//! The docked "Joints" panel (capability `ui@0.1`, SolidCraft 0.49 and later): the joints this
//! plugin made in the open design, with their state, and buttons to update them.
//!
//! The panel's layout lives in `plugin/panel.json`. The build copies it into the manifest's
//! `runtime.ui`, and `describe` reads the same file, so the two cannot differ: SolidCraft refuses
//! a plugin whose `describe` is not exactly what the user approved.

use serde_json::{json, Value};

use super::craft::plugin::types::{Datum, PluginError, Value as Cell};
use super::craft::plugin::ui;
use super::{invalid, Joints};
use crate::summary::{self, State, Summary};

/// The panel's id in `plugin/panel.json`.
pub const PANEL: &str = "joints";

// What `ui-provider.describe` returns: plugin/panel.json, turned into code by build.rs (in the
// package's language). SolidCraft calls `describe` before every run, so it parses nothing.
include!(concat!(env!("OUT_DIR"), "/panel_declarations.rs"));

pub fn declarations() -> ui::Declarations {
    generated_declarations()
}

/// A word of the panel in the package's language (see build.rs): the design listener cannot
/// afford to parse the plugin's messages, as `tr` does.
fn word(english: &str) -> String {
    panel_word(english).unwrap_or(english).to_owned()
}

/// Shows the panel again: the user may have closed it, and SolidCraft has no menu to bring a
/// plugin's panel back (`show-panel` reopens it, SolidCraft 0.50 and later).
pub fn show() -> Result<(), PluginError> {
    ui::show_panel(PANEL, true)
}

/// Fills the table from the summary the last run that changed the joints wrote (see summary.rs),
/// with each joint's state: made, to update (its boards changed since), or gone (its folder was
/// deleted by hand). A design last changed by 0.16 or earlier has no summary yet: its joints are
/// read from the plugin's document, and the next run that changes them writes one.
pub fn refresh() -> Result<String, PluginError> {
    let mut kept = Joints::load()?;
    let live = kept.live()?;
    let folders: Vec<u64> = live.iter().filter_map(|&i| kept.list()[i].get("folder").and_then(Value::as_u64)).collect();
    let text = super::measure_text()?;
    let now = summary::body_prints(&text);
    match super::read_summary()? {
        Some(mut s) => {
            // Refresh only reads: a board renamed shows under its new name, and the next run
            // that changes the joints renames it in them and their folders.
            let renames = s.renames(&now, &text);
            s.rename(&renames, &now);
            let states = s.states(&now, Some(&folders));
            let status = summary::status(&s, &states);
            show_rows(&s, &states, status, true)?;
            Ok(detail(&s, &states, status))
        }
        None => {
            // No summary: every joint still in the timeline counts as made, and the line under
            // the table says whether the bodies changed since the last update.
            let mut s = Summary { rows: super::rows_of(&mut kept), ..Default::default() };
            s.settle(&now);
            let states = s.states(&now, Some(&folders));
            let status = if s.rows.is_empty() || s.rows.iter().any(|r| r.folder.is_none()) {
                summary::status(&s, &states).to_owned()
            } else {
                match (kept.document.get("settled").and_then(Value::as_str).map(str::to_owned), super::fingerprint(&mut kept)) {
                    (Some(settled), Some(now)) if now == settled => summary::status(&s, &states).to_owned(),
                    (Some(_), Some(_)) => "Changed: press Update joints.".to_owned(),
                    _ => "Not updated yet.".to_owned(),
                }
            };
            show_rows(&s, &states, &status, true)?;
            Ok(detail(&s, &states, &status))
        }
    }
}

/// What the design listener does (SolidCraft 0.53): the same table from the summary and one
/// measure of the bodies, read as text, within the 1,000,000 fuel a listener gets. It does not
/// read the timeline: a folder deleted by hand shows on the next Refresh.
pub fn listen() -> Result<String, PluginError> {
    listen_inner(false)
}

/// The Joinery workspace's `on_enter` hook: the listener's work, within the same 1,000,000 fuel, but
/// a hook may clear the table (a listener may not), so no row of another design stays. Since
/// SolidCraft 0.63 the workspace no longer opens the panels its layout names: the hook shows it.
pub fn enter() -> Result<String, PluginError> {
    show()?;
    listen_inner(true)
}

fn listen_inner(can_clear: bool) -> Result<String, PluginError> {
    let Some(mut s) = super::read_summary()? else {
        // No joint of this plugin in the design (a new one, another tab): an empty table. A design
        // last changed by 0.16 or earlier has joints but no summary yet: the table stays as it is.
        let has_data = match super::craft::plugin::storage::get_document(None, 0, 16) {
            Ok(bytes) => !bytes.is_empty(),
            Err(PluginError::InvalidInput(_)) => false,
            Err(e) => return Err(e),
        };
        let status = if has_data { "Press Refresh to list the joints." } else { "No joint yet." };
        let mut data = vec![Datum { path: "/status/text".into(), value: Cell::Text(word(status)) }];
        if can_clear {
            ui::clear_data(PANEL)?;
        } else if !has_data {
            blank(&mut data, 0);
        }
        ui::set_data(PANEL, &data)?;
        return Ok(brief(0, status));
    };
    let text = super::measure_text()?;
    if s.rows.len() <= summary::LISTEN_ROWS && summary::affordable(s.rows.len(), text.len()) {
        let now = summary::body_prints(&text);
        // A board renamed in the navigator shows under its new name; the next run of the plugin
        // renames it in the joint and its folder (a listener may not change the design).
        let renames = s.renames(&now, &text);
        s.rename(&renames, &now);
        let states = s.states(&now, None);
        let status = summary::status(&s, &states);
        return Ok(brief(show_rows(&s, &states, status, can_clear)?, status));
    }
    // Too large to compare board by board: the design's signature says whether anything changed.
    // A kitchen has hundreds of parameters: past what the fuel allows, the table stays as it is.
    let parameters = super::parameters_text()?;
    let (sign, table) = summary::signable(s.rows.len(), parameters.len());
    let states = s.stored_states();
    let status = match s.sign {
        Some(was) if sign && was == summary::signature(&text, &parameters) => summary::status(&s, &states),
        Some(_) if sign => summary::CHANGED,
        // Too many parameters, or a design last changed by 0.24.1 or earlier (see `Summary::parse`).
        _ => summary::UNKNOWN,
    };
    if !table || s.rows.len() > summary::LISTEN_ROWS {
        ui::set_data(PANEL, &[Datum { path: "/status/text".into(), value: Cell::Text(word(status)) }])?;
        return Ok(brief(s.rows.len(), status));
    }
    Ok(brief(show_rows(&s, &states, status, can_clear)?, status))
}

/// The listener may not clear the table (`ui.clear-data` is refused to a listener), and the
/// list it shows can be shorter than the last one (an undo, another tab): it empties the rows
/// past the last one, up to this row. The longer the list, the fewer rows it empties, so that
/// its cost stays about the same (see `summary::affordable`).
fn blank(data: &mut Vec<Datum>, from: usize) {
    for r in from..summary::BLANK_UNTIL {
        for key in ["id", "kind", "boards", "state"] {
            data.push(Datum { path: format!("/joints/{r}/{key}"), value: Cell::None });
        }
    }
}

/// The listener's reply, written by hand: a JSON serializer would cost it fuel it does not have.
fn brief(rows: usize, status: &str) -> String {
    format!("{{\"joints\":{rows},\"status\":\"{}\"}}", status.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The reply of Refresh, for scripts and agents: each joint with its state, and the status line,
/// in English.
fn detail(s: &Summary, states: &[State], status: &str) -> String {
    let rows: Vec<Value> = s.rows.iter().zip(states).map(|(r, st)| json!({ "joint": r.name, "state": st.text() })).collect();
    json!({ "joints": s.rows.len(), "status": status, "rows": rows }).to_string()
}

/// Fills the table. A run of the plugin clears it first; the listener may not (`clear`
/// false), so it empties the rows past the last one instead.
fn show_rows(s: &Summary, states: &[State], status: &str, clear: bool) -> Result<usize, PluginError> {
    let mut data = vec![Datum { path: "/status/text".into(), value: Cell::Text(word(status)) }];
    let mut waiting = 0;
    for (r, (row, state)) in s.rows.iter().zip(states).enumerate() {
        // A row's id is its joint's folder: Edit, Replace and Delete find the joint by it.
        let id = row.folder.map_or_else(
            || {
                waiting += 1;
                format!("p{}", waiting - 1)
            },
            |f| f.to_string(),
        );
        data.push(Datum { path: format!("/joints/{r}/id"), value: Cell::Text(id) });
        data.push(Datum { path: format!("/joints/{r}/kind"), value: Cell::Text(word(short(&row.entry))) });
        data.push(Datum { path: format!("/joints/{r}/boards"), value: Cell::Text(boards_of(&row.name).to_owned()) });
        data.push(Datum { path: format!("/joints/{r}/state"), value: Cell::Text(word(state.text())) });
    }
    if clear {
        ui::clear_data(PANEL)?;
    } else {
        blank(&mut data, s.rows.len());
    }
    ui::set_data(PANEL, &data)?;
    Ok(s.rows.len())
}

/// The joint's short name, as on the ribbon.
fn short(entry: &str) -> &str {
    match entry {
        "mortise-tenon" => "Tenon",
        "loose-tenon" => "Loose tenon",
        "tongue-groove" => "Tongue",
        "half-lap" => "Half lap",
        "box-joint" => "Box joint",
        "groove" => "Groove",
        "housing" => "Housing",
        "miter" => "Miter",
        "scarf" => "Scarf",
        "dovetail" => "Dovetail",
        "dowels" => "Dowels",
        "biscuits" => "Biscuits",
        "screws" => "Screws",
        other => other,
    }
}

/// The boards in a folder name "Mortise and tenon: Rail / Stile".
fn boards_of(name: &str) -> &str {
    name.split_once(": ").map_or(name, |(_, boards)| boards)
}

thread_local! {
    /// The row of the panel the last click was on, until the entry it runs reads it.
    static CLICKED: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Keeps the row a panel click was on: the entry the click runs comes next, in the same instance.
pub fn clicked(row: Option<String>) {
    CLICKED.with(|c| *c.borrow_mut() = row);
}

/// The joint of the row that was double clicked, by its folder id, when the run comes from a
/// click in the panel.
pub fn clicked_joint(kept: &mut Joints) -> Result<Option<usize>, PluginError> {
    let Some(row) = CLICKED.with(|c| c.borrow_mut().take()) else { return Ok(None) };
    let folder: u64 = row.parse().map_err(|_| invalid("row", "this row is not a joint made in this design: press Update joints first"))?;
    let i = (0..kept.list().len())
        .find(|&i| kept.list()[i].get("folder").and_then(Value::as_u64) == Some(folder))
        .ok_or_else(|| invalid("row", "this joint is no longer in the design: press Refresh"))?;
    Ok(Some(i))
}

