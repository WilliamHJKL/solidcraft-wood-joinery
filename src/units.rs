//! The design's length unit. The plugin works in millimetres, whatever the design: SolidCraft gives
//! it millimetres and it sends millimetres back, with their unit. In a design set to inches (or
//! feet) two things change. The sizes the plugin picks itself, when a field is left empty, go to
//! the inch steps a workshop uses: a 1/4 in tenon for a 1/4 in chisel, 3/8 in dowels. And its
//! messages give their lengths in inches. A size typed in a field is never rounded.
//!
//! Dominos and biscuits keep their metric sizes, which are the same the world over.

use std::cell::Cell;

/// One inch, in millimetres.
pub const INCH: f64 = 25.4;

thread_local! {
    /// Whether the design of this run is in inches. Set once at the start of each run.
    static IMPERIAL: Cell<bool> = const { Cell::new(false) };
}

/// Sets the unit of this run: `units` as SolidCraft names it (`mm`, `cm`, `m`, `in`, `ft`).
pub fn set(units: Option<&str>) {
    IMPERIAL.with(|i| i.set(matches!(units, Some("in" | "ft"))));
}

pub fn imperial() -> bool {
    IMPERIAL.with(Cell::get)
}

/// `metric` millimetres in a metric design, `inches` inches (in millimetres) in an inch design.
pub fn either(metric: f64, inches: f64) -> f64 {
    if imperial() { inches * INCH } else { metric }
}

/// To the nearest `step`, a half step up, a hair of rounding error aside.
fn nearest(v: f64, step: f64) -> f64 {
    (v / step + 1e-9).round() * step
}

/// Down to a whole `step`, a hair of rounding error aside.
fn down(v: f64, step: f64) -> f64 {
    (v / step + 1e-9).floor() * step
}

/// The small step: 1 mm, or 1/16 in.
fn fine_step() -> f64 {
    either(1.0, 1.0 / 16.0)
}

/// The large step: 5 mm, or 1/4 in.
fn coarse_step() -> f64 {
    either(5.0, 0.25)
}

/// To the nearest millimetre, or sixteenth of an inch.
pub fn fine(v: f64) -> f64 {
    nearest(v, fine_step())
}

/// Down to a whole millimetre, or sixteenth of an inch.
pub fn fine_down(v: f64) -> f64 {
    down(v, fine_step())
}

/// To the nearest 5 mm, or quarter inch.
pub fn coarse(v: f64) -> f64 {
    nearest(v, coarse_step())
}

/// Down to a whole 5 mm, or quarter inch.
pub fn coarse_down(v: f64) -> f64 {
    down(v, coarse_step())
}

/// A thickness the plugin works out (a tenon, a tongue), cut down to a sixteenth of an inch in an
/// inch design, to suit a chisel or a cutter; as it is in a metric design, or when the sixteenths
/// would leave nothing.
pub fn cutter(v: f64) -> f64 {
    if !imperial() {
        return v;
    }
    let cut = down(v, INCH / 16.0);
    if cut > 0.0 { cut } else { v }
}

/// A drill: to the nearest half millimetre, or 1/64 in.
pub fn drill(v: f64) -> f64 {
    nearest(v, either(0.5, 1.0 / 64.0))
}

/// The dowel diameters of the trade, largest first, in millimetres.
pub fn dowel_diameters() -> Vec<f64> {
    if imperial() {
        [0.5, 0.375, 0.3125, 0.25].iter().map(|d| d * INCH).collect()
    } else {
        vec![12.0, 10.0, 8.0, 6.0, 5.0]
    }
}

/// `message` with each length in it ("6.0 mm", "6,0 mm") in the design's unit: in inches in an
/// inch design (`decimal` is the package's decimal mark), as it is otherwise. A Domino keeps its
/// metric name ("a 50 mm Domino").
pub fn say(message: &str, decimal: char) -> String {
    if !imperial() {
        return message.to_owned();
    }
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(at) = rest.find(" mm") {
        let after = &rest[at + 3..];
        let ends = after.chars().next().is_none_or(|c| !c.is_alphanumeric());
        // The number just before " mm": digits, one decimal mark, a minus sign.
        let head = &rest[..at];
        let start = head
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_ascii_digit() || *c == '.' || *c == ',' || *c == '-')
            .last()
            .map_or(at, |(i, _)| i);
        let text = &head[start..];
        let value = text.replace(',', ".").parse::<f64>().ok().filter(|_| text.chars().any(|c| c.is_ascii_digit()));
        match value {
            Some(mm) if ends && !after.starts_with(" Domino") => {
                out.push_str(&head[..start]);
                out.push_str(&inches(mm, decimal));
                out.push_str(" in");
            }
            _ => {
                out.push_str(head);
                out.push_str(" mm");
            }
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// A length in inches with three decimals at most, no trailing zeros: "0.25", "1.969", "2".
fn inches(mm: f64, decimal: char) -> String {
    let text = format!("{:.3}", mm / INCH);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    let text = if text == "-0" { "0" } else { text };
    text.replace('.', &decimal.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_metric_design_keeps_its_millimetres() {
        set(Some("mm"));
        assert!(close(fine(7.4), 7.0) && close(coarse(33.75), 35.0) && close(cutter(7.333), 7.333) && close(drill(2.8), 3.0));
        assert_eq!(dowel_diameters(), vec![12.0, 10.0, 8.0, 6.0, 5.0]);
        assert_eq!(say("a 6.0 mm cheek", '.'), "a 6.0 mm cheek");
        set(Some("cm"));
        assert!(!imperial());
    }

    #[test]
    fn an_inch_design_takes_inch_steps() {
        set(Some("in"));
        // A third of a 22 mm rail: 1/4 in, the chisel under it.
        assert!(close(cutter(22.0 / 3.0), 6.35));
        // Three quarters of a 45 mm stile, to the quarter inch: 1 1/4 in.
        assert!(close(coarse(33.75), 31.75));
        assert!(close(fine(6.0), 6.35) && close(fine_down(10.0), 9.525) && close(coarse_down(30.0), 25.4));
        assert!(close(drill(2.8), 2.778125));
        assert!(close(either(8.0, 0.3125), 7.9375));
        assert!(close(dowel_diameters()[1], 9.525));
        // Too thin for a sixteenth: left as it is.
        assert!(close(cutter(1.0), 1.0));
        set(Some("ft"));
        assert!(imperial());
        set(None);
        assert!(!imperial());
    }

    #[test]
    fn messages_say_their_lengths_in_inches() {
        set(Some("in"));
        assert_eq!(say("the mortise leaves a 6.350 mm cheek in the stile", '.'), "the mortise leaves a 0.25 in cheek in the stile");
        assert_eq!(say("la mortaise laisse une joue de 6,350 mm", ','), "la mortaise laisse une joue de 0,25 in");
        assert_eq!(say("depth (50.800 mm) would cut through the 25.4 mm board", '.'), "depth (2 in) would cut through the 1 in board");
        assert_eq!(say("an offset of -12.7 mm", '.'), "an offset of -0.5 in");
        assert_eq!(say("a 50 mm Domino is too long: 40.000 mm at most", '.'), "a 50 mm Domino is too long: 1.575 in at most");
        // Not a length: left alone.
        assert_eq!(say("8 mmHg, and mm alone, and a 3 mm3 hole", '.'), "8 mmHg, and mm alone, and a 3 mm3 hole");
        assert_eq!(say("no length here", '.'), "no length here");
        set(Some("mm"));
    }
}
