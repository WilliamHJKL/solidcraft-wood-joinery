//! Through dovetails: tails on the end of one board, through the other.
//!
//! Each tail is first made as a body of its own: a block whose two sides are cut at the slope.
//! That body cuts its socket in the pin board, then joins the tail board.

use crate::boards::{across, contact, measurable, FIT, too_many};
use crate::joint::{Aabb, Block};
use crate::slant::{beyond, Tool};

/// The most tails one call makes: see `boards::too_many`.
pub const MAX: u32 = 20;
/// The slopes a dovetail may take, 1:N: steeper than 1:4 leaves short grain at the tips of the
/// tails, flatter than 1:10 hardly holds.
pub const STEEPEST: f64 = 4.0;
pub const FLATTEST: f64 = 10.0;
/// The usual range: 1:5 to 1:6 in softwood, up to 1:8 in hardwood.
const USUAL: (f64, f64) = (5.0, 8.0);

/// How the tails and pins are laid out across the joint.
///
/// - `Cabinetmaker` (ébéniste): a module `a` of a fifth of the tail length, so a slope of 1:5;
///   pins `a` wide at their narrow end and `3a` at their base, the edge pins `2a` and `3a`; as many
///   tails as `(L - 3a) / (e + a)` allows, `L` the width and `e` the pin board, rounded down.
/// - `Joiner` (menuisier): the cube rule, an even number of divisions about one board thickness
///   wide, tails and pins as wide as each other at mid-length, half pins at the edges; 1:6.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Cabinetmaker,
    Joiner,
}

impl Style {
    pub fn parse(text: &str) -> Option<Style> {
        match text.trim().to_lowercase().as_str() {
            "cabinetmaker" | "ébéniste" | "ebeniste" => Some(Style::Cabinetmaker),
            "joiner" | "menuisier" => Some(Style::Joiner),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Style::Cabinetmaker => "cabinetmaker",
            Style::Joiner => "joiner",
        }
    }
}

/// What the user may set. `None` means the default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    pub style: Style,
    /// Number of tails. Default: by the style, from the width.
    pub count: Option<u32>,
    /// The slope as 1:N. Default: 5 for a cabinetmaker (about 79 degrees), 6 for a joiner.
    pub slope: Option<f64>,
    /// Width of a pin at its narrow end. Default: by the style. The edge pins are twice as wide
    /// for a cabinetmaker, half as wide for a joiner.
    pub pin: Option<f64>,
    /// Wood left in front of the tails, for half-blind dovetails. Default: 0, through dovetails.
    pub lap: Option<f64>,
    /// Softwood takes a slope of 1:6, hardwood 1:8, when the slope is left empty.
    pub wood: crate::boards::Wood,
}

/// One tail: the block it is cut from, and the two tools that slope its sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tail {
    pub blank: Block,
    pub sides: [Tool; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub tails: Vec<Tail>,
    pub style: Style,
    pub slope: f64,
    pub pin: f64,
    /// Width of each edge pin at its narrow end.
    pub edge_pin: f64,
    /// Width of a tail at its end, where it is widest, and at its base.
    pub tail_wide: f64,
    pub tail_narrow: f64,
    pub tail_length: f64,
    /// Volume of one tail outside the tail board, in mm3.
    pub tail_volume: f64,
    /// What is made, but against common practice: a slope outside the usual range.
    pub warnings: Vec<String>,
}

/// Plan dovetails where the end of `first`, the tail board, lies on a face of `second`.
pub fn plan(first: Aabb, second: Aabb, o: &Options) -> Result<Plan, String> {
    measurable(&first)?;
    measurable(&second)?;
    let c = contact(&first, &second).ok_or(
        "the end of the first board does not lie on a face of the second; move it against the second board first",
    )?;
    let n = c.axis;
    // The tails are counted across the joint, the width of the boards in a drawer corner; `m` is
    // the thickness of the tail board. Boards lying flat would have their tails cut across their
    // thickness: that is no dovetail.
    let (l, m) = across(&c, &second);
    let thinnest = crate::boards::thinnest(&first);
    if l == thinnest {
        return Err("dovetails join boards that meet on edge, as in a drawer corner: these lie flat, so their \
                    tails would cross the thickness. Use a box joint or a half lap instead"
            .into());
    }
    let (width, thickness) = (c.hi[l] - c.lo[l], c.hi[m] - c.lo[m]);
    let lap = o.lap.unwrap_or(0.0);
    if !(lap.is_finite() && lap >= 0.0) {
        return Err("lap must be zero or a positive length".into());
    }
    let tail_length = second.size(n) - lap;
    if tail_length < 3.0 - FIT {
        return Err(format!("a lap of {lap:.3} mm leaves no room for the tails in the {:.3} mm board", second.size(n)));
    }

    let slope = o.slope.unwrap_or(match (o.wood, o.style) {
        (crate::boards::Wood::Soft, _) => 6.0,
        (crate::boards::Wood::Hard, _) => 8.0,
        (_, Style::Cabinetmaker) => 5.0,
        (_, Style::Joiner) => 6.0,
    });
    if !(slope.is_finite() && (STEEPEST - FIT..=FLATTEST + FIT).contains(&slope)) {
        return Err(format!("slope must be from {STEEPEST} to {FLATTEST}: 6 means a slope of 1:6"));
    }
    let mut warnings = Vec::new();
    if slope < USUAL.0 - FIT || slope > USUAL.1 + FIT {
        warnings.push(format!(
            "a slope of 1:{slope} is outside the usual 1:{} to 1:{}: steeper tails break at their tips, flatter ones hold less",
            USUAL.0, USUAL.1
        ));
    }
    if let Some(pin) = o.pin {
        if !(pin.is_finite() && pin >= 2.0 - FIT) {
            return Err("pin must be at least 2 mm".into());
        }
    }
    let lean = tail_length / slope;
    // The module of the cabinetmaker: a fifth of the tail length.
    let module = tail_length / 5.0;
    let count = match o.count {
        Some(0) => return Err("count must be at least 1".into()),
        Some(k) if k > MAX => return Err(too_many(k, MAX, "tails")),
        Some(k) => k,
        None => {
            let k = match o.style {
                Style::Cabinetmaker => ((width - 3.0 * module) / (second.size(n) + module)).floor(),
                // Two divisions a tail, each about the thickness of the tail board.
                Style::Joiner => (width / (2.0 * thickness)).round(),
            };
            (k.max(1.0) as u32).min(MAX)
        }
    };
    let pin = match (o.pin, o.style) {
        (Some(pin), _) => pin,
        (None, Style::Cabinetmaker) => module,
        // Tails and pins as wide at mid-length: a division less the lean of one side.
        (None, Style::Joiner) => width / (2.0 * f64::from(count)) - lean,
    };
    if pin < 2.0 - FIT {
        return Err(format!(
            "{count} tails across {width:.3} mm leave pins under 2 mm at their narrow end; give fewer tails or a steeper slope"
        ));
    }
    let edge_pin = match o.style {
        Style::Cabinetmaker => 2.0 * pin,
        Style::Joiner => 0.5 * pin,
    };
    let tail_wide = (width - 2.0 * edge_pin - f64::from(count - 1) * pin) / f64::from(count);
    let tail_narrow = tail_wide - 2.0 * lean;
    if tail_narrow < 3.0 - FIT {
        return Err(format!(
            "{count} tails across {width:.3} mm leave tails under 3 mm wide at their base; give fewer tails or narrower pins"
        ));
    }
    let (base, far) = (c.plane(), c.plane() + c.dir * tail_length);
    // Each blank starts a hair inside the tail board, so the tail joins it into one body.
    let back = base - c.dir * 0.1_f64.min(first.size(n) * 0.05);
    let run = (tail_length * tail_length + lean * lean).sqrt();
    let mut tails = Vec::new();
    for i in 0..count {
        let middle = c.lo[l] + edge_pin + 0.5 * tail_wide + f64::from(i) * (tail_wide + pin);
        let mut corner = c.lo;
        let mut size = [0.0; 3];
        corner[l] = middle - 0.5 * tail_wide;
        size[l] = tail_wide;
        corner[n] = back.min(far);
        size[n] = (far - back).abs();
        size[m] = thickness;
        let mut keep = c.lo;
        keep[l] = middle;
        keep[n] = 0.5 * (base + far);
        let side = |sign: f64| {
            // The side runs from the base of the tail, where it is narrow, to its wide end.
            let mut from = c.lo;
            from[l] = middle + sign * 0.5 * tail_narrow;
            from[n] = base;
            let mut w = [0.0; 3];
            w[l] = sign * lean / run;
            w[n] = c.dir * tail_length / run;
            beyond(keep, from, w, m, l, (c.lo[m], c.hi[m]), tail_length + tail_wide)
        };
        tails.push(Tail { blank: Block { corner, size }, sides: [side(-1.0), side(1.0)] });
    }
    Ok(Plan {
        tails,
        style: o.style,
        slope,
        pin,
        edge_pin,
        tail_wide,
        tail_narrow,
        tail_length,
        tail_volume: 0.5 * (tail_wide + tail_narrow) * tail_length * thickness,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::bx;

    /// A drawer corner: the end of an 18 x 100 side on the face of an 18 x 100 front, at its end.
    fn corner() -> (Aabb, Aabb) {
        (bx([18.0, 0.0, 0.0], [300.0, 18.0, 100.0]), bx([0.0, 0.0, 0.0], [18.0, 300.0, 100.0]))
    }

    /// Two tails and 9 mm pins, set by hand on the joiner's layout: half pins at the edges.
    fn two_tails() -> Options {
        Options { style: Style::Joiner, count: Some(2), pin: Some(9.0), ..Options::default() }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_cabinetmaker_lays_out_from_a_fifth_of_the_tail() {
        let (side, front) = corner();
        let p = plan(side, front, &Options::default()).unwrap();
        // a = 18 / 5 = 3.6; (100 - 3a) / (18 + a) = 4.13, so 4 tails; slope 1:5, 3.6 mm each side.
        assert_eq!((p.style, p.tails.len(), p.slope), (Style::Cabinetmaker, 4, 5.0));
        assert!(near(p.pin, 3.6) && near(p.edge_pin, 7.2), "{} {}", p.pin, p.edge_pin);
        // Pins a / 3a, edge pins 2a / 3a: the four tails share the rest, 18.7 mm at their end.
        assert!(near(p.tail_wide, 18.7) && near(p.tail_narrow, 11.5), "{} {}", p.tail_wide, p.tail_narrow);
        assert!(near(p.tail_narrow + 2.0 * 3.6 - p.tail_wide, 0.0));
        // The first tail starts after the 7.2 mm edge pin, the next one 3.6 mm after it.
        assert!(near(p.tails[0].blank.corner[2], 7.2) && near(p.tails[1].blank.corner[2], 7.2 + 18.7 + 3.6));
        // The last one leaves 7.2 mm too.
        let last = p.tails[3].blank;
        assert!(near(100.0 - last.corner[2] - last.size[2], 7.2));
    }

    #[test]
    fn the_course_example_gets_four_tails() {
        // A 120 x 20 drawer front with a 5 mm lap: a = 15 / 5 = 3, (120 - 9) / 23 = 4.83, so 4.
        let side = bx([20.0, 0.0, 0.0], [300.0, 15.0, 120.0]);
        let front = bx([0.0, 0.0, 0.0], [20.0, 300.0, 120.0]);
        let p = plan(side, front, &Options { lap: Some(5.0), ..Options::default() }).unwrap();
        assert_eq!(p.tails.len(), 4);
        assert!(near(p.pin, 3.0) && near(p.edge_pin, 6.0) && near(p.tail_length, 15.0));
    }

    #[test]
    fn a_joiner_divides_by_the_cube_rule() {
        let (side, front) = corner();
        let p = plan(side, front, &Options { style: Style::Joiner, ..Options::default() }).unwrap();
        // 100 / 18 = 5.6 divisions, so 6: three tails, slope 1:6, 3 mm each side.
        assert_eq!((p.tails.len(), p.slope), (3, 6.0));
        let d = 100.0 / 6.0;
        // At mid-length, tails and pins are one division wide; half pins at the edges.
        assert!(near(p.pin + 3.0, d) && near(p.tail_wide - 3.0, d), "{} {}", p.pin, p.tail_wide);
        assert!(near(p.edge_pin, 0.5 * p.pin));
    }

    #[test]
    fn defaults_for_a_drawer_side() {
        let (side, front) = corner();
        let p = plan(side, front, &two_tails()).unwrap();
        // Two tails, pins 9 mm at their narrow end, slope 1:6 over 18 mm: 3 mm each side.
        assert_eq!((p.tails.len(), p.slope, p.pin, p.tail_wide, p.tail_narrow, p.tail_length), (2, 6.0, 9.0, 41.0, 35.0, 18.0));
        assert_eq!(p.tail_volume, 0.5 * (41.0 + 35.0) * 18.0 * 18.0);
        // The first blank: 41 wide around Z = 25, through the front, lapping 0.1 mm into the side.
        assert_eq!(p.tails[0].blank, Block { corner: [0.0, 0.0, 4.5], size: [18.1, 18.0, 41.0] });
        // Its sides turn about lines along Y at the base of the tail, 35 mm apart.
        assert_eq!((p.tails[0].sides[0].origin, p.tails[0].sides[1].origin), ([18.0, 0.0, 7.5], [18.0, 0.0, 42.5]));
        assert_eq!(p.tails[0].sides[0].axis, [0.0, 1.0, 0.0]);
        // The two sides lean the same amount, opposite ways.
        let lean = (1.0_f64 / 6.0).atan().to_degrees();
        assert!((p.tails[0].sides[0].angle.abs() - lean).abs() < 1e-9 || (p.tails[0].sides[0].angle.abs() - (180.0 - lean)).abs() < 1e-9);
    }

    #[test]
    fn bad_dovetails_are_refused_with_a_reason() {
        let (side, front) = corner();
        let err = |o: Options| plan(side, front, &o).unwrap_err();
        let apart = bx([30.0, 0.0, 0.0], [300.0, 18.0, 100.0]);
        assert!(plan(apart, front, &Options::default()).unwrap_err().contains("does not lie on a face"));
        assert!(err(Options { count: Some(9), ..Options::default() }).contains("under 3 mm"));
        assert!(err(Options { style: Style::Joiner, count: Some(12), ..Options::default() }).contains("pins under 2 mm"));
        assert!(err(Options { slope: Some(0.5), ..Options::default() }).contains("from 4 to 10"));
        assert!(err(Options { slope: Some(3.0), ..Options::default() }).contains("from 4 to 10"));
        assert!(err(Options { slope: Some(12.0), ..Options::default() }).contains("from 4 to 10"));
        assert!(err(Options { pin: Some(1.0), ..Options::default() }).contains("at least 2"));
        assert!(err(Options { count: Some(0), ..Options::default() }).contains("at least 1"));
        assert!(err(Options { lap: Some(16.0), ..Options::default() }).contains("no room"));
    }

    #[test]
    fn the_wood_sets_the_slope_left_empty_and_an_unusual_one_is_warned_of() {
        let (side, front) = corner();
        let slope = |wood, style| plan(side, front, &Options { wood, style, ..Options::default() }).unwrap().slope;
        use crate::boards::Wood;
        assert_eq!((slope(Wood::Any, Style::Cabinetmaker), slope(Wood::Any, Style::Joiner)), (5.0, 6.0));
        assert_eq!((slope(Wood::Soft, Style::Cabinetmaker), slope(Wood::Hard, Style::Joiner)), (6.0, 8.0));
        // A slope given by hand wins over the wood.
        assert_eq!(plan(side, front, &Options { wood: Wood::Hard, slope: Some(7.0), ..Options::default() }).unwrap().slope, 7.0);
        assert!(plan(side, front, &Options::default()).unwrap().warnings.is_empty());
        assert!(plan(side, front, &Options { slope: Some(4.0), count: Some(2), ..Options::default() }).unwrap().warnings[0].contains("outside the usual"));
    }

    #[test]
    fn boards_lying_flat_are_refused() {
        let side = bx([100.0, 0.0, 0.0], [300.0, 100.0, 18.0]);
        let front = bx([0.0, 0.0, 0.0], [100.0, 300.0, 18.0]);
        let err = plan(side, front, &Options::default()).unwrap_err();
        assert!(err.contains("box joint or a half lap"), "{err}");
    }

    #[test]
    fn a_lap_makes_half_blind_dovetails() {
        let (side, front) = corner();
        let p = plan(side, front, &Options { lap: Some(5.0), ..two_tails() }).unwrap();
        // The tails stop 5 mm short of the face of the front: 13 mm long, leaning 13 / 6 mm.
        assert_eq!((p.tail_length, p.tail_wide), (13.0, 41.0));
        assert!((p.tail_narrow - (41.0 - 2.0 * 13.0 / 6.0)).abs() < 1e-9, "{}", p.tail_narrow);
        let blank = p.tails[0].blank;
        assert_eq!((blank.corner, blank.size[1], blank.size[2]), ([5.0, 0.0, 4.5], 18.0, 41.0));
        assert!((blank.size[0] - 13.1).abs() < 1e-9);
    }

    #[test]
    fn a_3_m_corner_gets_20_tails_at_most() {
        let (a, b) = (bx([18.0, 0.0, 0.0], [300.0, 18.0, 3000.0]), bx([0.0, 0.0, 0.0], [18.0, 300.0, 3000.0]));
        // Worked out from the length: cut down to MAX.
        let p = plan(a, b, &Options::default()).unwrap();
        assert_eq!(p.tails.len() as u32, MAX);
        // Given above MAX: refused before anything is cut.
        assert!(plan(a, b, &Options { count: Some(MAX + 1), ..Options::default() }).unwrap_err().contains("or fewer"));
    }
}
