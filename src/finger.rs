//! A box joint: the end of one board meets the face of another in a row of square fingers.

use crate::boards::{across, contact, cut_block, measurable, FIT, too_many};
use crate::joint::{Aabb, Block};

/// The most divisions one call makes: see `boards::too_many`.
pub const MAX: u32 = 60;

/// What the user may set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    /// Fingers and gaps across the width. Default: the odd number that makes them nearest to
    /// square, at least 3.
    pub count: Option<u32>,
    /// The first board gets the second, fourth... fingers. `true` gives it the first, third...
    pub swap: bool,
    /// Added to the width of each socket, half on each side between two fingers. Default: 0.
    pub clearance: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Added to the first board.
    pub fingers: Vec<Block>,
    /// Removed from the second board.
    pub sockets: Vec<Block>,
    pub count: u32,
    pub finger_width: f64,
    pub finger_length: f64,
}

/// How far to move `first` so that its end lies on the face of `second`, at the nearest end of
/// `second`, with the two boards level across their width.
///
/// A board is read by its thickness, its smallest side, not by its longest one: a cabinet side
/// may be taller than it is long.
pub fn align(first: &Aabb, second: &Aabb) -> Result<[f64; 3], String> {
    measurable(first)?;
    measurable(second)?;
    let thin = crate::boards::thinnest;
    // `n` is square to the face of the second board, `m` runs along that board towards its
    // end, and `l` is the width the two boards share.
    let (m, n) = (thin(first), thin(second));
    let centre = |b: &Aabb, a: usize| 0.5 * (b.min[a] + b.max[a]);
    let mut shift = [0.0; 3];
    if m == n {
        // Both lying flat (or both on edge): an L in their plane. The end of the first goes
        // against the edge of the second, level with it, flush with its nearest end.
        let (Some(k), Some(r)) = (crate::boards::long_axis(first), crate::boards::long_axis(second)) else {
            return Err("these boards have no clear length; turn one so they make a corner".into());
        };
        if k == r || k == m || r == m {
            return Err("the two boards run the same way; a corner joins boards that cross".into());
        }
        shift[m] = second.min[m] - first.min[m];
        shift[k] = if centre(first, k) >= centre(second, k) { second.max[k] - first.min[k] } else { second.min[k] - first.max[k] };
        shift[r] = if centre(first, r) <= centre(second, r) { second.min[r] - first.min[r] } else { second.max[r] - first.max[r] };
        return Ok(shift);
    }
    let l = 3 - n - m;
    shift[n] = if centre(first, n) >= centre(second, n) { second.max[n] - first.min[n] } else { second.min[n] - first.max[n] };
    shift[m] = if centre(first, m) <= centre(second, m) { second.min[m] - first.min[m] } else { second.max[m] - first.max[m] };
    shift[l] = centre(second, l) - centre(first, l);
    Ok(shift)
}

/// Plan a box joint where the end of `first` lies on a face of `second`.
pub fn plan(first: Aabb, second: Aabb, o: &Options) -> Result<Plan, String> {
    measurable(&first)?;
    measurable(&second)?;
    let c = contact(&first, &second).ok_or(
        "the end of the first board does not lie on a face of the second; move it against the second board first",
    )?;
    let n = c.axis;
    // The fingers are counted across the joint: the height of a drawer corner, the thickness of
    // boards lying flat (a comb joint).
    let (l, m) = across(&c, &second);
    let (width, thickness) = (c.hi[l] - c.lo[l], c.hi[m] - c.lo[m]);

    let count = match o.count {
        Some(k) if k < 2 => return Err("count must be at least 2".into()),
        Some(k) if k > MAX => return Err(too_many(k, MAX, "divisions")),
        Some(k) => k,
        // Kept odd when it is cut down, so both ends stay the same.
        None => ((2.0 * ((width / thickness - 1.0) * 0.5).round() + 1.0).max(3.0) as u32).min(MAX - 1),
    };
    let finger_width = width / f64::from(count);
    if finger_width < 2.0 - FIT {
        return Err(format!("{count} fingers across {width:.3} mm are under 2 mm wide; give a smaller count"));
    }
    let clearance = o.clearance.unwrap_or(0.0);
    if !(clearance.is_finite() && clearance >= 0.0) {
        return Err("clearance must be zero or a positive length".into());
    }
    if clearance >= 0.5 * finger_width - FIT {
        return Err(format!("a clearance of {clearance:.3} mm leaves fingers under half their {finger_width:.3} mm; give less"));
    }
    // The fingers go through the whole second board.
    let finger_length = second.size(n);
    let far = c.plane() + c.dir * finger_length;
    // Each finger starts a hair inside the first board, so the two join into one body.
    let back = c.plane() - c.dir * 0.1_f64.min(first.size(n) * 0.05);

    let mut fingers = Vec::new();
    let mut sockets = Vec::new();
    for i in (if o.swap { 0 } else { 1 }..count).step_by(2) {
        let mut lo = c.lo;
        let mut hi = c.hi;
        lo[l] = c.lo[l] + finger_width * f64::from(i);
        hi[l] = c.lo[l] + finger_width * f64::from(i + 1);
        lo[n] = c.plane().min(far);
        hi[n] = c.plane().max(far);
        // The clearance widens a socket where it meets a finger of the second board, not at its ends.
        let (mut s_lo, mut s_hi) = (lo, hi);
        if i > 0 {
            s_lo[l] -= 0.5 * clearance;
        }
        if i + 1 < count {
            s_hi[l] += 0.5 * clearance;
        }
        sockets.push(cut_block(&second, s_lo, s_hi));
        lo[n] = back.min(far);
        hi[n] = back.max(far);
        fingers.push(Block { corner: lo, size: [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]] });
    }
    Ok(Plan { fingers, sockets, count, finger_width, finger_length })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::bx;

    /// A drawer corner: the end of an 18 x 100 side on the face of an 18 x 100 front, at its end.
    fn corner() -> (Aabb, Aabb) {
        (bx([18.0, 0.0, 0.0], [300.0, 18.0, 100.0]), bx([0.0, 0.0, 0.0], [18.0, 300.0, 100.0]))
    }

    #[test]
    fn a_clearance_widens_the_sockets_between_fingers_only() {
        let (side, front) = corner();
        let tight = plan(side, front, &Options { count: Some(5), ..Options::default() }).unwrap();
        let loose = plan(side, front, &Options { count: Some(5), clearance: Some(0.2), ..Options::default() }).unwrap();
        // Two sockets, each between two fingers of the front: 0.2 mm wider, the fingers unchanged.
        for (t, l) in tight.sockets.iter().zip(&loose.sockets) {
            assert!((l.size[2] - t.size[2] - 0.2).abs() < 1e-9 && (l.corner[2] - t.corner[2] + 0.1).abs() < 1e-9);
        }
        assert_eq!(tight.fingers, loose.fingers);
        assert!(plan(side, front, &Options { count: Some(5), clearance: Some(10.0), ..Options::default() }).unwrap_err().contains("give less"));
        assert!(plan(side, front, &Options { clearance: Some(-1.0), ..Options::default() }).unwrap_err().contains("zero or a positive"));
    }

    #[test]
    fn default_fingers_are_near_square() {
        let (side, front) = corner();
        let p = plan(side, front, &Options::default()).unwrap();
        assert_eq!((p.count, p.finger_width, p.finger_length), (5, 20.0, 18.0));
        // The side gets fingers 2 and 4, through the front, lapping 0.1 mm into the side.
        assert_eq!(p.fingers.len(), 2);
        assert_eq!(p.fingers[0], Block { corner: [0.0, 0.0, 20.0], size: [18.1, 18.0, 20.0] });
        // The sockets are open on both faces of the front and at its end.
        assert_eq!(p.sockets[1], Block { corner: [-0.5, -0.5, 60.0], size: [19.0, 18.5, 20.0] });
    }

    #[test]
    fn align_brings_boards_lying_flat_into_an_l() {
        // The side lies 30 mm above, 20 mm short of the front's edge and 15 mm along: it comes
        // down level, its end against the front's edge, flush with the front's near end.
        let side = bx([120.0, 15.0, 30.0], [300.0, 100.0, 18.0]);
        let front = bx([0.0, 0.0, 0.0], [100.0, 300.0, 18.0]);
        assert_eq!(align(&side, &front).unwrap(), [-20.0, -15.0, -30.0]);
    }

    #[test]
    fn boards_lying_flat_make_a_comb_through_their_thickness() {
        // An L of two 100 x 18 boards lying flat: the side's end against the front's edge.
        let side = bx([100.0, 0.0, 0.0], [300.0, 100.0, 18.0]);
        let front = bx([0.0, 0.0, 0.0], [100.0, 300.0, 18.0]);
        let p = plan(side, front, &Options { count: None, swap: false, ..Options::default() }).unwrap();
        // Three layers of 6 mm across the thickness, each the front's 100 mm width long.
        assert_eq!((p.count, p.finger_width, p.finger_length), (3, 6.0, 100.0));
        assert!(p.sockets.iter().all(|s| s.size[2] < 18.0), "{:?}", p.sockets);
    }

    #[test]
    fn swap_and_count() {
        let (side, front) = corner();
        let p = plan(side, front, &Options { count: Some(4), swap: true, ..Options::default() }).unwrap();
        assert_eq!((p.fingers.len(), p.finger_width), (2, 25.0));
        // The first finger is at the lower edge, so its socket is open there too.
        assert_eq!(p.sockets[0], Block { corner: [-0.5, -0.5, -0.5], size: [19.0, 18.5, 25.5] });
    }

    #[test]
    fn align_brings_the_first_board_to_the_nearest_corner() {
        let (side, front) = corner();
        assert_eq!(align(&side, &front).unwrap(), [0.0, 0.0, 0.0]);
        // 40 mm away, 25 mm in from the end of the front and 7 mm too high.
        let loose = bx([58.0, 25.0, 7.0], [300.0, 18.0, 100.0]);
        assert_eq!(align(&loose, &front).unwrap(), [-40.0, -25.0, -7.0]);
        // On the other side of the front, near its far end, and run into it by 5 mm.
        let other = bx([-295.0, 270.0, 0.0], [300.0, 18.0, 100.0]);
        assert_eq!(align(&other, &front).unwrap(), [-5.0, 12.0, 0.0]);
        let parallel = bx([40.0, 0.0, 0.0], [18.0, 300.0, 100.0]);
        assert!(align(&parallel, &front).unwrap_err().contains("same way"));
    }

    #[test]
    fn align_reads_a_board_by_its_thickness_not_its_longest_side() {
        // Two cabinet panels, both taller (400) than they are long: a side turned to run along
        // Y, and a back along X. The side sits 50 mm away and 30 mm too high.
        let side = bx([-18.0, 68.0, 30.0], [18.0, 300.0, 400.0]);
        let back = bx([-18.0, 0.0, 0.0], [350.0, 18.0, 400.0]);
        // The side comes down its length (Y) onto the back, not up onto its top edge.
        assert_eq!(align(&side, &back).unwrap(), [0.0, -50.0, -30.0]);
    }

    #[test]
    fn bad_box_joints_are_refused_with_a_reason() {
        let (side, front) = corner();
        let apart = bx([30.0, 0.0, 0.0], [300.0, 18.0, 100.0]);
        assert!(plan(apart, front, &Options::default()).unwrap_err().contains("does not lie on a face"));
        assert!(plan(side, front, &Options { count: Some(MAX), swap: false, ..Options::default() }).unwrap_err().contains("under 2 mm"));
        assert!(plan(side, front, &Options { count: Some(1), swap: false, ..Options::default() }).unwrap_err().contains("at least 2"));
    }

    #[test]
    fn a_3_m_corner_gets_59_divisions_at_most() {
        let (a, b) = (bx([18.0, 0.0, 0.0], [300.0, 18.0, 3000.0]), bx([0.0, 0.0, 0.0], [18.0, 300.0, 3000.0]));
        // Worked out from the length: cut down to MAX.
        let p = plan(a, b, &Options { count: None, swap: false, ..Options::default() }).unwrap();
        assert_eq!(p.count, MAX - 1);
        // Given above MAX: refused before anything is cut.
        assert!(plan(a, b, &Options { count: Some(MAX + 1), swap: false, ..Options::default() }).unwrap_err().contains("or fewer"));
    }
}
