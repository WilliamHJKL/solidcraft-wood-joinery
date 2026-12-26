//! The entries that manage joints already made: update, delete, replace, repeat and edit.

use super::*;

/// Makes every joint again, in the order they were made, on the boards as they are now: deletes
/// each joint's features and folder, then runs its entry with the params it was made with. A
/// joint whose features were all deleted by hand (with its folder) is forgotten. All of it is one
/// undo step, and a joint that no longer fits stops it with that joint's name, changing nothing.
/// When nothing changed since the last update ran to its end, it does nothing, unless `force`.
pub(super) fn update_joints(params: &str) -> Result<String, PluginError> {
    let p = serde_json::from_str::<Value>(params).unwrap_or(Value::Null);
    // The window sends its check box; a script that leaves it out never gets a window back.
    let reopen = p.get("reopen").and_then(Value::as_bool).unwrap_or(false);
    let force = p.get("force").and_then(Value::as_bool).unwrap_or(false);
    let mut kept = Joints::load_following()?;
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
pub(super) fn update_budget(p: &Value) -> usize {
    p.get("call_budget").and_then(Value::as_u64).map_or(JOB_CALL_BUDGET, |b| (b as usize).max(CALL_RESERVE + CALL_GUESS))
}

/// The params without the `replaces` field of an "Edit a joint" form, and the folder that field
/// names: "Mortise and tenon: Rail / Stile [12]" names folder 12.
pub(super) fn without_replaces(params: &str) -> (String, Option<u64>) {
    let Ok(mut p) = serde_json::from_str::<Value>(params) else { return (params.to_owned(), None) };
    let Some(text) = p.as_object_mut().and_then(|o| o.remove("replaces")) else { return (params.to_owned(), None) };
    let folder = text.as_str().and_then(folder_in);
    (p.to_string(), folder)
}

/// The folder a joint's tag names: "Mortise and tenon: Rail / Stile [12]" names folder 12.
pub(super) fn folder_in(text: &str) -> Option<u64> {
    text.trim().strip_suffix(']').and_then(|t| t.rsplit_once('[')).and_then(|(_, id)| id.trim().parse().ok())
}

/// A joint's name with its folder, as the forms carry it: "Mortise and tenon: Rail / Stile [12]".
pub(super) fn tag(kept: &mut Joints, i: usize) -> String {
    let name = kept.name(i);
    kept.folder(i).map_or(name.clone(), |f| format!("{name} [{f}]"))
}

/// The joint an entry is about: the panel row clicked or picked (SolidCraft 0.53 sends the picked
/// row with a button), a tag with its folder, part of its folder's name, or the selected boards.
pub(super) fn pick_joint(kept: &mut Joints, p: &Value) -> Result<usize, PluginError> {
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

/// The Joint field of the forms that name a joint, as a list: the joints still in the timeline,
/// each by its tag, "Mortise and tenon: Rail / Stile [12]", which `pick_joint` reads, and first an
/// empty value: the joint picked in the panel, or that of the boards selected in the view.
///
/// SolidCraft also asks it for a script's run, and refuses a value its list lacks: a script that
/// gives part of a folder name ("Rail") gets no list, so the field takes any text, as before.
pub(super) fn joint_choices(entry: &str, values: &str) -> Result<String, PluginError> {
    if !matches!(entry, "edit-joint" | "replace-joint" | "repeat-joint" | "delete-joint") {
        return Ok("{}".into());
    }
    let mut kept = Joints::load()?;
    let given = serde_json::from_str::<Value>(values)
        .ok()
        .and_then(|v| v.get("joint").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_default();
    let mut choices = vec![json!({ "const": "", "title": tr("The selected joint") })];
    let mut seen = std::collections::HashSet::new();
    // SolidCraft takes at most 256 choices.
    for i in kept.live()?.into_iter() {
        let value = tag(&mut kept, i);
        if choices.len() < 256 && seen.insert(value.clone()) {
            choices.push(json!({ "const": value, "title": kept.name(i) }));
        }
    }
    if choices.iter().all(|c| c["const"] != given.as_str()) {
        return Ok("{}".into());
    }
    Ok(json!({ "joint": { "choices": choices } }).to_string())
}

/// The entry of a kind of joint, by its name in English ("Dovetail") or its id ("dovetail").
pub(super) fn entry_of_kind(kind: &str) -> Option<&'static str> {
    JOINTS.iter().find(|(e, name, _)| *e == kind || name.eq_ignore_ascii_case(kind)).map(|(e, _, _)| *e)
}

/// Deletes a joint: its features and its folder leave the timeline, and the plugin forgets it.
/// The boards are as they were before the joint. One undo brings it back.
pub(super) fn delete_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    let mut kept = Joints::load_following()?;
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
pub(super) fn replace_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    let mut kept = Joints::load_following()?;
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
pub(super) fn repeat_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let mut kept = Joints::load_following()?;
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
pub(super) fn pick_to_repeat(kept: &mut Joints, p: &Value) -> Result<usize, PluginError> {
    let named = p.get("joint").and_then(Value::as_str).is_some_and(|t| !t.trim().is_empty());
    match kept.live()?.as_slice() {
        [only] if !named => Ok(*only),
        _ => pick_joint(kept, p),
    }
}

/// The panel's **Repeat…**: opens the form of Repeat a joint with the joint of the row picked. An entry
/// of its own, as Repeat a joint is a long job: SolidCraft runs a job apart from the click, and the row
/// clicked does not reach it.
pub(super) fn repeat_picked(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).unwrap_or_else(|_| json!({}));
    let mut kept = Joints::load_following()?;
    let i = pick_to_repeat(&mut kept, &p)?;
    let tagged = tag(&mut kept, i);
    craft::plugin::forms::open("repeat-joint", &json!({ "joint": tagged }).to_string())?;
    Ok(json!({ "repeating": tagged }).to_string())
}

/// The boards a field with several picks gives, each once: names, or what a pick sends (see
/// `one_board`).
pub(super) fn many(p: &Value, field: &str) -> Result<Vec<String>, PluginError> {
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
pub(super) fn edit_joint(params: &str) -> Result<String, PluginError> {
    let p: Value = serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
    let mut kept = Joints::load_following()?;
    kept.take_editing();
    // The joint's tag (its form's list), part of its name, the row double clicked in the panel, or
    // the selected boards.
    let i = pick_joint(&mut kept, &p)?;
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
    plain_choices(&mut stored);
    craft::plugin::forms::open(&entry, &stored.to_string())?;
    Ok(json!({ "editing": name }).to_string())
}

/// The fields of a joint's form that pick a board in the view, as Extrude picks its profiles.
pub(super) const PICK_FIELDS: [&str; 6] = ["rail", "stile", "first", "second", "body", "panel"];

/// A joint keeps its boards by name. Its form takes a picked board, so the names go back into the
/// form as picks; a joint made before the form picked is read the same way.
pub(super) fn as_picks(stored: &mut Value) {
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

/// Up to 0.26, the French package sent a choice as it showed it, "classique (classic)", and a
/// joint kept it so. The form now lists the script values only, so the choices of a joint go back
/// into it as their script values. The boards are picks by now, and `replaces` is no choice.
pub(super) fn plain_choices(stored: &mut Value) {
    let Some(map) = stored.as_object_mut() else { return };
    for (field, value) in map.iter_mut() {
        if field == "replaces" {
            continue;
        }
        if let Some(text) = value.as_str() {
            let plain = choice(text);
            if plain != text {
                *value = json!(plain);
            }
        }
    }
}

/// Runs one joint again, and names it in the error when it no longer fits.
pub(super) fn joint_named(entry: &str, params: &str, name: &str) -> Result<String, PluginError> {
    joint(entry, params).map_err(|e| explained(e, |reason| format!("`{name}` cannot be made again, so nothing was changed: {reason}")))
}

/// An error with its reason put in a sentence that names the joint.
pub(super) fn explained(e: PluginError, say: impl Fn(String) -> String) -> PluginError {
    match e {
        PluginError::InvalidInput(f) => invalid(&f.field, say(f.reason)),
        PluginError::CommandFailed(f) => PluginError::CommandFailed(CommandFailure { command: f.command, reason: say(f.reason) }),
        other => other,
    }
}

/// Runs one joint entry. Each run starts afresh: the bodies of the design, the features made
/// and the names taken from the selection are those of this joint only.
pub(super) fn joint(entry: &str, params: &str) -> Result<String, PluginError> {
    BEFORE.with(|b| *b.borrow_mut() = None);
    CREATED.with(|c| c.borrow_mut().clear());
    RESOLVED.with(|r| r.borrow_mut().clear());
    match JOINTS.iter().find(|(e, _, _)| *e == entry) {
        Some((_, _, make)) => make(params),
        None => Err(invalid("entry", format!("unknown entry `{entry}`"))),
    }
}
