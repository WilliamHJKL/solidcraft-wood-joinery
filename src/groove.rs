//! A groove, dado or rabbet along one face of an axis-aligned board.
//!
//! Pure arithmetic on a bounding box, in millimetres.

use crate::boards::{FIT, OVERCUT};
use crate::joint::{Aabb, Block};

/// What the user may set. `None` means the default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    /// Across the face. Default: 6 mm, or a third of a face under 18 mm, to the nearest mm.
    pub width: Option<f64>,
    /// Into the board. Default: 8 mm.
    pub depth: Option<f64>,
    /// From the edge of the face with the lower coordinate to the groove. Default: centred.
    pub offset: Option<f64>,
    /// Wood left uncut at the end with the lower coordinate. Default: none, the groove runs out.
    pub stop_start: Option<f64>,
    /// Wood left uncut at the other end.
    pub stop_end: Option<f64>,
    /// The axis the groove runs along (0 = X, 1 = Y, 2 = Z). Default: the longer side of the face.
    pub along: Option<usize>,
}

/// An axis by its letter, in either case.
pub fn axis(s: &str) -> Option<usize> {
    match s {
        "x" | "X" => Some(0),
        "y" | "Y" => Some(1),
        "z" | "Z" => Some(2),
        _ => None,
    }
}

/// A face of the bounding box: its axis (0 = X, 1 = Y, 2 = Z) and whether it is the high side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    pub axis: usize,
    pub high: bool,
}

impl Face {
    pub fn parse(s: &str) -> Option<Self> {
        let (high, axis) = match s {
            "+x" => (true, 0),
            "-x" => (false, 0),
            "+y" => (true, 1),
            "-y" => (false, 1),
            "+z" => (true, 2),
            "-z" => (false, 2),
            _ => return None,
        };
        Some(Self { axis, high })
    }
}

/// The block to cut, and the sizes used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub cut: Block,
    pub width: f64,
    pub depth: f64,
    pub length: f64,
}


fn size(name: &str, v: f64, zero_ok: bool) -> Result<f64, String> {
    if v.is_finite() && (v > 0.0 || (zero_ok && v == 0.0)) {
        Ok(v)
    } else if zero_ok {
        Err(format!("{name} must be zero or a positive length"))
    } else {
        Err(format!("{name} must be a positive length"))
    }
}

/// The axis the groove runs along and the axis across it, for a groove in `face` of `board`:
/// `along` if it is given, or else the longer side of the face.
fn axes(board: Aabb, face: Face, along: Option<usize>) -> Result<(usize, usize), String> {
    let extent = |a: usize| board.max[a] - board.min[a];
    let n = face.axis;
    let (p, q) = ((n + 1) % 3, (n + 2) % 3);
    match along {
        Some(a) if a == p => Ok((p, q)),
        Some(a) if a == q => Ok((q, p)),
        Some(_) => {
            let name = ["X", "Y", "Z"];
            Err(format!(
                "a groove in this face cannot run along {}: that axis goes into the board. Choose {} or {}",
                name[n], name[p.min(q)], name[p.max(q)]
            ))
        }
        None if extent(p) >= extent(q) => Ok((p, q)),
        None => Ok((q, p)),
    }
}

/// How far a panel may stop short of the face its groove is in, and still be taken as going in.
const REACH: f64 = 1.0;

/// The width and offset of a groove made for a panel that goes in it: the panel's thickness
/// across the groove plus `clearance`, centred on the panel. The panel must reach the face.
pub fn to_panel(board: Aabb, face: Face, along: Option<usize>, panel: Aabb, clearance: f64) -> Result<(f64, f64), String> {
    if !(clearance.is_finite() && clearance >= 0.0) {
        return Err("the clearance must be zero or a positive length".into());
    }
    let (_, across) = axes(board, face, along)?;
    let n = face.axis;
    let plane = if face.high { board.max[n] } else { board.min[n] };
    if panel.min[n] > plane + REACH || panel.max[n] < plane - REACH {
        return Err("it does not reach this face: choose the face it goes into".into());
    }
    let thickness = panel.max[across] - panel.min[across];
    if !(thickness.is_finite() && thickness > FIT) {
        return Err("it has no measurable thickness".into());
    }
    let width = thickness + clearance;
    let offset = panel.min[across] - 0.5 * clearance - board.min[across];
    let room = board.max[across] - board.min[across];
    if offset < -FIT || offset + width > room + FIT {
        return Err(format!(
            "with its clearance ({width:.3} mm), it does not fit in front of the {room:.3} mm face"
        ));
    }
    Ok((width, offset.max(0.0)))
}

/// Plan a groove in `face` of `board`. It runs along `along`, or along the longer side of the face.
pub fn plan(board: Aabb, face: Face, o: &Options) -> Result<Plan, String> {
    let extent = |a: usize| board.max[a] - board.min[a];
    for a in 0..3 {
        if !(board.min[a].is_finite() && board.max[a].is_finite() && extent(a) > FIT) {
            return Err("the body has no measurable size".into());
        }
    }
    let n = face.axis;
    let (along, across) = axes(board, face, o.along)?;

    // A third of the wood across the face, the usual rule, and 6 mm at most: an 18 mm board and
    // thicker keep the 6 mm of earlier versions.
    let width = size("width", o.width.unwrap_or(crate::units::fine(extent(across) / 3.0).clamp(crate::units::either(2.0, 0.0625), crate::units::either(6.0, 0.25))), false)?;
    let depth = size("depth", o.depth.unwrap_or_else(|| crate::units::either(8.0, 0.3125)), false)?;
    if depth >= extent(n) - FIT {
        return Err(format!("depth ({depth:.3} mm) would cut through the {:.3} mm board", extent(n)));
    }
    if width > extent(across) + FIT {
        return Err(format!("width ({width:.3} mm) is more than the {:.3} mm face", extent(across)));
    }
    let offset = size("offset", o.offset.unwrap_or(0.5 * (extent(across) - width)), true)?;
    if offset + width > extent(across) + FIT {
        return Err(format!(
            "offset ({offset:.3} mm) puts the {width:.3} mm groove outside the {:.3} mm face",
            extent(across)
        ));
    }
    let stop_start = size("stop_start", o.stop_start.unwrap_or(0.0), true)?;
    let stop_end = size("stop_end", o.stop_end.unwrap_or(0.0), true)?;
    let length = extent(along) - stop_start - stop_end;
    if length <= FIT {
        return Err("the two stops leave no groove".into());
    }

    let mut corner = [0.0; 3];
    let mut dims = [0.0; 3];
    // Across: a groove that reaches an edge is a rabbet, cut past that edge.
    let lo = board.min[across] + offset;
    let hi = lo + width;
    let lo = if offset <= FIT { lo - OVERCUT } else { lo };
    let hi = if hi >= board.max[across] - FIT { hi + OVERCUT } else { hi };
    corner[across] = lo;
    dims[across] = hi - lo;
    // Along: an end with no stop is cut past the end of the board.
    let start = board.min[along] + stop_start - if stop_start <= FIT { OVERCUT } else { 0.0 };
    let end = board.max[along] - stop_end + if stop_end <= FIT { OVERCUT } else { 0.0 };
    corner[along] = start;
    dims[along] = end - start;
    // Into the board from the face, starting just outside it.
    corner[n] = if face.high { board.max[n] - depth } else { board.min[n] - OVERCUT };
    dims[n] = depth + OVERCUT;

    Ok(Plan { cut: Block { corner, size: dims }, width, depth, length })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 35 x 35 x 830 mm stile standing on the origin.
    fn stile() -> Aabb {
        Aabb { min: [0.0, 0.0, 0.0], max: [35.0, 35.0, 830.0] }
    }

    #[test]
    fn default_groove_is_centred_and_runs_out_both_ends() {
        let p = plan(stile(), Face { axis: 0, high: true }, &Options::default()).unwrap();
        assert_eq!((p.width, p.depth, p.length), (6.0, 8.0, 830.0));
        // In the +X face: 8 deep from X = 35, centred across Y, past both ends in Z.
        assert_eq!(p.cut, Block { corner: [27.0, 14.5, -0.5], size: [8.5, 6.0, 831.0] });
    }

    #[test]
    fn a_thin_board_gets_a_groove_a_third_of_its_thickness() {
        // A 12 mm board, grooved in its edge: 4 mm, not 6.
        let thin = Aabb { min: [0.0, 0.0, 0.0], max: [12.0, 100.0, 600.0] };
        assert_eq!(plan(thin, Face { axis: 1, high: true }, &Options::default()).unwrap().width, 4.0);
    }

    #[test]
    fn low_face_offset_and_stops() {
        let o = Options { offset: Some(6.0), stop_start: Some(80.0), stop_end: Some(0.0), ..Options::default() };
        let p = plan(stile(), Face { axis: 1, high: false }, &o).unwrap();
        assert_eq!(p.length, 750.0);
        // In the -Y face: X from 6 to 12, Z from 80 to past the top.
        assert_eq!(p.cut, Block { corner: [6.0, -0.5, 80.0], size: [6.0, 8.5, 750.5] });
    }

    #[test]
    fn a_groove_at_the_edge_is_a_rabbet() {
        let o = Options { offset: Some(0.0), width: Some(10.0), depth: Some(5.0), ..Options::default() };
        let p = plan(stile(), Face { axis: 0, high: true }, &o).unwrap();
        assert_eq!(p.cut.corner[1], -0.5);
        assert_eq!(p.cut.size[1], 10.5);
    }

    #[test]
    fn the_direction_can_be_chosen() {
        // Across the +X face of the stile: along Y, 35 mm long, centred on the 830 mm height.
        let o = Options { along: Some(1), ..Options::default() };
        let p = plan(stile(), Face { axis: 0, high: true }, &o).unwrap();
        assert_eq!(p.length, 35.0);
        assert_eq!(p.cut, Block { corner: [27.0, -0.5, 412.0], size: [8.5, 36.0, 6.0] });
        // Along Z is what the default gives.
        let z = plan(stile(), Face { axis: 0, high: true }, &Options { along: Some(2), ..Options::default() }).unwrap();
        assert_eq!(z, plan(stile(), Face { axis: 0, high: true }, &Options::default()).unwrap());
        // Along X goes into the board.
        let err = plan(stile(), Face { axis: 0, high: true }, &Options { along: Some(0), ..Options::default() }).unwrap_err();
        assert!(err.contains("Choose Y or Z"));
        assert_eq!((axis("y"), axis("Z"), axis("w")), (Some(1), Some(2), None));
    }

    #[test]
    fn bad_grooves_are_refused_with_a_reason() {
        let err = |o: Options| plan(stile(), Face { axis: 0, high: true }, &o).unwrap_err();
        assert!(err(Options { depth: Some(35.0), ..Options::default() }).contains("cut through"));
        assert!(err(Options { width: Some(40.0), ..Options::default() }).contains("more than"));
        assert!(err(Options { offset: Some(30.0), ..Options::default() }).contains("outside"));
        assert!(err(Options { stop_start: Some(500.0), stop_end: Some(400.0), ..Options::default() }).contains("no groove"));
        assert!(err(Options { width: Some(-1.0), ..Options::default() }).contains("positive"));
        assert!(Face::parse("up").is_none());
    }

    #[test]
    fn a_groove_follows_the_panel_that_goes_in_it() {
        // A 12 mm panel standing on the +X face, 10 mm in from the low Y edge, 5 mm into the stile.
        let panel = Aabb { min: [30.0, 10.0, 100.0], max: [300.0, 22.0, 700.0] };
        let face = Face { axis: 0, high: true };
        let (width, offset) = to_panel(stile(), face, None, panel, 0.2).unwrap();
        assert!((width - 12.2).abs() < 1e-9 && (offset - 9.9).abs() < 1e-9, "{width} {offset}");
        // The same panel 11.6 mm thick: the groove narrows with it.
        let thin = Aabb { max: [300.0, 21.6, 700.0], ..panel };
        assert!((to_panel(stile(), face, None, thin, 0.2).unwrap().0 - 11.8).abs() < 1e-9);
        // The plan takes them as a width and an offset.
        let p = plan(stile(), face, &Options { width: Some(width), offset: Some(offset), ..Options::default() }).unwrap();
        assert!((p.cut.corner[1] - 9.9).abs() < 1e-9 && (p.cut.size[1] - 12.2).abs() < 1e-9);
    }

    #[test]
    fn a_panel_that_does_not_fit_the_face_is_refused() {
        let face = Face { axis: 0, high: true };
        let panel = Aabb { min: [30.0, 10.0, 100.0], max: [300.0, 22.0, 700.0] };
        // The other face of the stile: the panel is 35 mm away from it.
        assert!(to_panel(stile(), Face { axis: 0, high: false }, None, panel, 0.2).unwrap_err().contains("does not reach"));
        // A panel wider than the face.
        let wide = Aabb { min: [30.0, -5.0, 100.0], max: [300.0, 40.0, 700.0] };
        assert!(to_panel(stile(), face, None, wide, 0.2).unwrap_err().contains("does not fit"));
        assert!(to_panel(stile(), face, None, panel, -0.1).unwrap_err().contains("clearance"));
        // Flush with an edge and no clearance: a rabbet, offset 0.
        let flush = Aabb { min: [30.0, 0.0, 100.0], max: [300.0, 12.0, 700.0] };
        assert_eq!(to_panel(stile(), face, None, flush, 0.0).unwrap(), (12.0, 0.0));
    }
}
