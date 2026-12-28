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
wit_bindgen::generate!({ world: "panel-dialog-plugin", path: "wit" });

#[path = "panel.rs"]
mod panel;

#[path = "guest/store.rs"]
mod store;
#[path = "guest/manage.rs"]
mod manage;
#[path = "guest/joints.rs"]
mod joints;

use joints::*;
use manage::*;
use store::*;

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

// The forms that name a joint (Edit, Replace, Repeat, Delete) list the design's joints: SolidCraft
// 0.61 and later call this as their form opens (`dialog_hook` in the manifest).
impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        CALLS.with(|c| c.set(0));
        READ.with(|c| c.set(0));
        joint_choices(&entry, &values)
    }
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
    let mut kept = Joints::load_following()?;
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
/// it. A new joint is one line here, its function in guest/joints.rs and its planning module, and its entry in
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

/// The flat faces of a body with their areas, for `boards::trimmed`. None when the app cannot
/// list them: the board is then its box.
fn faced(body: &str) -> Vec<([f64; 3], [f64; 3], f64)> {
    listed_faces(body)
        .iter()
        .filter(|f| f.get("surface_type").and_then(Value::as_str) == Some("plane"))
        .filter_map(|f| Some((three(f.get("centroid")).or_else(|| three(f.get("point")))?, three(f.get("plane_normal"))?, f.get("area")?.as_f64()?)))
        .collect()
}

/// The round faces of a body square to X, Y or Z: dowels, pins and their holes.
fn rounds(body: &str) -> Vec<screw::Round> {
    listed_faces(body)
        .iter()
        .filter_map(|f| {
            let c = f.get("cylinder")?;
            let axis = three(c.get("axis"))?;
            let n = (0..3).find(|&k| axis[k].abs() >= 1.0 - 1e-6)?;
            let radius = c.get("radius")?.as_f64()?;
            // A whole round face: its length is its area over its girth, about its centroid.
            let middle = three(f.get("centroid"))?;
            let half = 0.5 * f.get("area")?.as_f64()? / (std::f64::consts::TAU * radius);
            Some(screw::Round { centre: three(c.get("origin"))?, axis: n, radius, span: (middle[n] - half, middle[n] + half) })
        })
        .collect()
}

/// The faces of a body as `model.faces` lists them, kept from `square` when it listed them.
fn listed_faces(body: &str) -> Vec<Value> {
    let kept = FACES.with(|f| f.borrow().iter().find(|(name, _)| name == body).map(|(_, listed)| listed.clone()));
    kept.or_else(|| run("model.faces", json!({ "body": body })).ok())
        .and_then(|l| l.get("faces").and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

fn three(v: Option<&Value>) -> Option<[f64; 3]> {
    let v = v?.as_array()?;
    Some([v.first()?.as_f64()?, v.get(1)?.as_f64()?, v.get(2)?.as_f64()?])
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
