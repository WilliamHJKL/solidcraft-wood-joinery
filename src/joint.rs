//! Mortise and tenon geometry between two axis-aligned boards.
//!
//! Pure arithmetic on bounding boxes: no CAD calls, so it is tested natively. All lengths are
//! millimetres.

use crate::boards::{not_negative, positive, FIT, OVERCUT, TOUCH};

/// Axis-aligned bounding box of a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    pub fn size(&self, axis: usize) -> f64 {
        self.max[axis] - self.min[axis]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    /// Blind mortise, tenon with a shoulder on each edge.
    #[default]
    Classic,
    /// Blind mortise with a short haunch on the edge nearest the end of the stile.
    Haunched,
    /// Tenon through the whole stile.
    Through,
    /// Open slot at the end of the stile, tongue across the full rail width.
    Bridle,
}

impl Variant {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "classic" => Some(Self::Classic),
            "haunched" => Some(Self::Haunched),
            "through" => Some(Self::Through),
            "bridle" => Some(Self::Bridle),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Haunched => "haunched",
            Self::Through => "through",
            Self::Bridle => "bridle",
        }
    }

    fn blind(self) -> bool {
        matches!(self, Self::Classic | Self::Haunched)
    }
}

/// What the user may set. `None` means the cabinetmaking default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Options {
    pub variant: Variant,
    pub thickness: Option<f64>,
    pub length: Option<f64>,
    pub shoulder: Option<f64>,
    pub haunch_width: Option<f64>,
    pub haunch_depth: Option<f64>,
    pub glue_relief: Option<f64>,
    pub clearance: Option<f64>,
    pub offset: Option<f64>,
    /// Two tenons side by side across the thickness of the rail, each in its own mortise.
    pub double: bool,
    pub position: Position,
    /// Pegs through the stile and the tenon: 0, 1 or 2.
    pub pegs: u32,
    /// Default: 6 mm, 8 mm when the tenon is 30 mm long or more.
    pub peg_diameter: Option<f64>,
    /// Draw-boring: the peg hole in the tenon sits this much nearer the shoulder than the hole in
    /// the stile, so the peg pulls the shoulder tight as it goes in. 0: a plain peg.
    pub drawbore: f64,
    /// Wedges driven into the end of a through tenon: 0, 1 or 2 per tenon.
    pub wedges: u32,
    /// Thickness of a wedge at the end of the tenon. Default: 4 mm.
    pub wedge_thickness: Option<f64>,
    /// The stile is a panel without grain (plywood, MDF): no warning of a mortise across it.
    pub no_grain: bool,
    /// A wedged mortise left straight: by default it flares toward the far face, and the tenon,
    /// spread by its wedges, fills it.
    pub no_flare: bool,
}

/// A wedge: the block it is cut from, and the two tools that slope its sides to a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wedge {
    pub blank: Block,
    pub sides: [crate::slant::Tool; 2],
}

/// One side of a wedged tenon or of its mortise, flared toward the far face of the stile: a block,
/// and the tool that slopes it to nothing at the tip of the wedges. `cut` from the stile, or
/// joined to the rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flare {
    pub blank: Block,
    pub side: crate::slant::Tool,
    pub cut: bool,
}

/// Where the tenon sits across the thickness of the rail.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Position {
    #[default]
    Centre,
    /// Level with the face of the rail that has the lower coordinate: a bare-faced tenon.
    Low,
    /// Level with the other face.
    High,
}

impl Position {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "centre" => Some(Self::Centre),
            "low" => Some(Self::Low),
            "high" => Some(Self::High),
            _ => None,
        }
    }
}

/// A peg: a cylinder from `base` along axis `axis`, towards the higher coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peg {
    pub base: [f64; 3],
    pub axis: usize,
    pub diameter: f64,
    pub height: f64,
    /// Where the hole in the tenon is, when it is draw-bored: `base` moved towards the shoulder.
    pub tenon_base: Option<[f64; 3]>,
}

/// An axis-aligned block to add to the rail or remove from the stile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub corner: [f64; 3],
    pub size: [f64; 3],
}

/// The blocks that make one joint, and the sizes that were used.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub tenon: Vec<Block>,
    pub mortise: Vec<Block>,
    pub thickness: f64,
    pub length: f64,
    /// Width of one tenon across the rail.
    pub width: f64,
    /// Tenons across the width of the rail: 1, or 2 twin tenons when one would be over
    /// [`WIDEST`] times as wide as it is thick.
    pub twins: u32,
    /// One per block of `tenon` and of `mortise`, in the same order: true for a haunch or the
    /// stub between twin tenons, false for a tenon.
    pub short: Vec<bool>,
    pub mortise_depth: f64,
    pub shoulder: f64,
    pub glue_relief: f64,
    /// Width and depth of the haunch, for the haunched variant.
    pub haunch: Option<(f64, f64)>,
    /// One per peg, through the whole stile.
    pub pegs: Vec<Peg>,
    /// Each wedge fills a slot of its own shape in the end of the tenon.
    pub wedges: Vec<Wedge>,
    /// What is made, but against common practice: a thin mortise cheek, a mortise across the
    /// grain of the stile.
    pub warnings: Vec<String>,
    /// Volume of one wedge, in mm3.
    pub wedge_volume: f64,
    /// The flared sides of a wedged tenon and of its mortise, and how far each side flares at the
    /// far face of the stile, in mm.
    pub flares: Vec<Flare>,
    pub flare: f64,
    /// How far the face of the stile slopes away from square to the rail, in degrees.
    pub slope: f64,
    /// When the end of the rail does not follow the face of the stile: what to add to the rail
    /// before the tenon, and the rail's box once that is done.
    pub fit: Option<Fit>,
}

/// The shoulder made to follow a sloping stile: `block` is joined to the rail, then the stile is
/// cut from the rail. The gap under a square end is filled, and an end that runs into the stile
/// is trimmed back to its face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub block: Block,
    pub rail: Aabb,
}

/// A flat face of a board: a point on it and the normal pointing out of the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flat {
    pub point: [f64; 3],
    pub normal: [f64; 3],
}

/// The flat faces of the rail and of the stile. Empty, the joint goes by the boxes alone: the
/// tenon starts on the face of the stile's box.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Faces {
    pub rail: Vec<Flat>,
    pub stile: Vec<Flat>,
}

/// A face this close to square to the rail is read as the face the joint is on: the normal is
/// within 45 degrees of the rail's length.
const FACING: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Gaps between the end of the rail and the face of the stile up to this, in mm, are left alone.
const SNUG: f64 = 0.05;

/// A tenon is at most this many times as wide as it is thick. A wider one is split into twin
/// tenons with a short haunch between them, so each mortise stays short and the rail can move.
pub const WIDEST: f64 = 6.0;

/// A tenon narrower than this, in mm, stays in one piece whatever its thickness: a 48 x 6 tenon in
/// a 60 mm rail is made whole. Twins are for wide rails.
pub const TWIN_FROM: f64 = 75.0;

/// Whether a tenon `width` wide and `thick` thick is too wide for one piece.
fn too_wide(width: f64, thick: f64) -> bool {
    width > WIDEST * thick + FIT && width > TWIN_FROM + FIT
}
/// The least wood, in mm, between a mortise and the end of the stile, whatever the tenon.
pub const END_WOOD: f64 = 12.0;

/// The least wall, in mm, between a mortise and another hollow in the stile (the mortise of a
/// rail on the next face of a leg, a hole): half the tenon, 3 mm at least.
pub fn wall_between(t: f64) -> f64 {
    (0.5 * t).max(3.0)
}

/// The box to sound the stile with before cutting `mortise`: the mortises grown by `wall` all
/// round, kept inside the stile's box. Where the stile is solid, its wood fills it; what is
/// missing is another hollow within `wall` of the mortise.
pub fn probe(mortise: &[Block], stile: &Aabb, wall: f64) -> Option<Block> {
    let first = mortise.first()?;
    let mut min = first.corner;
    let mut max = [0, 1, 2].map(|i| first.corner[i] + first.size[i]);
    for b in &mortise[1..] {
        for i in 0..3 {
            min[i] = min[i].min(b.corner[i]);
            max[i] = max[i].max(b.corner[i] + b.size[i]);
        }
    }
    let lo = [0, 1, 2].map(|i| (min[i] - wall).max(stile.min[i]));
    let hi = [0, 1, 2].map(|i| (max[i] + wall).min(stile.max[i]));
    (0..3).all(|i| hi[i] - lo[i] > FIT).then(|| Block { corner: lo, size: [0, 1, 2].map(|i| hi[i] - lo[i]) })
}

/// The wood a mortise leaves before the end of the stile, along its grain: twice the tenon, and
/// `END_WOOD` at least.
fn end_wood(t: f64) -> f64 {
    (2.0 * t).max(END_WOOD)
}

/// The tenons across `lo..hi`: the whole span, or twin tenons a third of it wide each, with the
/// middle third left for a haunch.
/// `thick` is what the tenons take across the rail thickness: a double tenon counts as one.
fn tenons_across(lo: f64, hi: f64, thick: f64) -> Vec<(f64, f64)> {
    let span = hi - lo;
    if !too_wide(span, thick) {
        return vec![(lo, hi)];
    }
    let third = span / 3.0;
    vec![(lo, lo + third), (hi - third, hi)]
}

/// Plan a mortise and tenon between the end of `rail` and a face of `stile`, from their boxes.
pub fn plan(rail: Aabb, stile: Aabb, o: &Options) -> Result<Plan, String> {
    plan_on(rail, stile, &Faces::default(), o)
}

/// Where the plane of `f` crosses the line along axis `a` through `pw` on `w` and `pe` on `e`.
fn level(f: &Flat, a: usize, w: usize, e: usize, pw: f64, pe: f64) -> f64 {
    f.point[a] - (f.normal[w] * (pw - f.point[w]) + f.normal[e] * (pe - f.point[e])) / f.normal[a]
}

/// Of the faces whose normal points along `sign` on axis `a` and whose plane crosses the line
/// through `at` inside `within` on that axis, the one that `key` ranks lowest.
/// `axes` is (`a`, `w`, `e`): the axis the line runs along, then the two that place it.
fn crossing(faces: &[Flat], axes: (usize, usize, usize), at: (f64, f64), sign: f64, within: &Aabb, key: impl Fn(f64) -> f64) -> Option<Flat> {
    let (a, w, e) = axes;
    faces
        .iter()
        .filter(|f| f.normal[a] * sign >= FACING)
        .filter_map(|f| {
            let s = level(f, a, w, e, at.0, at.1);
            (s >= within.min[a] - TOUCH && s <= within.max[a] + TOUCH).then(|| (key(s), *f))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, f)| f)
}

/// Where an end of `rail` lies on a face of `stile`: the axis along the rail, the side the stile
/// is on (+1 or -1) and the plane of that face. When more than one axis fits, the rail's longest
/// one is its length. A rail whose end reaches a little into the stile's box (a shoulder cut to a
/// splayed leg) is on the face it enters, of several the one it enters least.
fn find_joint(rail: &Aabb, stile: &Aabb) -> Option<(usize, f64, f64)> {
    let overlaps = |x: usize| rail.min[x].max(stile.min[x]) < rail.max[x].min(stile.max[x]) - FIT;
    let across = |a: usize| overlaps((a + 1) % 3) && overlaps((a + 2) % 3);
    let mut joint: Option<(usize, f64, f64)> = None;
    for a in (0..3).filter(|&a| across(a)) {
        let dir = if (rail.max[a] - stile.min[a]).abs() <= TOUCH {
            1.0
        } else if (rail.min[a] - stile.max[a]).abs() <= TOUCH {
            -1.0
        } else {
            continue;
        };
        let contact = if dir > 0.0 { stile.min[a] } else { stile.max[a] };
        if joint.is_none_or(|(b, _, _)| rail.size(a) > rail.size(b)) {
            joint = Some((a, dir, contact));
        }
    }
    if joint.is_some() {
        return joint;
    }
    let mut least: Option<f64> = None;
    for a in (0..3).filter(|&a| across(a)) {
        let (dir, contact, depth) = if rail.min[a] < stile.min[a] - FIT && rail.max[a] > stile.min[a] + TOUCH && rail.max[a] <= stile.max[a] + FIT {
            (1.0, stile.min[a], rail.max[a] - stile.min[a])
        } else if rail.max[a] > stile.max[a] + FIT && rail.min[a] < stile.max[a] - TOUCH && rail.min[a] >= stile.min[a] - FIT {
            (-1.0, stile.max[a], stile.max[a] - rail.min[a])
        } else {
            continue;
        };
        // Only a shallow entry: a rail that runs most of the way through is not a shoulder.
        if depth < 0.5 * stile.size(a) && least.is_none_or(|d| depth < d) {
            least = Some(depth);
            joint = Some((a, dir, contact));
        }
    }
    joint
}

/// Plan a mortise and tenon between the end of `rail` and a face of `stile`. With `faces`, the
/// face of the stile may slope across the rail (a splayed leg): the tenon still runs along the
/// rail, its length is measured from that face in the middle of the rail end, and the shoulder
/// is made to follow it.
pub fn plan_on(rail: Aabb, stile: Aabb, faces: &Faces, o: &Options) -> Result<Plan, String> {
    for b in [&rail, &stile] {
        for a in 0..3 {
            if !(b.min[a].is_finite() && b.max[a].is_finite() && b.size(a) > FIT) {
                return Err("a body has no measurable size".into());
            }
        }
    }

    let (a, dir, contact) = find_joint(&rail, &stile).ok_or(
        "the end of the rail does not lie on a face of the stile; move the rail against the stile first",
    )?;

    // Across the rail end: `w` is its width (the larger side), `e` its thickness.
    let (p, q) = ((a + 1) % 3, (a + 2) % 3);
    let (w, e) = if rail.size(p) >= rail.size(q) { (p, q) } else { (q, p) };
    // The joint is as wide as the two boards share: a rail wider than the stile, or one that
    // overhangs its end, gets a tenon over the part that lies on the stile.
    let (c_lo, c_hi) = (rail.min[w].max(stile.min[w]), rail.max[w].min(stile.max[w]));
    let (w_rail, e_rail) = (c_hi - c_lo, rail.size(e));

    // The faces the joint is on, found in the middle of the rail end: the face of the stile the
    // rail meets, the face behind it, and the end of the rail. Each one missing is the face of the
    // box, as without `faces`.
    let middle = (0.5 * (c_lo + c_hi), 0.5 * (rail.min[e] + rail.max[e]));
    let box_face = contact;
    let near = crossing(&faces.stile, (a, w, e), middle, -dir, &stile, |s| dir * s);
    let contact = near.map_or(box_face, |f| level(&f, a, w, e, middle.0, middle.1));
    let far = crossing(&faces.stile, (a, w, e), middle, dir, &stile, |s| if dir * (s - contact) > FIT { dir * s } else { f64::INFINITY });
    let end = crossing(&faces.rail, (a, w, e), middle, dir, &rail, |s| -dir * s);
    // Each face, on the line through `pw`, `pe`, as a distance from `contact` into the stile.
    let into = |f: Option<Flat>, fallback: f64| move |pw: f64, pe: f64| dir * (f.map_or(fallback, |f| level(&f, a, w, e, pw, pe)) - contact);
    let near_at = into(near, box_face);
    let far_at = into(far, if dir > 0.0 { stile.max[a] } else { stile.min[a] });
    let end_at = into(end, box_face);
    // The lowest and highest of `at` over the corners of a rectangle across the rail end.
    let corners = |at: &dyn Fn(f64, f64) -> f64, (w_lo, w_hi): (f64, f64), (e_lo, e_hi): (f64, f64)| {
        let v = [at(w_lo, e_lo), at(w_lo, e_hi), at(w_hi, e_lo), at(w_hi, e_hi)];
        (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    };
    let slope = near.map_or(0.0, |f| f.normal[a].abs().min(1.0).acos().to_degrees());
    let sloped = slope > 0.01;
    // Across the rail end where it lies on the stile.
    let (s_lo, s_hi) = (rail.min[e].max(stile.min[e]), rail.max[e].min(stile.max[e]));
    let section = ((c_lo, c_hi), (s_lo, s_hi));
    let stile_depth = corners(&far_at, section.0, section.1).0;
    if stile_depth <= FIT {
        return Err("the stile has no depth behind the face the rail meets".into());
    }
    if sloped && !o.variant.blind() {
        return Err(format!(
            "the face of the stile slopes by {slope:.1} degrees: a through tenon or a bridle needs a face square to the rail; \
             use the classic or haunched variant"
        ));
    }

    // The shoulder: when the end of the rail leaves a gap to the face of the stile, or runs into
    // it, a block from inside the rail to past the face is joined to the rail, and the stile is
    // then cut from it.
    let gaps = corners(&|pw, pe| near_at(pw, pe) - end_at(pw, pe), section.0, section.1);
    let fit = if gaps.0 < -SNUG || gaps.1 > SNUG {
        let from = corners(&end_at, section.0, section.1).0.min(corners(&near_at, section.0, section.1).0) - 0.1;
        let deepest = corners(&near_at, section.0, section.1).1;
        let to = deepest + OVERCUT;
        let (a0, a1) = (contact + dir * from, contact + dir * to);
        let mut corner = [0.0; 3];
        let mut size = [0.0; 3];
        corner[a] = a0.min(a1);
        size[a] = (a1 - a0).abs();
        corner[w] = c_lo;
        size[w] = c_hi - c_lo;
        corner[e] = s_lo;
        size[e] = s_hi - s_lo;
        // Once fitted, the end of the rail is the face of the stile, but where the rail runs past
        // the stile across its end, which keeps its own end.
        let overhang = rail.min[w] < c_lo - FIT || rail.max[w] > c_hi + FIT || rail.min[e] < s_lo - FIT || rail.max[e] > s_hi + FIT;
        let own_end = if dir > 0.0 { rail.max[a] } else { rail.min[a] };
        let mut reach = contact + dir * deepest;
        if overhang {
            reach = if dir > 0.0 { reach.max(own_end) } else { reach.min(own_end) };
        }
        let mut fitted = rail;
        if dir > 0.0 {
            fitted.max[a] = reach;
        } else {
            fitted.min[a] = reach;
        }
        Some(Fit { block: Block { corner, size }, rail: fitted })
    } else {
        None
    };
    // Where the tenon starts: a hair inside the rail end, the fitted one when there is one.
    let root_at = |pw: f64, pe: f64| if fit.is_some() { near_at(pw, pe) } else { end_at(pw, pe) };

    // A double tenon: two tenons a fifth of the rail thick, with as much wood between them.
    let t = positive("thickness", o.thickness.unwrap_or(crate::units::cutter(e_rail / if o.double { 5.0 } else { 3.0 })))?;
    if t >= e_rail - FIT {
        return Err(format!("thickness ({t:.3} mm) must be less than the rail thickness ({e_rail:.3} mm)"));
    }
    let off = o.offset.unwrap_or(0.0);
    // Half of what the tenons take across the rail.
    let half = if o.double { 1.5 * t } else { 0.5 * t };
    if o.position != Position::Centre && (o.double || off.abs() > FIT) {
        return Err("a tenon level with a face of the rail is single, and takes no offset".into());
    }
    if !off.is_finite() || off.abs() + half >= 0.5 * e_rail - FIT {
        return Err(if off.abs() > FIT {
            format!("offset ({off:.3} mm) puts the tenon outside the {e_rail:.3} mm rail; reduce thickness or offset")
        } else {
            format!("{} of {t:.3} mm do not fit in the {e_rail:.3} mm rail; give a thinner tenon", if o.double { "two tenons" } else { "a tenon" })
        });
    }
    let clr = not_negative("clearance", o.clearance.unwrap_or(0.0))?;
    if o.double && clr >= 0.5 * t - FIT {
        return Err(format!("a clearance of {clr:.3} mm joins the two mortises of a double tenon into one; give less than {:.3} mm", 0.5 * t));
    }
    let relief = not_negative("glue_relief", o.glue_relief.unwrap_or(if o.variant.blind() { 2.0 } else { 0.0 }))?;

    let length = match o.length {
        Some(l) => l,
        None if o.variant.blind() => {
            // Three quarters of the stile, to the nearest 5 mm (quarter inch), the mortise 2 mm
            // deeper (glue relief), leaving wood behind it.
            let most = (stile_depth - relief - 2.0).max(stile_depth * 0.5);
            crate::units::coarse(stile_depth * 0.75).clamp(crate::units::either(5.0, 0.25).min(most), most)
        }
        None => stile_depth,
    };
    let length = positive("length", length)?;
    if !o.variant.blind() && length < stile_depth - FIT {
        return Err(format!(
            "a through tenon or a bridle runs through the whole {stile_depth:.3} mm stile; leave length empty, or use the classic variant for a {length:.3} mm tenon"
        ));
    }
    if o.variant.blind() && length + relief >= stile_depth - FIT {
        return Err(format!(
            "the mortise ({:.3} mm with its glue relief) would come through the {stile_depth:.3} mm stile; \
             reduce length or glue_relief, or use the through variant",
            length + relief
        ));
    }

    let default_shoulder = if o.variant == Variant::Bridle { 0.0 } else { ((e_rail - t) * 0.5).min(w_rail * 0.2) };
    let shoulder = not_negative("shoulder", o.shoulder.unwrap_or(default_shoulder))?;

    // Thickness range of the tenon, and how far the stile runs past each edge of the rail.
    let e_mid = match o.position {
        Position::Centre => 0.5 * (rail.min[e] + rail.max[e]) + off,
        Position::Low => rail.min[e] + 0.5 * t,
        Position::High => rail.max[e] - 0.5 * t,
    };
    // One range across the rail thickness per tenon, then the range they take together.
    let cheeks: Vec<(f64, f64)> = if o.double {
        vec![(e_mid - 1.5 * t, e_mid - 0.5 * t), (e_mid + 0.5 * t, e_mid + 1.5 * t)]
    } else {
        vec![(e_mid - 0.5 * t, e_mid + 0.5 * t)]
    };
    let (e_lo, e_hi) = (e_mid - half, e_mid + half);
    let gap_lo = rail.min[w] - stile.min[w];
    let gap_hi = stile.max[w] - rail.max[w];

    let lands = |lo: f64, hi: f64| -> Result<(), String> {
        if lo < stile.min[w] - FIT || hi > stile.max[w] + FIT || e_lo < stile.min[e] - FIT || e_hi > stile.max[e] + FIT {
            return Err("the tenon does not land on the stile; move the rail onto the stile".into());
        }
        if e_lo - clr <= stile.min[e] + FIT || e_hi + clr >= stile.max[e] - FIT {
            return Err("the mortise leaves no cheek in the stile; reduce thickness, clearance or offset".into());
        }
        Ok(())
    };

    // The tenon starts a hair inside the rail, so the two join into one body.
    let back = -0.1_f64.min(e_rail * 0.05);
    // A tenon block starts a hair inside the rail, and a mortise block a little before the face
    // of the stile, all across the block: with a sloping face, from its nearest corner.
    let t_from = |w_lo: f64, w_hi: f64, e_lo: f64, e_hi: f64| corners(&root_at, (w_lo, w_hi), (e_lo, e_hi)).0 + back;
    let m_from = |w_lo: f64, w_hi: f64, e_lo: f64, e_hi: f64| corners(&near_at, (w_lo, w_hi), (e_lo, e_hi)).0 - OVERCUT;
    let block = |from: f64, to: f64, w_lo: f64, w_hi: f64, e_lo: f64, e_hi: f64| {
        let (a0, a1) = (contact + dir * from, contact + dir * to);
        let mut corner = [0.0; 3];
        let mut size = [0.0; 3];
        corner[a] = a0.min(a1);
        size[a] = (a1 - a0).abs();
        corner[w] = w_lo;
        size[w] = w_hi - w_lo;
        corner[e] = e_lo;
        size[e] = e_hi - e_lo;
        Block { corner, size }
    };
    let mortise_depth = if o.variant.blind() { length + relief } else { length.max(stile_depth) + OVERCUT };

    // Tenons over `lo..hi` across the rail and their mortises: one, or twins with a stub `depth`
    // deep between them (it laps a hair into each, so the rail stays one body).
    let twin = |lo: f64, hi: f64, depth: f64, e_lo: f64, e_hi: f64, tenon: &mut Vec<Block>, mortise: &mut Vec<Block>| {
        let parts = tenons_across(lo, hi, 2.0 * half);
        for &(p_lo, p_hi) in &parts {
            tenon.push(block(t_from(p_lo, p_hi, e_lo, e_hi), length, p_lo, p_hi, e_lo, e_hi));
            mortise.push(block(m_from(p_lo - clr, p_hi + clr, e_lo - clr, e_hi + clr), mortise_depth, p_lo - clr, p_hi + clr, e_lo - clr, e_hi + clr));
        }
        if let [(_, g_lo), (g_hi, _)] = parts[..] {
            let lap = 0.1_f64.min((g_hi - g_lo) * 0.1);
            tenon.push(block(t_from(g_lo - lap, g_hi + lap, e_lo, e_hi), depth, g_lo - lap, g_hi + lap, e_lo, e_hi));
            mortise.push(block(m_from(g_lo - clr, g_hi + clr, e_lo - clr, e_hi + clr), depth + clr, g_lo - clr, g_hi + clr, e_lo - clr, e_hi + clr));
        }
        parts
    };

    type Made = (Vec<Block>, Vec<Block>, Option<(f64, f64)>, Vec<(f64, f64)>);
    let make = |e_lo: f64, e_hi: f64| -> Result<Made, String> {
        Ok(if o.variant == Variant::Haunched {
        // Wide enough to keep the mortise proper the end wood away from the end of a stile whose
        // grain runs along the rail width (twice the tenon, 12 mm at least), as wide as the tenon
        // is thick otherwise, and a third of the rail at most.
        let near = gap_lo.min(gap_hi).max(0.0);
        let along = crate::boards::long_axis(&stile) == Some(w);
        let want = if along { t.max(end_wood(t) - near + clr) } else { t };
        let hw = positive("haunch_width", o.haunch_width.unwrap_or(want.min(w_rail / 3.0)))?;
        let hd = positive("haunch_depth", o.haunch_depth.unwrap_or(t.min(length * 0.4)))?;
        if hd >= length - FIT {
            return Err(format!("haunch_depth ({hd:.3} mm) must be less than the tenon length ({length:.3} mm)"));
        }
        if shoulder + hw >= w_rail - FIT {
            return Err("the shoulder and the haunch leave no tenon across the rail".into());
        }
        // The haunch is on the rail edge nearest the end of the stile.
        let at_low = gap_lo < gap_hi;
        let (main_lo, main_hi, h_lo, h_hi) = if at_low {
            (c_lo + hw, c_hi - shoulder, c_lo, c_lo + hw)
        } else {
            (c_lo + shoulder, c_hi - hw, c_hi - hw, c_hi)
        };
        lands(main_lo.min(h_lo), main_hi.max(h_hi))?;
        // The haunch block laps a hair into the main tenon so the join leaves one body.
        let lap = 0.1_f64.min(hw * 0.1);
        let (hj_lo, hj_hi) = if at_low { (h_lo, h_hi + lap) } else { (h_lo - lap, h_hi) };
        let (mut tenon, mut mortise) = (Vec::new(), Vec::new());
        let parts = twin(main_lo, main_hi, hd, e_lo, e_hi, &mut tenon, &mut mortise);
        tenon.push(block(t_from(hj_lo, hj_hi, e_lo, e_hi), hd, hj_lo, hj_hi, e_lo, e_hi));
        mortise.push(block(m_from(h_lo - clr, h_hi + clr, e_lo - clr, e_hi + clr), hd + clr, h_lo - clr, h_hi + clr, e_lo - clr, e_hi + clr));
        (tenon, mortise, Some((hw, hd)), parts)
    } else {
        if 2.0 * shoulder >= w_rail - FIT {
            return Err("the two shoulders leave no tenon across the rail".into());
        }
        let (lo, hi) = (c_lo + shoulder, c_hi - shoulder);
        lands(lo, hi)?;
        let (open_lo, open_hi) = (gap_lo <= FIT, gap_hi <= FIT);
        let bridle = o.variant == Variant::Bridle;
        if bridle {
            if shoulder > FIT {
                return Err("a bridle joint has no shoulder; leave shoulder out, or use the through variant".into());
            }
            if !(open_lo || open_hi) {
                return Err(format!(
                    "a bridle joint needs the rail flush with the end of the stile (the nearest end is {:.3} mm away); \
                     move the rail, or use the through variant",
                    gap_lo.min(gap_hi)
                ));
            }
        }
        // A bridle slot is cut past the open end of the stile.
        if bridle {
            let m_lo = lo - clr - if open_lo { OVERCUT } else { 0.0 };
            let m_hi = hi + clr + if open_hi { OVERCUT } else { 0.0 };
            (
                vec![block(t_from(lo, hi, e_lo, e_hi), length, lo, hi, e_lo, e_hi)],
                vec![block(m_from(m_lo, m_hi, e_lo - clr, e_hi + clr), mortise_depth, m_lo, m_hi, e_lo - clr, e_hi + clr)],
                None,
                vec![(lo, hi)],
            )
        } else {
            let (mut tenon, mut mortise) = (Vec::new(), Vec::new());
            let parts = twin(lo, hi, t.min(length * 0.4), e_lo, e_hi, &mut tenon, &mut mortise);
            (tenon, mortise, None, parts)
        }
        })
    };
    let (mut tenon, mut mortise, mut short) = (Vec::new(), Vec::new(), Vec::new());
    let (mut haunch, mut parts) = (None, Vec::new());
    for (lo, hi) in cheeks.iter().copied() {
        let made = make(lo, hi)?;
        // The tenons come first, then the stub between twins and the haunch.
        short.extend((0..made.0.len()).map(|i| i >= made.3.len()));
        tenon.extend(made.0);
        mortise.extend(made.1);
        (haunch, parts) = (made.2, made.3);
    }
    // Every tenon across the rail is as wide as the others.
    let width = parts[0].1 - parts[0].0;

    let laid = Laid { o, a, w, e, dir, contact, stile: &stile, length, stile_depth, t, half, clr, cheeks: &cheeks, parts: &parts, width, e_lo, e_hi };
    let (wedges, wedge_volume) = wedges(&laid)?;
    let (flares, flare) = if slope > 0.01 { (Vec::new(), 0.0) } else { flares(&laid) };
    let pegs = pegs(&laid)?;
    let warnings = warnings(&laid);

    Ok(Plan {
        tenon,
        mortise,
        thickness: t,
        length,
        width,
        twins: parts.len() as u32,
        short,
        mortise_depth: if o.variant.blind() { length + relief } else { stile_depth },
        shoulder,
        glue_relief: if o.variant.blind() { relief } else { 0.0 },
        haunch,
        pegs,
        wedges,
        wedge_volume,
        flares,
        flare,
        warnings,
        slope,
        fit,
    })
}

/// A joint once laid out across the rail: what the wedges, the pegs and the warnings are worked
/// out from. `a` runs along the rail into the stile, `w` across its width, `e` across its
/// thickness; `dir` is the side the stile is on and `contact` the plane of its face.
#[derive(Clone, Copy)]
struct Laid<'a> {
    o: &'a Options,
    a: usize,
    w: usize,
    e: usize,
    dir: f64,
    contact: f64,
    stile: &'a Aabb,
    length: f64,
    stile_depth: f64,
    t: f64,
    half: f64,
    clr: f64,
    cheeks: &'a [(f64, f64)],
    parts: &'a [(f64, f64)],
    width: f64,
    e_lo: f64,
    e_hi: f64,
}

/// Wedges in the end of a through tenon, and the volume of one.
fn wedges(l: &Laid) -> Result<(Vec<Wedge>, f64), String> {
    let Laid { o, a, w, e, dir, contact, length, t, cheeks, parts, width, .. } = *l;
    // Wedges: in the end of a through tenon, three quarters of its length deep. The wood is not
    // spread: each wedge fills a slot of its own shape, so the volumes stay true.
    let mut wedges = Vec::new();
    let mut wedge_volume = 0.0;
    if o.wedges > 2 {
        return Err("wedges must be 0, 1 or 2".into());
    }
    if o.wedges > 0 {
        if o.variant != Variant::Through {
            return Err("wedges go in a through tenon; choose the through joint".into());
        }
        let thick = positive("wedge_thickness", o.wedge_thickness.unwrap_or_else(|| crate::units::either(4.0, 0.125)))?;
        let room = width / f64::from(o.wedges + 1);
        if thick > 0.5 * room + FIT {
            return Err(format!("{} wedges {thick:.3} mm thick leave too little tenon between them; give fewer or thinner ones", o.wedges));
        }
        let deep = 0.75 * length;
        let (end, tip) = (contact + dir * length, contact + dir * (length - deep));
        let run = (deep * deep + 0.25 * thick * thick).sqrt();
        // Each tenon gets its wedges, twin tenons as a single one.
        for ((e_lo, e_hi), (lo, hi)) in cheeks.iter().copied().flat_map(|c| parts.iter().map(move |&p| (c, p))) {
            for i in 0..o.wedges {
                // One wedge in the middle, or two a fifth of the width in from each edge.
                let middle = if o.wedges == 1 { 0.5 * (lo + hi) } else { lo + (hi - lo) * (0.2 + 0.6 * f64::from(i)) };
                let mut corner = [0.0; 3];
                let mut size = [0.0; 3];
                corner[a] = end.min(tip);
                size[a] = deep;
                corner[w] = middle - 0.5 * thick;
                size[w] = thick;
                corner[e] = e_lo;
                size[e] = e_hi - e_lo;
                let mut point = [0.0; 3];
                point[a] = tip;
                point[w] = middle;
                let mut keep = point;
                keep[a] = contact + dir * (length - 0.25 * deep);
                let side = |sign: f64| {
                    let mut along = [0.0; 3];
                    along[w] = sign * 0.5 * thick / run;
                    along[a] = dir * deep / run;
                    crate::slant::beyond(keep, point, along, e, w, (e_lo, e_hi), deep + thick)
                };
                wedges.push(Wedge { blank: Block { corner, size }, sides: [side(-1.0), side(1.0)] });
            }
        }
        wedge_volume = 0.5 * thick * deep * t;
    }

    Ok((wedges, wedge_volume))
}

/// The flare of a wedged mortise. Driven home, the wedges spread the tenon by their thickness:
/// each side of each tenon then flares by half the wedges' thickness put together, from the tip
/// of the wedges to the far face of the stile. The mortise is cut to that shape, and the tenon is
/// drawn spread to fill it, so nothing is left open and nothing overlaps.
fn flares(l: &Laid) -> (Vec<Flare>, f64) {
    let Laid { o, a, w, e, dir, contact, length, stile_depth, clr, cheeks, parts, .. } = *l;
    if o.wedges == 0 || o.no_flare || o.variant != Variant::Through {
        return (Vec::new(), 0.0);
    }
    let f = f64::from(o.wedges) * o.wedge_thickness.unwrap_or_else(|| crate::units::either(4.0, 0.125)) * 0.5;
    let tip = contact + dir * 0.25 * length;
    let exit = contact + dir * stile_depth;
    let d = (exit - tip) * dir;
    if d <= FIT || f <= FIT {
        return (Vec::new(), 0.0);
    }
    let run = (d * d + f * f).sqrt();
    let mut flares = Vec::new();
    for &(c_lo, c_hi) in cheeks {
        for &(lo, hi) in parts {
            for s in [-1.0, 1.0] {
                // The tenon's side, then the mortise's, a clearance out and past the far face.
                for (cut, grow, over) in [(false, 0.0, 0.0), (true, clr, crate::boards::OVERCUT)] {
                    let base = if s < 0.0 { lo } else { hi } + s * grow;
                    let reach = f * (d + over) / d;
                    let (e_lo, e_hi) = (c_lo - grow, c_hi + grow);
                    let mut corner = [0.0; 3];
                    let mut size = [0.0; 3];
                    corner[a] = tip.min(exit + dir * over);
                    size[a] = d + over;
                    corner[w] = base.min(base + s * reach);
                    size[w] = reach;
                    corner[e] = e_lo;
                    size[e] = e_hi - e_lo;
                    let mut origin = [0.0; 3];
                    origin[a] = tip;
                    origin[w] = base;
                    let mut keep = origin;
                    keep[a] = tip + dir * 0.9 * d;
                    keep[w] = base + s * 0.25 * f;
                    let mut along = [0.0; 3];
                    along[w] = s * f / run;
                    along[a] = dir * d / run;
                    let side = crate::slant::beyond(keep, origin, along, e, w, (e_lo, e_hi), d + f + 2.0);
                    flares.push(Flare { blank: Block { corner, size }, side, cut });
                }
            }
        }
    }
    (flares, f)
}

/// Pegs through the stile and the tenon.
fn pegs(l: &Laid) -> Result<Vec<Peg>, String> {
    let Laid { o, a, w, e, dir, contact, stile, length, stile_depth, parts, width, .. } = *l;
    // Pegs: through the stile and the tenon. One sits half way along the tenon; two sit on a
    // diagonal, at a third and two thirds of it, so they do not split the stile along one line.
    let mut pegs = Vec::new();
    if o.pegs > 2 {
        return Err("pegs must be 0, 1 or 2".into());
    }
    if !(o.drawbore.is_finite() && o.drawbore >= 0.0) || (o.drawbore > FIT && o.pegs == 0) {
        return Err("drawbore must be 0 or more, and needs pegs".into());
    }
    if o.pegs > 0 {
        let diameter = positive("peg_diameter", o.peg_diameter.unwrap_or_else(|| if length >= 30.0 - FIT { crate::units::either(8.0, 0.3125) } else { crate::units::either(6.0, 0.25) }))?;
        let reach = length.min(stile_depth);
        // Pegs go in the tenons, never in the stub between twins: one each in twin tenons.
        let per_tenon = f64::from(o.pegs.div_ceil(parts.len() as u32));
        if diameter > reach - 6.0 + FIT || diameter * per_tenon > width - 6.0 * per_tenon + FIT {
            return Err(format!("a {diameter:.3} mm peg leaves too little wood around it in this tenon; give a thinner peg"));
        }
        for i in 0..o.pegs {
            let mut base = [0.0; 3];
            let along = if o.pegs == 1 { 0.5 } else { (f64::from(i) + 1.0) / 3.0 };
            base[a] = contact + dir * along * reach;
            // A drawbore of half the peg at most, and its hole still in the tenon, 2 mm from the
            // shoulder at least.
            if o.drawbore > 0.5 * diameter + FIT || along * reach - o.drawbore - 0.5 * diameter < 2.0 - FIT {
                return Err(format!(
                    "a drawbore of {:.3} mm is too much for a {diameter:.3} mm peg {:.3} mm from the shoulder; give at most {:.3} mm",
                    o.drawbore,
                    along * reach,
                    (0.5 * diameter).min(along * reach - 0.5 * diameter - 2.0).max(0.0)
                ));
            }
            base[w] = if let [(lo0, hi0), (lo1, hi1)] = parts[..] {
                let (lo, hi) = if i == 0 { (lo0, hi0) } else { (lo1, hi1) };
                0.5 * (lo + hi)
            } else {
                parts[0].0 + width * (f64::from(i) + 0.5) / f64::from(o.pegs)
            };
            base[e] = stile.min[e];
            let tenon_base = (o.drawbore > FIT).then(|| {
                let mut b = base;
                b[a] -= dir * o.drawbore;
                b
            });
            pegs.push(Peg { base, axis: e, diameter, height: stile.size(e), tenon_base });
        }
    }

    Ok(pegs)
}

/// What is made but against common practice.
fn warnings(l: &Laid) -> Vec<String> {
    let Laid { o, w, e, stile, t, half, clr, parts, width, e_lo, e_hi, .. } = *l;
    // Common practice, checked but not enforced: a mortise cheek as thick as the tenon, or a quarter
    // of the stile when that is less (a tenon at a third leaves cheeks of a third), and a mortise
    // that runs along the grain of the stile (its length), whatever the rail.
    let mut warnings = Vec::new();
    let cheek = (e_lo - clr - stile.min[e]).min(stile.max[e] - e_hi - clr);
    let least = t.min(0.25 * stile.size(e));
    if cheek < least - FIT {
        warnings.push(format!(
            "the mortise leaves a {cheek:.1} mm cheek in the stile, under {least:.1} mm (the tenon, or a quarter of the stile); centre the tenon or use a thinner one"
        ));
    }
    if o.variant != Variant::Bridle && too_wide(width, 2.0 * half) {
        warnings.push(format!(
            "each tenon is {width:.1} mm wide, over {WIDEST} times its {:.1} mm thickness: its mortise weakens the stile and the rail cannot move; give a thicker tenon",
            2.0 * half
        ));
    }
    // A mortise near the end of the stile, along its grain, leaves short grain that breaks out
    // when the joint is wedged, pegged or clamped: twice the tenon, 12 mm at least. A haunch is
    // the cure, if it is wide enough (only the mortise proper counts: the haunch's is shallow),
    // and a bridle is open there by design.
    if o.variant != Variant::Bridle && crate::boards::long_axis(stile) == Some(w) {
        let lo = parts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min) - clr;
        let hi = parts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max) + clr;
        let end = (lo - stile.min[w]).min(stile.max[w] - hi);
        let least = end_wood(t);
        if end < least - FIT {
            warnings.push(if o.variant == Variant::Haunched {
                format!(
                    "the mortise is {end:.1} mm from the end of the stile, under {least:.1} mm: the short grain there may break out. \
                     Leave a horn (a longer stile, cut off after glue-up), or give a wider haunch"
                )
            } else {
                format!(
                    "the mortise is {end:.1} mm from the end of the stile, under {least:.1} mm: the short grain there may break out. \
                     Leave a horn (a longer stile, cut off after glue-up), take a wider shoulder, or use the haunched variant"
                )
            });
        }
    }
    if !o.no_grain && crate::boards::long_axis(stile) == Some(e) {
        warnings.push("the mortise runs across the grain of the stile and may split it; a rail lying flat would rather have its tenon on edge, or dowels".into());
    }

    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bx(min: [f64; 3], size: [f64; 3]) -> Aabb {
        Aabb { min, max: [min[0] + size[0], min[1] + size[1], min[2] + size[2]] }
    }

    /// A 35 x 35 x 830 stile and a 360 x 18 x 45 rail against its X = 35 face, lower edge at `z`.
    fn cabinet(z: f64) -> (Aabb, Aabb) {
        (bx([35.0, 0.0, z], [360.0, 18.0, 45.0]), bx([0.0, 0.0, 0.0], [35.0, 35.0, 830.0]))
    }

    fn volume(blocks: &[Block]) -> f64 {
        blocks.iter().map(|b| b.size[0] * b.size[1] * b.size[2]).sum()
    }

    #[test]
    fn a_rail_wider_than_the_stile_gets_a_tenon_over_what_they_share() {
        // A 22 x 275 x 250 panel standing on a 350 x 250 x 22 one, overhanging 12.5 mm each side.
        let rail = bx([0.0, 12.5, 22.0], [22.0, 275.0, 250.0]);
        let stile = bx([0.0, 25.0, 0.0], [350.0, 250.0, 22.0]);
        let p = plan(rail, stile, &Options::default()).unwrap();
        let t = 22.0 / 3.0;
        assert!((p.thickness - t).abs() < 1e-9 && (p.shoulder - t).abs() < 1e-9);
        assert_eq!((p.length, p.mortise_depth), (15.0, 17.0));
        // The tenons run over the 250 mm of the lower panel, a shoulder in from each of its ends:
        // too wide for one, so twin tenons a third of it each.
        assert_eq!(p.twins, 2);
        assert!((p.width - (250.0 - 2.0 * t) / 3.0).abs() < 1e-9);
        assert!((p.tenon[0].corner[1] - (25.0 + t)).abs() < 1e-9);
    }

    #[test]
    fn a_double_tenon_is_two_tenons_a_fifth_of_the_rail_thick() {
        let (rail, stile) = cabinet(400.0);
        let p = plan(rail, stile, &Options { double: true, ..Options::default() }).unwrap();
        assert!((p.thickness - 3.6).abs() < 1e-9);
        assert_eq!((p.tenon.len(), p.mortise.len()), (2, 2));
        // Centred on the 18 mm rail, 3.6 mm apart: Y from 3.6 to 7.2 and from 10.8 to 14.4.
        assert!((p.tenon[0].corner[1] - 3.6).abs() < 1e-9 && (p.tenon[1].corner[1] - 10.8).abs() < 1e-9);
        assert!((p.tenon[1].size[1] - 3.6).abs() < 1e-9);
    }

    #[test]
    fn a_tenon_can_lie_level_with_a_face_of_the_rail() {
        // The rail stands 10 mm in from the face of the stile, so the mortise keeps a cheek.
        let rail = bx([35.0, 10.0, 400.0], [360.0, 18.0, 45.0]);
        let (_, stile) = cabinet(400.0);
        let low = plan(rail, stile, &Options { position: Position::Low, ..Options::default() }).unwrap();
        assert_eq!((low.tenon[0].corner[1], low.tenon[0].size[1]), (10.0, 6.0));
        let high = plan(rail, stile, &Options { position: Position::High, ..Options::default() }).unwrap();
        assert_eq!((high.tenon[0].corner[1], high.tenon[0].size[1]), (22.0, 6.0));
        let err = plan(rail, stile, &Options { position: Position::Low, double: true, ..Options::default() }).unwrap_err();
        assert!(err.contains("is single"));
    }

    #[test]
    fn a_drawbored_peg_hole_sits_nearer_the_shoulder_in_the_tenon() {
        let (rail, stile) = cabinet(400.0);
        let p = plan(rail, stile, &Options { pegs: 1, drawbore: 1.5, ..Options::default() }).unwrap();
        // The shoulder is at X = 35; the tenon runs towards X = 0. Its hole is 1.5 mm nearer X = 35.
        assert_eq!(p.pegs[0].tenon_base, Some([24.0, 0.0, 422.5]));
        assert!(plan(rail, stile, &Options { drawbore: 1.5, ..Options::default() }).unwrap_err().contains("needs pegs"));
        assert!(plan(rail, stile, &Options { pegs: 1, drawbore: 20.0, ..Options::default() }).unwrap_err().contains("at most 3.000"));
        // A through tenon shorter than the stile, or a double tenon whose clearance joins its mortises.
        let through = Options { variant: Variant::Through, length: Some(20.0), ..Options::default() };
        assert!(plan(rail, stile, &through).unwrap_err().contains("runs through the whole"));
        let double = Options { double: true, clearance: Some(2.0), ..Options::default() };
        assert!(plan(rail, stile, &double).unwrap_err().contains("into one"));
    }

    #[test]
    fn a_panel_without_grain_is_not_warned_of_a_mortise_across_it() {
        // A 35 x 830 x 35 stile lying along Y, and a rail whose thickness runs along it: its
        // mortise crosses the grain of the stile.
        let rail = bx([35.0, 400.0, 2.0], [360.0, 18.0, 30.0]);
        let stile = bx([0.0, 0.0, 0.0], [35.0, 830.0, 35.0]);
        let across = |o: &Options| plan(rail, stile, o).unwrap().warnings.iter().any(|w| w.contains("across the grain"));
        assert!(across(&Options::default()));
        assert!(!across(&Options { no_grain: true, ..Options::default() }));
    }

    #[test]
    fn a_mortise_near_the_end_of_the_stile_is_warned_of() {
        // The rail flush with the top of the 830 mm stile: a 6 mm shoulder leaves 6 mm of short grain.
        let (rail, stile) = cabinet(785.0);
        let near = |o: &Options| plan(rail, stile, o).unwrap().warnings.iter().any(|w| w.contains("end of the stile"));
        assert!(near(&Options::default()));
        assert!(near(&Options { variant: Variant::Through, ..Options::default() }));
        // A 12 mm shoulder is enough; the haunched variant and a rail lower down are not warned of.
        assert!(!near(&Options { shoulder: Some(12.0), ..Options::default() }));
        assert!(!near(&Options { variant: Variant::Haunched, ..Options::default() }));
        // The default haunch is as wide as that end wood needs (twice the 6 mm tenon, 12 mm), not
        // as the tenon is thick; a 6 mm haunch the user gives leaves 6 mm and is warned of.
        let haunched = plan(rail, stile, &Options { variant: Variant::Haunched, ..Options::default() }).unwrap();
        assert!((haunched.haunch.unwrap().0 - 12.0).abs() < 1e-9, "{:?}", haunched.haunch);
        assert!(near(&Options { variant: Variant::Haunched, haunch_width: Some(6.0), ..Options::default() }));
        // A third of the rail at most: a 30 mm rail gets a 10 mm haunch, and the warning.
        let narrow = bx([35.0, 0.0, 800.0], [360.0, 18.0, 30.0]);
        let p = plan(narrow, stile, &Options { variant: Variant::Haunched, ..Options::default() }).unwrap();
        assert!((p.haunch.unwrap().0 - 10.0).abs() < 1e-9, "{:?}", p.haunch);
        assert!(p.warnings.iter().any(|w| w.contains("give a wider haunch")), "{:?}", p.warnings);
        let (low, _) = cabinet(400.0);
        assert!(!plan(low, stile, &Options::default()).unwrap().warnings.iter().any(|w| w.contains("end of the stile")));
    }

    #[test]
    fn the_probe_rings_the_mortise_inside_the_stile() {
        // Half a 7.33 mm tenon is under 3 mm: the wall is 3.67 mm; a 4 mm tenon gets 3 mm.
        assert!((wall_between(22.0 / 3.0) - 11.0 / 3.0).abs() < 1e-9);
        assert!((wall_between(4.0) - 3.0).abs() < 1e-9);
        // A mortise 20 deep in the X = 0 face of a 45 x 45 stile: the probe runs 4 mm past it
        // every way but out through that face, and through the top, which the mortise is 2 mm from.
        let stile = bx([0.0, 0.0, 0.0], [45.0, 45.0, 728.0]);
        let mortise = [Block { corner: [0.0, 18.0, 660.0], size: [20.0, 8.0, 66.0] }];
        let p = probe(&mortise, &stile, 4.0).unwrap();
        assert_eq!(p.corner, [0.0, 14.0, 656.0]);
        assert_eq!(p.size, [24.0, 16.0, 72.0]);
        assert!(probe(&[], &stile, 4.0).is_none());
    }

    #[test]
    fn thin_cheeks_and_mortises_across_the_grain_are_warned_of() {
        // The rail is flush with a face of the 35 mm stile. A 6 mm tenon leaves a 6 mm cheek on that
        // side, as thick as the tenon: right. A 10 mm one leaves 4 mm, under the tenon and 8.75 mm.
        let (rail, stile) = cabinet(400.0);
        assert!(plan(rail, stile, &Options::default()).unwrap().warnings.is_empty());
        let p = plan(rail, stile, &Options { thickness: Some(10.0), ..Options::default() }).unwrap();
        assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);
        assert!(p.warnings[0].contains("4.0 mm cheek"));
        // A rail lying flat: its tenon lies across the stile, so the mortise crosses the grain.
        let flat = bx([35.0, 0.0, 400.0], [360.0, 35.0, 18.0]);
        let p = plan(flat, stile, &Options::default()).unwrap();
        assert!(p.warnings.iter().any(|w| w.contains("across the grain")), "{:?}", p.warnings);
        // In a 45 mm stile, 5 mm in from its face, the 6 mm tenon keeps 11 mm cheeks, on edge: no warning.
        let wide = bx([0.0, -5.0, 0.0], [35.0, 45.0, 830.0]);
        let w = plan(rail, wide, &Options::default()).unwrap().warnings;
        assert!(w.is_empty(), "{w:?}");
        // A tenon at a third of a 20 mm leg leaves cheeks of a third: right by the rule, no warning.
        let leg = bx([0.0, 0.0, 0.0], [35.0, 20.0, 830.0]);
        let rail20 = bx([35.0, 0.0, 400.0], [360.0, 20.0, 45.0]);
        let p = plan(rail20, leg, &Options { thickness: Some(8.0), ..Options::default() }).unwrap();
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    }

    #[test]
    fn pegs_go_through_the_stile_half_way_along_the_tenon() {
        let (rail, stile) = cabinet(400.0);
        let p = plan(rail, stile, &Options { pegs: 1, ..Options::default() }).unwrap();
        // 6 mm, across the 35 mm stile along Y, 12.5 mm from the shoulder, in the middle of the tenon.
        assert_eq!(p.pegs, vec![Peg { base: [22.5, 0.0, 422.5], axis: 1, diameter: 6.0, height: 35.0, tenon_base: None }]);
        // Two pegs on a diagonal: a third and two thirds along the 25 mm tenon, low and high.
        let two = plan(rail, stile, &Options { pegs: 2, ..Options::default() }).unwrap();
        assert_eq!((two.pegs[0].base[2], two.pegs[1].base[2]), (414.25, 430.75));
        assert!((two.pegs[0].base[0] - (35.0 - 25.0 / 3.0)).abs() < 1e-9 && (two.pegs[1].base[0] - (35.0 - 50.0 / 3.0)).abs() < 1e-9);
        assert!(plan(rail, stile, &Options { pegs: 3, ..Options::default() }).unwrap_err().contains("0, 1 or 2"));
        assert!(plan(rail, stile, &Options { pegs: 1, peg_diameter: Some(20.0), ..Options::default() }).unwrap_err().contains("too little wood"));
    }

    #[test]
    fn wedges_go_in_the_end_of_a_through_tenon() {
        let (rail, stile) = cabinet(400.0);
        let through = Options { variant: Variant::Through, wedges: 2, ..Options::default() };
        let p = plan(rail, stile, &through).unwrap();
        // The tenon is 35 long and 33 wide: wedges 4 thick, 26.25 deep, a fifth in from each edge.
        assert_eq!(p.wedges.len(), 2);
        assert_eq!(p.wedge_volume, 0.5 * 4.0 * 26.25 * 6.0);
        assert_eq!(p.wedges[0].blank, Block { corner: [0.0, 6.0, 410.6], size: [26.25, 6.0, 4.0] });
        assert!((p.wedges[1].blank.corner[2] - 430.4).abs() < 1e-9);
        // Both sides of a wedge turn about its point, 26.25 mm from the end of the tenon.
        assert_eq!(p.wedges[0].sides[0].origin, p.wedges[0].sides[1].origin);
        assert!((p.wedges[0].sides[0].origin[0] - 26.25).abs() < 1e-9);
        let blind = plan(rail, stile, &Options { wedges: 1, ..Options::default() }).unwrap_err();
        assert!(blind.contains("through tenon"));
        assert!(plan(rail, stile, &Options { wedges: 3, ..through }).unwrap_err().contains("0, 1 or 2"));
    }

    #[test]
    fn a_wedged_mortise_flares_toward_the_far_face() {
        let (rail, stile) = cabinet(400.0);
        let through = Options { variant: Variant::Through, wedges: 2, ..Options::default() };
        let p = plan(rail, stile, &through).unwrap();
        // Two 4 mm wedges spread the 33 mm tenon by 8 mm: 4 mm each side at the far face (X = 0),
        // nothing at the tip of the wedges, 26.25 mm in. Each side: the tenon's, then the mortise's.
        assert_eq!(p.flare, 4.0);
        assert_eq!(p.flares.len(), 4);
        assert_eq!(p.flares[0], Flare { blank: Block { corner: [0.0, 6.0, 402.0], size: [26.25, 6.0, 4.0] }, ..p.flares[0] });
        assert!(!p.flares[0].cut && p.flares[1].cut);
        // The mortise's runs past the far face, at the same slope.
        let m = p.flares[1].blank;
        let over = crate::boards::OVERCUT;
        assert!((m.corner[0] + over).abs() < 1e-9 && (m.size[0] - 26.25 - over).abs() < 1e-9);
        assert!((m.size[2] - 4.0 * (26.25 + over) / 26.25).abs() < 1e-9);
        // The other side starts at the far edge of the tenon, 439.
        assert_eq!(p.flares[2].blank.corner[2], 439.0);
        // One wedge flares each side by 2 mm; no wedges, a blind tenon or `no_flare`, nothing.
        assert_eq!(plan(rail, stile, &Options { wedges: 1, ..through }).unwrap().flare, 2.0);
        for o in [Options { no_flare: true, ..through }, Options { wedges: 0, ..through }, Options::default()] {
            let q = plan(rail, stile, &o).unwrap();
            assert!(q.flares.is_empty() && q.flare == 0.0);
        }
    }

    #[test]
    fn classic_defaults_follow_the_rule_of_thirds() {
        let (rail, stile) = cabinet(400.0);
        let p = plan(rail, stile, &Options::default()).unwrap();
        assert_eq!((p.thickness, p.length, p.width, p.mortise_depth), (6.0, 25.0, 33.0, 27.0));
        // Tenon: 6 x 33 x 25 into the stile (X from 10 to 35), plus the 0.1 mm lap into the rail.
        assert_eq!(p.tenon, vec![Block { corner: [10.0, 6.0, 406.0], size: [25.1, 6.0, 33.0] }]);
        // Mortise: 6 x 33 x 27 inside the stile (X from 8 to 35), plus the 0.5 mm overcut.
        assert_eq!(p.mortise, vec![Block { corner: [8.0, 6.0, 406.0], size: [27.5, 6.0, 33.0] }]);
    }

    #[test]
    fn a_rail_on_the_other_side_points_the_tenon_the_other_way() {
        let rail = bx([-360.0, 0.0, 400.0], [360.0, 18.0, 45.0]);
        let stile = bx([0.0, 0.0, 0.0], [35.0, 35.0, 830.0]);
        let p = plan(rail, stile, &Options::default()).unwrap();
        assert_eq!(p.mortise, vec![Block { corner: [-0.5, 6.0, 406.0], size: [27.5, 6.0, 33.0] }]);
    }

    #[test]
    fn the_haunch_goes_to_the_edge_nearest_the_stile_end() {
        // Rail 20 mm under the top of the stile: haunch on the upper edge.
        let (rail, stile) = cabinet(765.0);
        let o = Options { variant: Variant::Haunched, ..Options::default() };
        let p = plan(rail, stile, &o).unwrap();
        let haunch = p.tenon[1];
        assert!((haunch.corner[2] + haunch.size[2] - 810.0).abs() < 1e-9, "{haunch:?}");
        // Rail 20 mm above the foot of the stile: haunch on the lower edge.
        let (rail, stile) = cabinet(20.0);
        let p = plan(rail, stile, &o).unwrap();
        assert!((p.tenon[1].corner[2] - 20.0).abs() < 1e-9, "{:?}", p.tenon[1]);
        // Default haunch: as wide as the 6 mm tenon is thick, 6 mm deep; main tenon 45 - 6 - 6 = 33 wide.
        assert_eq!((p.width, p.twins, p.haunch), (33.0, 1, Some((6.0, 6.0))));
    }

    /// The test cabinet with a rail `wide` mm wide, 20 mm under the top of the stile.
    fn wide(wide: f64) -> (Aabb, Aabb) {
        (bx([35.0, 7.5, 810.0 - wide], [300.0, 20.0, wide]), bx([0.0, 0.0, 0.0], [35.0, 35.0, 830.0]))
    }

    #[test]
    fn a_wide_rail_gets_twin_tenons_with_a_haunch_between() {
        let o = Options { variant: Variant::Haunched, ..Options::default() };
        let t = 20.0 / 3.0;
        // 120 mm: haunch t wide at the top, shoulder t at the bottom, 120 - 2t left: twin tenons
        // a third of it each, the middle third a stub as deep as the haunch.
        let (rail, stile) = wide(120.0);
        let p = plan(rail, stile, &o).unwrap();
        let third = (120.0 - 2.0 * t) / 3.0;
        assert_eq!((p.twins, p.tenon.len(), p.short), (2, 4, vec![false, false, true, true]));
        assert!((p.width - third).abs() < 1e-9, "{}", p.width);
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        // From the bottom: shoulder, tenon, stub, tenon, haunch.
        let lows: Vec<f64> = p.mortise.iter().map(|b| b.corner[2]).collect();
        assert!((lows[0] - (690.0 + t)).abs() < 1e-9 && (lows[1] - (690.0 + t + 2.0 * third)).abs() < 1e-9, "{lows:?}");
        assert!((p.tenon[2].size[0] - (t + 0.1)).abs() < 1e-9, "{:?}", p.tenon[2]);
        // 45 mm: one tenon, as before.
        let (rail, stile) = wide(45.0);
        assert_eq!(plan(rail, stile, &o).unwrap().twins, 1);
        // 60 mm: a 46.7 mm tenon, over 6 times its thickness but under 75 mm, stays whole and is
        // not warned of.
        let (rail, stile) = wide(60.0);
        let p = plan(rail, stile, &o).unwrap();
        assert_eq!(p.twins, 1);
        assert!((p.width - (60.0 - 2.0 * t)).abs() < 1e-9, "{}", p.width);
        assert!(!p.warnings.iter().any(|w| w.contains("over 6 times")), "{:?}", p.warnings);
    }

    #[test]
    fn twin_tenons_still_too_wide_are_warned_of() {
        // 300 mm: twins of (300 - 2t) / 3 = 95.6 mm, over 6 t = 40 mm.
        let (rail, stile) = wide(300.0);
        let p = plan(rail, stile, &Options { variant: Variant::Haunched, ..Options::default() }).unwrap();
        assert_eq!(p.twins, 2);
        assert!(p.warnings.iter().any(|w| w.contains("over 6 times")), "{:?}", p.warnings);
    }

    #[test]
    fn pegs_in_twin_tenons_go_one_in_each() {
        let (rail, stile) = wide(120.0);
        let p = plan(rail, stile, &Options { pegs: 2, ..Options::default() }).unwrap();
        assert_eq!(p.twins, 2);
        for (peg, tenon) in p.pegs.iter().zip(&p.tenon) {
            let mid = tenon.corner[2] + 0.5 * tenon.size[2];
            assert!((peg.base[2] - mid).abs() < 1e-9, "{peg:?} {tenon:?}");
        }
        // A double tenon counts as one across the rail thickness: 3 x 4 = 12 mm, so 120 mm still splits.
        let p = plan(rail, stile, &Options { double: true, ..Options::default() }).unwrap();
        assert_eq!((p.twins, p.tenon.len()), (2, 6));
    }

    #[test]
    fn through_and_bridle_run_the_whole_stile() {
        let (rail, stile) = cabinet(785.0);
        let through = plan(rail, stile, &Options { variant: Variant::Through, ..Options::default() }).unwrap();
        assert_eq!((through.length, through.mortise_depth), (35.0, 35.0));
        assert!((volume(&through.tenon) - 6.0 * 33.0 * 35.1).abs() < 1e-6);
        let bridle = plan(rail, stile, &Options { variant: Variant::Bridle, ..Options::default() }).unwrap();
        assert_eq!(bridle.width, 45.0);
        // The slot runs 0.5 mm past the open top of the stile.
        let slot = bridle.mortise[0];
        assert!((slot.corner[2] + slot.size[2] - 830.5).abs() < 1e-9, "{slot:?}");
    }

    #[test]
    fn a_rail_whose_shoulder_follows_a_sloping_stile_is_joined_on_the_face_it_enters() {
        // A splayed leg: the rail's box runs 11 mm into the stile's box, where the leg is cut away.
        let stile = bx([0.0, -173.0, 0.0], [20.0, 75.0, 400.0]);
        let rail = bx([0.0, -109.0, 300.0], [20.0, 218.0, 100.0]);
        let o = Options { thickness: Some(10.0), length: Some(34.0), shoulder: Some(20.0), ..Options::default() };
        let p = plan(rail, stile, &o).unwrap();
        let square = plan(bx([0.0, -98.0, 300.0], [20.0, 196.0, 100.0]), stile, &o).unwrap();
        // The same tenon and mortise as for a rail cut square at the stile's face.
        assert_eq!(format!("{:?}", p.tenon), format!("{:?}", square.tenon));
        assert_eq!(format!("{:?}", p.mortise), format!("{:?}", square.mortise));
        // A rail that runs most of the way through the stile is still refused.
        let through = plan(bx([0.0, -160.0, 300.0], [20.0, 260.0, 100.0]), stile, &o).unwrap_err();
        assert!(through.contains("does not lie on a face"), "{through}");
    }

    #[test]
    fn bad_joints_are_refused_with_a_reason() {
        let (rail, stile) = cabinet(400.0);
        let err = |o: Options| plan(rail, stile, &o).unwrap_err();
        assert!(err(Options { length: Some(34.0), ..Options::default() }).contains("come through"));
        assert!(err(Options { thickness: Some(18.0), ..Options::default() }).contains("less than the rail thickness"));
        assert!(err(Options { variant: Variant::Bridle, ..Options::default() }).contains("flush with the end"));
        assert!(err(Options { shoulder: Some(23.0), ..Options::default() }).contains("no tenon"));
        assert!(err(Options { thickness: Some(f64::NAN), ..Options::default() }).contains("positive"));
        // A rail 10 mm away from the stile.
        let apart = plan(bx([45.0, 0.0, 400.0], [360.0, 18.0, 45.0]), stile, &Options::default()).unwrap_err();
        assert!(apart.contains("does not lie on a face"), "{apart}");
        // A rail as thick as the stile: with its clearance, the mortise opens the stile's sides.
        let fat = plan(
            bx([35.0, 0.0, 400.0], [360.0, 35.0, 45.0]),
            stile,
            &Options { thickness: Some(34.9), clearance: Some(0.1), ..Options::default() },
        );
        assert!(fat.unwrap_err().contains("no cheek"));
    }

    /// The bedside leg of the course: a 20 x 75 x 400 box whose inner edge slopes from Y = -98 at
    /// the top to -143 at the floor, its outer edge from -150 to -173. The rail runs along Y.
    fn splayed_leg() -> (Aabb, Vec<Flat>) {
        let slope = |y_top: f64, y_floor: f64, out: f64| {
            // Along the edge: (0, y_top - y_floor, 400); square to it in YZ, pointing `out` on Y.
            let (dy, dz) = (y_top - y_floor, 400.0);
            let n = (dy * dy + dz * dz).sqrt();
            Flat { point: [10.0, y_floor, 0.0], normal: [0.0, out * dz / n, -out * dy / n] }
        };
        let faces = vec![
            slope(-98.0, -143.0, 1.0),
            slope(-150.0, -173.0, -1.0),
            Flat { point: [0.0, -120.0, 200.0], normal: [-1.0, 0.0, 0.0] },
            Flat { point: [20.0, -120.0, 200.0], normal: [1.0, 0.0, 0.0] },
            Flat { point: [10.0, -120.0, 400.0], normal: [0.0, 0.0, 1.0] },
            Flat { point: [10.0, -160.0, 0.0], normal: [0.0, 0.0, -1.0] },
        ];
        (bx([0.0, -173.0, 0.0], [20.0, 75.0, 400.0]), faces)
    }

    /// Y of the inner edge of the splayed leg at height `z`.
    fn inner(z: f64) -> f64 {
        -143.0 + 45.0 * z / 400.0
    }

    fn square_end(y: f64) -> Flat {
        Flat { point: [10.0, y, 350.0], normal: [0.0, -1.0, 0.0] }
    }

    fn sloped_options() -> Options {
        Options { thickness: Some(10.0), length: Some(34.0), shoulder: Some(20.0), ..Options::default() }
    }

    #[test]
    fn square_rail_end_on_a_splayed_leg_is_fitted() {
        let (stile, stile_faces) = splayed_leg();
        let rail = bx([0.0, -98.0, 300.0], [20.0, 196.0, 100.0]);
        let faces = Faces { rail: vec![square_end(-98.0)], stile: stile_faces };
        let p = plan_on(rail, stile, &faces, &sloped_options()).unwrap();
        assert!((p.slope - (45.0_f64 / 400.0).atan().to_degrees()).abs() < 1e-9);
        // The length is measured from the edge in the middle of the rail end, at Z = 350.
        let t = p.tenon[0];
        assert!((t.corner[1] - (inner(350.0) - 34.0)).abs() < 1e-9, "{t:?}");
        // The tenon starts a hair inside the rail at its upper corner, where the edge is nearest.
        assert!((t.corner[1] + t.size[1] - (inner(380.0) + 0.1)).abs() < 1e-9, "{t:?}");
        // The mortise opens before the edge all across, and is 34 + 2 deep from the middle.
        let m = p.mortise[0];
        assert!((m.corner[1] + m.size[1] - (inner(380.0) + 0.5)).abs() < 1e-9, "{m:?}");
        assert!((m.corner[1] - (inner(350.0) - 36.0)).abs() < 1e-9, "{m:?}");
        // The square end leaves a gap under the rail: the shoulder is fitted down to the edge.
        let fit = p.fit.expect("a fitted shoulder");
        assert!((fit.rail.min[1] - inner(300.0)).abs() < 1e-9 && fit.rail.max == rail.max, "{fit:?}");
        assert!(fit.block.corner[1] < inner(300.0) && fit.block.corner[1] + fit.block.size[1] > -98.0, "{fit:?}");
        assert_eq!((fit.block.corner[2], fit.block.size[2]), (300.0, 100.0));
    }

    #[test]
    fn rail_end_cut_to_the_slope_needs_no_fit() {
        let (stile, stile_faces) = splayed_leg();
        let rail = bx([0.0, inner(300.0), 300.0], [20.0, -2.0 * inner(300.0), 100.0]);
        // The end of the rail lies on the edge of the leg: the same plane, facing the other way.
        let mut end = stile_faces[0];
        end.normal = end.normal.map(|v| -v);
        let faces = Faces { rail: vec![end], stile: stile_faces };
        let p = plan_on(rail, stile, &faces, &sloped_options()).unwrap();
        assert!(p.fit.is_none());
        assert!((p.tenon[0].corner[1] - (inner(350.0) - 34.0)).abs() < 1e-9);
        // The boxes alone measure from Y = -98, the top of the edge: the tenon reached 6.4 mm less.
        let by_box = plan(rail, stile, &sloped_options()).unwrap();
        assert!((by_box.tenon[0].corner[1] - (-98.0 - 34.0)).abs() < 1e-9);
    }

    #[test]
    fn low_rail_on_a_splayed_leg() {
        let (stile, stile_faces) = splayed_leg();
        // A rail half way down, its square end on the edge at its upper corner.
        let rail = bx([0.0, inner(250.0), 150.0], [20.0, -2.0 * inner(250.0), 100.0]);
        let faces = Faces { rail: vec![square_end(inner(250.0))], stile: stile_faces };
        let p = plan_on(rail, stile, &faces, &sloped_options()).unwrap();
        assert!((p.tenon[0].corner[1] - (inner(200.0) - 34.0)).abs() < 1e-9);
        let fit = p.fit.expect("a fitted shoulder");
        assert!((fit.rail.min[1] - inner(150.0)).abs() < 1e-9);
    }

    #[test]
    fn through_tenon_refused_on_a_sloping_face() {
        let (stile, stile_faces) = splayed_leg();
        let rail = bx([0.0, -98.0, 300.0], [20.0, 196.0, 100.0]);
        let faces = Faces { rail: vec![square_end(-98.0)], stile: stile_faces };
        let o = Options { variant: Variant::Through, thickness: Some(10.0), ..Options::default() };
        assert!(plan_on(rail, stile, &faces, &o).unwrap_err().contains("slopes by 6.4 degrees"));
    }

    #[test]
    fn square_faces_change_nothing() {
        let (rail, stile) = cabinet(400.0);
        let faces = Faces {
            rail: vec![Flat { point: [35.0, 9.0, 420.0], normal: [-1.0, 0.0, 0.0] }],
            stile: vec![Flat { point: [35.0, 17.0, 400.0], normal: [1.0, 0.0, 0.0] }],
        };
        assert_eq!(plan_on(rail, stile, &faces, &Options::default()).unwrap(), plan(rail, stile, &Options::default()).unwrap());
    }
}
