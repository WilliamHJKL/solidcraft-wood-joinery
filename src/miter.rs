//! A miter: two boards that meet at a corner, each cut along the plane from the outer corner to
//! the inner one.
//!
//! The cut is at an angle: each board is cut by a tool box turned about the outer corner.

use crate::boards::{measurable, FIT, TOUCH};
use crate::dowel::Bore;
use crate::joint::{Aabb, Block};
use crate::loose::{Domino, Fit, Shape};
use crate::slant::{beyond, cross, dot, Tool};

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Wood added first to a board that stops at the other one, so that it reaches the corner.
    pub extend_first: Option<Block>,
    pub extend_second: Option<Block>,
    pub tool_first: Tool,
    pub tool_second: Tool,
    /// The angle of the cut across the first board, in degrees: 45 when both are equally thick.
    pub angle: f64,
    /// Volume the cut takes from each board, in mm3.
    pub cut_first: f64,
    pub cut_second: f64,
    /// Loose splines across the cut, one or one per key: each body, built along the axes and then
    /// turned like a tool, and the volume of the slot it leaves in each board.
    pub splines: Vec<(Tool, f64)>,
    /// Dominos square to the cut, in place of a spline.
    pub dominos: Option<Dominos>,
    /// The Domino the row is made of, as given or as picked by `domino_auto`.
    pub domino: Option<Domino>,
}

/// Dominos across a miter. Each shape is built along the axes, then turned as `turn` is, about
/// the outer corner: it then stands square to the cut, as deep on each side of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Dominos {
    pub mortises_first: Vec<Shape>,
    pub mortises_second: Vec<Shape>,
    /// The Dominos themselves, when they are made as bodies.
    pub bodies: Vec<Shape>,
    pub turn: Tool,
    /// How deep each mortise is, from the cut.
    pub depth: f64,
    /// The row runs along the cut, from the outer corner to the inner one, as in a flat frame;
    /// otherwise along the corner, as in a mitered box.
    pub along_cut: bool,
    /// The second board's mortises across the row.
    pub width_second: f64,
    /// Where a row along the corner crosses the cut, in mm from the outer corner: half way along
    /// the cut, or nearer the inner corner when the wood half way is too thin.
    pub across: f64,
}

/// The most keys one cut takes.
pub const MAX_KEYS: u32 = 8;

use crate::boards::thinnest as thin;

/// Plan the miter between `first` and `second`.
pub fn plan(first: Aabb, second: Aabb, o: &Options) -> Result<Plan, String> {
    measurable(&first)?;
    measurable(&second)?;
    // In the plane of the corner, `a` is the side of the first board that the cut crosses, `b`
    // that of the second; the corner runs along `l`. Two boards standing on edge are read by
    // their thickness. Two boards lying flat, as in a picture frame, are equally thin: they are
    // read by their length, and the cut crosses their width.
    let long = |x: &Aabb| (0..3).max_by(|&i, &j| x.size(i).total_cmp(&x.size(j))).unwrap_or(0);
    let (a, b) = match (thin(&first), thin(&second), long(&first), long(&second)) {
        (ta, tb, _, _) if ta != tb => (ta, tb),
        (_, _, la, lb) if la != lb => (lb, la),
        _ => return Err("the two boards run the same way; turn one so they make a corner".into()),
    };
    let l = 3 - a - b;
    let meets = |x: usize| first.min[x].max(second.min[x]) <= first.max[x].min(second.max[x]) + TOUCH;
    if !(meets(a) && meets(b)) || first.min[l].max(second.min[l]) >= first.max[l].min(second.max[l]) - FIT {
        return Err("the two boards do not meet at a corner; move one against the end of the other".into());
    }
    let centre = |x: &Aabb, i: usize| 0.5 * (x.min[i] + x.max[i]);
    // The corner square: the thickness of each board. The inner corner is on the side of the
    // other board.
    let mut outer = [0.0; 3];
    let mut inner = [0.0; 3];
    (outer[a], inner[a]) = if centre(&second, a) > centre(&first, a) { (first.min[a], first.max[a]) } else { (first.max[a], first.min[a]) };
    (outer[b], inner[b]) = if centre(&first, b) > centre(&second, b) { (second.min[b], second.max[b]) } else { (second.max[b], second.min[b]) };
    let (ta, tb) = (first.size(a), second.size(b));
    // The thinner board's own thickness: its smallest side, also for two boards lying flat.
    let thinnest = first.size(thin(&first)).min(second.size(thin(&second)));
    if o.domino.is_none() && o.domino_auto {
        if o.spline.is_some_and(|t| t > 0.0) {
            return Err("a miter takes a spline or Dominos, not both; set the spline to 0".into());
        }
        return auto_domino(first, second, o, thinnest);
    }
    let diagonal = (ta * ta + tb * tb).sqrt();
    let w = [(inner[0] - outer[0]) / diagonal, (inner[1] - outer[1]) / diagonal, (inner[2] - outer[2]) / diagonal];

    let reach = ta + tb + 1.0;
    // The tool lies on the side of the cut plane away from the board.
    let tool = |board: &Aabb| {
        let keep = [centre(board, 0), centre(board, 1), centre(board, 2)];
        beyond(keep, outer, w, l, a, (board.min[l], board.max[l]), reach)
    };
    // A board that stops at the other one is first made to reach the outer corner.
    let extend = |board: &Aabb, across: usize, along: usize| {
        let (lo, hi) = (outer[along].min(inner[along]), outer[along].max(inner[along]));
        if board.min[along] <= lo + FIT && board.max[along] >= hi - FIT {
            return None;
        }
        let lap = 0.1_f64.min(board.size(along) * 0.05);
        let mut corner = [0.0; 3];
        let mut size = [0.0; 3];
        corner[across] = board.min[across];
        size[across] = board.size(across);
        let (from, to) = if board.min[along] > lo + FIT { (lo, board.min[along] + lap) } else { (board.max[along] - lap, hi) };
        corner[along] = from;
        size[along] = to - from;
        corner[l] = board.min[l];
        size[l] = board.size(l);
        Some(Block { corner, size })
    };
    let thickness = o.spline.unwrap_or(0.0);
    if !(thickness.is_finite() && thickness >= 0.0) {
        return Err("spline must be zero or a positive thickness".into());
    }
    if o.keys > 0 && thickness <= 0.0 {
        return Err("keys need a spline thickness".into());
    }
    if o.keys > MAX_KEYS {
        return Err(format!("at most {MAX_KEYS} keys"));
    }
    // Where the cut runs, seen along the axes before the turn: the point `s` along the cut from
    // the outer corner is at `outer[b] + along * s`, and the cut's normal is along `a`.
    let turn = tool(&first);
    let along = {
        let mut u = [0.0; 3];
        u[l] = 1.0;
        let mut e = [0.0; 3];
        e[a] = 1.0;
        let angle = turn.angle.to_radians();
        let across = cross(u, e);
        let d = [e[0] * angle.cos() + across[0] * angle.sin(), e[1] * angle.cos() + across[1] * angle.sin(), e[2] * angle.cos() + across[2] * angle.sin()];
        (if dot(cross(u, d), w) > 0.0 { 1.0 } else { -1.0 }) * across[b]
    };
    let (l_lo, l_hi) = (first.min[l].max(second.min[l]), first.max[l].min(second.max[l]));
    if o.domino.is_some() && thickness > 0.0 {
        return Err("a miter takes a spline or Dominos, not both; set the spline to 0".into());
    }
    let splines = if thickness > 0.0 {
        let depth = o.spline_depth.unwrap_or(ta.min(tb) / 3.0);
        // Half way along the cut, the wood on each side is half the diagonal deep at most; the
        // spline's outer face, half its thickness nearer the outer corner, must keep 2 mm of it.
        let most = 0.5 * (diagonal - thickness) * (ta / tb).min(tb / ta) - 2.0;
        if !(depth.is_finite() && depth > FIT) || depth > most + FIT {
            return Err(format!("spline_depth must be more than zero and at most {:.3} mm for these boards", most.max(0.0)));
        }
        if thickness > 0.5 * diagonal {
            return Err(format!("a {thickness:.3} mm spline is too thick for a cut {diagonal:.3} mm long"));
        }
        let tool = turn;
        // The spline lies square to the cut: `depth` each way across it, `thickness` along it,
        // around the middle of the cut. It is built along the axes, then turned as the tool is.
        let (from, to) = (along * (0.5 * diagonal - 0.5 * thickness), along * (0.5 * diagonal + 0.5 * thickness));
        // One spline over all the boards share, or `keys` keys, each half its share long.
        let pieces: Vec<(f64, f64)> = if o.keys == 0 {
            vec![(l_lo, l_hi)]
        } else {
            let share = (l_hi - l_lo) / f64::from(o.keys);
            (0..o.keys).map(|i| l_lo + share * (f64::from(i) + 0.25)).map(|s| (s, s + 0.5 * share)).collect()
        };
        pieces
            .into_iter()
            .map(|(s0, s1)| {
                let mut corner = outer;
                let mut size = [0.0; 3];
                corner[a] = outer[a] - depth;
                size[a] = 2.0 * depth;
                corner[b] = outer[b] + from.min(to);
                size[b] = thickness;
                corner[l] = s0;
                size[l] = s1 - s0;
                (Tool { block: Block { corner, size }, ..tool }, thickness * depth * (s1 - s0))
            })
            .collect()
    } else {
        Vec::new()
    };
    let dominos = match o.domino {
        None => None,
        Some(domino) => Some(dominos(domino, o, Corner { outer, a, b, l, along, diagonal, thinner: ta.min(tb), thicker: ta.max(tb), l_lo, l_hi, turn })?),
    };
    Ok(Plan {
        splines,
        dominos,
        extend_first: extend(&first, a, b),
        extend_second: extend(&second, b, a),
        tool_first: tool(&first),
        tool_second: tool(&second),
        angle: tb.atan2(ta).to_degrees(),
        cut_first: 0.5 * ta * tb * first.size(l),
        cut_second: 0.5 * ta * tb * second.size(l),
        domino: o.domino,
    })
}

/// The Domino a miter takes when its size is left to the plugin: at most a third of the thinner
/// board thick, as a loose tenon, and the thickest, then the longest, whose row fits the cut.
fn auto_domino(first: Aabb, second: Aabb, o: &Options, thinnest: f64) -> Result<Plan, String> {
    let mut sizes: Vec<Domino> = crate::loose::DOMINOS.iter().map(|(_, d)| *d).filter(|d| d.thickness <= thinnest / 3.0 + 1e-9).collect();
    sizes.sort_by(|x, y| y.thickness.total_cmp(&x.thickness).then(y.length.total_cmp(&x.length)));
    let mut last = format!("boards {thinnest:.1} mm thick are too thin for the smallest Domino, 4 mm thick (12 mm at least)");
    for d in sizes {
        match plan(first, second, &Options { domino: Some(d), domino_auto: false, ..*o }) {
            Ok(p) => return Ok(p),
            Err(e) => last = e,
        }
    }
    Err(format!("no Domino fits this miter: {last}"))
}

/// The corner as `plan` reads it, for the Dominos.
struct Corner {
    outer: [f64; 3],
    a: usize,
    b: usize,
    l: usize,
    along: f64,
    diagonal: f64,
    /// The two boards' thicknesses at the miter, the thinner and the thicker.
    thinner: f64,
    thicker: f64,
    l_lo: f64,
    l_hi: f64,
    turn: Tool,
}

/// Wood kept round a Domino's mortise, towards a face of the board.
const WALL: f64 = 2.0;

/// Dominos in a row across the cut, square to it, half their length in each board: along the
/// cut in a flat frame (the cut is longer than the boards are thick), along the corner in a box.
fn dominos(domino: Domino, o: &Options, c: Corner) -> Result<Dominos, String> {
    let Corner { outer, a, b, l, along, diagonal, thinner, thicker, l_lo, l_hi, turn } = c;
    let (t, w) = (domino.thickness, domino.width);
    let width_second = match o.fit {
        Fit::Tight => w,
        Fit::Medium => w + domino.medium,
        Fit::Wide => w + domino.wide,
    };
    let depth = 0.5 * domino.length;
    let span = l_hi - l_lo;
    let along_cut = diagonal >= span;
    // The row, in mm along the cut from the outer corner, or along the corner.
    // Where the row crosses the cut, in mm from the outer corner: half way, unless the wood there
    // is too thin (see below).
    let mut across_s = 0.5 * diagonal;
    let (row_lo, row_hi) = if along_cut {
        if t > span - 6.0 + FIT {
            return Err(format!("a {t:.0} mm Domino leaves no cheek beside it: the boards are {span:.3} mm thick at the miter"));
        }
        // A mortise square to the cut runs from it towards the outer edge of each rail: at `s`
        // along the cut, the narrower rail has `s * thinner / diagonal` of wood to its outer edge,
        // and a mortise `depth` deep takes `depth * thicker / diagonal` of it. So towards the
        // outer tip a mortise's edge keeps `outer` from it, to leave `WALL` of wood, square to
        // the edges. Towards the heel (the inner corner) the mortise moves away from the inner
        // edges as it goes in: only its mouth, on the cut, has to keep `WALL` from them. The
        // row reaches `WALL / 2` past both, as the walls between the mortises are shared.
        let outer = (depth * thicker + WALL * diagonal) / thinner;
        let heel = diagonal * (1.0 - WALL / thinner);
        (outer - 0.5 * WALL, heel + 0.5 * WALL)
    } else {
        // A box corner: the row runs along the corner, and crosses the cut at `across_s`. A
        // mortise square to the cut runs towards the outer face of each board: at `s` along the
        // cut, the thinner board has `s * thinner / diagonal` of wood to its outer face, and a mortise
        // `depth` deep takes `depth * thicker / diagonal` of it. So the wood grows towards the inner
        // corner, the heel of the miter, where Festool sets its Dominos in a miter. The row stays
        // half way when it fits there; else it moves towards the heel, just enough to keep
        // `WALL` of wood to the outer faces, and never so far that less than `WALL` is left to the
        // inner faces. Both walls are measured square to the faces.
        let outer_wall = |depth: f64| (depth * thicker + WALL * diagonal) / thinner + 0.5 * t;
        let farthest = diagonal * (1.0 - WALL / thinner) - 0.5 * t;
        across_s = across_s.max(outer_wall(depth));
        if across_s > farthest + FIT {
            let most = ((farthest - 0.5 * t) * thinner - WALL * diagonal) / thicker;
            return Err(format!(
                "a {:.0} mm Domino is too long for this miter: its mortises would come out of the faces; take one at most {:.0} mm long",
                domino.length,
                (2.0 * most).max(0.0).floor()
            ));
        }
        (l_lo, l_hi)
    };
    let room = row_hi - row_lo;
    let fits = if room > 0.0 { (room / (width_second + WALL) + 1e-9).floor() as u32 } else { 0 };
    let count = match o.domino_count {
        Some(0) => return Err("count must be at least 1".into()),
        Some(n) if n > MAX_KEYS => return Err(format!("at most {MAX_KEYS} Dominos across one miter")),
        Some(n) => n,
        // Along a frame's cut, as many as fit with half a Domino's width of wood between two.
        None if along_cut => ((room / (width_second + (0.5 * w).max(WALL)) + 1e-9).floor() as u32).max(1).min(fits).min(MAX_KEYS),
        None => ((room / 120.0).ceil().max(1.0) as u32).min(fits.max(1)).min(MAX_KEYS),
    };
    if count == 0 {
        return Err(format!("no Domino this size fits across this miter: {:.3} mm for its mortises; take a smaller one", room.max(0.0)));
    }
    let pitch = room / f64::from(count);
    if width_second > pitch - WALL + FIT {
        return Err(format!("{count} Dominos {width_second:.1} mm wide do not fit across this miter, in {room:.3} mm; give fewer, or a smaller Domino"));
    }
    let middle_l = 0.5 * (l_lo + l_hi);
    let at = |s: f64| outer[b] + along * s;
    // One rounded shape: `width` along the row, `t` across it, `h` each way from the cut.
    let shape = |centre: f64, width: f64, h: f64| {
        let half = 0.5 * (width - t);
        let mut corner = [0.0; 3];
        let mut size = [0.0; 3];
        corner[a] = outer[a] - h;
        size[a] = 2.0 * h;
        let mut base = [0.0; 3];
        base[a] = outer[a] - h;
        let (row, rows_at, across, across_at): (usize, &dyn Fn(f64) -> f64, usize, f64) =
            if along_cut { (b, &at, l, middle_l) } else { (l, &|s: f64| s, b, at(across_s)) };
        let (r0, r1) = (rows_at(centre - half), rows_at(centre + half));
        corner[row] = r0.min(r1);
        size[row] = (r1 - r0).abs();
        corner[across] = across_at - 0.5 * t;
        size[across] = t;
        let ends = [r0, r1].map(|r| {
            let mut base = base;
            base[row] = r;
            base[across] = across_at;
            Bore { base, axis: a, dir: 1.0, diameter: t, height: 2.0 * h }
        });
        Shape::Rounded { core: Block { corner, size }, ends }
    };
    let centres: Vec<f64> = (0..count).map(|i| row_lo + pitch * (f64::from(i) + 0.5)).collect();
    Ok(Dominos {
        mortises_first: centres.iter().map(|&s| shape(s, w, depth)).collect(),
        mortises_second: centres.iter().map(|&s| shape(s, width_second, depth)).collect(),
        bodies: if o.bodies { centres.iter().map(|&s| shape(s, w, depth)).collect() } else { Vec::new() },
        turn,
        depth,
        along_cut,
        width_second,
        across: across_s,
    })
}

/// What the user may set. The cut itself always runs from the outer corner to the inner one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    /// Thickness of a loose spline across the cut. Default: 0, no spline.
    pub spline: Option<f64>,
    /// How far the spline goes into each board. Default: a third of the thinner board.
    pub spline_depth: Option<f64>,
    /// Loose tenons (keys) in place of one spline the whole length of the cut: 0, one spline.
    /// Each key is half the length its share of the cut gives it, in the middle of that share.
    pub keys: u32,
    /// Festool Dominos square to the cut, in place of a spline.
    pub domino: Option<Domino>,
    /// Dominos were asked for without their size: `plan` picks it (see `auto_domino`).
    pub domino_auto: bool,
    /// How many Dominos. Default: as many as fit along the cut of a flat frame with half a Domino's width between two, one every
    /// 120 mm or so along a box's corner.
    pub domino_count: Option<u32>,
    /// The second board's mortise width setting. The first is tight.
    pub fit: Fit,
    /// The Dominos are made as bodies too.
    pub bodies: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::bx;

    /// Two 18 x 100 boards drawn through each other at a corner: one along X, one along Y.
    fn corner() -> (Aabb, Aabb) {
        (bx([0.0, 0.0, 0.0], [300.0, 18.0, 100.0]), bx([0.0, 0.0, 0.0], [18.0, 300.0, 100.0]))
    }

    #[test]
    fn dominos_left_to_the_plugin_are_the_biggest_that_fit() {
        // 18 mm boards: at most 6 mm thick, so a 6 x 40 if it fits the corner of a box.
        let (x, y) = corner();
        let auto = Options { domino_auto: true, fit: Fit::Tight, bodies: true, ..Options::default() };
        let p = plan(x, y, &auto).unwrap();
        let d = p.domino.unwrap();
        assert!(d.thickness <= 6.0 && p.dominos.is_some(), "{d:?}");
        assert_eq!(p, plan(x, y, &Options { domino: Some(d), ..auto }).unwrap());
        // A size given is kept.
        let given = plan(x, y, &Options { domino: crate::loose::domino("4x20"), ..auto }).unwrap();
        assert_eq!(given.domino, crate::loose::domino("4x20"));
        // 10 mm boards take no Domino: 4 mm is more than a third of them.
        let thin = (bx([0.0, 0.0, 0.0], [300.0, 10.0, 100.0]), bx([0.0, 0.0, 0.0], [10.0, 300.0, 100.0]));
        assert!(plan(thin.0, thin.1, &auto).unwrap_err().contains("too thin"));
    }

    #[test]
    fn equal_boards_are_cut_at_45_degrees() {
        let (x, y) = corner();
        let p = plan(x, y, &Options::default()).unwrap();
        assert!((p.angle - 45.0).abs() < 1e-9);
        assert_eq!((p.extend_first, p.extend_second), (None, None));
        assert_eq!((p.cut_first, p.cut_second), (16200.0, 16200.0));
        // Both tools turn about the outer corner, the vertical line through the origin.
        assert_eq!((p.tool_first.origin, p.tool_first.axis), ([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
        // The board along X loses what lies beyond the plane x = y on the Y side.
        assert!((p.tool_first.angle - 45.0).abs() < 1e-9);
        assert!((p.tool_second.angle + 135.0).abs() < 1e-9);
        assert_eq!(p.tool_first.block, Block { corner: [-37.0, 0.0, -0.5], size: [74.0, 37.0, 101.0] });
    }

    #[test]
    fn a_board_that_stops_at_the_other_is_extended_first() {
        // The board along X stops at the inner face of the one along Y.
        let x = bx([18.0, 0.0, 0.0], [282.0, 18.0, 100.0]);
        let (_, y) = corner();
        let p = plan(x, y, &Options::default()).unwrap();
        let ext = p.extend_first.unwrap();
        assert!((ext.corner[0] - 0.0).abs() < 1e-9 && (ext.size[0] - 18.1).abs() < 1e-9);
        assert_eq!((ext.corner[1], ext.size[1], ext.size[2]), (0.0, 18.0, 100.0));
        assert_eq!(p.extend_second, None);
    }

    #[test]
    fn unequal_boards_and_other_corners() {
        // A 12 mm board along X on the far end of a 20 mm board along Y.
        let x = bx([-300.0, 282.0, 0.0], [300.0, 12.0, 100.0]);
        let y = bx([-20.0, -6.0, 0.0], [20.0, 300.0, 100.0]);
        let p = plan(x, y, &Options::default()).unwrap();
        assert!((p.angle - (20.0_f64).atan2(12.0).to_degrees()).abs() < 1e-9);
        // The outer corner is at x = 0, y = 294.
        assert_eq!(p.tool_first.origin, [0.0, 294.0, 0.0]);
        assert_eq!(p.cut_first, 0.5 * 12.0 * 20.0 * 100.0);
    }

    #[test]
    fn a_flat_frame_is_cut_across_its_width() {
        // Two 45 x 18 boards lying flat, as two sides of a picture frame.
        let x = bx([0.0, 0.0, 0.0], [300.0, 45.0, 18.0]);
        let y = bx([0.0, 0.0, 0.0], [45.0, 300.0, 18.0]);
        let p = plan(x, y, &Options::default()).unwrap();
        assert!((p.angle - 45.0).abs() < 1e-9);
        assert_eq!((p.tool_first.axis, p.cut_first), ([0.0, 0.0, 1.0], 0.5 * 45.0 * 45.0 * 18.0));
    }

    #[test]
    fn a_spline_lies_square_to_the_cut_half_way_along_it() {
        let (x, y) = corner();
        let p = plan(x, y, &Options { spline: Some(4.0), ..Options::default() }).unwrap();
        let (body, slot) = p.splines[0];
        // 6 mm into each board, 4 thick, over the 100 mm the boards share.
        assert_eq!(slot, 4.0 * 6.0 * 100.0);
        assert_eq!((body.block.size[1], body.block.size[2]), (12.0, 100.0));
        assert!((body.block.size[0] - 4.0).abs() < 1e-9);
        // It turns with the first tool, about the outer corner.
        assert_eq!((body.origin, body.angle), (p.tool_first.origin, p.tool_first.angle));
        // The middle of the cut is 12.73 mm from the outer corner.
        let middle = body.block.corner[0].abs() + 2.0;
        assert!((middle - 0.5 * (2.0_f64 * 18.0 * 18.0).sqrt()).abs() < 1e-9);
        assert!(plan(x, y, &Options { spline: Some(4.0), spline_depth: Some(12.0), ..Options::default() }).unwrap_err().contains("at most"));
        // A 6 mm spline in 18 mm boards: at most (25.456 - 6) / 2 - 2 = 7.728 mm into each, or it
        // comes out of the outer faces.
        assert!(plan(x, y, &Options { spline: Some(6.0), spline_depth: Some(10.0), ..Options::default() }).unwrap_err().contains("at most 7.728"));
    }

    #[test]
    fn keys_take_the_place_of_one_spline() {
        let (x, y) = corner();
        // Two keys over the 100 mm the boards share: 25 mm long each, at 12.5 and 62.5.
        let p = plan(x, y, &Options { spline: Some(4.0), keys: 2, ..Options::default() }).unwrap();
        assert_eq!(p.splines.len(), 2);
        assert_eq!((p.splines[0].0.block.corner[2], p.splines[0].0.block.size[2]), (12.5, 25.0));
        assert_eq!((p.splines[1].0.block.corner[2], p.splines[1].0.block.size[2]), (62.5, 25.0));
        assert_eq!(p.splines[1].1, 4.0 * 6.0 * 25.0);
        assert!(plan(x, y, &Options { keys: 2, ..Options::default() }).unwrap_err().contains("need a spline"));
    }

    fn dominos(name: &str) -> Options {
        Options { domino: crate::loose::domino(name), fit: Fit::Tight, bodies: true, ..Options::default() }
    }

    #[test]
    fn dominos_lie_in_a_row_along_the_cut_of_a_flat_frame() {
        // Festool's stool top: rails 60 wide and 20 thick, two 5 x 30 Dominos across each miter,
        // 15 mm deep in each rail (system book, p. 44 and 45).
        let x = bx([0.0, 0.0, 0.0], [300.0, 60.0, 20.0]);
        let y = bx([0.0, 0.0, 0.0], [60.0, 300.0, 20.0]);
        let p = plan(x, y, &dominos("5x30")).unwrap();
        let d = p.dominos.unwrap();
        assert!(d.along_cut);
        assert_eq!((d.mortises_first.len(), d.mortises_second.len(), d.bodies.len(), d.depth), (2, 2, 2, 15.0));
        assert_eq!((d.turn.origin, d.turn.angle), (p.tool_first.origin, p.tool_first.angle));
        // Before the turn the cut runs along X from the outer corner, its normal along Y; the
        // Dominos sit at mid-thickness. Towards the outer tip of the 84.85 mm cut a mortise keeps
        // 15 + 2 * sqrt 2 = 17.83 mm, so 2 mm of wood are left to the outer edges, square to them.
        // Towards the heel it goes away from the inner edges: its mouth keeps 2 * sqrt 2 there.
        // The row reaches 1 mm past both, the half of a wall between two mortises.
        let Shape::Rounded { core, ends } = d.mortises_first[0] else { panic!("rounded") };
        let s2 = (2.0_f64).sqrt();
        let (row_lo, row_hi) = (15.0 + 2.0 * s2 - 1.0, 60.0 * s2 - 2.0 * s2 + 1.0);
        let centre = row_lo + (row_hi - row_lo) / 4.0;
        assert_eq!((core.corner[1], core.size[1]), (-15.0, 30.0));
        assert!((core.corner[2] - 7.5).abs() < 1e-9 && (core.size[2] - 5.0).abs() < 1e-9);
        assert!((core.size[0] - 13.8).abs() < 1e-9);
        let middle = ends.iter().map(|e| e.base[0].abs()).sum::<f64>() / 2.0;
        assert!((middle - centre).abs() < 1e-9, "{middle} {centre}");
        assert_eq!((ends[0].axis, ends[0].diameter, ends[0].height, ends[0].base[1], ends[0].base[2]), (1, 5.0, 30.0, -15.0, 10.0));
        // The last mortise keeps its 2 mm to the inner edges, and more.
        let Shape::Rounded { core: last, .. } = d.mortises_first[1] else { panic!("rounded") };
        assert!(last.corner[0] + last.size[0] + 2.5 < 60.0 * s2 - 2.0 * s2);
        // Three tight ones fit when asked, 3.3 mm apart, but not by default: half a Domino's
        // width is kept between two. Three wider second mortises do not fit.
        assert_eq!(plan(x, y, &Options { domino_count: Some(3), ..dominos("5x30") }).unwrap().dominos.unwrap().mortises_first.len(), 3);
        let wide = Options { fit: Fit::Medium, ..dominos("5x30") };
        assert_eq!(plan(x, y, &wide).unwrap().dominos.unwrap().width_second, 24.8);
        assert!(plan(x, y, &Options { domino_count: Some(3), ..wide }).unwrap_err().contains("do not fit"));
        // An 8 mm Domino 40 long, 21.9 wide: 61.2 mm for the row, one by default, two when asked.
        assert_eq!(plan(x, y, &dominos("8x40")).unwrap().dominos.unwrap().mortises_first.len(), 1);
        assert_eq!(plan(x, y, &Options { domino_count: Some(2), ..dominos("8x40") }).unwrap().dominos.unwrap().mortises_first.len(), 2);
        // A narrow frame, rails 30 wide: one 5 x 30 now fits, in the middle of the row.
        let narrow_x = bx([0.0, 0.0, 0.0], [300.0, 30.0, 20.0]);
        let narrow_y = bx([0.0, 0.0, 0.0], [30.0, 300.0, 20.0]);
        let n = plan(narrow_x, narrow_y, &dominos("5x30")).unwrap().dominos.unwrap();
        let Shape::Rounded { ends, .. } = n.mortises_first[0] else { panic!("rounded") };
        let mid = (ends[0].base[0].abs() + ends[1].base[0].abs()) / 2.0;
        assert_eq!(n.mortises_first.len(), 1);
        assert!((mid - (row_lo + 28.0 * s2 + 1.0) / 2.0).abs() < 1e-9, "{mid}");
        // Rails of two widths, 60 and 40: the narrower one sets the walls. Along the 72.11 mm
        // cut the mortises keep (15 * 60 + 2 * 72.11) / 40 = 26.11 mm from the outer tip and
        // 72.11 * (1 - 2 / 40) = 68.51 mm at most from it.
        let mixed_y = bx([0.0, 0.0, 0.0], [40.0, 300.0, 20.0]);
        let m = plan(x, mixed_y, &dominos("5x30")).unwrap().dominos.unwrap();
        let diag = (60.0_f64 * 60.0 + 40.0 * 40.0).sqrt();
        for shape in &m.mortises_second {
            let Shape::Rounded { core, .. } = shape else { panic!("rounded") };
            assert!(core.corner[0] - 2.5 >= (15.0 * 60.0 + 2.0 * diag) / 40.0 - 1e-9);
            assert!(core.corner[0] + core.size[0] + 2.5 <= diag * (1.0 - 2.0 / 40.0) + 1e-9);
        }
        // No Domino with a spline.
        assert!(plan(x, y, &Options { spline: Some(4.0), ..dominos("5x30") }).unwrap_err().contains("not both"));
        // A 10 mm Domino in 12 mm thick rails leaves no cheek.
        let thin_x = bx([0.0, 0.0, 0.0], [300.0, 60.0, 12.0]);
        let thin_y = bx([0.0, 0.0, 0.0], [60.0, 300.0, 12.0]);
        assert!(plan(thin_x, thin_y, &dominos("10x50")).unwrap_err().contains("no cheek"));
    }

    #[test]
    fn dominos_lie_along_the_corner_of_a_box() {
        // Two 22 mm sides 400 high, mitered: the row runs up the corner, the Dominos across the
        // middle of the 31.1 mm cut.
        let x = bx([0.0, 0.0, 0.0], [300.0, 22.0, 400.0]);
        let y = bx([0.0, 0.0, 0.0], [22.0, 300.0, 400.0]);
        let p = plan(x, y, &dominos("4x20")).unwrap();
        let d = p.dominos.unwrap();
        assert!(!d.along_cut);
        assert_eq!(d.mortises_first.len(), 4);
        let Shape::Rounded { core, ends } = d.mortises_first[0] else { panic!("rounded") };
        assert_eq!((core.size[0], core.size[1]), (4.0, 20.0));
        assert!((core.size[2] - 12.6).abs() < 1e-9);
        // Four over 400 mm: the first centred at 50, its round ends 6.3 mm each side.
        assert!((ends[0].base[2] - 50.0 + 6.3).abs() < 1e-9 && (ends[1].base[2] - 50.0 - 6.3).abs() < 1e-9);
        assert!((ends[0].base[0].abs() - 0.5 * (2.0_f64).sqrt() * 22.0).abs() < 1e-9);
        assert!((d.across - 0.5 * (2.0_f64).sqrt() * 22.0).abs() < 1e-9);
        // A 5 x 30 goes 15 mm deep: half way along the 31.11 mm cut, 15.56 mm from the outer
        // corner, it would leave 0.56 mm to the outer face. It moves towards the heel, to
        // 15 + 2 * 31.11 / 22 + 2.5 = 20.33 mm, where 2 mm are left, square to the face.
        let five = plan(x, y, &dominos("5x30")).unwrap().dominos.unwrap();
        let heel = 15.0 + 2.0 * (2.0_f64).sqrt() + 2.5;
        assert!((five.across - heel).abs() < 1e-9, "{}", five.across);
        let Shape::Rounded { ends, .. } = five.mortises_first[0] else { panic!("rounded") };
        assert!((ends[0].base[0].abs() - heel).abs() < 1e-9);
        // A 6 x 40, 20 mm deep, would come within 2 mm of the inner faces before it is far
        // enough from the outer ones: 38 mm at most.
        assert!(plan(x, y, &dominos("6x40")).unwrap_err().contains("at most 38 mm long"));
    }

    #[test]
    fn dominos_move_towards_the_heel_of_an_18_mm_box() {
        // The most common box: 18 mm sides. Half way along the 25.46 mm cut, a 4 x 20 (10 mm deep)
        // would leave 0.73 mm to the outer face; 2.1 mm nearer the inner corner it leaves 2 mm.
        let x = bx([0.0, 0.0, 0.0], [300.0, 18.0, 200.0]);
        let y = bx([0.0, 0.0, 0.0], [18.0, 300.0, 200.0]);
        let d = plan(x, y, &dominos("4x20")).unwrap().dominos.unwrap();
        assert!((d.across - (10.0 + 2.0 * (2.0_f64).sqrt() + 2.0)).abs() < 1e-9, "{}", d.across);
        assert_eq!(d.mortises_first.len(), 2);
        // A 5 x 30 does not fit: 29 mm at most.
        assert!(plan(x, y, &dominos("5x30")).unwrap_err().contains("at most 29 mm long"));
        // Boards of two thicknesses: the thinner one sets the walls.
        let thick = bx([0.0, 0.0, 0.0], [22.0, 300.0, 200.0]);
        assert!(plan(x, thick, &dominos("4x20")).is_ok());
    }

    #[test]
    fn bad_miters_are_refused_with_a_reason() {
        let (x, y) = corner();
        let beside = bx([0.0, 40.0, 0.0], [300.0, 18.0, 100.0]);
        assert!(plan(x, beside, &Options::default()).unwrap_err().contains("same way"));
        let apart = bx([60.0, 60.0, 0.0], [18.0, 300.0, 100.0]);
        assert!(plan(x, apart, &Options::default()).unwrap_err().contains("do not meet"));
        let _ = y;
    }
}
