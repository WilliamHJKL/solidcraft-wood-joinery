//! Turns plugin/panel.json into Rust code that builds the panel's declarations.
//!
//! SolidCraft calls `ui-provider.describe` before every run of the plugin, and checks it against
//! the manifest. Parsing panel.json there cost about a third of the 1,000,000 fuel a design
//! listener gets (SolidCraft 0.53). The code this writes builds the same declarations with no
//! parsing. The French package (feature `fr`) gets its labels from plugin/locales/fr.json, as
//! tools/localize.py translates the manifest's copy of the panel, so the two stay equal.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde_json::Value;

fn main() {
    println!("cargo:rerun-if-changed=plugin/panel.json");
    println!("cargo:rerun-if-changed=plugin/locales/fr.json");
    let panel: Value = serde_json::from_str(&fs::read_to_string("plugin/panel.json").expect("plugin/panel.json")).expect("panel.json is JSON");
    let words: serde_json::Map<String, Value> = if env::var_os("CARGO_FEATURE_FR").is_some() {
        serde_json::from_str(&fs::read_to_string("plugin/locales/fr.json").expect("plugin/locales/fr.json")).expect("fr.json is JSON")
    } else {
        serde_json::Map::new()
    };
    let g = Gen { words };
    let mut out = String::from("// Written by build.rs from plugin/panel.json: do not edit.\n");
    out.push_str("pub fn generated_declarations() -> ui::Declarations {\n    ui::Declarations {\n");
    let _ = writeln!(out, "        ui_version: {},", panel["ui_version"].as_u64().unwrap_or(1));
    let _ = writeln!(out, "        panels: vec![{}],", list(&panel["panels"], |p| g.panel(p)));
    let _ = writeln!(out, "        workspaces: vec![{}],", list(&panel["workspaces"], |w| g.workspace(w)));
    out.push_str("    }\n}\n");
    // The words the panel shows (states, the line under the table, kinds of joint), in the
    // package's language, without parsing plugin/messages/fr.json at run time: the design
    // listener could not afford it. Only the messages with no value in them ("{}").
    println!("cargo:rerun-if-changed=plugin/messages/fr.json");
    // The English package has no words to give, so the match keeps only its `_` arm.
    out.push_str("#[allow(clippy::match_single_binding)]\npub fn panel_word(english: &str) -> Option<&'static str> {\n    match english {\n");
    if env::var_os("CARGO_FEATURE_FR").is_some() {
        let messages: serde_json::Map<String, Value> =
            serde_json::from_str(&fs::read_to_string("plugin/messages/fr.json").expect("plugin/messages/fr.json")).expect("messages are JSON");
        for (english, french) in &messages {
            if let Some(french) = french.as_str().filter(|_| !english.contains("{}")) {
                let _ = writeln!(out, "        {english:?} => Some({french:?}),");
            }
        }
    }
    out.push_str("        _ => None,\n    }\n}\n");
    let dest = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("panel_declarations.rs");
    fs::write(dest, out).expect("write the generated declarations");
}

struct Gen {
    words: serde_json::Map<String, Value>,
}

fn list(v: &Value, f: impl Fn(&Value) -> String) -> String {
    v.as_array().map(|a| a.iter().map(f).collect::<Vec<_>>().join(", ")).unwrap_or_default()
}

/// A Rust string literal.
fn lit(s: &str) -> String {
    format!("{s:?}.to_owned()")
}

fn text(v: &Value) -> String {
    lit(v.as_str().unwrap_or_default())
}

fn maybe(v: &Value) -> String {
    v.as_str().map_or("None".to_owned(), |s| format!("Some({})", lit(s)))
}

fn strings(v: &Value) -> String {
    format!("vec![{}]", list(v, text))
}

fn zone(z: &Value) -> &'static str {
    match z.as_str() {
        Some("left") => "ui::DockZone::Left",
        Some("bottom") => "ui::DockZone::Bottom",
        _ => "ui::DockZone::Right",
    }
}

impl Gen {
    /// A text the panel shows, in the package's language.
    fn label(&self, v: &Value) -> String {
        let english = v.as_str().unwrap_or_default();
        lit(self.words.get(english).and_then(Value::as_str).unwrap_or(english))
    }

    fn panel(&self, p: &Value) -> String {
        format!(
            "ui::PanelSpec {{ id: {}, title: {}, zones: vec![{}], layout: ui::Layout {{ root: {}, nodes: vec![{}] }} }}",
            text(&p["id"]),
            self.label(&p["title"]),
            p["zones"].as_array().map(|z| z.iter().map(zone).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
            p["layout"]["root"].as_u64().unwrap_or(0),
            list(&p["layout"]["nodes"], |n| format!("ui::Node {{ widget: {} }}", self.widget(&n["widget"]))),
        )
    }

    fn widget(&self, w: &Value) -> String {
        if let Some(children) = w.get("group").and_then(Value::as_array) {
            let ids: Vec<String> = children.iter().filter_map(Value::as_u64).map(|c| c.to_string()).collect();
            return format!("ui::Widget::Group(vec![{}])", ids.join(", "));
        }
        if let Some(buttons) = w.get("toolbar") {
            let button = |b: &Value| format!("ui::ButtonSpec {{ label: {}, icon: {}, entry: {} }}", self.label(&b["label"]), maybe(&b["icon"]), text(&b["entry"]));
            return format!("ui::Widget::Toolbar(vec![{}])", list(buttons, button));
        }
        if let Some(t) = w.get("table") {
            let select = match t["select"].as_str() {
                Some("single") => "ui::SelectionMode::Single",
                Some("multi") => "ui::SelectionMode::Multi",
                _ => "ui::SelectionMode::None",
            };
            let column = |c: &Value| format!("ui::Column {{ key: {}, label: {}, unit: {} }}", text(&c["key"]), self.label(&c["label"]), maybe(&c["unit"]));
            return format!(
                "ui::Widget::Table(ui::TableSpec {{ bind: {}, row_id: {}, columns: vec![{}], select: {}, on_select: {}, on_edit: {} }})",
                text(&t["bind"]),
                text(&t["row_id"]),
                list(&t["columns"], column),
                select,
                maybe(&t["on_select"]),
                maybe(&t["on_edit"]),
            );
        }
        if let Some(f) = w.get("form") {
            let kind = |k: &Value| match k.as_str() {
                Some("number") => "ui::FieldKind::Number",
                Some("length") => "ui::FieldKind::Length",
                Some("angle") => "ui::FieldKind::Angle",
                Some("toggle") => "ui::FieldKind::Toggle",
                Some("choice") => "ui::FieldKind::Choice",
                Some("selection") => "ui::FieldKind::Selection",
                _ => "ui::FieldKind::Text",
            };
            let field = |x: &Value| {
                format!(
                    "ui::Field {{ key: {}, label: {}, kind: {}, choices: {}, on_change: {} }}",
                    text(&x["key"]),
                    self.label(&x["label"]),
                    kind(&x["kind"]),
                    strings(&x["choices"]),
                    maybe(&x["on_change"]),
                )
            };
            return format!("ui::Widget::Form(ui::FormSpec {{ bind: {}, fields: vec![{}] }})", text(&f["bind"]), list(&f["fields"], field));
        }
        format!("ui::Widget::Text({})", text(&w["text"]))
    }

    fn workspace(&self, w: &Value) -> String {
        let kind = |k: &Value| match k.as_str() {
            Some("assembly") => "ui::DesignKind::Assembly",
            Some("sketch") => "ui::DesignKind::Sketch",
            Some("drawing") => "ui::DesignKind::Drawing",
            _ => "ui::DesignKind::Part",
        };
        let group = |g: &Value| format!("ui::RibbonGroup {{ name: {}, entries: {} }}", self.label(&g["name"]), strings(&g["entries"]));
        let tab = |t: &Value| format!("ui::RibbonTab {{ name: {}, groups: vec![{}] }}", self.label(&t["name"]), list(&t["groups"], group));
        let placed = |p: &Value| format!("({}, {})", zone(&p[0]), strings(&p[1]));
        format!(
            "ui::WorkspaceSpec {{ id: {}, name: {}, icon: {}, applies_to: vec![{}], ribbon: vec![{}], panels: vec![{}], builtin_panels: {}, on_enter: {}, on_exit: {} }}",
            text(&w["id"]),
            self.label(&w["name"]),
            text(&w["icon"]),
            w["applies_to"].as_array().map(|a| a.iter().map(kind).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
            list(&w["ribbon"], tab),
            list(&w["panels"], placed),
            strings(&w["builtin_panels"]),
            maybe(&w["on_enter"]),
            maybe(&w["on_exit"]),
        )
    }
}
