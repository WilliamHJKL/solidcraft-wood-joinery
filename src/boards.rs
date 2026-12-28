//! What the joints share: how two axis-aligned boards touch, and how a cut is opened.

use crate::joint::{Aabb, Block};

pub const FIT: f64 = 1e-6;
/// Two faces this close are in contact.
pub const TOUCH: f64 = 1e-2;
/// How far a cutting block runs past a face it opens, so no skin is left there.
pub const OVERCUT: f64 = 0.5;
/// How far apart, in mm, two boards may lie for a joint to bring them together by itself;
/// farther, only Align does.
pub const FARTHEST: f64 = 100.0;

/// SolidCraft stops a plugin call after 30 s, or at its 256th command. Each joint with a count
/// has a `MAX` that stays well inside both on a Raspberry Pi 5: a count given above it is
/// refused, and a count worked out from the length is cut down to it.
pub fn too_many(count: u32, max: u32, what: &str) -> String {
    format!("{count} {what} are more than the {max} one call can make before SolidCraft stops it; give {max} or fewer")
}

/// Where a row of dowels, screws or biscuits starts and ends along the contact, and how far apart
/// they may be. With every length empty, the row is spread evenly over the contact, half a pitch at
/// each end, as `count` alone has always done.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spacing {
    /// From the front edge to the centre of the first fastener. The front edge is the end of the
    /// contact at its smallest X, Y or Z.
    pub front: Option<f64>,
    /// From the back edge, the other end, to the centre of the last one.
    pub back: Option<f64>,
    /// The most there may be between two centres. Not with a count.
    pub max_pitch: Option<f64>,
    /// A fixed step instead, as the 32 mm system bores: the first at `front`, then one every step,
    /// none nearer the back edge than `back`. Nothing is spread. It is counted on the board bored in
    /// its face (see `Overrun`), so that every row in one cabinet side falls on one grid.
    pub step: Option<f64>,
    /// Takes the front edge at the largest X, Y or Z instead.
    pub flip: bool,
}

/// How far the board bored in its face reaches past the contact, at its low and high ends: 6 mm at
/// the front of a side, when the shelf is set back 6 mm. Zero at both when neither board, or both,
/// have their face there: the contact then counts alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Overrun {
    pub low: f64,
    pub high: f64,
}

impl Overrun {
    /// For a row along the axis `l` of the contact `c`.
    pub fn of(c: &Contact, first: &Aabb, second: &Aabb, l: usize) -> Self {
        let face = match (thinnest(first) == c.axis, thinnest(second) == c.axis) {
            (true, false) => first,
            (false, true) => second,
            _ => return Self::default(),
        };
        Self { low: c.lo[l] - face.min[l], high: face.max[l] - c.hi[l] }
    }
}

/// The most a max pitch or a fixed step may be, in mm. Under 32 inches, so that the usual steps of the
/// 32 mm system (32, 64, 96...) are refused when they were read in inches.
pub const WIDEST_PITCH: f64 = 800.0;

/// What a kind of fastener asks of its row.
pub struct Row {
    /// Their name, for the messages.
    pub what: &'static str,
    /// The pitch aimed for when neither a count nor a max pitch is given.
    pub every: f64,
    /// The least from an end of the contact to a centre, and between two centres.
    pub edge: f64,
    pub apart: f64,
    /// The most one call makes: see `too_many`.
    pub max: u32,
}

impl Spacing {
    /// The centres along a contact `long` mm long, from its low end, front to back or, with `flip`,
    /// the same row seen from the other end. `None` when every length is empty: `count` alone then
    /// decides, as before these fields.
    pub fn centres(&self, long: f64, count: Option<u32>, row: &Row, over: Overrun) -> Result<Option<Vec<f64>>, String> {
        let what = row.what;
        let front = self.front.map(|v| positive("front_distance", v)).transpose()?;
        let back = self.back.map(|v| positive("back_distance", v)).transpose()?;
        let max_pitch = self.max_pitch.map(|v| positive("max_pitch", v)).transpose()?;
        if count == Some(0) {
            return Err("count must be at least 1".into());
        }
        if let Some(step) = self.step {
            let step = positive("step", step)?;
            if max_pitch.is_some() {
                return Err("give step or max_pitch, not both".into());
            }
            let Some(front) = front else {
                return Err("a fixed step starts from the front edge: give front_distance too".into());
            };
            let ahead = if self.flip { over.high } else { over.low };
            let centres = stepped(long, count, row, front - ahead, back.unwrap_or(front), step)?;
            return Ok(Some(self.turned(long, centres)));
        }
        if count.is_some() && max_pitch.is_some() {
            return Err("give count or max_pitch, not both".into());
        }
        // As few as keep the pitch, a hair of rounding error aside.
        let spaces = |length: f64, pitch: f64| (length / pitch - FIT).ceil().max(0.0);
        let fits = |k: f64| if k > f64::from(row.max) { Err(too_many(k.min(f64::from(u32::MAX)) as u32, row.max, what)) } else { Ok(k) };
        let (first, last) = match (front, back, max_pitch) {
            (None, None, None) => return Ok(None),
            // No distances: half a pitch at each end, as with a count.
            (None, None, Some(pitch)) => {
                let k = fits(spaces(long, pitch).max(1.0))?;
                (0.5 * long / k, long - 0.5 * long / k)
            }
            // One distance only: the same at the other end.
            (front, back, _) => {
                let (f, b) = (front.or(back).unwrap_or(0.0), back.or(front).unwrap_or(0.0));
                (f, long - b)
            }
        };
        let near = first.min(long - last);
        if near < row.edge - FIT {
            return Err(format!("{what} {near:.3} mm from an edge are too near it: {:.3} mm at least", row.edge));
        }
        let span = last - first;
        let no_room = || Err(format!("the distances from the edges do not fit in {long:.3} mm, where the boards touch"));
        let centres = if count == Some(1) && (front.is_none() || back.is_none()) {
            // One alone goes at the one distance given.
            let at = if front.is_some() { first } else { last };
            if at < row.edge - FIT || at > long - row.edge + FIT {
                return no_room();
            }
            vec![at]
        } else {
            if span < -FIT {
                return no_room();
            }
            if count == Some(1) && span > FIT {
                return Err("one alone cannot keep both distances from the edges; give one of them".into());
            }
            let between = match count {
                Some(k) => f64::from(k) - 1.0,
                None => fits(spaces(span, max_pitch.unwrap_or(row.every)) + 1.0)? - 1.0,
            };
            if count.is_some() {
                fits(between + 1.0)?;
            }
            // The two distances meet: one fastener does for both.
            if between == 0.0 || (count.is_none() && span <= FIT) {
                vec![0.5 * (first + last)]
            } else {
                let pitch = span / between;
                if pitch < row.apart - FIT {
                    return Err(format!("{what} would be {pitch:.3} mm apart, {:.3} mm at least; give fewer, or smaller distances from the edges", row.apart));
                }
                (0..=between as u32).map(|i| first + pitch * f64::from(i)).collect()
            }
        };
        Ok(Some(self.turned(long, centres)))
    }

    /// The same row seen from the other end, with `flip`.
    fn turned(&self, long: f64, centres: Vec<f64>) -> Vec<f64> {
        if self.flip { centres.iter().rev().map(|at| long - at).collect() } else { centres }
    }
}

/// The places of a fixed step along a contact `long` mm long: `start`, then every `step`, those
/// before the contact or too near its front edge left out, up to `back` from its back edge.
fn stepped(long: f64, count: Option<u32>, row: &Row, start: f64, back: f64, step: f64) -> Result<Vec<f64>, String> {
    let what = row.what;
    if back < row.edge - FIT {
        return Err(format!("{what} {back:.3} mm from an edge are too near it: {:.3} mm at least", row.edge));
    }
    if step < row.apart - FIT {
        return Err(format!("{what} would be {step:.3} mm apart, {:.3} mm at least; give a longer step", row.apart));
    }
    let skipped = ((row.edge - start) / step - FIT).ceil().max(0.0);
    let first = start + skipped * step;
    let fit = (((long - back - first) / step + FIT).floor() + 1.0).max(0.0);
    if fit < 1.0 {
        return Err(format!("no place of the fixed step falls in the {long:.3} mm where the boards touch, between the distances from the edges"));
    }
    let wanted = count.map_or(fit, f64::from);
    if wanted > fit + FIT {
        return Err(format!("only {fit:.0} of the {wanted:.0} {what} fit at this step before the back edge; give fewer, or a shorter step"));
    }
    if wanted > f64::from(row.max) {
        return Err(too_many(wanted.min(f64::from(u32::MAX)) as u32, row.max, what));
    }
    Ok((0..wanted as u32).map(|i| first + step * f64::from(i)).collect())
}

/// Each first board with each second board it touches, by index, in the order given. `same` tells
/// that a first and a second board are one body, and `twin` that two pairs join the same two bodies
/// the other way round (both boards are in both lists): the first of the two is kept.
pub fn pairs(
    firsts: &[Aabb],
    seconds: &[Aabb],
    same: impl Fn(usize, usize) -> bool,
    twin: impl Fn(usize, usize, usize, usize) -> bool,
) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (a, first) in firsts.iter().enumerate() {
        for (b, second) in seconds.iter().enumerate() {
            if !same(a, b) && contact(first, second).is_some() && !out.iter().any(|&(c, d)| twin(a, b, c, d)) {
                out.push((a, b));
            }
        }
    }
    out
}

/// The axis along which a board is longest, or `None` when two of its sides are about equal (a
/// square panel has no length).
pub fn long_axis(b: &Aabb) -> Option<usize> {
    let mut axes = [0, 1, 2];
    axes.sort_by(|&x, &y| b.size(y).total_cmp(&b.size(x)));
    (b.size(axes[0]) > b.size(axes[1]) + FIT).then_some(axes[0])
}

/// The two sides of a contact, `(across, other)`, for joints whose sockets go right through the
/// second board (box joints, dovetails). A socket runs through that board along the contact's
/// axis and spans the whole contact along `other`: it must not span the board there too, or it
/// would cut the board in two. In a drawer corner `across` is the height; with the boards lying
/// flat, end against edge, it is their thickness. Of two sides that would do, the longer.
pub fn across(c: &Contact, second: &Aabb) -> (usize, usize) {
    let (p, q) = ((c.axis + 1) % 3, (c.axis + 2) % 3);
    let longer = if c.hi[p] - c.lo[p] >= c.hi[q] - c.lo[q] { [(p, q), (q, p)] } else { [(q, p), (p, q)] };
    longer.into_iter().find(|&(_, m)| c.hi[m] - c.lo[m] < second.size(m) - FIT).unwrap_or(longer[0])
}

/// The axis along which a board is thinnest: its thickness.
pub fn thinnest(b: &Aabb) -> usize {
    (0..3).min_by(|&x, &y| b.size(x).total_cmp(&b.size(y))).unwrap_or(0)
}

/// `v`, when it is a positive length; `name` says which one is not.
pub fn positive(name: &str, v: f64) -> Result<f64, String> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(format!("{name} must be a positive length"))
    }
}

/// `v`, when it is zero or a positive length.
pub fn not_negative(name: &str, v: f64) -> Result<f64, String> {
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(format!("{name} must be zero or a positive length"))
    }
}

pub fn measurable(b: &Aabb) -> Result<(), String> {
    for a in 0..3 {
        if !(b.min[a].is_finite() && b.max[a].is_finite() && b.size(a) > FIT) {
            return Err("a body has no measurable size".into());
        }
    }
    Ok(())
}

/// Where a face of the first board lies on a face of the second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// The axis square to the two faces.
    pub axis: usize,
    /// +1 when the second board is on the high side of the first, -1 otherwise.
    pub dir: f64,
    /// The rectangle the two faces share. On `axis`, both bounds are the contact plane.
    pub lo: [f64; 3],
    pub hi: [f64; 3],
}

impl Contact {
    pub fn plane(&self) -> f64 {
        self.lo[self.axis]
    }
}

/// The largest rectangle where `a` and `b` touch, if they do.
///
/// Two boards already joined by tenons, fingers or tails no longer touch by their boxes: the
/// box of the first reaches into the second. They are then read as touching on the face of the
/// second that the first enters.
pub fn contact(a: &Aabb, b: &Aabb) -> Option<Contact> {
    touching(a, b).or_else(|| entering(a, b))
}

/// Where `a` enters `b` through one of its faces without coming out of the other side.
fn entering(a: &Aabb, b: &Aabb) -> Option<Contact> {
    let mut best: Option<(f64, Contact)> = None;
    for n in 0..3 {
        // From the low side: `a` starts outside `b` and ends inside it. Or the same from the high side.
        let (dir, plane, depth) = if a.min[n] < b.min[n] - FIT && a.max[n] > b.min[n] + TOUCH && a.max[n] <= b.max[n] + FIT {
            (1.0, b.min[n], a.max[n] - b.min[n])
        } else if a.max[n] > b.max[n] + FIT && a.min[n] < b.max[n] - TOUCH && a.min[n] >= b.min[n] - FIT {
            (-1.0, b.max[n], b.max[n] - a.min[n])
        } else {
            continue;
        };
        let mut lo = [plane; 3];
        let mut hi = [plane; 3];
        let mut shared = true;
        for x in [(n + 1) % 3, (n + 2) % 3] {
            lo[x] = a.min[x].max(b.min[x]);
            hi[x] = a.max[x].min(b.max[x]);
            shared &= hi[x] - lo[x] > FIT;
        }
        // Of several faces, the one `a` enters least is the joint.
        if shared && best.is_none_or(|(least, _)| depth < least) {
            best = Some((depth, Contact { axis: n, dir, lo, hi }));
        }
    }
    best.map(|(_, c)| c)
}

fn touching(a: &Aabb, b: &Aabb) -> Option<Contact> {
    let mut best: Option<(f64, Contact)> = None;
    for n in 0..3 {
        let (dir, plane) = if (a.max[n] - b.min[n]).abs() <= TOUCH {
            (1.0, b.min[n])
        } else if (a.min[n] - b.max[n]).abs() <= TOUCH {
            (-1.0, b.max[n])
        } else {
            continue;
        };
        let mut lo = [plane; 3];
        let mut hi = [plane; 3];
        let mut area = 1.0;
        for x in [(n + 1) % 3, (n + 2) % 3] {
            lo[x] = a.min[x].max(b.min[x]);
            hi[x] = a.max[x].min(b.max[x]);
            area *= (hi[x] - lo[x]).max(0.0);
            if hi[x] - lo[x] <= FIT {
                area = 0.0;
            }
        }
        if area > 0.0 && best.is_none_or(|(most, _)| area > most) {
            best = Some((area, Contact { axis: n, dir, lo, hi }));
        }
    }
    best.map(|(_, c)| c)
}

/// How far to slide `first` along `axis` so that `second` covers it there, or it covers `second`.
/// Zero when that is already so: a board that is in place does not move.
fn cover(first: &Aabb, second: &Aabb, axis: usize) -> f64 {
    let low = second.min[axis] - first.min[axis];
    let high = second.max[axis] - first.max[axis];
    // `low` and `high` have opposite signs, or one is zero, when one board covers the other.
    if low * high <= 0.0 {
        0.0
    } else if low.abs() < high.abs() {
        low
    } else {
        high
    }
}

/// How far to move `first` so that it lies against `second`, face on face.
///
/// It moves along its length when there is a gap that way, otherwise across the widest gap.
/// Boards that run into each other part along the axis where they overlap least. On the two other axes it moves only as far as it must
/// to land on `second`.
pub fn align_end(first: &Aabb, second: &Aabb) -> Result<[f64; 3], String> {
    measurable(first)?;
    measurable(second)?;
    let gap = |a: usize| (second.min[a] - first.max[a]).max(first.min[a] - second.max[a]);
    let by = |a: usize, b: usize, f: &dyn Fn(usize) -> f64| f(a).total_cmp(&f(b));
    let length = (0..3).max_by(|&a, &b| by(a, b, &|x| first.size(x))).unwrap_or(0);
    let widest = (0..3).max_by(|&a, &b| by(a, b, &gap)).unwrap_or(0);
    // Boards that run into each other part along the axis where they overlap least.
    let n = if gap(length) > TOUCH { length } else { widest };
    let mut shift = [0.0; 3];
    for (a, s) in shift.iter_mut().enumerate() {
        *s = if a != n {
            cover(first, second, a)
        } else if first.min[a] + first.max[a] >= second.min[a] + second.max[a] {
            second.max[a] - first.min[a]
        } else {
            second.min[a] - first.max[a]
        };
    }
    Ok(shift)
}

/// How a fastener of `length` is shared between two boards `first_depth` and `second_depth`
/// thick along it: half in each, unless a board is too thin. 3 mm of wood and the glue relief
/// stay under each hole. `Err` gives the longest fastener that fits.
pub fn share(length: f64, relief: f64, first_depth: f64, second_depth: f64) -> Result<(f64, f64), f64> {
    let most_first = first_depth - 3.0 - relief;
    let most_second = second_depth - 3.0 - relief;
    let mut in_first = (0.5 * length).min(most_first);
    let mut in_second = length - in_first;
    if in_second > most_second {
        in_second = most_second;
        in_first = length - in_second;
    }
    if in_first > most_first + FIT || in_first <= FIT || in_second <= FIT {
        return Err((most_first + most_second).max(0.0));
    }
    Ok((in_first, in_second))
}

/// The block that removes `lo..hi` from `target`. It runs past every face of the target that the
/// region reaches, so the cut is open there.
pub fn cut_block(target: &Aabb, lo: [f64; 3], hi: [f64; 3]) -> Block {
    let mut corner = [0.0; 3];
    let mut size = [0.0; 3];
    for a in 0..3 {
        let l = if lo[a] <= target.min[a] + FIT { lo[a] - OVERCUT } else { lo[a] };
        let h = if hi[a] >= target.max[a] - FIT { hi[a] + OVERCUT } else { hi[a] };
        corner[a] = l;
        size[a] = h - l;
    }
    Block { corner, size }
}

/// The wood the boards are made of, when it changes a default: a dovetail's slope, a screw's
/// pilot hole. `Any` keeps the defaults of earlier versions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wood {
    #[default]
    Any,
    Soft,
    Hard,
}

impl Wood {
    pub fn parse(text: &str) -> Option<Wood> {
        match text {
            "" | "any" => Some(Wood::Any),
            "softwood" => Some(Wood::Soft),
            "hardwood" => Some(Wood::Hard),
            _ => None,
        }
    }
}

/// A board whose flat faces lie square to X, Y or Z over less than this share of their area is
/// turned: its bounding box is not the board, and no joint can be planned from it.
pub const SQUARE_ENOUGH: f64 = 0.5;

/// The share of the area of a board's flat faces, each given by its normal and its area, that
/// lies square to X, Y or Z. A board lying along the axes is near 1, even with miters, a splay
/// or dovetails cut in it; a board turned by an angle is near 0.
pub fn square_share(faces: &[([f64; 3], f64)]) -> f64 {
    let total: f64 = faces.iter().map(|(_, area)| area.max(0.0)).sum();
    if total <= FIT {
        return 1.0;
    }
    let square: f64 = faces.iter().filter(|(n, _)| n.iter().any(|c| c.abs() >= 1.0 - 1e-6)).map(|(_, area)| area.max(0.0)).sum();
    square / total
}

/// The board inside `b`, its box, read from its flat faces, each given by a point on it, its
/// outward normal and its area: on each of the six sides, the plane of the largest face looking
/// that way. Pins, dowels or a tenon that are part of the body and stick out of a face no longer
/// count as the board: the end of an 8 mm pin is 50 mm2, the face it comes out of far more. A side
/// with no face looking that way, or whose largest face is already on the box, is left as it is.
pub fn trimmed(b: &Aabb, faces: &[([f64; 3], [f64; 3], f64)]) -> Aabb {
    let mut out = *b;
    for n in 0..3 {
        for dir in [-1.0, 1.0] {
            let largest = faces
                .iter()
                .filter(|(_, normal, _)| normal[n] * dir >= 1.0 - 1e-6)
                .max_by(|x, y| x.2.total_cmp(&y.2));
            let Some((point, _, _)) = largest else { continue };
            let at = point[n];
            if dir > 0.0 && at < out.max[n] - TOUCH && at > out.min[n] + TOUCH {
                out.max[n] = at;
            } else if dir < 0.0 && at > out.min[n] + TOUCH && at < out.max[n] - TOUCH {
                out.min[n] = at;
            }
        }
    }
    out
}

/// Whether all that sticks out of the board `trimmed` found in `raw` is round pins: every flat
/// face out of it is the end of a pin, a disc of one of the `radii`. A tenon, a finger or a tail
/// has flat cheeks out of the board, and is not.
pub fn only_pins(raw: &Aabb, trimmed: &Aabb, faces: &[([f64; 3], [f64; 3], f64)], radii: &[f64]) -> bool {
    if raw == trimmed {
        return false;
    }
    let out = |p: &[f64; 3]| (0..3).any(|k| p[k] < trimmed.min[k] - TOUCH || p[k] > trimmed.max[k] + TOUCH);
    let disc = |area: f64| radii.iter().any(|r| (std::f64::consts::PI * r * r - area).abs() <= 0.02 * area);
    faces.iter().filter(|(p, _, _)| out(p)).all(|(_, _, area)| disc(*area))
}

#[cfg(test)]
pub fn bx(min: [f64; 3], size: [f64; 3]) -> Aabb {
    Aabb { min, max: [min[0] + size[0], min[1] + size[1], min[2] + size[2]] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_sticking_out_of_a_board_are_not_the_board() {
        // A 300 x 250 x 18 shelf at X = 18, with two 8 mm pins reaching 15 mm out of its end, to X = 3.
        let raw = bx([3.0, 0.0, 200.0], [315.0, 250.0, 18.0]);
        let pin = std::f64::consts::PI * 16.0;
        let faces = [
            ([18.0, 100.0, 209.0], [-1.0, 0.0, 0.0], 250.0 * 18.0 - 2.0 * pin),
            ([3.0, 30.0, 209.0], [-1.0, 0.0, 0.0], pin),
            ([3.0, 220.0, 209.0], [-1.0, 0.0, 0.0], pin),
            ([318.0, 100.0, 209.0], [1.0, 0.0, 0.0], 250.0 * 18.0),
            ([100.0, 100.0, 218.0], [0.0, 0.0, 1.0], 300.0 * 250.0),
            ([100.0, 100.0, 200.0], [0.0, 0.0, -1.0], 300.0 * 250.0),
        ];
        assert_eq!(trimmed(&raw, &faces), bx([18.0, 0.0, 200.0], [300.0, 250.0, 18.0]));
        // A plain board, or one whose faces are not known, keeps its box.
        assert_eq!(trimmed(&raw, &faces[3..]), raw);
        assert_eq!(trimmed(&raw, &[]), raw);
    }

    #[test]
    fn pins_are_told_from_a_tenon() {
        let raw = bx([3.0, 0.0, 200.0], [315.0, 250.0, 18.0]);
        let board = bx([18.0, 0.0, 200.0], [300.0, 250.0, 18.0]);
        let pin_end = ([3.0, 30.0, 209.0], [-1.0, 0.0, 0.0], std::f64::consts::PI * 16.0);
        let inside = ([100.0, 100.0, 218.0], [0.0, 0.0, 1.0], 75000.0);
        assert!(only_pins(&raw, &board, &[pin_end, inside], &[4.0]));
        // A tenon's cheek and end are flat faces out of the board, and no disc.
        let cheek = ([10.0, 125.0, 212.0], [0.0, 0.0, 1.0], 15.0 * 200.0);
        assert!(!only_pins(&raw, &board, &[pin_end, cheek], &[4.0]));
        assert!(!only_pins(&raw, &board, &[pin_end], &[]));
        // Nothing sticks out: not pins.
        assert!(!only_pins(&board, &board, &[inside], &[4.0]));
    }

    const DOWELS: Row = Row { what: "dowels", every: 96.0, edge: 8.0, apart: 16.0, max: 30 };

    fn row(long: f64, count: Option<u32>, front: Option<f64>, back: Option<f64>, max_pitch: Option<f64>) -> Result<Option<Vec<f64>>, String> {
        Spacing { front, back, max_pitch, ..Spacing::default() }.centres(long, count, &DOWELS, Overrun::default())
    }

    #[test]
    fn empty_distances_leave_the_row_to_the_count() {
        assert_eq!(row(300.0, None, None, None, None), Ok(None));
        assert_eq!(row(300.0, Some(4), None, None, None), Ok(None));
        // The side of the front edge alone changes nothing.
        assert_eq!(Spacing { flip: true, ..Spacing::default() }.centres(300.0, Some(4), &DOWELS, Overrun::default()), Ok(None));
    }

    #[test]
    fn a_row_starts_and_ends_at_its_distances_and_keeps_the_max_pitch() {
        // 580 long, 37 from the front, 35 from the back: 508 between, six spaces of 84.667.
        let at = row(580.0, None, Some(37.0), Some(35.0), Some(96.0)).unwrap().unwrap();
        assert_eq!(at.len(), 7);
        assert!((at[0] - 37.0).abs() < 1e-9 && (at[6] - 545.0).abs() < 1e-9 && (at[1] - at[0] - 508.0 / 6.0).abs() < 1e-9);
        // Exactly five spaces of 96: no sixth for a rounding error.
        assert_eq!(row(554.0, None, Some(37.0), None, Some(96.0)).unwrap().unwrap().len(), 6);
        // A count sets the pitch, and neither takes the usual one (96 mm for dowels).
        assert_eq!(row(300.0, Some(3), Some(50.0), Some(50.0), None), Ok(Some(vec![50.0, 150.0, 250.0])));
        assert_eq!(row(300.0, None, Some(54.0), Some(54.0), None), Ok(Some(vec![54.0, 150.0, 246.0])));
        // A max pitch alone: half a pitch at each end, as a count spreads them.
        assert_eq!(row(300.0, None, None, None, Some(100.0)), Ok(Some(vec![50.0, 150.0, 250.0])));
    }

    #[test]
    fn a_distance_left_empty_is_the_other_one() {
        assert_eq!(row(300.0, Some(2), Some(40.0), None, None), Ok(Some(vec![40.0, 260.0])));
        assert_eq!(row(300.0, Some(2), None, Some(40.0), None), Ok(Some(vec![40.0, 260.0])));
        // One alone goes at the distance given, from the edge it is given for.
        assert_eq!(row(300.0, Some(1), Some(40.0), None, None), Ok(Some(vec![40.0])));
        assert_eq!(row(300.0, Some(1), None, Some(40.0), None), Ok(Some(vec![260.0])));
        // The two distances meet.
        assert_eq!(row(80.0, None, Some(40.0), Some(40.0), Some(96.0)), Ok(Some(vec![40.0])));
    }

    #[test]
    fn the_front_edge_may_be_the_far_one() {
        let s = Spacing { front: Some(40.0), back: Some(60.0), flip: true, ..Spacing::default() };
        assert_eq!(s.centres(300.0, Some(3), &DOWELS, Overrun::default()), Ok(Some(vec![60.0, 160.0, 260.0])));
    }

    #[test]
    fn a_fixed_step_stays_on_its_grid_and_stops_before_the_back() {
        let grid = Spacing { front: Some(37.0), back: Some(32.0), step: Some(96.0), ..Spacing::default() };
        let at = |s: Spacing, long: f64, count: Option<u32>, over: Overrun| s.centres(long, count, &DOWELS, over).map(Option::unwrap);
        let none = Overrun::default();
        // A 23 1/2 in side: 37 + 96 n, the last 80 mm from the back, never spread to 32.
        assert_eq!(at(grid, 596.9, None, none), Ok(vec![37.0, 133.0, 229.0, 325.0, 421.0, 517.0]));
        // A place just at the back distance is kept, a hair past it is not.
        assert_eq!(at(grid, 165.0, None, none), Ok(vec![37.0, 133.0]));
        assert_eq!(at(grid, 164.9, None, none), Ok(vec![37.0]));
        // A number takes the first ones.
        assert_eq!(at(grid, 596.9, Some(3), none), Ok(vec![37.0, 133.0, 229.0]));
        // The back distance left empty is that of the front.
        assert_eq!(at(Spacing { back: None, ..grid }, 169.0, None, none), Ok(vec![37.0]));
        // A shelf set back 7 mm in the side: 30 mm from its own front, 37 from the side's.
        assert_eq!(at(grid, 300.0, None, Overrun { low: 7.0, high: 0.0 }), Ok(vec![30.0, 126.0, 222.0]));
        // Set back 32 mm, the first place would be 5 mm from its front: left out, the grid kept.
        assert_eq!(at(grid, 300.0, None, Overrun { low: 32.0, high: 0.0 }), Ok(vec![101.0, 197.0]));
        // From the far end, over that end's own overrun.
        assert_eq!(at(Spacing { flip: true, ..grid }, 300.0, None, Overrun { low: 50.0, high: 7.0 }), Ok(vec![78.0, 174.0, 270.0]));

        let err = |s: Spacing, long: f64, count: Option<u32>| at(s, long, count, none).unwrap_err();
        assert!(err(Spacing { front: None, ..grid }, 300.0, None).contains("front_distance too"));
        assert!(err(Spacing { max_pitch: Some(96.0), ..grid }, 300.0, None).contains("not both"));
        assert!(err(grid, 300.0, Some(4)).contains("only 3 of the 4"));
        assert!(err(grid, 60.0, None).contains("no place"));
        assert!(err(Spacing { step: Some(10.0), ..grid }, 300.0, None).contains("longer step"));
        assert!(err(Spacing { back: Some(3.0), ..grid }, 300.0, None).contains("too near"));
        assert!(err(Spacing { step: Some(0.0), ..grid }, 300.0, None).contains("positive"));
        assert!(err(grid, 6000.0, None).contains("or fewer"));
    }

    #[test]
    fn the_grid_is_that_of_the_board_bored_in_its_face() {
        let side = bx([0.0, 0.0, 0.0], [18.0, 580.0, 700.0]);
        let shelf = bx([18.0, 7.0, 300.0], [564.0, 560.0, 18.0]);
        let c = contact(&side, &shelf).unwrap();
        assert_eq!(Overrun::of(&c, &side, &shelf, 1), Overrun { low: 7.0, high: 13.0 });
        let c = contact(&shelf, &side).unwrap();
        assert_eq!(Overrun::of(&c, &shelf, &side, 1), Overrun { low: 7.0, high: 13.0 });
        // Face on face: neither is the side, so the contact counts alone.
        let doubler = bx([18.0, 7.0, 0.0], [18.0, 560.0, 700.0]);
        let c = contact(&side, &doubler).unwrap();
        assert_eq!(Overrun::of(&c, &side, &doubler, 1), Overrun::default());
    }

    #[test]
    fn distances_that_cannot_be_kept_are_refused() {
        let err = |r: Result<Option<Vec<f64>>, String>| r.unwrap_err();
        assert!(err(row(300.0, Some(3), None, None, Some(96.0))).contains("not both"));
        assert!(err(row(300.0, Some(1), Some(40.0), Some(40.0), None)).contains("one alone"));
        assert!(err(row(300.0, None, Some(5.0), None, None)).contains("too near"));
        assert!(err(row(300.0, None, Some(200.0), Some(150.0), None)).contains("do not fit"));
        assert!(err(row(300.0, Some(1), Some(400.0), None, None)).contains("do not fit"));
        assert!(err(row(90.0, None, Some(40.0), Some(40.0), None)).contains("apart"));
        assert!(err(row(300.0, None, Some(-1.0), None, None)).contains("positive"));
        assert!(err(row(300.0, None, None, None, Some(0.0))).contains("positive"));
        // Over the most one call makes: refused, not cut down, for the pitch would not be kept.
        assert!(err(row(6000.0, None, Some(40.0), None, Some(96.0))).contains("or fewer"));
    }

    #[test]
    fn pairs_are_the_boards_that_touch_each_once() {
        let left = bx([0.0, 0.0, 0.0], [18.0, 580.0, 700.0]);
        let right = bx([582.0, 0.0, 0.0], [18.0, 580.0, 700.0]);
        let bottom = bx([18.0, 0.0, 0.0], [564.0, 580.0, 18.0]);
        let loose = bx([18.0, 0.0, 900.0], [564.0, 580.0, 18.0]);
        let never = |_: usize, _: usize, _: usize, _: usize| false;
        assert_eq!(pairs(&[bottom, loose], &[left, right], |_, _| false, never), [(0, 0), (0, 1)]);
        // All the boards in both lists: a board is no pair with itself, and each pair comes once.
        let all = [left, right, bottom];
        assert_eq!(pairs(&all, &all, |a, b| a == b, |a, b, c, d| a == d && b == c), [(0, 2), (1, 2)]);
    }

    #[test]
    fn a_board_turned_by_an_angle_is_told_from_one_along_the_axes() {
        let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
        // 18 x 300 x 500, turned 30 degrees about Z: only its two 18 x 300 ends stay square.
        let turned = [([0.0, 0.0, 1.0], 5400.0), ([0.0, 0.0, -1.0], 5400.0), ([-c, -s, 0.0], 150000.0), ([c, s, 0.0], 150000.0), ([-s, c, 0.0], 9000.0), ([s, -c, 0.0], 9000.0)];
        assert!(square_share(&turned) < 0.05);
        // A frame rail mitered at both ends: the miters are a small part of it.
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let mitered = [([0.0, 0.0, 1.0], 18000.0), ([0.0, 0.0, -1.0], 18000.0), ([0.0, 1.0, 0.0], 8100.0), ([0.0, -1.0, 0.0], 8100.0), ([h, h, 0.0], 1145.0), ([-h, h, 0.0], 1145.0)];
        assert!(square_share(&mitered) > 0.9);
        assert!(square_share(&[]) >= SQUARE_ENOUGH);
    }

    #[test]
    fn boards_joined_by_fingers_still_have_a_contact() {
        // A drawer side whose fingers go through the 18 mm front: its box starts at X = 0.
        let side = bx([0.0, 0.0, 0.0], [318.0, 18.0, 100.0]);
        let front = bx([0.0, 0.0, 0.0], [18.0, 300.0, 100.0]);
        let c = contact(&side, &front).unwrap();
        // They are read as touching on the inner face of the front, X = 18.
        assert_eq!((c.axis, c.dir, c.plane()), (0, -1.0, 18.0));
        assert_eq!((c.lo[1], c.hi[1], c.lo[2], c.hi[2]), (0.0, 18.0, 0.0, 100.0));
        // Two boards that cross, as for a half lap, do not: each comes out of the other.
        let x = bx([0.0, 0.0, 0.0], [300.0, 45.0, 18.0]);
        let y = bx([100.0, -100.0, 0.0], [45.0, 300.0, 18.0]);
        assert!(contact(&x, &y).is_none());
    }

    #[test]
    fn align_end_closes_the_gap_and_keeps_what_is_in_place() {
        let stile = bx([0.0, 0.0, 0.0], [35.0, 35.0, 830.0]);
        // In place already: nothing moves, the rail stays where it is on the stile.
        let rail = bx([35.0, 10.0, 400.0], [360.0, 18.0, 45.0]);
        assert_eq!(align_end(&rail, &stile).unwrap(), [0.0; 3]);
        // 10 mm away and hanging 5 mm off the front of the stile.
        let loose = bx([45.0, -5.0, 400.0], [360.0, 18.0, 45.0]);
        assert_eq!(align_end(&loose, &stile).unwrap(), [-10.0, 5.0, 0.0]);
        // On the other side, run 4 mm into the stile.
        let into = bx([-356.0, 0.0, 400.0], [360.0, 18.0, 45.0]);
        assert_eq!(align_end(&into, &stile).unwrap(), [-4.0, 0.0, 0.0]);
    }

    #[test]
    fn align_end_does_not_take_the_longest_side_for_the_length() {
        // A shelf deeper (400) than it is long (300), run 6 mm into an upright panel.
        let shelf = bx([12.0, 0.0, 200.0], [300.0, 400.0, 18.0]);
        let upright = bx([0.0, 0.0, 0.0], [18.0, 400.0, 600.0]);
        assert_eq!(align_end(&shelf, &upright).unwrap(), [6.0, 0.0, 0.0]);
    }

    #[test]
    fn align_end_joins_two_boards_edge_to_edge() {
        // Two boards of a panel, 20 mm apart across their width, one 30 mm further along.
        let a = bx([30.0, 120.0, 0.0], [600.0, 100.0, 18.0]);
        let b = bx([0.0, 0.0, 0.0], [600.0, 100.0, 18.0]);
        assert_eq!(align_end(&a, &b).unwrap(), [-30.0, -20.0, 0.0]);
    }
}
