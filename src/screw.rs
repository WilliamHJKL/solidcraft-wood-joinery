//! Screws through one board into another: a clearance hole with a countersink in the first
//! board, a pilot hole in the second.

use crate::boards::{contact, measurable, Overrun, Row, Spacing, FIT, OVERCUT, too_many};
use crate::dowel::Bore;
use crate::joint::Aabb;

/// The most screws one call makes: see `boards::too_many`.
pub const MAX: u32 = 15;

/// What the user may set. `None` means the default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    /// Diameter of the screw. Default: 4 mm.
    pub diameter: Option<f64>,
    /// Length of the screw. Default: two and a half times the first board, to the nearest 5 mm.
    pub length: Option<f64>,
    /// Default: one, two from 60 mm, then one every 150 mm or so.
    pub count: Option<u32>,
    /// Distances from the two edges, a max pitch or a fixed step, in place of `count`'s even spread.
    pub spacing: Spacing,
    /// A countersink for the head. Default: true.
    pub countersink: Option<bool>,
    /// The pilot hole: 0.55 of the screw in softwood, 0.7 in hardwood and by default.
    pub wood: crate::boards::Wood,
}

/// A countersink: a cone that narrows from `diameter` to `top_diameter` over `height`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sink {
    pub base: [f64; 3],
    pub axis: usize,
    pub dir: f64,
    pub diameter: f64,
    pub top_diameter: f64,
    pub height: f64,
}

/// A round hole or pin already in one of the boards (a dowel, its hole), square to X, Y or Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    /// A point on its axis.
    pub centre: [f64; 3],
    pub axis: usize,
    pub radius: f64,
    /// Where it starts and ends along its axis.
    pub span: (f64, f64),
}

/// Wood kept between a screw's head or hole and a dowel beside it, in mm.
const BESIDE: f64 = 2.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Through the first board.
    pub clearance: Vec<Bore>,
    pub sinks: Vec<Sink>,
    /// In the second board.
    pub pilots: Vec<Bore>,
    pub diameter: f64,
    pub length: f64,
    pub clearance_diameter: f64,
    pub pilot_diameter: f64,
    pub pilot_depth: f64,
    /// Depth of the countersink, 0 without one.
    pub sink_depth: f64,
}

/// Two boards with their faces the same way (both lying flat, say) that overlap seen from above,
/// drawn in one plane or apart, are laid one on the other before they are screwed: this is how
/// far to move `first`, the board under the heads, onto the face of `second`. `None` when they
/// already lie face on face, or do not have their faces the same way.
pub fn stack(first: &Aabb, second: &Aabb, unlimited: bool) -> Result<Option<[f64; 3]>, String> {
    let thin = crate::boards::thinnest;
    let n = thin(first);
    if thin(second) != n {
        return Ok(None);
    }
    let shares = |a: usize| first.min[a].max(second.min[a]) < first.max[a].min(second.max[a]) - FIT;
    if !(0..3).filter(|&a| a != n).all(shares) {
        return Ok(None);
    }
    let face_on_face = (first.min[n] - second.max[n]).abs() <= FIT || (first.max[n] - second.min[n]).abs() <= FIT;
    if face_on_face {
        return Ok(None);
    }
    let gap = (second.min[n] - first.max[n]).max(first.min[n] - second.max[n]);
    if gap > crate::boards::FARTHEST + FIT && !unlimited {
        return Err(crate::lap::far(gap));
    }
    // Onto the side it is on; drawn in the same plane, on top.
    let mut shift = [0.0; 3];
    shift[n] = if first.min[n] + first.max[n] >= second.min[n] + second.max[n] {
        second.max[n] - first.min[n]
    } else {
        second.min[n] - first.max[n]
    };
    Ok(Some(shift))
}

/// Whether a screw along `axis` would run through `board` the long way, not through its thickness.
fn long_way(board: &Aabb, axis: usize) -> bool {
    board.size(axis) > 2.5 * board.size(crate::boards::thinnest(board)) + FIT
}

/// Whether the two boards can only be screwed the other way round: the screws would run the long way
/// through `first`, but through the thickness of `second`.
pub fn backwards(first: &Aabb, second: &Aabb) -> bool {
    contact(first, second).is_some_and(|c| long_way(first, c.axis) && !long_way(second, c.axis))
}

/// Plan screws through `first` into `second`, where the two touch.
#[cfg(test)]
pub fn plan(first: Aabb, second: Aabb, o: &Options) -> Result<Plan, String> {
    plan_among(first, second, o, &[])
}

/// The same, beside the round holes and pins `rounds` already in the boards: screws that would fall
/// on them go between them instead, one in each gap, when the count and distances are left empty.
pub fn plan_among(first: Aabb, second: Aabb, o: &Options, rounds: &[Round]) -> Result<Plan, String> {
    measurable(&first)?;
    measurable(&second)?;
    let c = contact(&first, &second)
        .ok_or("the two boards do not touch; move one against the other, where the screws go")?;
    let n = c.axis;
    let (p, q) = ((n + 1) % 3, (n + 2) % 3);
    let (l, m) = if c.hi[p] - c.lo[p] >= c.hi[q] - c.lo[q] { (p, q) } else { (q, p) };
    let (long, short) = (c.hi[l] - c.lo[l], c.hi[m] - c.lo[m]);
    let through = first.size(n);
    if long_way(&first, n) {
        return Err(if long_way(&second, n) {
            format!(
                "the screws would run {through:.3} mm through the first board, the long way, and swapping the two \
                 boards would not help; lay one on the other face on face, where the screws go"
            )
        } else {
            format!(
                "the screws would run {through:.3} mm through the first board, the long way; swap the two boards: \
                 first the one under the screw heads, second the one whose edge the screws go into"
            )
        });
    }

    let diameter = o.diameter.unwrap_or(4.0);
    if !(diameter.is_finite() && diameter >= 1.0 - FIT) {
        return Err("diameter must be 1 mm or more".into());
    }
    let clearance_diameter = diameter + 0.5;
    let head = 2.0 * diameter;
    let countersink = o.countersink.unwrap_or(true);
    if (if countersink { head } else { clearance_diameter }) > short - 2.0 + FIT {
        return Err(format!("a {diameter:.3} mm screw leaves no wood beside it: the boards touch over {short:.3} mm only"));
    }
    // Empty: 2.5 times the first board, to 5 mm (quarter inch), but never through the second one;
    // when those steps leave too short a bite in thin boards, the longest whole millimetre
    // (sixteenth of an inch) that fits.
    let longest = through + second.size(n) - 3.0;
    let length = o.length.unwrap_or_else(|| {
        let stepped = crate::units::coarse(2.5 * through).min(crate::units::coarse_down(longest));
        if stepped - through >= 5.0 - FIT { stepped } else { crate::units::fine_down(longest) }
    });
    if !(length.is_finite() && length > FIT) {
        return Err("length must be a positive length".into());
    }
    let pilot_depth = length - through;
    if pilot_depth < 5.0 - FIT {
        return Err(format!(
            "a {length:.3} mm screw does not reach through the {through:.3} mm first board; \
             give a longer screw, or take the thinner board as the first one"
        ));
    }
    if pilot_depth > second.size(n) - 3.0 + FIT {
        return Err(format!(
            "a {length:.3} mm screw would come through the second board; give a length of at most {:.3} mm",
            through + second.size(n) - 3.0
        ));
    }
    let row = Row { what: "screws", every: 150.0, edge: head, apart: 2.0 * head, max: MAX };
    let centres = match o.spacing.centres(long, o.count, &row, Overrun::of(&c, &first, &second, l))? {
        Some(centres) => centres,
        None => {
            let count = match o.count {
                Some(0) => return Err("count must be at least 1".into()),
                Some(k) if k > MAX => return Err(too_many(k, MAX, "screws")),
                Some(k) => k,
                None if long < 60.0 => 1,
                None => ((long / 150.0).ceil().max(2.0) as u32).min(MAX),
            };
            let pitch = long / f64::from(count);
            if 0.5 * pitch < head - FIT {
                return Err(format!("{count} screws of {diameter:.3} mm do not fit in {long:.3} mm; give fewer"));
            }
            (0..count).map(|i| pitch * (f64::from(i) + 0.5)).collect()
        }
    };
    // Dowels across the joint, along the screws' line: a screw on one goes between them.
    let mid = 0.5 * (c.lo[m] + c.hi[m]);
    let plane = c.plane();
    let reach = 0.5 * head + BESIDE;
    let across: Vec<&Round> = rounds
        .iter()
        // Only those the screws' path meets, from the heads to the bottoms of the pilot holes.
        .filter(|r| {
            let (a, b) = (plane - c.dir * through, plane + c.dir * pilot_depth);
            r.span.0.min(r.span.1) < a.max(b) + BESIDE && r.span.0.max(r.span.1) > a.min(b) - BESIDE
        })
        .filter(|r| r.axis == n && (r.centre[m] - mid).abs() < r.radius + reach)
        .filter(|r| r.centre[l] > c.lo[l] - r.radius && r.centre[l] < c.hi[l] + r.radius)
        .collect();
    let on_one = |x: f64| across.iter().any(|r| (c.lo[l] + x - r.centre[l]).abs() < r.radius + reach);
    let centres = if centres.iter().any(|&x| on_one(x)) {
        if o.count.is_some() || o.spacing != Spacing::default() {
            let at: Vec<String> = centres.iter().filter(|&&x| on_one(x)).map(|x| format!("{x:.3}")).collect();
            return Err(format!(
                "screws at {} mm from the edge would fall on the dowels already in the joint; leave the count and \
                 the distances empty to put one screw between each two dowels",
                at.join(", ")
            ));
        }
        // Between each two dowels, and between the edges and the dowels next to them.
        let mut stops: Vec<f64> = across.iter().map(|r| r.centre[l] - c.lo[l]).collect();
        stops.sort_by(f64::total_cmp);
        stops.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        let mut ends = vec![0.0];
        ends.extend(stops.iter().copied().filter(|&x| x > 0.0 && x < long));
        ends.push(long);
        let between: Vec<f64> = ends.windows(2).map(|w| 0.5 * (w[0] + w[1])).filter(|&x| x >= head - FIT && x <= long - head + FIT && !on_one(x)).collect();
        if between.is_empty() {
            return Err(format!("the dowels already in the joint leave no room for a {diameter:.3} mm screw between them"));
        }
        if between.len() > MAX as usize {
            return Err(too_many(between.len() as u32, MAX, "screws"));
        }
        between
    } else {
        centres
    };
    // 0.7 of the screw, to the nearest half millimetre (1/64 in); less in softwood, which the
    // thread needs to grip.
    let share = if o.wood == crate::boards::Wood::Soft { 0.55 } else { 0.7 };
    let pilot_diameter = crate::units::drill(share * diameter).max(crate::units::either(0.5, 1.0 / 64.0));
    // A 90 degree countersink, from the head's diameter down to the clearance hole.
    let sink_depth = if countersink { 0.5 * (head - clearance_diameter) } else { 0.0 };
    if sink_depth >= through - FIT {
        return Err("the first board is too thin for the head of this screw".into());
    }

    let mut plan = Plan {
        clearance: Vec::new(),
        sinks: Vec::new(),
        pilots: Vec::new(),
        diameter,
        length,
        clearance_diameter,
        pilot_diameter,
        pilot_depth,
        sink_depth,
    };
    // The head is on the face of the first board away from the second one.
    let outside = plane - c.dir * through;
    for centre in centres {
        let mut at = [0.0; 3];
        at[l] = c.lo[l] + centre;
        at[m] = mid;
        let mut from_outside = at;
        from_outside[n] = outside - c.dir * OVERCUT;
        plan.clearance.push(Bore { base: from_outside, axis: n, dir: c.dir, diameter: clearance_diameter, height: through + 2.0 * OVERCUT });
        if countersink {
            // Started just outside the face and that much wider, so the slope stays at 45 degrees.
            plan.sinks.push(Sink {
                base: from_outside,
                axis: n,
                dir: c.dir,
                diameter: head + 2.0 * OVERCUT,
                top_diameter: clearance_diameter,
                height: sink_depth + OVERCUT,
            });
        }
        let mut from_contact = at;
        from_contact[n] = plane - c.dir * OVERCUT;
        plan.pilots.push(Bore { base: from_contact, axis: n, dir: c.dir, diameter: pilot_diameter, height: pilot_depth + OVERCUT });
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boards::bx;

    /// An 18 x 250 x 400 side screwed onto the end of a 300 x 250 x 18 shelf.
    fn side_and_shelf() -> (Aabb, Aabb) {
        (bx([0.0, 0.0, 0.0], [18.0, 250.0, 400.0]), bx([18.0, 0.0, 200.0], [300.0, 250.0, 18.0]))
    }

    #[test]
    fn planks_overlapping_in_one_plane_are_laid_one_on_the_other() {
        // Two 220 x 1360 x 22 planks lying flat, drawn in one plane, overlapping by 205 mm.
        let bottom = bx([843.0, 0.0, 0.0], [220.0, 1360.0, 22.0]);
        let top = bx([858.0, 0.0, 0.0], [220.0, 1360.0, 22.0]);
        assert_eq!(stack(&top, &bottom, false).unwrap(), Some([0.0, 0.0, 22.0]));
        // 68 mm apart, the top one above: it comes down onto the other.
        let low = bx([843.0, 0.0, -90.0], [220.0, 1360.0, 22.0]);
        assert_eq!(stack(&top, &low, false).unwrap(), Some([0.0, 0.0, -68.0]));
        // Already face on face, or a side on a shelf: left as they are.
        let on = bx([858.0, 0.0, 22.0], [220.0, 1360.0, 22.0]);
        assert_eq!(stack(&on, &bottom, false).unwrap(), None);
        let (side, shelf) = side_and_shelf();
        assert_eq!(stack(&side, &shelf, false).unwrap(), None);
        // Laid on it, 22 + 22 mm: the default screw is 40 mm, not 55, so it stays in the wood.
        let mut moved = top;
        moved.min[2] += 22.0;
        moved.max[2] += 22.0;
        assert_eq!(plan(moved, bottom, &Options::default()).unwrap().length, 40.0);
    }

    #[test]
    fn screws_on_dowels_go_between_them() {
        // Two 8 mm dowels at 62.5 and 187.5 mm along the 250 mm joint, where two screws would go.
        let (side, shelf) = side_and_shelf();
        let dowel = |y: f64| Round { centre: [10.0, y, 209.0], axis: 0, radius: 4.0, span: (3.0, 33.0) };
        let rounds = [dowel(62.5), dowel(187.5), dowel(62.5)];
        let p = plan_among(side, shelf, &Options::default(), &rounds).unwrap();
        let along: Vec<f64> = p.pilots.iter().map(|b| b.base[1]).collect();
        assert_eq!(along, vec![31.25, 125.0, 218.75]);
        // A count asked for is kept: the screws on the dowels are refused, with where they fall.
        let two = Options { count: Some(2), ..Options::default() };
        let refused = plan_among(side, shelf, &two, &rounds).unwrap_err();
        assert!(refused.contains("62.500, 187.500") && refused.contains("leave the count"), "{refused}");
        // Dowels clear of the screws, or along another axis, change nothing.
        // So do holes on the screws' line but away from their path, as the pilot holes of the
        // screws at the shelf's other end.
        let far = Round { span: (290.0, 318.0), ..dowel(62.5) };
        let clear = [dowel(20.0), Round { centre: [100.0, 62.5, 209.0], axis: 2, radius: 4.0, span: (200.0, 218.0) }, far];
        assert_eq!(plan_among(side, shelf, &Options::default(), &clear).unwrap(), plan(side, shelf, &Options::default()).unwrap());
    }

    #[test]
    fn two_11_mm_boards_get_a_19_mm_screw() {
        let top = bx([0.0, 0.0, 11.0], [300.0, 45.0, 11.0]);
        let bottom = bx([0.0, 0.0, 0.0], [300.0, 45.0, 11.0]);
        let p = plan(top, bottom, &Options::default()).unwrap();
        assert_eq!((p.length, p.pilot_depth), (19.0, 8.0));
        // Far apart, they are not laid together without Align.
        let far = bx([0.0, 0.0, 150.0], [300.0, 45.0, 11.0]);
        assert!(stack(&far, &bottom, false).unwrap_err().contains("139 mm apart"));
        assert!(plan(top, bottom, &Options { diameter: Some(0.4), ..Options::default() }).unwrap_err().contains("1 mm or more"));
    }

    #[test]
    fn screws_never_go_the_long_way_through_a_board() {
        let bottom = bx([843.0, 0.0, 0.0], [220.0, 1360.0, 22.0]);
        let beside = bx([1063.0, 0.0, 0.0], [220.0, 1360.0, 22.0]);
        let err = plan(beside, bottom, &Options { length: Some(20.0), ..Options::default() }).unwrap_err();
        assert!(err.contains("the long way") && err.contains("would not help"), "{err}");
        assert!(!backwards(&beside, &bottom));
    }

    #[test]
    fn defaults_for_a_side_on_a_shelf_end() {
        let (side, shelf) = side_and_shelf();
        let p = plan(side, shelf, &Options::default()).unwrap();
        assert_eq!((p.diameter, p.length, p.clearance_diameter, p.pilot_diameter, p.pilot_depth, p.sink_depth), (4.0, 45.0, 4.5, 3.0, 27.0, 1.75));
        assert_eq!(p.clearance.len(), 2);
        // Through the side from its outer face, towards +X.
        assert_eq!(p.clearance[0], Bore { base: [-0.5, 62.5, 209.0], axis: 0, dir: 1.0, diameter: 4.5, height: 19.0 });
        // The pilot hole starts at the contact and goes 27 mm into the shelf.
        assert_eq!(p.pilots[1], Bore { base: [17.5, 187.5, 209.0], axis: 0, dir: 1.0, diameter: 3.0, height: 27.5 });
        assert_eq!(p.sinks[0].diameter, 9.0);
    }

    #[test]
    fn softwood_takes_a_smaller_pilot_hole() {
        let (side, shelf) = side_and_shelf();
        let pilot = |wood| plan(side, shelf, &Options { wood, ..Options::default() }).unwrap().pilot_diameter;
        use crate::boards::Wood;
        assert_eq!((pilot(Wood::Any), pilot(Wood::Hard), pilot(Wood::Soft)), (3.0, 3.0, 2.0));
    }

    #[test]
    fn bad_screws_are_refused_with_a_reason() {
        let (side, shelf) = side_and_shelf();
        let err = |o: Options| plan(side, shelf, &o).unwrap_err();
        // The other way round, the screw would have to go 300 mm through the shelf, the long way.
        assert!(plan(shelf, side, &Options { length: Some(45.0), ..Options::default() }).unwrap_err().contains("the long way; swap the two boards"));
        assert!(backwards(&shelf, &side) && !backwards(&side, &shelf));
        assert!(err(Options { length: Some(400.0), ..Options::default() }).contains("come through"));
        assert!(err(Options { diameter: Some(10.0), ..Options::default() }).contains("no wood beside"));
        // 15 heads of 8 mm in a 100 mm deep shelf: under 7 mm apart.
        let narrow = (bx([0.0, 0.0, 0.0], [18.0, 100.0, 400.0]), bx([18.0, 0.0, 200.0], [300.0, 100.0, 18.0]));
        assert!(plan(narrow.0, narrow.1, &Options { count: Some(MAX), ..Options::default() }).unwrap_err().contains("do not fit"));
        let apart = bx([30.0, 0.0, 200.0], [300.0, 250.0, 18.0]);
        assert!(plan(side, apart, &Options::default()).unwrap_err().contains("do not touch"));
    }

    #[test]
    fn a_6_m_joint_gets_15_screws_at_most() {
        let (a, b) = (bx([0.0, 0.0, 0.0], [18.0, 6000.0, 400.0]), bx([18.0, 0.0, 200.0], [300.0, 6000.0, 18.0]));
        // Worked out from the length: cut down to MAX.
        let p = plan(a, b, &Options::default()).unwrap();
        assert_eq!(p.clearance.len() as u32, MAX);
        // Given above MAX: refused before anything is cut.
        assert!(plan(a, b, &Options { count: Some(MAX + 1), ..Options::default() }).unwrap_err().contains("or fewer"));
    }
}
