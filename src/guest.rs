//! The WebAssembly side: reads the entry's JSON, calls SolidCraft's commands, reports the result.

use serde_json::{json, Value};

use crate::boards;
use crate::biscuit;
use crate::dovetail;
use crate::dowel::{self, Bore};
use crate::finger;
use crate::groove;
use crate::housing;
use crate::joint::{plan_on, Aabb, Block, Faces, Flat, Options, Position, Variant};
use crate::lap;
use crate::mark;
use crate::loose;
use crate::miter;
use crate::params;
use crate::scarf;
use crate::screw;
use crate::slant::Tool;
use crate::summary::{self, Summary};
use crate::tongue;

// The panel world (capability ui@0.1) brings the docked "Joints" panel. A panel action that opens
// a form needs SolidCraft 0.51 (tangency-labs/solidcraft#22044).
wit_bindgen::generate!({ world: "panel-plugin", path: "wit" });

#[path = "panel.rs"]
mod panel;

use craft::plugin::commands;
use craft::plugin::types::{CommandFailure, FieldFailure, PluginError};

struct Plugin;

export!(Plugin);

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        // What the plugin says, it says in the language of its package.
        run_entry(entry, params).map_err(|e| match e {
            PluginError::InvalidInput(f) => PluginError::InvalidInput(FieldFailure { field: f.field, reason: tr(&f.reason) }),
            PluginError::Trap(text) => PluginError::Trap(tr(&text)),
            PluginError::Unsupported(text) => PluginError::Unsupported(tr(&text)),
            other => other,
        })
    }
}

fn run_entry(entry: String, params: String) -> Result<String, PluginError> {
    // Each run starts its own count of host calls, with no body names known yet.
    CALLS.with(|c| c.set(0));
    READ.with(|c| c.set(0));
    NAMES.with(|n| *n.borrow_mut() = None);
    HIDDEN.with(|h| *h.borrow_mut() = None);
    FACES.with(|f| f.borrow_mut().clear());
    crate::units::set(None);
    if entry == "panel-refresh" {
        // SolidCraft 0.53 also calls this entry as the panel's design listener, with
        // `{"design": …}`, after each change while the panel is open: with at most 1,000,000 fuel,
        // and with no right to open the panel. It reads the summary, never the plugin's JSON.
        if params.contains("\"design\"") {
            return panel::listen();
        }
        // The Joinery workspace's on_enter hook (SolidCraft 0.55 and later) calls it too, with
        // `{"workspace": …}`: 1,000,000 fuel like a listener, but it may clear the table, so stale
        // rows of another design go away. The same entry, so no extra button on the ribbon.
        if params.contains("\"workspace\"") {
            return panel::enter();
        }
        panel::show()?;
        return panel::refresh();
    }
    crate::units::set(design_units().as_deref());
    let out = joint_entry(entry, params)?;
    // Every entry that changes the joints shows the change in the panel at once.
    panel::refresh()?;
    Ok(out)
}

impl exports::craft::plugin::ui_provider::Guest for Plugin {
    fn describe() -> craft::plugin::ui::Declarations {
        panel::declarations()
    }
    // A panel click runs the entry plugin/panel.json names, after this: a double click on a row
    // runs Edit a joint, which takes the joint of that row.
    fn on_event(event: craft::plugin::ui::UiEvent) -> Result<(), PluginError> {
        panel::clicked(event.row);
        Ok(())
    }
    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}

/// The design's length unit (`mm`, `in`…), or none when SolidCraft does not say: the plugin then
/// works and speaks in millimetres, as before 0.24.
fn design_units() -> Option<String> {
    let out = run_text("document.inspect", r#"{"timeline":false,"bodies":false}"#).ok()?;
    let found: Value = serde_json::from_str(&out).ok()?;
    found.get("units").and_then(Value::as_str).map(str::to_owned)
}

fn joint_entry(entry: String, params: String) -> Result<String, PluginError> {
    match entry.as_str() {
        "update-joints" => return update_joints(&params),
        "edit-joint" => return edit_joint(&params),
        "replace-joint" => return replace_joint(&params),
        "delete-joint" => return delete_joint(&params),
        "repeat-joint" => return repeat_joint(&params),
        "repeat-picked" => return repeat_picked(&params),
        _ => {}
    }
    // A form opened by "Edit a joint" names, in its greyed `replaces` field, the joint it
    // replaces when it runs on the same boards. The field is not one of the joint's settings.
    let (params, replaces) = without_replaces(&params);
    let mut kept = Joints::load()?;
    // A design last saved by 0.14 may still hold the pending edit in its document.
    let editing = replaces.map(|folder| json!({ "folder": folder })).or(kept.take_editing());
    let at = editing.and_then(|marker| kept.edited_by(&marker, &entry, &params));
    // The boards as the run finds them: one changed by hand since the plugin last saw it keeps
    // the other joints on it "to update" (see summary.rs).
    let before = prints_now()?;
    let mut touched = Vec::new();
    if let Some(i) = at {
        touched = kept.boards(i);
        kept.unmake(&[i])?;
    }
    let start = calls();
    let out = joint(&entry, &params)?;
    let folder = kept.keep_at(&entry, &params, at)?;
    kept.cost(at, calls() - start);
    let mut exempt = None;
    if folder.is_some() {
        let i = at.unwrap_or(kept.list().len() - 1);
        touched.extend(kept.boards(i));
        exempt = kept.folder(i);
    }
    sync_summary(&mut kept, &touched, &before, exempt.as_slice(), false)?;
    kept.save()?;
    show_hidden()?;
    let mut out: Value = serde_json::from_str(&out).unwrap_or_else(|_| json!({}));
    if let (Some(out), Some(folder)) = (out.as_object_mut(), folder) {
        out.insert("folder".into(), json!(folder));
        if at.is_some() {
            out.insert("replaced".into(), json!(true));
        }
    }
    Ok(out.to_string())
}

/// The joints: each entry, the English name of the timeline folder that holds one, and what makes
/// it. A new joint is one line here, its function and its planning module, and its entry in
/// plugin/plugin.json.
type MakeJoint = fn(&str) -> Result<String, PluginError>;
const JOINTS: [(&str, &str, MakeJoint); 13] = [
    ("mortise-tenon", "Mortise and tenon", mortise_tenon),
    ("loose-tenon", "Loose tenon", loose_tenon),
    ("groove", "Groove", groove),
    ("tongue-groove", "Tongue and groove", tongue_groove),
    ("housing", "Housing", housing),
    ("half-lap", "Half lap", half_lap),
    ("miter", "Miter", miter),
    ("scarf", "Scarf", scarf),
    ("box-joint", "Box joint", box_joint),
    ("dovetail", "Dovetail", dovetail),
    ("dowels", "Dowels", dowels),
    ("biscuits", "Biscuits", biscuits),
    ("screws", "Screws", screws),
];

/// The English name of a joint, for the timeline folder that holds it.
fn label(entry: &str) -> &str {
    JOINTS.iter().find(|(e, _, _)| *e == entry).map_or(entry, |(_, name, _)| name)
}

/// The joints this plugin made in the open design, kept in the design (capability `storage@0.1`)
/// so that "Update joints" can make them again on the boards as they are now: a joint's
/// features are plain boxes and cylinders at fixed sizes, so they do not follow the parameters.
/// Each joint's features sit in a timeline folder of their own. Each joint is kept as
/// `{entry, params, boards, folder, features, name}`; `boards` maps each field that names a
/// board (or a face) to what the joint used. Up to 0.14, a pending "Edit a joint" form was kept as
/// `editing` (its folder and entry); a form now carries it in `replaces`. An update that ran to its end leaves
/// `settled`, the fingerprint of what it made, so that the next one does nothing if nothing changed.
struct Joints {
    document: Value,
}

impl Joints {
    fn load() -> Result<Self, PluginError> {
        let got = run("storage.get", json!({}))?;
        let mut document = got.get("document").cloned().unwrap_or(Value::Null);
        if !document.get("joints").is_some_and(Value::is_array) {
            document = json!({ "joints": [] });
        }
        Ok(Self { document })
    }

    fn list(&mut self) -> &mut Vec<Value> {
        self.document["joints"].as_array_mut().expect("load makes a list")
    }

    fn take_editing(&mut self) -> Option<Value> {
        self.document.as_object_mut().and_then(|d| d.remove("editing"))
    }

    /// The joint that a pending "Edit a joint" form stands for, when this run of `entry` is on
    /// the same boards: that form was filled with the joint's own settings.
    fn edited_by(&mut self, marker: &Value, entry: &str, params: &str) -> Option<usize> {
        let p: Value = serde_json::from_str(params).ok()?;
        let folder = marker.get("folder")?.as_u64()?;
        let i = self.list().iter().position(|j| j.get("folder").and_then(Value::as_u64) == Some(folder))?;
        let joint = &self.list()[i];
        if joint.get("entry").and_then(Value::as_str) != Some(entry) {
            // "Replace with…": another kind of joint, on boards of the joint it replaces. A
            // groove names one of them only.
            let old = boards_of_record(joint);
            let given: Vec<&str> = PICK_FIELDS.iter().filter_map(|f| p.get(*f).and_then(one_board).map(str::trim)).collect();
            return (!given.is_empty() && given.iter().all(|g| old.iter().any(|o| o == g))).then_some(i);
        }
        let same = joint.get("boards").and_then(Value::as_object).is_some_and(|boards| {
            !boards.is_empty()
                && boards.iter().all(|(field, value)| {
                    let given = p.get(field).and_then(one_board).map(str::trim);
                    given.is_some_and(|given| value.as_str().is_some_and(|v| choice(v) == choice(given)))
                })
        });
        same.then_some(i)
    }

    /// The joints whose features are still in the timeline, by index.
    fn live(&mut self) -> Result<Vec<usize>, PluginError> {
        let there = feature_ids()?;
        Ok(self
            .list()
            .iter()
            .enumerate()
            .filter(|(_, j)| features_of(j).iter().any(|id| there.contains(id)))
            .map(|(i, _)| i)
            .collect())
    }

    /// Deletes the features and the folders of these joints. Their records stay, for the caller
    /// to replace or drop.
    fn unmake(&mut self, joints: &[usize]) -> Result<(), PluginError> {
        let there = feature_ids()?;
        let mut doomed = Vec::new();
        let mut folders = Vec::new();
        for &i in joints {
            let joint = &self.list()[i];
            let mine: Vec<u64> = features_of(joint).into_iter().filter(|id| there.contains(id)).collect();
            if !mine.is_empty() {
                doomed.extend(mine);
                folders.extend(joint.get("folder").and_then(Value::as_u64));
            }
        }
        if !doomed.is_empty() {
            run("timeline.delete", json!({ "features": doomed }))?;
            // The folders are empty now. A folder taken apart by hand (Ungroup) is gone, and
            // deleting it would fail: the README says to delete a joint's folder, not to ungroup it.
            run("timeline.delete", json!({ "groups": folders }))?;
        }
        Ok(())
    }

    /// Puts the features the entry just made in a folder, and records the joint with the names
    /// it resolved from the selection, so that it can run again without a selection: at `at` in
    /// the list (the joint it replaces), or at the end.
    fn keep_at(&mut self, entry: &str, params: &str, at: Option<usize>) -> Result<Option<String>, PluginError> {
        let Some(made) = folder(entry, params)? else { return Ok(None) };
        let record = json!({
            "entry": entry,
            "params": made.params,
            "boards": made.boards,
            "folder": made.id,
            "features": made.features,
            "name": made.name,
        });
        match at {
            Some(i) => self.list()[i] = record,
            None => self.list().push(record),
        }
        Ok(Some(made.name))
    }

    /// Notes in the joint just kept (at `at`, or the last one) how many host calls it took, so
    /// that "Update joints" knows whether it still fits in the run.
    fn cost(&mut self, at: Option<usize>, calls: usize) {
        let list = self.list();
        let i = at.unwrap_or(list.len().saturating_sub(1));
        if let Some(joint) = list.get_mut(i).and_then(Value::as_object_mut) {
            joint.insert("calls".into(), json!(calls));
        }
    }

    /// The joints an update stopped before, for lack of host calls: the next update makes them.
    fn take_pending(&mut self) -> Vec<Value> {
        match self.document.as_object_mut().and_then(|d| d.remove("pending")) {
            Some(Value::Array(pending)) => pending,
            _ => Vec::new(),
        }
    }

    /// The boards joint `i` joins, in the order of its form's fields.
    fn boards(&mut self, i: usize) -> Vec<String> {
        boards_of_record(&self.list()[i])
    }

    fn folder(&mut self, i: usize) -> Option<u64> {
        self.list()[i].get("folder").and_then(Value::as_u64)
    }

    fn name(&mut self, i: usize) -> String {
        self.list()[i].get("name").and_then(Value::as_str).unwrap_or_default().to_owned()
    }

    /// The joint a user means: part of its folder's name, or, when that is empty, the joint of
    /// the selected boards.
    fn find(&mut self, text: Option<&str>) -> Result<usize, PluginError> {
        let live = self.live()?;
        let names: Vec<(usize, String)> = live.iter().map(|&i| (i, self.name(i))).collect();
        let listed = || {
            if names.is_empty() {
                "this design has no joint made by this plugin since version 0.12.0".to_owned()
            } else {
                format!("the joints are: {}", names.iter().map(|(_, n)| format!("`{n}`")).collect::<Vec<_>>().join(", "))
            }
        };
        let found: Vec<usize> = match text {
            Some(text) => {
                let lower = text.to_lowercase();
                let exact: Vec<usize> = names.iter().filter(|(_, n)| n.to_lowercase() == lower).map(|(i, _)| *i).collect();
                if exact.is_empty() {
                    names.iter().filter(|(_, n)| n.to_lowercase().contains(&lower)).map(|(i, _)| *i).collect()
                } else {
                    exact
                }
            }
            None => {
                let picked = selected_bodies()?;
                if picked.is_empty() {
                    return Err(invalid("joint", format!("select the boards of the joint, or type part of its folder name; {}", listed())));
                }
                live.iter()
                    .copied()
                    .filter(|&i| {
                        let boards: Vec<String> = self.list()[i]
                            .get("boards")
                            .and_then(Value::as_object)
                            .map(|b| b.iter().filter(|(f, _)| f.as_str() != "face").filter_map(|(_, v)| v.as_str().map(str::to_owned)).collect())
                            .unwrap_or_default();
                        picked.iter().all(|name| boards.contains(name))
                    })
                    .collect()
            }
        };
        match found.as_slice() {
            [i] => Ok(*i),
            [] => Err(invalid("joint", format!("no joint matches; {}", listed()))),
            many => Err(invalid(
                "joint",
                format!(
                    "{} joints match: {}. Type more of the folder name",
                    many.len(),
                    many.iter().map(|&i| format!("`{}`", self.name(i))).collect::<Vec<_>>().join(", ")
                ),
            )),
        }
    }

    fn save(&self) -> Result<(), PluginError> {
        run("storage.set", json!({ "document": self.document })).map(|_| ())
    }
}

/// The boards a joint's record names (its `boards`, without the face), in the order of the form.
fn boards_of_record(joint: &Value) -> Vec<String> {
    let fields: Vec<(String, String)> = joint
        .get("boards")
        .and_then(Value::as_object)
        .map(|b| b.iter().filter(|(f, _)| f.as_str() != "face").filter_map(|(f, v)| one_board(v).map(|n| (f.clone(), n.trim().to_owned()))).collect())
        .unwrap_or_default();
    summary::ordered_boards(&fields)
}

/// The panel's rows: the joints made, then those an update stopped before.
fn rows_of(kept: &mut Joints) -> Vec<summary::Row> {
    let row = |j: &Value, folder: Option<u64>| summary::Row {
        folder,
        entry: j.get("entry").and_then(Value::as_str).unwrap_or_default().to_owned(),
        name: j.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(),
        boards: boards_of_record(j),
    };
    let mut rows: Vec<summary::Row> = kept.list().iter().map(|j| row(j, j.get("folder").and_then(Value::as_u64))).collect();
    if let Some(Value::Array(pending)) = kept.document.get("pending") {
        rows.extend(pending.iter().map(|j| row(j, None)));
    }
    rows
}

/// The text a command returns, unparsed: the summary reads it without the cost of a JSON parser.
fn run_text(command: &str, args: &str) -> Result<String, PluginError> {
    CALLS.with(|c| c.set(c.get() + 1));
    commands::run(command, args)
}

/// The measure of every body, as SolidCraft writes it.
fn measure_text() -> Result<String, PluginError> {
    run_text("inspect.measure", "{}")
}

/// A print of every body as it is now (see `summary::body_prints`).
fn prints_now() -> Result<Vec<(String, u64)>, PluginError> {
    Ok(summary::body_prints(&measure_text()?))
}

/// The design's signature (see `summary::signature`), from a measure already read.
fn signature(measure: &str) -> Result<u64, PluginError> {
    Ok(summary::signature(measure, &parameters_text()?))
}

/// The user's parameters, as SolidCraft writes them.
fn parameters_text() -> Result<String, PluginError> {
    run_text("parameters.list", r#"{"filter":"user"}"#)
}

/// The panel's summary as the last run that changed the joints left it; none in a design last
/// changed by 0.16 or earlier. Only a missing blob (`InvalidInput`) means none: any other storage
/// error fails the run, rather than being taken for a design without a summary.
fn read_summary() -> Result<Option<Summary>, PluginError> {
    match craft::plugin::storage::get_blob(None, summary::FILE, 0, 1 << 20) {
        Ok(bytes) => Ok(std::str::from_utf8(&bytes).ok().and_then(Summary::parse)),
        Err(PluginError::InvalidInput(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Writes the panel's summary after a run that changed the joints: the rows, and the prints of
/// the `touched` boards (all of them when `settle`, after an update). Part of the run's undo step.
fn sync_summary(kept: &mut Joints, touched: &[String], before: &[(String, u64)], exempt: &[u64], settle: bool) -> Result<(), PluginError> {
    let old = read_summary()?;
    let fresh = old.is_none();
    let mut s = old.unwrap_or_default();
    s.rows = rows_of(kept);
    let text = measure_text()?;
    let now = summary::body_prints(&text);
    s.sign = Some(signature(&text)?);
    if settle || fresh {
        s.settle(&now);
    } else {
        s.record(touched, before, &now, exempt);
    }
    craft::plugin::storage::put_blob(summary::FILE, s.to_text().as_bytes(), false, false).map(|_| ())
}

fn features_of(joint: &Value) -> Vec<u64> {
    joint.get("features").and_then(Value::as_array).map(|ids| ids.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

/// A joint's timeline folder, made from the features the entry made.
struct Made {
    id: u64,
    features: Vec<u64>,
    name: String,
    /// The entry's params, with the boards and face it took from the selection.
    params: Value,
    /// Each field that names a board or a face, and what the joint used.
    boards: serde_json::Map<String, Value>,
}

/// Groups the features made since the entry began in one timeline folder.
fn folder(entry: &str, params: &str) -> Result<Option<Made>, PluginError> {
    let features = CREATED.with(|c| std::mem::take(&mut *c.borrow_mut()));
    let resolved = RESOLVED.with(|r| std::mem::take(&mut *r.borrow_mut()));
    if features.is_empty() {
        return Ok(None);
    }
    let mut stored: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    if !stored.is_object() {
        stored = json!({});
    }
    let mut names = Vec::new();
    let mut boards = serde_json::Map::new();
    for (field, value) in resolved {
        if let Some(name) = value.as_str().filter(|_| field != "face") {
            names.push(name.to_owned());
        }
        stored[&field] = value.clone();
        boards.insert(field, value);
    }
    let name = format!("{}: {}", label(entry), names.join(" / "));
    let made = run("timeline.group", json!({ "name": name, "features": features }))?;
    let id = made
        .get("group")
        .and_then(Value::as_u64)
        .ok_or_else(|| PluginError::Trap("timeline.group returned no folder id".into()))?;
    Ok(Some(Made { id, features, name, params: stored, boards }))
}

/// The ids of the features in the timeline. A command that fails ends the plugin's whole run, so
/// what is still there is read, never tried.
fn feature_ids() -> Result<Vec<u64>, PluginError> {
    let doc = run(
        "document.inspect",
        json!({ "timeline": "summary", "bodies": false, "measure": false, "sketches": false, "joints": false }),
    )?;
    Ok(doc
        .get("timeline")
        .and_then(Value::as_array)
        .map(|features| features.iter().filter_map(|f| f.get("id").and_then(Value::as_u64)).collect())
        .unwrap_or_default())
}

/// What an update depends on, in one line: each joint's features, and the volume, area and box of
/// every body, rounded to a thousandth. Equal after a parameter changed back, different after
/// anything moved, grew or was cut. None when the bodies cannot be measured: then it is not known.
fn fingerprint(kept: &mut Joints) -> Option<String> {
    let measured = run("inspect.measure", json!({})).ok()?;
    let mut text = String::new();
    for joint in kept.list().iter() {
        text.push_str(&format!("{:?};", features_of(joint)));
    }
    let round = |v: Option<&Value>| v.and_then(Value::as_f64).map_or(String::from("-"), |x| format!("{:.3}", x));
    for body in measured.get("bodies").and_then(Value::as_array)? {
        text.push_str(body.get("name").and_then(Value::as_str).unwrap_or_default());
        text.push('|');
        text.push_str(&round(body.get("volume_mm3")));
        text.push('|');
        text.push_str(&round(body.get("area_mm2")));
        for corner in ["min", "max"] {
            for i in 0..3 {
                text.push('|');
                text.push_str(&round(body.get("bbox").and_then(|b| b.get(corner)).and_then(|c| c.get(i))));
            }
        }
        text.push(';');
    }
    // FNV-1a: a short, stable digest of that line, kept in the design instead of the line.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    Some(format!("{hash:016x}"))
}

/// Makes every joint again, in the order they were made, on the boards as they are now: deletes
/// each joint's features and folder, then runs its entry with the params it was made with. A
/// joint whose features were all deleted by hand (with its folder) is forgotten. All of it is one
/// undo step, and a joint that no longer fits stops it with that joint's name, changing nothing.
/// When nothing changed since the last update ran to its end, it does nothing, unless `force`.
fn update_joints(params: &str) -> Result<String, PluginError> {
    let p = serde_json::from_str::<Value>(params).unwrap_or(Value::Null);
    // The window sends its check box; a script that leaves it out never gets a window back.
    let reopen = p.get("reopen").and_then(Value::as_bool).unwrap_or(false);
    let force = p.get("force").and_then(Value::as_bool).unwrap_or(false);
    let mut kept = Joints::load()?;
    kept.take_editing();
    // An update that ran out of host calls left the rest of its joints here: finish those first,
    // in their order, without touching the ones it already made again.
    let pending = kept.take_pending();
    let settled = kept.document.as_object_mut().and_then(|d| d.remove("settled"));
    let (queue, forgotten) = if pending.is_empty() {
        let total = kept.list().len();
        let live = kept.live()?;
        // Nothing changed since the last update ran to its end: the same joints, all still there,
        // on bodies of the same sizes. Making them again would only take the design apart for a
        // while, run after run, to put it back as it was.
        if !force && live.len() == total {
            if let (Some(settled), Some(now)) = (settled.as_ref(), fingerprint(&mut kept)) {
                if settled.as_str() == Some(now.as_str()) {
                    if read_summary()?.is_none() {
                        sync_summary(&mut kept, &[], &[], &[], true)?;
                    }
                    craft::plugin::log::log(craft::plugin::log::Level::Info, "Nothing changed since the last update: no joint made again.");
                    return Ok(json!({ "updated": 0, "remaining": 0, "forgotten": 0, "joints": [], "unchanged": true }).to_string());
                }
            }
        }
        kept.unmake(&live)?;
        let joints: Vec<Value> = live.iter().map(|&i| kept.list()[i].clone()).collect();
        kept.list().clear();
        (joints, total - live.len())
    } else {
        (pending, 0)
    };
    let mut names = Vec::new();
    let mut left = Vec::new();
    let budget = update_budget(&p);
    for (k, joint) in queue.iter().enumerate() {
        let need = joint.get("calls").and_then(Value::as_u64).map_or(CALL_GUESS, |c| c as usize + 4);
        if k > 0 && !room(need, budget) {
            left = queue[k..].to_vec();
            break;
        }
        let entry = joint.get("entry").and_then(Value::as_str).unwrap_or_default().to_owned();
        let params = joint.get("params").cloned().unwrap_or_else(|| json!({})).to_string();
        let was = joint.get("name").and_then(Value::as_str).unwrap_or(&entry).to_owned();
        // The job's row in the operations panel shows which joint is being made, and how far along.
        craft::plugin::control::progress(k as f32 / queue.len() as f32, &format!("{was} ({}/{})", k + 1, queue.len()));
        let start = calls();
        joint_named(&entry, &params, &was)?;
        if let Some(name) = kept.keep_at(&entry, &params, None)? {
            kept.cost(None, calls() - start);
            names.push(name);
        }
    }
    if !left.is_empty() {
        craft::plugin::log::log(
            craft::plugin::log::Level::Warn,
            &format!("{} joints made again, {} left: run Update joints again to finish.", names.len(), left.len()),
        );
        kept.document["pending"] = json!(left);
    } else if let Some(now) = fingerprint(&mut kept) {
        kept.document["settled"] = json!(now);
    }
    sync_summary(&mut kept, &[], &[], &[], true)?;
    kept.save()?;
    if reopen && !left.is_empty() {
        // The app shows only "finished": the window coming back is what says joints are left.
        craft::plugin::forms::open("update-joints", &json!({ "reopen": true }).to_string())?;
    }
    Ok(json!({ "updated": names.len(), "remaining": left.len(), "forgotten": forgotten, "joints": names }).to_string())
}

/// The host calls "Update joints" plans for: a job's. A script may pass a smaller `call_budget`
/// (not in the window) to try the update in several runs, as on a host that gave it only
/// an ordinary run's 256 calls: the joints left wait in the design for the next run.
fn update_budget(p: &Value) -> usize {
    p.get("call_budget").and_then(Value::as_u64).map_or(JOB_CALL_BUDGET, |b| (b as usize).max(CALL_RESERVE + CALL_GUESS))
}

/// The params without the `replaces` field of an "Edit a joint" form, and the folder that field
/// names: "Mortise and tenon: Rail / Stile [12]" names folder 12.
fn without_replaces(params: &str) -> (String, Option<u64>) {
    let Ok(mut p) = serde_json::from_str::<Value>(params) else { return (params.to_owned(), None) };
    let Some(text) = p.as_object_mut().and_then(|o| o.remove("replaces")) else { return (params.to_owned(), None) };
    let folder = text.as_str().and_then(folder_in);
    (p.to_string(), folder)
}

/// The folder a joint's tag names: "Mortise and tenon: Rail / Stile [12]" names folder 12.
fn folder_in(text: &str) -> Option<u64> {
    text.trim().strip_suffix(']').and_then(|t| t.rsplit_once('[')).and_then(|(_, id)| id.trim().parse().ok())
}

/// A joint's name with its folder, as the forms carry it: "Mortise and tenon: Rail / Stile [12]".
fn tag(kept: &mut Joints, i: usize) -> String {
    let name = kept.name(i);
    kept.folder(i).map_or(name.clone(), |f| format!("{name} [{f}]"))
}

/// The joint an entry is about: the panel row clicked or picked (SolidCraft 0.53 sends the picked
/// row with a button), a tag with its folder, part of its folder's name, or the selected boards.
fn pick_joint(kept: &mut Joints, p: &Value) -> Result<usize, PluginError> {
    let text = p.get("joint").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty());
    if let Some(folder) = text.and_then(folder_in) {
        if let Some(i) = (0..kept.list().len()).find(|&i| kept.folder(i) == Some(folder)) {
            return Ok(i);
        }
    }
    let row = if text.is_none() { panel::clicked_joint(kept)? } else { None };
    match row {
        Some(i) => Ok(i),
        None => kept.find(text),
    }
}

/// The entry of a kind of joint, by its name in English ("Dovetail") or its id ("dovetail").
fn entry_of_kind(kind: &str) -> Option<&'static str> {
    JOINTS.iter().find(|(e, name, _)| *e == kind || name.eq_ignore_ascii_case(kind)).map(|(e, _, _)| *e)
}

/// Deletes a joint: its features and its folder leave the timeline, and the plugin forgets it.
/// The boards are as they were before the joint. One undo brings it back.
fn delete_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    let mut kept = Joints::load()?;
    kept.take_editing();
    let i = pick_joint(&mut kept, &p)?;
    let name = kept.name(i);
    let touched = kept.boards(i);
    let before = prints_now()?;
    kept.unmake(&[i])?;
    kept.list().remove(i);
    sync_summary(&mut kept, &touched, &before, &[], false)?;
    kept.save()?;
    Ok(json!({ "deleted": name }).to_string())
}

/// "Replace with…": another kind of joint on the same boards, in place of this one. Clicked in
/// the panel or the ribbon, it opens its own form to pick the kind; run, it opens that kind's
/// form, filled with the boards and carrying the joint it replaces in `replaces`, as Edit a joint
/// does. A script gives `with` and the new joint's `settings`, and the joint is replaced at once.
fn replace_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    let mut kept = Joints::load()?;
    kept.take_editing();
    let i = pick_joint(&mut kept, &p)?;
    let name = kept.name(i);
    let tagged = tag(&mut kept, i);
    // A panel button sends its event, not the form's fields: open the form to pick the kind.
    let with = if p.get("event").is_some() { None } else { p.get("with").and_then(Value::as_str).map(choice).filter(|k| !k.is_empty()) };
    let Some(kind) = with else {
        craft::plugin::forms::open("replace-joint", &json!({ "joint": tagged }).to_string())?;
        return Ok(json!({ "replacing": name }).to_string());
    };
    let entry = entry_of_kind(kind).ok_or_else(|| invalid("with", format!("unknown kind of joint `{kind}`")))?;
    let boards = kept.boards(i);
    let mut stored = json!({});
    for (field, board) in summary::pick_fields(entry).iter().zip(&boards) {
        stored[*field] = json!(board);
    }
    if let Some(settings) = p.get("settings") {
        let Some(settings) = settings.as_object() else {
            return Err(invalid("settings", "expected an object of the new joint's fields and their values"));
        };
        for (field, value) in settings {
            stored[field] = value.clone();
        }
        let stored = stored.to_string();
        let before = prints_now()?;
        let mut touched = boards;
        kept.unmake(&[i])?;
        let start = calls();
        joint_named(entry, &stored, &name)?;
        let now = kept.keep_at(entry, &stored, Some(i))?;
        kept.cost(Some(i), calls() - start);
        touched.extend(kept.boards(i));
        let exempt = kept.folder(i);
        sync_summary(&mut kept, &touched, &before, exempt.as_slice(), false)?;
        kept.save()?;
        return Ok(json!({ "replaced": name, "by": now }).to_string());
    }
    stored["replaces"] = json!(tagged);
    as_picks(&mut stored);
    craft::plugin::forms::open(entry, &stored.to_string())?;
    Ok(json!({ "replacing": name, "with": entry }).to_string())
}

/// "Repeat a joint": makes the joint picked again, with the same settings, on every pair of a first
/// and a second board that touch. One joint and one record per pair, all of it one undo step. It is a
/// long job, as Update joints, so the 30 s of an ordinary run do not bound it. A pair that already
/// has a joint of this kind is left alone: the joint repeated may be among the boards, and a second
/// run makes only what is missing. A script may give the kind in `with` and its `settings` instead of
/// a joint, or on top of one.
fn repeat_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let mut kept = Joints::load()?;
    kept.take_editing();
    let with = p.get("with").and_then(Value::as_str).map(choice).filter(|k| !k.is_empty());
    let (entry, mut stored) = match with {
        Some(kind) => (entry_of_kind(kind).ok_or_else(|| invalid("with", format!("unknown kind of joint `{kind}`")))?, json!({})),
        None => {
            let i = pick_to_repeat(&mut kept, &p)?;
            let joint = &kept.list()[i];
            let kind = joint.get("entry").and_then(Value::as_str).unwrap_or_default();
            let entry = entry_of_kind(kind).ok_or_else(|| invalid("joint", format!("unknown kind of joint `{kind}`")))?;
            (entry, joint.get("params").cloned().unwrap_or_else(|| json!({})))
        }
    };
    let [one, other] = summary::pick_fields(entry) else {
        return Err(invalid("joint", "a groove is cut in one board; only a joint between two boards can be repeated"));
    };
    if let Some(settings) = p.get("settings") {
        let Some(settings) = settings.as_object() else {
            return Err(invalid("settings", "expected an object of the joint's fields and their new values"));
        };
        for (field, value) in settings {
            stored[field] = value.clone();
        }
    }
    // Only boards that touch are joined: none is moved.
    stored["align"] = json!(false);

    let (firsts, seconds) = (many(&p, "first")?, many(&p, "second")?);
    let named: Vec<(&str, &str)> = firsts.iter().map(|n| ("first", n.as_str())).chain(seconds.iter().map(|n| ("second", n.as_str()))).collect();
    known(&named)?;
    let measured = run("inspect.measure", json!({}))?;
    let boxed = |names: &[String]| names.iter().map(|n| bbox(&measured, n)).collect::<Result<Vec<_>, _>>();
    // Found before anything is cut: a tenon or a finger changes its board's box.
    let (first_boxes, second_boxes) = (boxed(&firsts)?, boxed(&seconds)?);
    let pairs = boards::pairs(&first_boxes, &second_boxes, |a, b| firsts[a] == seconds[b], |a, b, c, d| {
        firsts[a] == seconds[d] && firsts[c] == seconds[b]
    });
    let alone: Vec<&String> = (0..firsts.len()).filter(|a| pairs.iter().all(|(x, _)| x != a)).map(|a| &firsts[a]).collect();
    if pairs.is_empty() {
        return Err(invalid("first", "none of the first boards touches one of the second boards; move them against each other, where the joints go"));
    }
    let live = kept.live()?;
    let mut joined: Vec<Vec<String>> = Vec::new();
    for i in live {
        if kept.list()[i].get("entry").and_then(Value::as_str) == Some(entry) {
            joined.push(kept.boards(i));
        }
    }
    let total = pairs.len();
    // Screws picked the other way round, a shelf then the side it stands against, would run through the
    // shelf from end to end: that pair is taken as side, then shelf. The other joints take either order.
    let backwards = |a: usize, b: usize| entry == "screws" && crate::screw::backwards(&first_boxes[a], &second_boxes[b]);
    let todo: Vec<(&String, &String, bool)> = pairs
        .iter()
        .map(|&(a, b)| if backwards(a, b) { (&seconds[b], &firsts[a], true) } else { (&firsts[a], &seconds[b], false) })
        .filter(|(a, b, _)| !joined.iter().any(|boards| boards.contains(a) && boards.contains(b)))
        .collect();
    let already = total - todo.len();

    let before = prints_now()?;
    let budget = update_budget(&p);
    let (mut names, mut touched, mut fresh, mut swapped) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut need = CALL_GUESS;
    for (k, (a, b, turned)) in todo.iter().enumerate() {
        if k > 0 && !room(need, budget) {
            break;
        }
        let was = format!("{}: {a} / {b}", label(entry));
        craft::plugin::control::progress(k as f32 / todo.len() as f32, &format!("{was} ({}/{})", k + 1, todo.len()));
        stored[*one] = json!(a);
        stored[*other] = json!(b);
        let params = stored.to_string();
        let start = calls();
        joint(entry, &params).map_err(|e| explained(e, |reason| format!("`{was}` cannot be made, so nothing was changed: {reason}")))?;
        if let Some(name) = kept.keep_at(entry, &params, None)? {
            need = need.max(calls() - start + 4);
            kept.cost(None, calls() - start);
            let i = kept.list().len() - 1;
            fresh.extend(kept.folder(i));
            if *turned {
                swapped.push(name.clone());
            }
            names.push(name);
        }
        touched.extend([(*a).clone(), (*b).clone()]);
    }
    let remaining = todo.len() - names.len();
    let note = |level, text: String| craft::plugin::log::log(level, &tr(&text));
    use craft::plugin::log::Level;
    if remaining > 0 {
        note(Level::Warn, format!("{} joints made, {remaining} left: run Repeat a joint again on the same boards to finish.", names.len()));
    }
    if !swapped.is_empty() {
        let list = swapped.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
        note(Level::Info, format!("screwed the other way round, as the screws only fit through the second board: {list}"));
    }
    if already > 0 {
        note(Level::Info, format!("{already} pairs already have this kind of joint: left as they are."));
    }
    if !alone.is_empty() {
        let list = alone.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
        note(Level::Warn, format!("these boards touch none of the second boards, so they got no joint: {list}"));
    }
    if !names.is_empty() {
        sync_summary(&mut kept, &touched, &before, &fresh, false)?;
        kept.save()?;
    }
    Ok(json!({
        "kind": entry,
        "made": names.len(),
        "remaining": remaining,
        "already_joined": already,
        "touching_none": alone,
        "swapped": swapped,
        "joints": names,
    })
    .to_string())
}

/// The joint to repeat: the one named or picked, or the only one in the design.
fn pick_to_repeat(kept: &mut Joints, p: &Value) -> Result<usize, PluginError> {
    let named = p.get("joint").and_then(Value::as_str).is_some_and(|t| !t.trim().is_empty());
    match kept.live()?.as_slice() {
        [only] if !named => Ok(*only),
        _ => pick_joint(kept, p),
    }
}

/// The panel's **Repeat…**: opens the form of Repeat a joint with the joint of the row picked. An entry
/// of its own, as Repeat a joint is a long job: SolidCraft runs a job apart from the click, and the row
/// clicked does not reach it.
fn repeat_picked(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    let mut kept = Joints::load()?;
    let i = pick_to_repeat(&mut kept, &p)?;
    let tagged = tag(&mut kept, i);
    craft::plugin::forms::open("repeat-joint", &json!({ "joint": tagged }).to_string())?;
    Ok(json!({ "repeating": tagged }).to_string())
}

/// The boards a field with several picks gives, each once: names, or what a pick sends (see
/// `one_board`).
fn many(p: &Value, field: &str) -> Result<Vec<String>, PluginError> {
    let mut names: Vec<String> = Vec::new();
    for item in p.get(field).and_then(Value::as_array).into_iter().flatten() {
        let name = one_board(&json!([item])).map(str::trim).unwrap_or_default().to_owned();
        if name.is_empty() {
            return Err(invalid(field, "expected the names of the boards"));
        }
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        return Err(invalid(field, "pick one board or more"));
    }
    Ok(names)
}

/// Opens a joint's own form, filled with the settings it was made with. Run in that form, on the
/// same boards, replaces the joint in place. A script cannot open a form: it gives the settings
/// to change in `settings`, and the joint is made again with them at once.
fn edit_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let mut kept = Joints::load()?;
    kept.take_editing();
    let text = p.get("joint").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty());
    // From the panel: the joint of the row that was double clicked.
    let row = if text.is_none() { panel::clicked_joint(&mut kept)? } else { None };
    let i = match row {
        Some(i) => i,
        None => kept.find(text)?,
    };
    let joint = kept.list()[i].clone();
    let entry = joint.get("entry").and_then(Value::as_str).unwrap_or_default().to_owned();
    let name = kept.name(i);
    let mut stored = joint.get("params").cloned().unwrap_or_else(|| json!({}));
    if let Some(settings) = p.get("settings") {
        let Some(settings) = settings.as_object() else {
            return Err(invalid("settings", "expected an object of the joint's fields and their new values"));
        };
        for (field, value) in settings {
            stored[field] = value.clone();
        }
        let stored = stored.to_string();
        let before = prints_now()?;
        let mut touched = kept.boards(i);
        kept.unmake(&[i])?;
        joint_named(&entry, &stored, &name)?;
        let now = kept.keep_at(&entry, &stored, Some(i))?;
        touched.extend(kept.boards(i));
        let exempt = kept.folder(i);
        sync_summary(&mut kept, &touched, &before, exempt.as_slice(), false)?;
        kept.save()?;
        return Ok(json!({ "edited": now }).to_string());
    }
    // Nothing is written here: a form opened by a run that changed the design would ask to be
    // checked, and applied twice. The form itself carries the joint it replaces.
    if let Some(folder) = joint.get("folder").and_then(Value::as_u64) {
        stored["replaces"] = json!(format!("{name} [{folder}]"));
    }
    as_picks(&mut stored);
    craft::plugin::forms::open(&entry, &stored.to_string())?;
    Ok(json!({ "editing": name }).to_string())
}

/// The fields of a joint's form that pick a board in the view, as Extrude picks its profiles.
const PICK_FIELDS: [&str; 6] = ["rail", "stile", "first", "second", "body", "panel"];

/// A joint keeps its boards by name. Its form takes a picked board, so the names go back into the
/// form as picks; a joint made before the form picked is read the same way.
fn as_picks(stored: &mut Value) {
    for field in PICK_FIELDS {
        let Some(name) = stored.get(field).and_then(Value::as_str).map(str::trim).map(str::to_owned) else { continue };
        if name.is_empty() {
            if let Some(map) = stored.as_object_mut() {
                map.remove(field);
            }
        } else {
            stored[field] = json!([{ "type": "body", "name": name }]);
        }
    }
}

/// Runs one joint again, and names it in the error when it no longer fits.
fn joint_named(entry: &str, params: &str, name: &str) -> Result<String, PluginError> {
    joint(entry, params).map_err(|e| explained(e, |reason| format!("`{name}` cannot be made again, so nothing was changed: {reason}")))
}

/// An error with its reason put in a sentence that names the joint.
fn explained(e: PluginError, say: impl Fn(String) -> String) -> PluginError {
    match e {
        PluginError::InvalidInput(f) => invalid(&f.field, say(f.reason)),
        PluginError::CommandFailed(f) => PluginError::CommandFailed(CommandFailure { command: f.command, reason: say(f.reason) }),
        other => other,
    }
}

/// Runs one joint entry. Each run starts afresh: the bodies of the design, the features made
/// and the names taken from the selection are those of this joint only.
fn joint(entry: &str, params: &str) -> Result<String, PluginError> {
    BEFORE.with(|b| *b.borrow_mut() = None);
    CREATED.with(|c| c.borrow_mut().clear());
    RESOLVED.with(|r| r.borrow_mut().clear());
    match JOINTS.iter().find(|(e, _, _)| *e == entry) {
        Some((_, _, make)) => make(params),
        None => Err(invalid("entry", format!("unknown entry `{entry}`"))),
    }
}

/// A note in SolidCraft's plugin log: what was made, but against common practice.
fn warn(message: &str) {
    craft::plugin::log::log(craft::plugin::log::Level::Warn, &tr(message));
}

/// A message in the package's language: the French package is built with the feature `fr`, and
/// carries the templates of plugin/messages/fr.json (see src/lang.rs).
fn tr(message: &str) -> String {
    // Lengths in the design's unit, after the translation: the templates name millimetres.
    let decimal = if cfg!(feature = "fr") { ',' } else { '.' };
    crate::units::say(&translated(message), decimal)
}

fn translated(message: &str) -> String {
    #[cfg(feature = "fr")]
    {
        thread_local! {
            static FRENCH: crate::lang::Language = {
                let templates: serde_json::Map<String, Value> =
                    serde_json::from_str(include_str!("../plugin/messages/fr.json")).unwrap_or_default();
                let templates = templates.iter().filter_map(|(english, french)| french.as_str().map(|f| crate::lang::Template::new(english, f)));
                crate::lang::Language::new(templates.collect(), ',')
            };
        }
        FRENCH.with(|french| french.translate(message))
    }
    #[cfg(not(feature = "fr"))]
    message.to_owned()
}

fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.into() })
}

/// The one board a field gives: a name, a list of one name, or what a selection field sends when
/// a board is picked in the view (a body by its name, a face or an edge by the body it belongs to).
fn one_board(v: &Value) -> Option<&str> {
    match v {
        Value::String(name) => Some(name),
        Value::Array(items) => match items.as_slice() {
            [Value::String(name)] => Some(name),
            [Value::Object(pick)] => {
                let key = if pick.get("type").and_then(Value::as_str) == Some("body") { "name" } else { "body" };
                pick.get(key).and_then(Value::as_str)
            }
            _ => None,
        },
        _ => None,
    }
}

/// One body name, typed or picked (see `one_board`).
fn body(p: &Value, field: &str) -> Result<String, PluginError> {
    match p.get(field).and_then(one_board).map(str::trim) {
        Some(name) if !name.is_empty() => Ok(name.to_owned()),
        _ => Err(invalid(field, "expected the name of one body")),
    }
}

/// The script value of a choice. A translated package shows "classique (classic)": the value is
/// then the text in the last brackets.
fn choice(text: &str) -> &str {
    let text = text.trim();
    match (text.rfind('('), text.strip_suffix(')')) {
        (Some(open), Some(inner)) => inner[open + 1..].trim(),
        _ => text,
    }
}

/// A body name, or `None` when the field is left empty.
fn named(p: &Value, field: &str) -> Result<Option<String>, PluginError> {
    match p.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(name)) if name.trim().is_empty() => Ok(None),
        Some(Value::Array(names)) if names.is_empty() => Ok(None),
        Some(_) => body(p, field).map(Some),
    }
}

/// What is selected in SolidCraft, in the order it was picked.
fn selection(detail: bool) -> Result<Vec<Value>, PluginError> {
    let got = run("selection.get", json!({ "detail": detail }))?;
    Ok(got.get("items").and_then(Value::as_array).cloned().unwrap_or_default())
}

/// The bodies that are selected, or that own a selected face or edge, each one once.
fn selected_bodies() -> Result<Vec<String>, PluginError> {
    let mut names: Vec<String> = Vec::new();
    for item in selection(false)? {
        let key = if item.get("type").and_then(Value::as_str) == Some("body") { "name" } else { "body" };
        if let Some(name) = item.get(key).and_then(Value::as_str) {
            if !names.iter().any(|n| n == name) {
                names.push(name.to_owned());
            }
        }
    }
    Ok(names)
}

/// The two bodies of a joint: typed in the two fields, or the two that are selected, in order.
fn two(p: &Value, first: &str, second: &str) -> Result<(String, String), PluginError> {
    let (a, b) = match (named(p, first)?, named(p, second)?) {
        (Some(a), Some(b)) => (a, b),
        (None, None) => {
            let mut picked = selected_bodies()?;
            if picked.len() != 2 {
                return Err(invalid(
                    first,
                    format!(
                        "select two bodies, the {first} one first, or type both names ({} selected)",
                        picked.len()
                    ),
                ));
            }
            let b = picked.remove(1);
            (picked.remove(0), b)
        }
        (None, Some(_)) => return Err(invalid(first, "expected the name of one body")),
        (Some(_), None) => return Err(invalid(second, "expected the name of one body")),
    };
    if a == b {
        return Err(invalid(second, "the joint needs two different bodies"));
    }
    resolved(first, json!(a));
    resolved(second, json!(b));
    Ok((a, b))
}

fn number(p: &Value, field: &str) -> Result<Option<f64>, PluginError> {
    params::number(p, field).map_err(|reason| invalid(field, reason))
}

fn length(p: &Value, field: &str) -> Result<Option<f64>, PluginError> {
    params::length(p, field).map_err(|reason| invalid(field, reason))
}

fn count(p: &Value, field: &str) -> Result<Option<u32>, PluginError> {
    params::count(p, field).map_err(|reason| invalid(field, reason))
}

/// The row of dowels, screws or biscuits: its distances from the edges, its max pitch or its step.
fn spacing(p: &Value) -> Result<boards::Spacing, PluginError> {
    // In an inch design a form reads a bare 96 as 96 inches: one fastener, and no reason why.
    for field in ["max_pitch", "step"] {
        if let Some(v) = length(p, field)?.filter(|v| *v > boards::WIDEST_PITCH) {
            return Err(invalid(field, format!("{v:.3} mm between two centres is too much; if you meant millimetres, type the unit after the number")));
        }
    }
    Ok(boards::Spacing {
        front: length(p, "front_distance")?,
        back: length(p, "back_distance")?,
        max_pitch: length(p, "max_pitch")?,
        step: length(p, "step")?,
        flip: flag(p, "flip_front", false)?,
    })
}

/// The wood field of a dovetail or of screws: empty or `any` keeps the defaults.
fn wood(p: &Value) -> Result<boards::Wood, PluginError> {
    match p.get("wood") {
        None | Some(Value::Null) => Ok(boards::Wood::Any),
        Some(v) => v.as_str().map(choice).and_then(boards::Wood::parse).ok_or_else(|| invalid("wood", "expected any, softwood or hardwood")),
    }
}

fn flag(p: &Value, field: &str, default: bool) -> Result<bool, PluginError> {
    params::flag(p, field, default).map_err(|reason| invalid(field, reason))
}

/// The two boards of a joint: their names, bounding boxes and volumes, and how far the first
/// one was moved.
struct Pair {
    first: String,
    second: String,
    a: Aabb,
    b: Aabb,
    volume_a: f64,
    volume_b: f64,
    moved: [f64; 3],
}

/// A length in mm to six decimals: the box and cylinder inputs keep float noise out of the design.
fn r(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

/// A length for a command field that takes an expression. A bare number there is read in the
/// design's unit (inches in an inch design), so the length goes as text with its unit.
fn mm(v: f64) -> Value {
    Value::String(format!("{} mm", r(v)))
}

/// A point or a shift whose coordinates are lengths, each with its unit (see `mm`).
fn mm3(p: [f64; 3]) -> Value {
    json!([mm(p[0]), mm(p[1]), mm(p[2])])
}

/// What a body must look like once the entry has run.
enum Want {
    /// Smaller than this volume: a cut took wood away.
    Cut(f64),
    /// This bounding box: the body was moved, or wood was added to it.
    Bounds(Aabb),
}

/// Checks that each body ended up as planned. SolidCraft takes the sizes of a new feature in
/// the frame of the active component, so a joint planned from world sizes can land beside the
/// boards. The error undoes the whole entry.
fn landed(checks: &[(&str, Want)]) -> Result<(), PluginError> {
    // `whole` lists the bodies; the next joint of this run reuses that list.
    whole(checks.iter().map(|(name, _)| *name))?;
    let names: Vec<&str> = checks.iter().map(|(name, _)| *name).collect();
    let measured = run("inspect.measure", json!({ "bodies": names }))?;
    for (name, want) in checks {
        let ok = match want {
            Want::Cut(before) => volume(&measured, name)? < before - 1e-6,
            Want::Bounds(want) => {
                let got = bbox(&measured, name)?;
                (0..3).all(|i| (got.min[i] - want.min[i]).abs() < 0.01 && (got.max[i] - want.max[i]).abs() < 0.01)
            }
        };
        if !ok {
            return Err(invalid(
                "boards",
                format!(
                    "the joint did not land on `{name}` as planned, so nothing was changed. This happens when a \
                     component other than the top one is active, or when a board is in a component that was \
                     turned or moved. Activate the top component, or turn the body itself and not its \
                     component, then run the command again"
                ),
            ));
        }
    }
    Ok(())
}

thread_local! {
    /// The bodies of the design when the entry began, to tell a board that a cut split in two.
    static BEFORE: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
    /// The features the joint made, in order: they go in the joint's timeline folder.
    static CREATED: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The boards (and face) the joint took from the selection, by field, so that it can be
    /// made again without one.
    static RESOLVED: std::cell::RefCell<Vec<(String, Value)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The body names after the last command that listed them in this run.
    static NAMES: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
    /// The commands this run has sent to SolidCraft: an ordinary run may send 256 (`MAX_CALLS` in
    /// craft-plugin-wasm), a long job far more (`JOB_CALL_BUDGET`).
    static CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The bytes of JSON this run has read from those commands: what its fuel goes on.
    static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// What `model.faces` gave for each board this joint measured, for `flats`.
    static FACES: std::cell::RefCell<Vec<(String, Value)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The two boards of the joint and the pieces it hides in them, for the preview's marks.
    static HIDDEN: std::cell::RefCell<Option<(Aabb, Aabb, Vec<Aabb>)>> = const { std::cell::RefCell::new(None) };
}

/// The calls an ordinary run may send, and those kept back after the marks for the panel.
const RUN_CALLS: usize = 256;
const MARK_RESERVE: usize = 16;

/// Notes the pieces a joint hides inside boards `a` and `b`, for `show_hidden`.
fn hide(a: Aabb, b: Aabb, pieces: Vec<Aabb>) {
    HIDDEN.with(|h| *h.borrow_mut() = Some((a, b, pieces)));
}

/// In a preview, marks the pieces the joint hides (see mark.rs): thin orange plates through the
/// boards. A run whose result is kept, and a host that cannot say, gets none.
fn show_hidden() -> Result<(), PluginError> {
    let Some((a, b, pieces)) = HIDDEN.with(|h| h.borrow_mut().take()) else { return Ok(()) };
    if pieces.is_empty() {
        return Ok(());
    }
    let preview = run("plugin.preview", json!({})).ok().and_then(|v| v.get("preview").and_then(Value::as_bool)).unwrap_or(false);
    if !preview {
        return Ok(());
    }
    // One call per mark, one to colour them all.
    let room = RUN_CALLS.saturating_sub(calls() + MARK_RESERVE + 1);
    let marks = mark::plan(&pieces, &a, &b, room);
    let names = free_names("Joint preview", marks.len())?;
    for (block, name) in marks.iter().zip(&names) {
        body_from(block, name, "Joint preview")?;
    }
    if !names.is_empty() {
        // An older SolidCraft without this look still shows the marks, in the New Body colour.
        let _ = run("appearance.assign", json!({ "bodies": names, "color": mark::COLOR, "opacity": mark::OPACITY }));
    }
    Ok(())
}

/// What a long job may call: "Update joints" is one (`"job": true` in the manifest), and SolidCraft
/// gives a job at least 1,048,576 host calls, so it makes every joint again in one run.
const JOB_CALL_BUDGET: usize = 1_048_576;
/// What a long job may read. The fuel of a run (1,000,000,000, in the manifest) goes on parsing the
/// answers of its commands, some 170 to 250 for each byte, and the answers grow with the holes in the
/// boards: this keeps a quarter of the fuel. It is some sixty rows of seven dowels in two sides.
const JOB_READ_BUDGET: usize = 4_000_000;
/// Calls kept back for what "Update joints" does after the last joint: saving the list, the log.
const CALL_RESERVE: usize = 24;
/// What a joint is taken to cost when its record does not say: more than any entry uses.
const CALL_GUESS: usize = 40;

/// Whether a job has room for one more joint that takes `need` calls. A run stopped by SolidCraft
/// keeps nothing, so it makes what fits, keeps it, and says what is left.
fn room(need: usize, budget: usize) -> bool {
    calls() + need + CALL_RESERVE <= budget && READ.with(std::cell::Cell::get) < JOB_READ_BUDGET
}

fn calls() -> usize {
    CALLS.with(std::cell::Cell::get)
}

fn resolved(field: &str, value: Value) {
    RESOLVED.with(|r| r.borrow_mut().push((field.to_owned(), value)));
}

fn body_names() -> Result<Vec<String>, PluginError> {
    let listed = run("inspect.measure", json!({ "names_only": true }))?;
    let names: Vec<String> = listed
        .get("bodies")
        .and_then(Value::as_array)
        .map(|bodies| bodies.iter().filter_map(|b| b.get("name").and_then(Value::as_str).map(str::to_owned)).collect())
        .unwrap_or_default();
    NAMES.with(|n| *n.borrow_mut() = Some(names.clone()));
    Ok(names)
}

/// Checks that no board was cut in two: SolidCraft names the pieces of a split body `Name (1)`,
/// `Name (2)`… A joint that would leave a board in pieces is refused, and nothing is changed.
fn whole<'a>(boards: impl Iterator<Item = &'a str>) -> Result<(), PluginError> {
    let Some(before) = BEFORE.with(|b| b.borrow().clone()) else { return Ok(()) };
    let now = body_names()?;
    for board in boards {
        let piece = format!("{board} (");
        if now.iter().any(|n| n.starts_with(&piece) && !before.contains(n)) {
            return Err(invalid(
                "boards",
                format!(
                    "the joint would cut `{board}` in two pieces, so nothing was changed. The boards are \
                     not placed as this joint needs: check which board is first and how they meet. If a \
                     board is in a component that was turned or moved, activate the top component, or turn \
                     the body itself and not its component"
                ),
            ));
        }
    }
    Ok(())
}

/// The box around `body` and the blocks added to it.
fn grown(body: &Aabb, blocks: &[Block]) -> Aabb {
    let mut all = *body;
    for block in blocks {
        for i in 0..3 {
            all.min[i] = all.min[i].min(block.corner[i]);
            all.max[i] = all.max[i].max(block.corner[i] + block.size[i]);
        }
    }
    all
}

/// Checks that each name is a body of the design, and names the bodies when one is not: the
/// name may be mistyped, or a cut may have split the board in two bodies with new names.
fn known(names: &[(&str, &str)]) -> Result<(), PluginError> {
    // The names the last joint of this run left are still good, unless one is missing from them.
    let cached = NAMES.with(|n| n.borrow().clone()).filter(|listed| names.iter().all(|(_, name)| listed.iter().any(|l| l == name)));
    let listed = match cached {
        Some(listed) => listed,
        None => body_names()?,
    };
    BEFORE.with(|b| {
        b.borrow_mut().get_or_insert_with(|| listed.clone());
    });
    let bodies: Vec<&str> = listed.iter().map(String::as_str).collect();
    for (field, name) in names {
        if !bodies.contains(name) {
            let shown = bodies.iter().take(12).map(|b| format!("`{b}`")).collect::<Vec<_>>().join(", ");
            // The count of the others is in the sentence, so that it is translated with it.
            let reason = match bodies.len().saturating_sub(12) {
                0 => format!("unknown body name `{name}`. The bodies of this design are: {shown}"),
                more => format!("unknown body name `{name}`. The bodies of this design are: {shown}, and {more} more"),
            };
            return Err(invalid(field, reason));
        }
    }
    Ok(())
}

/// The two boards of a joint. With `align` on, the first board is moved by what `shift` returns
/// before anything is cut.
fn pair(p: &Value, names: (&str, &str), shift: fn(&Aabb, &Aabb) -> Result<[f64; 3], String>) -> Result<Pair, PluginError> {
    let (first, second) = two(p, names.0, names.1)?;
    known(&[(names.0, &first), (names.1, &second)])?;
    square(&[(names.0, &first), (names.1, &second)])?;
    let measured = run("inspect.measure", json!({ "bodies": [first, second] }))?;
    let (mut a, b) = (bbox(&measured, &first)?, bbox(&measured, &second)?);
    let (volume_a, volume_b) = (volume(&measured, &first)?, volume(&measured, &second)?);
    let mut moved = [0.0; 3];
    if flag(p, "align", false)? {
            let by = shift(&a, &b).map_err(|reason| invalid("align", reason))?.map(r);
        if by.iter().any(|d| *d != 0.0) {
            run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
            // Its faces moved with it: `flats` asks for them again.
            FACES.with(|f| f.borrow_mut().retain(|(name, _)| *name != first));
            for (i, d) in by.iter().enumerate() {
                a.min[i] += d;
                a.max[i] += d;
            }
            moved = by;
            landed(&[(&first, Want::Bounds(a))])?;
        }
    }
    Ok(Pair { first, second, a, b, volume_a, volume_b, moved })
}

/// Refuses a board turned by an angle: joints are planned from the boards' boxes, which are the
/// boards only when they lie along X, Y and Z. Keeps each board's faces for `flats`.
fn square(boards: &[(&str, &str)]) -> Result<(), PluginError> {
    FACES.with(|f| f.borrow_mut().clear());
    for (field, board) in boards {
        let Ok(listed) = run("model.faces", json!({ "body": board })) else { continue };
        let faces: Vec<([f64; 3], f64)> = listed
            .get("faces")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|f| f.get("surface_type").and_then(Value::as_str) == Some("plane"))
            .filter_map(|f| {
                let n = f.get("plane_normal")?.as_array()?;
                Some(([n.first()?.as_f64()?, n.get(1)?.as_f64()?, n.get(2)?.as_f64()?], f.get("area")?.as_f64()?))
            })
            .collect();
        FACES.with(|f| f.borrow_mut().push(((*board).to_owned(), listed)));
        if boards::square_share(&faces) < boards::SQUARE_ENOUGH {
            return Err(invalid(
                field,
                format!(
                    "`{board}` is turned by an angle, not square to X, Y and Z: the joint is planned from boards that lie \
                     along the axes. Make the joint before turning the boards, then turn them together"
                ),
            ));
        }
    }
    Ok(())
}

/// The flat faces of a body, as `model.faces` gives them. None when the app cannot list them:
/// the joint then goes by the boxes alone.
fn flats(body: &str) -> Vec<Flat> {
    let kept = FACES.with(|f| f.borrow().iter().find(|(name, _)| name == body).map(|(_, listed)| listed.clone()));
    let listed = match kept {
        Some(listed) => listed,
        None => match run("model.faces", json!({ "body": body })) {
            Ok(listed) => listed,
            Err(_) => return Vec::new(),
        },
    };
    let three = |v: Option<&Value>| -> Option<[f64; 3]> {
        let v = v?.as_array()?;
        Some([v.first()?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?])
    };
    listed
        .get("faces")
        .and_then(Value::as_array)
        .map(|faces| {
            faces
                .iter()
                .filter(|f| f.get("surface_type").and_then(Value::as_str) == Some("plane"))
                .filter_map(|f| Some(Flat { point: three(f.get("point"))?, normal: three(f.get("plane_normal"))? }))
                .collect()
        })
        .unwrap_or_default()
}

fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    CALLS.with(|c| c.set(c.get() + 1));
    let out = commands::run(command, &args.to_string())?;
    READ.with(|c| c.set(c.get() + out.len()));
    let out: Value = serde_json::from_str(&out).map_err(|e| PluginError::Trap(format!("{command} returned invalid JSON: {e}")))?;
    if let Some(feature) = out.get("feature").and_then(Value::as_u64) {
        CREATED.with(|c| c.borrow_mut().push(feature));
    }
    Ok(out)
}

fn measured_body<'a>(measured: &'a Value, name: &str) -> Result<&'a Value, PluginError> {
    measured
        .get("bodies")
        .and_then(Value::as_array)
        .and_then(|bodies| bodies.iter().find(|b| b.get("name").and_then(Value::as_str) == Some(name)))
        .ok_or_else(|| invalid("body", format!("no body named `{name}`")))
}

fn volume(measured: &Value, name: &str) -> Result<f64, PluginError> {
    measured_body(measured, name)?
        .get("volume_mm3")
        .and_then(Value::as_f64)
        .ok_or_else(|| PluginError::Trap(format!("no volume for `{name}`")))
}

fn bbox(measured: &Value, name: &str) -> Result<Aabb, PluginError> {
    let found = measured_body(measured, name)?;
    let corner = |key: &str| -> Option<[f64; 3]> {
        let v = found.get("bbox")?.get(key)?.as_array()?;
        Some([v.first()?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?])
    };
    match (corner("min"), corner("max")) {
        (Some(min), Some(max)) => Ok(Aabb { min, max }),
        _ => Err(PluginError::Trap(format!("no bounding box for `{name}`"))),
    }
}

fn add(block: &Block, operation: &str, target: &str, name: &str) -> Result<(), PluginError> {
    run(
        "solid.box",
        json!({
            "corner": [r(block.corner[0]), r(block.corner[1]), r(block.corner[2])],
            "length": mm(block.size[0]),
            "width": mm(block.size[1]),
            "height": mm(block.size[2]),
            "operation": operation,
            "targets": [target],
            "name": name,
        }),
    )
    .map(|_| ())
}

/// Cuts a mortise: a box, or a box and its two round ends.
fn cut_shape(shape: &loose::Shape, target: &str, name: &str) -> Result<(), PluginError> {
    match shape {
        loose::Shape::Square(block) => add(block, "cut", target, name),
        loose::Shape::Rounded { core, ends } => {
            add(core, "cut", target, name)?;
            for end in ends {
                bore(end, json!({ "operation": "cut", "targets": [target] }), &format!("{name} end"))?;
            }
            Ok(())
        }
    }
}

/// `count` body names that are free, as `Dowel 1`, `Dowel 2`... SolidCraft renames a body whose
/// name is taken, so the numbers go past the ones already there.
fn free_names(prefix: &str, count: usize) -> Result<Vec<String>, PluginError> {
    let listed = run("inspect.measure", json!({ "names_only": true }))?;
    let taken: Vec<&str> = listed
        .get("bodies")
        .and_then(Value::as_array)
        .map(|bodies| bodies.iter().filter_map(|b| b.get("name").and_then(Value::as_str)).collect())
        .unwrap_or_default();
    let mut names = Vec::new();
    let mut number = 0;
    while names.len() < count {
        number += 1;
        let name = format!("{prefix} {number}");
        if !taken.contains(&name.as_str()) {
            names.push(name);
        }
    }
    Ok(names)
}

/// Whether another hollow of `stile` (a mortise on its next face, a hole) lies within `wall` of the
/// `mortise` about to be cut: a probe box round it, measured against the stile, then deleted.
fn near_hollow(stile: &str, stile_box: &Aabb, mortise: &[Block], wall: f64) -> Result<Option<String>, PluginError> {
    let Some(probe) = crate::joint::probe(mortise, stile_box, wall) else { return Ok(None) };
    let name = free_names("Joint probe", 1)?.remove(0);
    body_from(&probe, &name, "Joint probe")?;
    let found = run("inspect.interference", json!({ "bodies": [name], "against": [stile] }));
    // The probe goes whatever the measure gave, and out of the joint's features.
    if let Some(feature) = CREATED.with(|c| c.borrow_mut().pop()) {
        run("timeline.delete", json!({ "feature": feature }))?;
    }
    let wood: f64 = found?
        .get("interferences")
        .and_then(Value::as_array)
        .map(|pairs| pairs.iter().filter_map(|p| p.get("volume_mm3").and_then(Value::as_f64)).sum())
        .unwrap_or(0.0);
    let full = probe.size[0] * probe.size[1] * probe.size[2];
    Ok((full - wood > 1.0 + 1e-6 * full).then(|| {
        format!(
            "another hollow in the stile (a mortise, a hole) comes within {wall:.1} mm of this mortise: the wall between them may break. \
             Shorten the tenons, mitre their ends, or move a rail"
        )
    }))
}

/// A new body from a block.
fn body_from(block: &Block, body_name: &str, name: &str) -> Result<(), PluginError> {
    run(
        "solid.box",
        json!({
            "corner": [r(block.corner[0]), r(block.corner[1]), r(block.corner[2])],
            "length": mm(block.size[0]),
            "width": mm(block.size[1]),
            "height": mm(block.size[2]),
            "operation": "new",
            "body_name": body_name,
            "name": name,
        }),
    )
    .map(|_| ())
}

/// A cut at an angle: a tool box along the axes, turned about a line, then cut from `target`.
/// The cut uses the tool up.
fn slanted_cut(target: &str, tool: &Tool, tool_name: &str, label: &str) -> Result<(), PluginError> {
    body_from(&tool.block, tool_name, &format!("{label} tool"))?;
    run(
        "solid.move",
        json!({ "bodies": [tool_name], "origin": mm3(tool.origin), "axis": tool.axis, "angle": r(tool.angle), "name": format!("{label} tool turn") }),
    )?;
    run("solid.combine", json!({ "target": target, "tools": [tool_name], "operation": "cut", "name": label })).map(|_| ())
}

fn bore(b: &Bore, operation: Value, name: &str) -> Result<(), PluginError> {
    let mut axis = [0.0; 3];
    axis[b.axis] = b.dir;
    let mut args = json!({
        "base": [r(b.base[0]), r(b.base[1]), r(b.base[2])],
        "axis": axis,
        "diameter": mm(b.diameter),
        "height": mm(b.height),
        "name": name,
    });
    if let (Some(args), Value::Object(operation)) = (args.as_object_mut(), operation) {
        args.extend(operation);
    }
    run("solid.cylinder", args).map(|_| ())
}

fn mortise_tenon(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first: rail, second: stile, a: rail_box, b: stile_box, volume_b: stile_volume, moved, .. } =
        pair(&p, ("rail", "stile"), boards::align_end)?;
    let variant = match p.get("variant") {
        None | Some(Value::Null) => Variant::Classic,
        Some(v) => v
            .as_str()
            .map(choice)
            .and_then(Variant::parse)
            .ok_or_else(|| invalid("variant", "expected classic, haunched, through or bridle"))?,
    };
    let options = Options {
        variant,
        thickness: length(&p, "thickness")?,
        length: length(&p, "length")?,
        shoulder: length(&p, "shoulder")?,
        haunch_width: length(&p, "haunch_width")?,
        haunch_depth: length(&p, "haunch_depth")?,
        glue_relief: length(&p, "glue_relief")?,
        clearance: length(&p, "clearance")?,
        offset: length(&p, "offset")?,
        double: flag(&p, "double", false)?,
        position: match p.get("position").filter(|v| !v.is_null() && v.as_str() != Some("")) {
            None => Position::Centre,
            Some(v) => v.as_str().map(choice).and_then(Position::parse).ok_or_else(|| invalid("position", "expected centre, low or high"))?,
        },
        pegs: count(&p, "pegs")?.unwrap_or(0),
        peg_diameter: length(&p, "peg_diameter")?,
        drawbore: length(&p, "drawbore")?.unwrap_or(0.0),
        wedges: count(&p, "wedges")?.unwrap_or(0),
        wedge_thickness: length(&p, "wedge_thickness")?,
        no_grain: flag(&p, "no_grain", false)?,
        no_flare: !flag(&p, "flare", true)?,
    };

    let faces = Faces { rail: flats(&rail), stile: flats(&stile) };
    let plan = plan_on(rail_box, stile_box, &faces, &options).map_err(|reason| invalid("rail", reason))?;

    let mut sizes = json!({
        "variant": variant.name(),
        "rail": rail,
        "stile": stile,
        "tenon_thickness_mm": plan.thickness,
        "tenon_length_mm": plan.length,
        "tenon_width_mm": plan.width,
        "shoulder_mm": plan.shoulder,
        "glue_relief_mm": plan.glue_relief,
        "mortise_depth_mm": plan.mortise_depth,
    });
    if plan.twins > 1 {
        sizes["twin_tenons"] = json!(plan.twins);
    }
    if let Some((width, depth)) = plan.haunch {
        sizes["haunch_width_mm"] = json!(width);
        sizes["haunch_depth_mm"] = json!(depth);
    }
    if plan.slope > 0.01 {
        sizes["stile_slope_deg"] = json!((plan.slope * 100.0).round() / 100.0);
    }
    sizes["shoulder_fitted"] = json!(plan.fit.is_some());
    // A shoulder made to follow the stile: the gap filled, then the stile cut from the rail.
    if let Some(fit) = &plan.fit {
        add(&fit.block, "join", &rail, "Shoulder fit")?;
        run(
            "solid.combine",
            json!({ "target": rail, "tools": [stile], "operation": "cut", "keep_tools": true, "name": "Shoulder fit trim" }),
        )?;
    }
    // Before cutting: another hollow too near the mortise (a square stile only: a sloping one
    // does not fill its box).
    let near = if plan.slope > 0.01 { None } else { near_hollow(&stile, &stile_box, &plan.mortise, crate::joint::wall_between(plan.thickness))? };
    // A haunch, or the stub between twin tenons, is named a haunch.
    let haunch = |i: usize| plan.short[i];
    for (i, block) in plan.tenon.iter().enumerate() {
        add(block, "join", &rail, if haunch(i) { "Haunch" } else { "Tenon" })?;
    }
    for (i, block) in plan.mortise.iter().enumerate() {
        add(block, "cut", &stile, if haunch(i) { "Haunch mortise" } else { "Mortise" })?;
    }
    // A wedged mortise flares toward the far face, and the tenon is spread to fill it.
    if !plan.flares.is_empty() {
        let tool = free_names("Flare tool", 1)?.remove(0);
        for (flare, name) in plan.flares.iter().zip(free_names("Flare", plan.flares.len())?) {
            body_from(&flare.blank, &name, "Flare")?;
            slanted_cut(&name, &flare.side, &tool, "Flare side")?;
            let (target, operation) = if flare.cut { (&stile, "cut") } else { (&rail, "join") };
            run("solid.combine", json!({ "target": target, "tools": [name], "operation": operation, "name": if flare.cut { "Mortise flare" } else { "Tenon flare" } }))?;
        }
        sizes["flare_mm"] = json!(plan.flare);
    }
    let spread: Vec<Block> = plan.tenon.iter().copied().chain(plan.flares.iter().filter(|f| !f.cut).map(|f| f.blank)).collect();
    let rail_before = plan.fit.map_or(rail_box, |fit| fit.rail);
    landed(&[(&rail, Want::Bounds(grown(&rail_before, &spread))), (&stile, Want::Cut(stile_volume))])?;
    hide(rail_box, stile_box, plan.mortise.iter().map(mark::of_block).collect());
    // Each peg: a hole through the stile and the tenon, then the peg itself.
    for (peg, name) in plan.pegs.iter().zip(free_names("Peg", plan.pegs.len())?) {
        let mut out = peg.base;
        out[peg.axis] -= boards::OVERCUT;
        let hole = Bore { base: out, axis: peg.axis, dir: 1.0, diameter: peg.diameter, height: peg.height + 2.0 * boards::OVERCUT };
        match peg.tenon_base {
            None => bore(&hole, json!({ "operation": "cut", "targets": [stile, rail] }), "Peg hole")?,
            // Draw-bored: the hole in the tenon sits nearer the shoulder than the one in the stile.
            Some(at) => {
                bore(&hole, json!({ "operation": "cut", "targets": [stile] }), "Peg hole")?;
                let mut at = at;
                at[peg.axis] -= boards::OVERCUT;
                bore(&Bore { base: at, ..hole }, json!({ "operation": "cut", "targets": [rail] }), "Drawbore hole")?;
            }
        }
        let body = Bore { base: peg.base, axis: peg.axis, dir: 1.0, diameter: peg.diameter, height: peg.height };
        bore(&body, json!({ "operation": "new", "body_name": name }), "Peg")?;
    }
    sizes["pegs"] = json!(plan.pegs.len());
    // Each wedge: a block with its two sides sloped to a point, which then cuts its own slot in
    // the end of the tenon and stays as a body.
    let tools = free_names("Wedge tool", 2)?;
    for (wedge, name) in plan.wedges.iter().zip(free_names("Wedge", plan.wedges.len())?) {
        body_from(&wedge.blank, &name, "Wedge")?;
        for (side, tool) in wedge.sides.iter().zip(&tools) {
            slanted_cut(&name, side, tool, "Wedge side")?;
        }
        run("solid.combine", json!({ "target": rail, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Wedge slot" }))?;
    }
    sizes["wedges"] = json!(plan.wedges.len());

    sizes["moved_rail_mm"] = json!(moved);
    let mut warnings = plan.warnings.clone();
    warnings.extend(near);
    for w in &warnings {
        warn(w);
    }
    sizes["warnings"] = json!(warnings);
    Ok(sizes.to_string())
}

fn groove(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let typed = named(&p, "body")?;
    let (board, face) = match p.get("face").filter(|f| !f.is_null() && f.as_str() != Some("")) {
        Some(face) => {
            let face = face
                .as_str()
                .map(choice)
                .and_then(groove::Face::parse)
                .ok_or_else(|| invalid("face", "expected +x, -x, +y, -y, +z or -z"))?;
            let board = match typed {
                Some(board) => board,
                None => match selected_bodies()?.as_slice() {
                    [board] => board.clone(),
                    _ => return Err(invalid("body", "type the name of the board, or select it alone")),
                },
            };
            (board, face)
        }
        None => {
            let (board, face) = picked_face()?;
            if typed.is_some_and(|name| name != board) {
                return Err(invalid("face", "the selected face is not on the board that is named"));
            }
            (board, face)
        }
    };
    resolved("body", json!(board));
    resolved("face", json!(format!("{}{}", if face.high { '+' } else { '-' }, ['x', 'y', 'z'][face.axis])));
    let mut options = groove::Options {
        width: length(&p, "width")?,
        depth: length(&p, "depth")?,
        offset: length(&p, "offset")?,
        stop_start: length(&p, "stop_start")?,
        stop_end: length(&p, "stop_end")?,
        along: match p.get("along").filter(|a| !a.is_null() && a.as_str() != Some("")) {
            None => None,
            Some(a) => Some(a.as_str().map(choice).and_then(groove::axis).ok_or_else(|| invalid("along", "expected x, y or z"))?),
        },
    };
    // A panel that goes in the groove gives its width (its thickness plus the clearance) and,
    // unless an offset is typed, its place. Its name is kept, not the sizes: an update measures
    // the panel again, so the groove follows a panel that changed thickness or moved.
    let panel = named(&p, "panel")?;
    if panel.is_some() && options.width.is_some() {
        return Err(invalid("width", "give the width or the panel, not both: with a panel, the width is its thickness plus the clearance"));
    }
    if panel.as_deref() == Some(board.as_str()) {
        return Err(invalid("panel", "the panel must be another body than the board"));
    }
    let mut bodies = vec![("body", board.as_str())];
    if let Some(panel) = &panel {
        bodies.push(("panel", panel.as_str()));
    }
    known(&bodies)?;
    square(&bodies[..1])?;
    let names: Vec<&str> = bodies.iter().map(|(_, name)| *name).collect();
    let measured = run("inspect.measure", json!({ "bodies": names }))?;
    let stock = bbox(&measured, &board)?;
    if let Some(panel) = &panel {
        resolved("panel", json!(panel));
        let clearance = length(&p, "clearance")?.unwrap_or(0.2);
        let (width, offset) = groove::to_panel(stock, face, options.along, bbox(&measured, panel)?, clearance)
            .map_err(|reason| invalid("panel", format!("the panel `{panel}`: {reason}")))?;
        options.width = Some(width);
        options.offset = options.offset.or(Some(offset));
    }
    let plan = groove::plan(stock, face, &options).map_err(|reason| invalid("body", reason))?;
    add(&plan.cut, "cut", &board, "Groove")?;
    landed(&[(&board, Want::Cut(volume(&measured, &board)?))])?;
    Ok(json!({
        "body": board,
        "panel": panel,
        "width_mm": plan.width,
        "depth_mm": plan.depth,
        "length_mm": plan.length,
    })
    .to_string())
}

/// The one face that is selected: its body, and which side of the bounding box it is.
fn picked_face() -> Result<(String, groove::Face), PluginError> {
    let hint = "choose a face in the list, or select one flat face of the board";
    let items = selection(true)?;
    let [item] = items.as_slice() else {
        return Err(invalid("face", format!("{hint} ({} items selected)", items.len())));
    };
    let board = item.get("body").and_then(Value::as_str);
    let normal = item.get("surface").and_then(|s| s.get("normal")).and_then(Value::as_array);
    let (Some("face"), Some(board), Some(normal)) = (item.get("type").and_then(Value::as_str), board, normal) else {
        return Err(invalid("face", hint));
    };
    let n: Vec<f64> = normal.iter().filter_map(Value::as_f64).collect();
    let axis = (0..n.len().min(3)).find(|&a| n[a].abs() > 0.999_999);
    match (n.len(), axis) {
        (3, Some(axis)) => Ok((board.to_owned(), groove::Face { axis, high: n[axis] > 0.0 })),
        _ => Err(invalid("face", "the selected face must be flat and square to the X, Y or Z axis")),
    }
}

fn half_lap(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, mut a, b, volume_a, volume_b, mut moved } = pair(&p, ("first", "second"), lap::align)?;
    // Boards edge to edge or end to end: the first slides over the second by the overlap.
    if let Some(by) = lap::slide(&a, &b, length(&p, "overlap")?, flag(&p, "align", false)?).map_err(|reason| invalid("overlap", reason))? {
        run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
        for i in 0..3 {
            a.min[i] += by[i];
            a.max[i] += by[i];
            moved[i] += by[i];
        }
        landed(&[(&first, Want::Bounds(a))])?;
    }
    let options = lap::Options { depth: length(&p, "depth")?, flip: flag(&p, "flip", false)? };
    let plan = lap::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    add(&plan.cut_first, "cut", &first, "Half lap")?;
    add(&plan.cut_second, "cut", &second, "Half lap")?;
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "thickness_mm": plan.thickness,
        "depth_first_mm": plan.depth_first,
        "depth_second_mm": plan.depth_second,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn dowels(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let options = dowel::Options {
        diameter: length(&p, "diameter")?,
        length: length(&p, "length")?,
        count: count(&p, "count")?,
        spacing: spacing(&p)?,
        glue_relief: length(&p, "glue_relief")?,
    };
    let with_bodies = flag(&p, "dowel_bodies", true)?;
    let plan = dowel::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for hole in &plan.holes_first {
        bore(hole, json!({ "operation": "cut", "targets": [first] }), "Dowel hole")?;
    }
    for hole in &plan.holes_second {
        bore(hole, json!({ "operation": "cut", "targets": [second] }), "Dowel hole")?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    hide(a, b, plan.dowels.iter().map(mark::of_bore).collect());
    if with_bodies {
        for (peg, name) in plan.dowels.iter().zip(free_names("Dowel", plan.dowels.len())?) {
            bore(peg, json!({ "operation": "new", "body_name": name }), "Dowel")?;
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.dowels.len(),
        "diameter_mm": plan.diameter,
        "length_mm": plan.length,
        "in_first_mm": plan.in_first,
        "in_second_mm": plan.in_second,
        "dowel_bodies": with_bodies,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn box_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_b, moved, .. } = pair(&p, ("first", "second"), finger::align)?;
    let options = finger::Options { count: count(&p, "count")?, swap: flag(&p, "swap", false)?, clearance: length(&p, "clearance")? };
    let plan = finger::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for socket in &plan.sockets {
        add(socket, "cut", &second, "Finger socket")?;
    }
    for finger in &plan.fingers {
        add(finger, "join", &first, "Finger")?;
    }
    landed(&[(&first, Want::Bounds(grown(&a, &plan.fingers))), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.count,
        "fingers_on_first": plan.fingers.len(),
        "finger_width_mm": plan.finger_width,
        "finger_length_mm": plan.finger_length,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn loose_tenon(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let domino = domino_field(&p)?;
    let fit = fit_field(&p, loose::Fit::Medium)?;
    let with_bodies = flag(&p, "tenon_bodies", true)?;
    let options = loose::Options {
        thickness: length(&p, "thickness")?,
        width: length(&p, "width")?,
        length: length(&p, "length")?,
        count: count(&p, "count")?,
        glue_relief: length(&p, "glue_relief")?,
        domino,
        fit,
        bodies: with_bodies,
    };
    // A miter already cut between these boards leaves their boxes overlapping at the corner, and
    // the tenons would be placed by the boxes, along the inner edge of one board instead of
    // across the cut (#12). The miter's own spline or keys go across the cut.
    if mitered(&first, &second)? {
        return Err(invalid(
            "first",
            format!(
                "`{first}` and `{second}` are joined by a miter, and loose tenons would not go across it; give the miter Dominos, a spline or keys, or delete the miter first"
            ),
        ));
    }
    let plan = loose::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let (label, body) = if domino.is_some() { ("Domino mortise", "Domino") } else { ("Loose tenon mortise", "Loose tenon") };
    for mortise in &plan.mortises_first {
        cut_shape(mortise, &first, label)?;
    }
    for mortise in &plan.mortises_second {
        cut_shape(mortise, &second, label)?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    let shape_box = |s: &loose::Shape| match s {
        loose::Shape::Square(block) => mark::of_block(block),
        loose::Shape::Rounded { core, ends } => ends.iter().fold(mark::of_block(core), |u, e| mark::union(&u, &mark::of_bore(e))),
    };
    // The mortises in both boards, end to end: the tenon that fills them.
    hide(a, b, plan.mortises_first.iter().zip(&plan.mortises_second).map(|(x, y)| mark::union(&shape_box(x), &shape_box(y))).collect());
    if with_bodies {
        for (tenon, name) in plan.tenons.iter().zip(free_names(body, plan.tenons.len())?) {
            match tenon {
                loose::Shape::Square(block) => body_from(block, &name, body)?,
                loose::Shape::Rounded { core, ends } => {
                    body_from(core, &name, body)?;
                    for end in ends {
                        bore(end, json!({ "operation": "join", "targets": [name] }), &format!("{body} end"))?;
                    }
                }
            }
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.tenons.len(),
        "thickness_mm": plan.thickness,
        "width_mm": plan.width,
        "width_second_mm": plan.width_second,
        "length_mm": plan.length,
        "domino": domino.map(|d| format!("{}x{}", d.thickness, d.length)),
        "in_first_mm": plan.in_first,
        "in_second_mm": plan.in_second,
        "tenon_bodies": with_bodies,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn housing(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_b, moved, .. } = pair(&p, ("first", "second"), boards::align_end)?;
    let options = housing::Options {
        depth: length(&p, "depth")?,
        stop_start: length(&p, "stop_start")?,
        stop_end: length(&p, "stop_end")?,
        slope: number(&p, "slope")?,
        clearance: length(&p, "clearance")?,
    };
    let plan = housing::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    match &plan.sides {
        None => {
            add(&plan.socket, "cut", &second, "Housing")?;
            add(&plan.tongue, "join", &first, "Housing tongue")?;
        }
        // A sliding dovetail: the tongue is a body of its own, its two sides cut at the slope.
        // It cuts its housing in the side, then becomes part of the shelf.
        Some((sides, _)) => {
            let name = free_names("Dovetail", 1)?.remove(0);
            body_from(&plan.tongue, &name, "Dovetail tongue")?;
            for (side, tool) in sides.iter().zip(free_names("Dovetail tool", 2)?) {
                slanted_cut(&name, side, &tool, "Dovetail side")?;
            }
            run("solid.combine", json!({ "target": second, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Dovetail housing" }))?;
            run("solid.combine", json!({ "target": first, "tools": [name], "operation": "join", "name": "Dovetail tongue" }))?;
        }
    }
    landed(&[(&first, Want::Bounds(grown(&a, &[plan.tongue]))), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "depth_mm": plan.depth,
        "width_mm": plan.width,
        "neck_mm": plan.sides.map_or(plan.width, |(_, neck)| neck),
        "length_mm": plan.length,
        "moved_first_mm": moved,
    })
    .to_string())
}

/// The `domino` field: none for `custom` (Loose tenon) or `none` (Miter).
fn domino_field(p: &Value) -> Result<Option<loose::Domino>, PluginError> {
    match p.get("domino").and_then(Value::as_str).map(choice) {
        None | Some("") | Some("custom") | Some("none") => Ok(None),
        Some(name) => Ok(Some(loose::domino(name).ok_or_else(|| {
            let names: Vec<&str> = loose::DOMINOS.iter().map(|(n, _)| *n).collect();
            invalid("domino", format!("no Domino `{name}`; the sizes are {}", names.join(", ")))
        })?)),
    }
}

/// The `domino_fit` field, the second mortise's width setting.
fn fit_field(p: &Value, default: loose::Fit) -> Result<loose::Fit, PluginError> {
    match p.get("domino_fit").and_then(Value::as_str).map(choice) {
        None | Some("") => Ok(default),
        Some("tight") => Ok(loose::Fit::Tight),
        Some("medium") => Ok(loose::Fit::Medium),
        Some("wide") => Ok(loose::Fit::Wide),
        Some(other) => Err(invalid("domino_fit", format!("`{other}` is not a width: tight, medium or wide"))),
    }
}

/// Rounded shapes as new bodies, turned as `turn` is: Dominos, or their mortises before they cut.
fn turned_shapes(shapes: &[loose::Shape], prefix: &str, turn: &Tool, label: &str) -> Result<Vec<String>, PluginError> {
    let names = free_names(prefix, shapes.len())?;
    for (shape, name) in shapes.iter().zip(&names) {
        match shape {
            loose::Shape::Square(block) => body_from(block, name, label)?,
            loose::Shape::Rounded { core, ends } => {
                body_from(core, name, label)?;
                for end in ends {
                    bore(end, json!({ "operation": "join", "targets": [name] }), &format!("{label} end"))?;
                }
            }
        }
    }
    run(
        "solid.move",
        json!({ "bodies": names, "origin": mm3(turn.origin), "axis": turn.axis, "angle": r(turn.angle), "name": format!("{label} turn") }),
    )?;
    Ok(names)
}

/// Whether a miter made by this plugin, still in the timeline, joins these two boards.
fn mitered(first: &str, second: &str) -> Result<bool, PluginError> {
    let mut kept = Joints::load()?;
    let miters: Vec<usize> = (0..kept.list().len())
        .filter(|&i| kept.list()[i].get("entry").and_then(Value::as_str) == Some("miter"))
        .collect();
    if miters.is_empty() {
        return Ok(false);
    }
    let live = kept.live()?;
    let same = |a: &str, b: &str| a.trim() == b.trim();
    Ok(miters.into_iter().filter(|i| live.contains(i)).any(|i| {
        let boards = kept.boards(i);
        boards.len() == 2
            && ((same(&boards[0], first) && same(&boards[1], second)) || (same(&boards[0], second) && same(&boards[1], first)))
    }))
}

fn miter(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), finger::align)?;
    let keys = count(&p, "keys")?.unwrap_or(0);
    let domino = domino_field(&p)?;
    let options = miter::Options {
        spline: length(&p, "spline")?,
        spline_depth: length(&p, "spline_depth")?,
        keys,
        domino,
        // Festool's mitered frames: the first mortise tight, the second tight or wider.
        fit: fit_field(&p, loose::Fit::Tight)?,
        domino_count: if domino.is_some() { count(&p, "count")? } else { None },
        bodies: flag(&p, "tenon_bodies", true)?,
    };
    let plan = miter::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let names = free_names("Miter tool", 2)?;
    let mut grown_by = [0.0; 2];
    let boards = [(&first, plan.extend_first, plan.tool_first), (&second, plan.extend_second, plan.tool_second)];
    for (i, (board, extend, tool)) in boards.into_iter().enumerate() {
        if let Some(block) = extend {
            add(&block, "join", board, "Miter extension")?;
            // The extension laps a hair into the board: only what lies outside it is new wood.
            grown_by[i] = block.size[0] * block.size[1] * block.size[2] * 0.9;
        }
        slanted_cut(board, &tool, &names[i], "Miter")?;
    }
    landed(&[(&first, Want::Cut(volume_a + grown_by[0])), (&second, Want::Cut(volume_b + grown_by[1]))])?;
    // A loose spline, or keys: each a body turned square to the cut, which then cuts its slot in
    // both boards.
    let names = free_names(if keys > 0 { "Miter key" } else { "Miter spline" }, plan.splines.len())?;
    for ((body, _), name) in plan.splines.iter().zip(names) {
            body_from(&body.block, &name, "Miter spline")?;
        run(
            "solid.move",
            json!({ "bodies": [name], "origin": mm3(body.origin), "axis": body.axis, "angle": r(body.angle), "name": "Miter spline turn" }),
        )?;
        for board in [&first, &second] {
            run("solid.combine", json!({ "target": board, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Spline slot" }))?;
        }
    }
    // Dominos: each board's mortises, turned square to the cut, then cut from it; the Dominos.
    let mut domino_bodies = Vec::new();
    if let Some(d) = &plan.dominos {
        for (board, mortises) in [(&first, &d.mortises_first), (&second, &d.mortises_second)] {
            let tools = turned_shapes(mortises, "Domino mortise", &d.turn, "Domino mortise")?;
            run("solid.combine", json!({ "target": board, "tools": tools, "operation": "cut", "name": "Domino mortise" }))?;
        }
        if !d.bodies.is_empty() {
            domino_bodies = turned_shapes(&d.bodies, "Domino", &d.turn, "Domino")?;
        }
    }
    // The slots come after the landing check: they must not cut a board in two either.
    whole([first.as_str(), second.as_str()].into_iter())?;
    Ok(json!({
        "first": first,
        "second": second,
        "dominos": plan.dominos.as_ref().map_or(0, |d| d.mortises_first.len()),
        "domino_bodies": domino_bodies,
        // A row along the corner of a box: where it crosses the cut, from the outer corner.
        "domino_from_outer_corner_mm": plan.dominos.as_ref().filter(|d| !d.along_cut).map(|d| r(d.across)),
        "spline": !plan.splines.is_empty(),
        "keys": keys,
        "angle_deg": plan.angle,
        "extended_first": plan.extend_first.is_some(),
        "extended_second": plan.extend_second.is_some(),
        "moved_first_mm": moved,
    })
    .to_string())
}

fn tongue_groove(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let options = tongue::Options {
        thickness: length(&p, "thickness")?,
        depth: length(&p, "depth")?,
        glue_relief: length(&p, "glue_relief")?,
        spline: flag(&p, "spline", false)?,
    };
    let plan = tongue::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let mut spline = None;
    add(&plan.groove, "cut", &second, "Groove")?;
    match &plan.groove_first {
        // A loose spline: both boards grooved, then the strip as a body of its own.
        Some(groove) => {
            add(groove, "cut", &first, "Groove")?;
            landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
            let name = free_names("Spline", 1)?.remove(0);
            body_from(&plan.tongue, &name, "Spline")?;
            spline = Some(name);
        }
        None => {
            add(&plan.tongue, "join", &first, "Tongue")?;
            landed(&[(&first, Want::Bounds(grown(&a, &[plan.tongue]))), (&second, Want::Cut(volume_b))])?;
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "spline": spline,
        "bastard": plan.bastard,
        "thickness_mm": plan.thickness,
        "depth_mm": plan.depth,
        "groove_depth_mm": plan.groove_depth,
        "length_mm": plan.length,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn scarf(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, mut a, b, volume_a, volume_b, mut moved } = pair(&p, ("first", "second"), scarf::align)?;
    // Boards end to end that only meet: the first slides over the second by the slope's length.
    if let Some(by) = scarf::slide(&a, &b, number(&p, "slope")?, flag(&p, "align", false)?).map_err(|reason| invalid("slope", reason))? {
        run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
        for i in 0..3 {
            a.min[i] += by[i];
            a.max[i] += by[i];
            moved[i] += by[i];
        }
        landed(&[(&first, Want::Bounds(a))])?;
    }
    let options = scarf::Options { flip: flag(&p, "flip", false)?, key: flag(&p, "key", false)?, key_width: length(&p, "key_width")? };
    let plan = scarf::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    match &plan.tabled {
        None => {
            let names = free_names("Scarf tool", 2)?;
            slanted_cut(&first, &plan.tool_first, &names[0], "Scarf")?;
            slanted_cut(&second, &plan.tool_second, &names[1], "Scarf")?;
        }
        // A tabled scarf: two steps cut from each board, and the key between them.
        Some(tabled) => {
            for block in &tabled.cuts_first {
                add(block, "cut", &first, "Scarf table")?;
            }
            for block in &tabled.cuts_second {
                add(block, "cut", &second, "Scarf table")?;
            }
        }
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    if let Some(tabled) = &plan.tabled {
        body_from(&tabled.key, &free_names("Scarf key", 1)?.remove(0), "Scarf key")?;
    }
    Ok(json!({
        "first": first,
        "second": second,
        "length_mm": plan.length,
        "slope": plan.slope,
        "tabled": plan.tabled.is_some(),
        "moved_first_mm": moved,
    })
    .to_string())
}

fn dovetail(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_b, moved, .. } = pair(&p, ("first", "second"), finger::align)?;
    let style = match p.get("style") {
        None | Some(Value::Null) => dovetail::Style::default(),
        Some(v) => v
            .as_str()
            .map(choice)
            .and_then(dovetail::Style::parse)
            .ok_or_else(|| invalid("style", "expected cabinetmaker or joiner"))?,
    };
    let options = dovetail::Options {
        style,
        count: count(&p, "count")?,
        slope: number(&p, "slope")?,
        pin: length(&p, "pin")?,
        lap: length(&p, "lap")?,
        wood: wood(&p)?,
    };
    let plan = dovetail::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    let tools = free_names("Dovetail tool", 2)?;
    let blanks: Vec<Block> = plan.tails.iter().map(|tail| tail.blank).collect();
    for (tail, name) in plan.tails.iter().zip(free_names("Dovetail", plan.tails.len())?) {
        // The tail as a body of its own: a block, with its two sides cut at the slope.
        body_from(&tail.blank, &name, "Dovetail blank")?;
        for (side, tool) in tail.sides.iter().zip(&tools) {
            slanted_cut(&name, side, tool, "Dovetail side")?;
        }
        // It cuts its socket in the pin board, then becomes part of the tail board.
        run("solid.combine", json!({ "target": second, "tools": [name], "operation": "cut", "keep_tools": true, "name": "Dovetail socket" }))?;
        run("solid.combine", json!({ "target": first, "tools": [name], "operation": "join", "name": "Dovetail" }))?;
    }
    landed(&[(&first, Want::Bounds(grown(&a, &blanks))), (&second, Want::Cut(volume_b))])?;
    for w in &plan.warnings {
        warn(w);
    }
    Ok(json!({
        "first": first,
        "second": second,
        "tails": plan.tails.len(),
        "warnings": plan.warnings,
        "style": plan.style.name(),
        "slope": plan.slope,
        "pin_mm": plan.pin,
        "edge_pin_mm": plan.edge_pin,
        "tail_wide_mm": plan.tail_wide,
        "tail_narrow_mm": plan.tail_narrow,
        "tail_length_mm": plan.tail_length,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn screws(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, mut a, b, volume_a, volume_b, mut moved } = pair(&p, ("first", "second"), boards::align_end)?;
    // Boards whose boxes overlap but whose wood does not are joined already (a tenon, a lap):
    // their boxes no longer tell where their faces meet.
    if (0..3).all(|i| a.min[i].max(b.min[i]) < a.max[i].min(b.max[i]) - 1e-6) {
        let found = run("inspect.interference", json!({ "bodies": [first, second] }))?;
        let shared: f64 = found.get("interferences").and_then(Value::as_array).into_iter().flatten().filter_map(|i| i.get("volume_mm3").and_then(Value::as_f64)).sum();
        if shared < 1.0 {
            return Err(invalid(
                "first",
                format!("`{first}` and `{second}` are already joined (a tenon, a lap…); screw them before cutting that joint, or pick two boards that lie face on face"),
            ));
        }
    }
    // Boards with their faces the same way, overlapping seen from above: the first is laid on the second.
    if let Some(by) = screw::stack(&a, &b, flag(&p, "align", false)?).map_err(|reason| invalid("first", reason))? {
        run("solid.move", json!({ "bodies": [first], "translate": mm3(by) }))?;
        for i in 0..3 {
            a.min[i] += by[i];
            a.max[i] += by[i];
            moved[i] += by[i];
        }
        landed(&[(&first, Want::Bounds(a))])?;
    }
    let options = screw::Options {
        diameter: length(&p, "diameter")?,
        length: length(&p, "length")?,
        count: count(&p, "count")?,
        spacing: spacing(&p)?,
        countersink: Some(flag(&p, "countersink", true)?),
        wood: wood(&p)?,
    };
    let plan = screw::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for hole in &plan.clearance {
        bore(hole, json!({ "operation": "cut", "targets": [first] }), "Screw clearance hole")?;
    }
    for sink in &plan.sinks {
        let mut axis = [0.0; 3];
        axis[sink.axis] = sink.dir;
        run(
            "solid.cone",
            json!({
                "base": sink.base.map(r),
                "axis": axis,
                "diameter": mm(sink.diameter),
                "top_diameter": mm(sink.top_diameter),
                "height": mm(sink.height),
                "operation": "cut",
                "targets": [first],
                "name": "Countersink",
            }),
        )?;
    }
    for hole in &plan.pilots {
        bore(hole, json!({ "operation": "cut", "targets": [second] }), "Screw pilot hole")?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.pilots.len(),
        "diameter_mm": plan.diameter,
        "length_mm": plan.length,
        "clearance_diameter_mm": plan.clearance_diameter,
        "pilot_diameter_mm": plan.pilot_diameter,
        "pilot_depth_mm": plan.pilot_depth,
        "countersink_depth_mm": plan.sink_depth,
        "moved_first_mm": moved,
    })
    .to_string())
}

fn biscuits(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let Pair { first, second, a, b, volume_a, volume_b, moved } = pair(&p, ("first", "second"), boards::align_end)?;
    let size = match p.get("size").filter(|v| !v.is_null() && v.as_str() != Some("")) {
        None => None,
        Some(v) => Some(
            v.as_u64()
                .or_else(|| v.as_str().map(choice).and_then(|s| s.parse().ok()))
                .and_then(|k| u32::try_from(k).ok())
                .ok_or_else(|| invalid("size", "expected 0, 10 or 20"))?,
        ),
    };
    let options = biscuit::Options { size, count: count(&p, "count")?, spacing: spacing(&p)? };
    let with_bodies = flag(&p, "biscuit_bodies", true)?;
    let plan = biscuit::plan(a, b, &options).map_err(|reason| invalid("first", reason))?;
    for slot in &plan.slots_first {
        bore(slot, json!({ "operation": "cut", "targets": [first] }), "Biscuit slot")?;
    }
    for slot in &plan.slots_second {
        bore(slot, json!({ "operation": "cut", "targets": [second] }), "Biscuit slot")?;
    }
    landed(&[(&first, Want::Cut(volume_a)), (&second, Want::Cut(volume_b))])?;
    hide(a, b, plan.pieces());
    if with_bodies {
        // A biscuit is what the two discs of the blade share.
        let names = free_names("Biscuit", plan.slots_first.len())?;
        for ((one, other), name) in plan.slots_first.iter().zip(&plan.slots_second).zip(names) {
            bore(one, json!({ "operation": "new", "body_name": name }), "Biscuit")?;
            bore(other, json!({ "operation": "intersect", "targets": [name] }), "Biscuit")?;
        }
    }
    Ok(json!({
        "first": first,
        "second": second,
        "count": plan.slots_first.len(),
        "size": plan.size,
        "depth_mm": plan.depth,
        "slot_length_mm": plan.slot_length,
        "biscuit_bodies": with_bodies,
        "moved_first_mm": moved,
    })
    .to_string())
}
