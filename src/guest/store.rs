//! The record of the joints made in the open design, and the panel's summary of them.

use super::*;

/// The joints this plugin made in the open design, kept in the design (capability `storage@0.1`)
/// so that "Update joints" can make them again on the boards as they are now: a joint's
/// features are plain boxes and cylinders at fixed sizes, so they do not follow the parameters.
/// Each joint's features sit in a timeline folder of their own. Each joint is kept as
/// `{entry, params, boards, folder, features, name}`; `boards` maps each field that names a
/// board (or a face) to what the joint used. Up to 0.14, a pending "Edit a joint" form was kept as
/// `editing` (its folder and entry); a form now carries it in `replaces`. An update that ran to its end leaves
/// `settled`, the fingerprint of what it made, so that the next one does nothing if nothing changed.
pub(super) struct Joints {
    pub(super) document: Value,
}

impl Joints {
    pub(super) fn load() -> Result<Self, PluginError> {
        let got = run("storage.get", json!({}))?;
        let mut document = got.get("document").cloned().unwrap_or(Value::Null);
        if !document.get("joints").is_some_and(Value::is_array) {
            document = json!({ "joints": [] });
        }
        Ok(Self { document })
    }

    pub(super) fn list(&mut self) -> &mut Vec<Value> {
        self.document["joints"].as_array_mut().expect("load makes a list")
    }

    pub(super) fn take_editing(&mut self) -> Option<Value> {
        self.document.as_object_mut().and_then(|d| d.remove("editing"))
    }

    /// The joint that a pending "Edit a joint" form stands for, when this run of `entry` is on
    /// the same boards: that form was filled with the joint's own settings.
    pub(super) fn edited_by(&mut self, marker: &Value, entry: &str, params: &str) -> Option<usize> {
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
    pub(super) fn live(&mut self) -> Result<Vec<usize>, PluginError> {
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
    pub(super) fn unmake(&mut self, joints: &[usize]) -> Result<(), PluginError> {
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
    pub(super) fn keep_at(&mut self, entry: &str, params: &str, at: Option<usize>) -> Result<Option<String>, PluginError> {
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
    pub(super) fn cost(&mut self, at: Option<usize>, calls: usize) {
        let list = self.list();
        let i = at.unwrap_or(list.len().saturating_sub(1));
        if let Some(joint) = list.get_mut(i).and_then(Value::as_object_mut) {
            joint.insert("calls".into(), json!(calls));
        }
    }

    /// The joints an update stopped before, for lack of host calls: the next update makes them.
    pub(super) fn take_pending(&mut self) -> Vec<Value> {
        match self.document.as_object_mut().and_then(|d| d.remove("pending")) {
            Some(Value::Array(pending)) => pending,
            _ => Vec::new(),
        }
    }

    /// The boards joint `i` joins, in the order of its form's fields.
    pub(super) fn boards(&mut self, i: usize) -> Vec<String> {
        boards_of_record(&self.list()[i])
    }

    pub(super) fn folder(&mut self, i: usize) -> Option<u64> {
        self.list()[i].get("folder").and_then(Value::as_u64)
    }

    pub(super) fn name(&mut self, i: usize) -> String {
        self.list()[i].get("name").and_then(Value::as_str).unwrap_or_default().to_owned()
    }

    /// The joint a user means: part of its folder's name, or, when that is empty, the joint of
    /// the selected boards.
    pub(super) fn find(&mut self, text: Option<&str>) -> Result<usize, PluginError> {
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
                    if names.is_empty() {
                        return Err(invalid("joint", listed()));
                    }
                    return Err(invalid("joint", "choose the joint in the list, or select its boards".to_owned()));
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

    pub(super) fn save(&self) -> Result<(), PluginError> {
        let args = json!({ "document": self.document });
        let count = self.document["joints"].as_array().map_or(0, Vec::len);
        too_large(args.to_string().len(), count)?;
        run("storage.set", args).map(|_| ())
    }
}

/// What SolidCraft takes in one command or one file write is 1 MiB. The record of the joints and
/// the panel's summary are each written in one, and read back in one, so neither may grow past it:
/// 64 KiB are kept for what `storage.get` sends beside the record. A joint takes some 300 bytes
/// in the record and 160 in the summary, so this is thousands of joints.
pub(super) const MAX_WRITE: usize = (1 << 20) - (64 << 10);

/// Refuses, before anything is written, a record of `count` joints that would take `bytes`.
pub(super) fn too_large(bytes: usize, count: usize) -> Result<(), PluginError> {
    if bytes <= MAX_WRITE {
        return Ok(());
    }
    Err(invalid(
        "params",
        format!("this design keeps {count} joints, more than the plugin can record in one design (1 MiB); delete the joints you no longer need, or split the design into several"),
    ))
}

/// The boards a joint's record names (its `boards`, without the face), in the order of the form.
pub(super) fn boards_of_record(joint: &Value) -> Vec<String> {
    let fields: Vec<(String, String)> = joint
        .get("boards")
        .and_then(Value::as_object)
        .map(|b| b.iter().filter(|(f, _)| f.as_str() != "face").filter_map(|(f, v)| one_board(v).map(|n| (f.clone(), n.trim().to_owned()))).collect())
        .unwrap_or_default();
    summary::ordered_boards(&fields)
}

/// The panel's rows: the joints made, then those an update stopped before.
pub(super) fn rows_of(kept: &mut Joints) -> Vec<summary::Row> {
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
pub(super) fn run_text(command: &str, args: &str) -> Result<String, PluginError> {
    CALLS.with(|c| c.set(c.get() + 1));
    commands::run(command, args)
}

/// The measure of every body, as SolidCraft writes it.
pub(super) fn measure_text() -> Result<String, PluginError> {
    run_text("inspect.measure", "{}")
}

/// A print of every body as it is now (see `summary::body_prints`).
pub(super) fn prints_now() -> Result<Vec<(String, u64)>, PluginError> {
    Ok(summary::body_prints(&measure_text()?))
}

/// The design's signature (see `summary::signature`), from a measure already read.
pub(super) fn signature(measure: &str) -> Result<u64, PluginError> {
    Ok(summary::signature(measure, &parameters_text()?))
}

/// The user's parameters, as SolidCraft writes them.
pub(super) fn parameters_text() -> Result<String, PluginError> {
    run_text("parameters.list", r#"{"filter":"user"}"#)
}

/// The panel's summary as the last run that changed the joints left it; none in a design last
/// changed by 0.16 or earlier. Only a missing blob (`InvalidInput`) means none: any other storage
/// error fails the run, rather than being taken for a design without a summary.
pub(super) fn read_summary() -> Result<Option<Summary>, PluginError> {
    match craft::plugin::storage::get_blob(None, summary::FILE, 0, 1 << 20) {
        Ok(bytes) => Ok(std::str::from_utf8(&bytes).ok().and_then(Summary::parse)),
        Err(PluginError::InvalidInput(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Writes the panel's summary after a run that changed the joints: the rows, and the prints of
/// the `touched` boards (all of them when `settle`, after an update). Part of the run's undo step.
pub(super) fn sync_summary(kept: &mut Joints, touched: &[String], before: &[(String, u64)], exempt: &[u64], settle: bool) -> Result<(), PluginError> {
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
    let text = s.to_text();
    too_large(text.len(), s.rows.len())?;
    craft::plugin::storage::put_blob(summary::FILE, text.as_bytes(), false, false).map(|_| ())
}

pub(super) fn features_of(joint: &Value) -> Vec<u64> {
    joint.get("features").and_then(Value::as_array).map(|ids| ids.iter().filter_map(Value::as_u64).collect()).unwrap_or_default()
}

/// A joint's timeline folder, made from the features the entry made.
pub(super) struct Made {
    id: u64,
    features: Vec<u64>,
    name: String,
    /// The entry's params, with the boards and face it took from the selection.
    params: Value,
    /// Each field that names a board or a face, and what the joint used.
    boards: serde_json::Map<String, Value>,
}

/// Groups the features made since the entry began in one timeline folder.
pub(super) fn folder(entry: &str, params: &str) -> Result<Option<Made>, PluginError> {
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
pub(super) fn feature_ids() -> Result<Vec<u64>, PluginError> {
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
pub(super) fn fingerprint(kept: &mut Joints) -> Option<String> {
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
