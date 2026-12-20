//! Preview marks: where a joint hides its pieces inside the boards (biscuits, dowels, loose
//! tenons, mortises), a thin orange plate the shape of the piece, through the board and 0.5 mm
//! proud of both faces. SolidCraft draws a plugin's preview on the boards as they are, opaque,
//! so without them a joint inside the wood shows nothing until it is made. Only a preview
//! makes them: a run whose result is kept never does.

use crate::dowel::Bore;
use crate::joint::{Aabb, Block};

/// How far a mark stands proud of the board's faces, in mm.
pub const PROUD: f64 = 0.5;
/// The colour and opacity SolidCraft gives the marks (a body in a see-through look is drawn
/// see-through in a plugin's preview from SolidCraft 0.68).
pub const COLOR: &str = "#f97316";
pub const OPACITY: f64 = 0.45;

/// The box of a block.
pub fn of_block(b: &Block) -> Aabb {
    Aabb { min: b.corner, max: [0, 1, 2].map(|i| b.corner[i] + b.size[i]) }
}

/// The box of a cylinder.
pub fn of_bore(b: &Bore) -> Aabb {
    let mut min = [0.0; 3];
    let mut max = [0.0; 3];
    for i in 0..3 {
        if i == b.axis {
            let end = b.base[i] + b.dir * b.height;
            (min[i], max[i]) = (b.base[i].min(end), b.base[i].max(end));
        } else {
            (min[i], max[i]) = (b.base[i] - 0.5 * b.diameter, b.base[i] + 0.5 * b.diameter);
        }
    }
    Aabb { min, max }
}

/// The smallest box around both.
pub fn union(a: &Aabb, b: &Aabb) -> Aabb {
    Aabb { min: [0, 1, 2].map(|i| a.min[i].min(b.min[i])), max: [0, 1, 2].map(|i| a.max[i].max(b.max[i])) }
}

/// The mark of a piece hidden where boards `a` and `b` meet, or `None` when the boards do not
/// share a thickness to show it through.
///
/// The mark runs across the axis along which the two boards overlap least (their thickness where
/// they meet; the axis they touch along has no overlap and is left out). Along it, the mark spans
/// that overlap and the whole of each board whose thinnest side lies on that axis, so it stands
/// proud of a thick stile as well as of the rail in it, but not across a wide bottom that a side
/// stands on.
pub fn across(piece: &Aabb, a: &Aabb, b: &Aabb) -> Option<Block> {
    let overlap = |i: usize| a.max[i].min(b.max[i]) - a.min[i].max(b.min[i]);
    let m = (0..3).filter(|&i| overlap(i) > 1e-6).min_by(|&x, &y| overlap(x).total_cmp(&overlap(y)))?;
    let mut lo = a.min[m].max(b.min[m]);
    let mut hi = a.max[m].min(b.max[m]);
    for board in [a, b] {
        let thinnest = (0..3).map(|i| board.size(i)).fold(f64::INFINITY, f64::min);
        if board.size(m) <= thinnest + 1e-6 {
            lo = lo.min(board.min[m]);
            hi = hi.max(board.max[m]);
        }
    }
    let mut corner = piece.min;
    let mut size = [0, 1, 2].map(|i| piece.max[i] - piece.min[i]);
    corner[m] = lo - PROUD;
    size[m] = hi - lo + 2.0 * PROUD;
    Some(Block { corner, size })
}

/// The marks of `pieces`, as many as `room` host calls allow: one each, or when there is not
/// room for that, one plate over the whole row.
pub fn plan(pieces: &[Aabb], a: &Aabb, b: &Aabb, room: usize) -> Vec<Block> {
    if pieces.is_empty() || room == 0 {
        return Vec::new();
    }
    if pieces.len() <= room {
        return pieces.iter().filter_map(|p| across(p, a, b)).collect();
    }
    let all = pieces.iter().skip(1).fold(pieces[0], |u, p| union(&u, p));
    across(&all, a, b).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::bx;

    fn close(a: &Block, corner: [f64; 3], size: [f64; 3]) -> bool {
        (0..3).all(|i| (a.corner[i] - corner[i]).abs() < 1e-9 && (a.size[i] - size[i]).abs() < 1e-9)
    }

    #[test]
    fn a_biscuit_in_a_cabinet_corner_shows_through_the_side_only() {
        // The side stands on the bottom: 18 thick along X, the bottom 400 wide along X.
        let side = bx([0.0, 0.0, 18.0], [18.0, 300.0, 500.0]);
        let bottom = bx([0.0, 0.0, 0.0], [400.0, 300.0, 18.0]);
        let biscuit = Aabb { min: [7.0, 40.0, 6.0], max: [11.0, 100.0, 30.0] };
        let m = across(&biscuit, &side, &bottom).unwrap();
        assert!(close(&m, [-0.5, 40.0, 6.0], [19.0, 60.0, 24.0]), "{m:?}");
    }

    #[test]
    fn a_mortise_shows_through_the_whole_stile() {
        // A 22 mm rail ends on a 35 mm stile, set back 6.5 mm from its faces.
        let rail = bx([35.0, 6.5, 300.0], [365.0, 22.0, 70.0]);
        let stile = bx([0.0, 0.0, 0.0], [35.0, 35.0, 830.0]);
        let mortise = Aabb { min: [5.0, 11.0, 310.0], max: [35.0, 21.0, 360.0] };
        let m = across(&mortise, &rail, &stile).unwrap();
        assert!(close(&m, [5.0, -0.5, 310.0], [30.0, 36.0, 50.0]), "{m:?}");
    }

    #[test]
    fn boards_that_share_no_thickness_get_no_mark() {
        let a = bx([0.0, 0.0, 0.0], [10.0, 10.0, 10.0]);
        let b = bx([10.0, 10.0, 0.0], [20.0, 20.0, 10.0]);
        assert_eq!(across(&a, &a, &b).map(|_| ()), Some(()));
        let c = bx([10.0, 10.0, 10.0], [20.0, 20.0, 20.0]);
        assert_eq!(across(&a, &a, &c), None);
    }

    #[test]
    fn too_many_pieces_for_the_calls_left_make_one_plate() {
        let side = bx([0.0, 0.0, 18.0], [18.0, 300.0, 500.0]);
        let bottom = bx([0.0, 0.0, 0.0], [400.0, 300.0, 18.0]);
        let pieces: Vec<Aabb> = (0..3).map(|i| Aabb { min: [7.0, 10.0 + 100.0 * f64::from(i), 6.0], max: [11.0, 70.0 + 100.0 * f64::from(i), 30.0] }).collect();
        assert_eq!(plan(&pieces, &side, &bottom, 3).len(), 3);
        let one = plan(&pieces, &side, &bottom, 2);
        assert_eq!(one.len(), 1);
        assert!(close(&one[0], [-0.5, 10.0, 6.0], [19.0, 260.0, 24.0]), "{:?}", one[0]);
        assert!(plan(&pieces, &side, &bottom, 0).is_empty());
    }

    #[test]
    fn boxes_of_blocks_and_bores() {
        let b = of_block(&Block { corner: [1.0, 2.0, 3.0], size: [4.0, 5.0, 6.0] });
        assert_eq!((b.min, b.max), ([1.0, 2.0, 3.0], [5.0, 7.0, 9.0]));
        let c = of_bore(&Bore { base: [10.0, 20.0, 30.0], axis: 2, dir: -1.0, diameter: 8.0, height: 30.0 });
        assert_eq!((c.min, c.max), ([6.0, 16.0, 0.0], [14.0, 24.0, 30.0]));
    }
}
