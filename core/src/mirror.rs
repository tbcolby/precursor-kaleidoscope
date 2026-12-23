//! Kaleidoscope maths. Seed segments are drawn inside half a sector (between
//! the mirror axis at angle 0 and the next axis half a sector away); the
//! dihedral group of order `2 * folds` then fills the circle: `folds`
//! rotations, each also applied to the mirror image across the x axis.
//!
//! The old version drew seeds across a fixed 45 degrees whatever the fold
//! count, truncated the sector width (a visible seam for 7, 9, 11, 13 folds),
//! and used a sine that was 0 at 0 and 90 degrees, collapsing most segments to
//! the centre. Angles now come from `fixed::step_angle`, which has no seam.

use precursor_appkit_core::entropy::{below, SimRng};
use precursor_appkit_core::fixed::{isqrt, polar, rotate, step_angle, TURN};

/// A pixel point.
pub type Pt = (i32, i32);
/// A line segment in pixels.
pub type Seg = (Pt, Pt);

pub const MIN_FOLDS: i32 = 3;
pub const MAX_FOLDS: i32 = 16;

/// Angle units spanned by half a sector (the seed wedge).
pub fn wedge_units(folds: i32) -> i32 { TURN / (2 * folds.max(1)) }

/// Shapes that may be shaded, and pixels between the shading lines.
const SHADED: usize = 4;
const SHADE_GAP: i32 = 3;

/// `shapes` pieces of coloured glass inside the seed wedge, within `radius` of
/// `center`, as line segments. Deterministic for a given `seed`.
///
/// Most pieces stand on one of the two mirrors, so the reflection closes them
/// into kites and petals; loose sticks (the earlier version) only ever looked
/// like scattered sticks. The first two pieces reach the rim, one on each
/// mirror, so that every pattern fills its circle.
pub fn generate_seed(seed: u32, center: Pt, radius: i32, shapes: usize, folds: i32) -> Vec<Seg> {
    let mut rng = SimRng::new(seed);
    let mut draw = |lo: i32, hi: i32| lo + below(&mut rng, (hi - lo).max(0) as u32 + 1).expect("SimRng is infallible") as i32;
    let half = wedge_units(folds);
    let r = radius.max(8);
        // Straight pieces in a petal's edge: narrow wedges need fewer, and are drawn more often.
    let steps = if folds > 8 { 5 } else { 8 };
    let mut out = Vec::new();
    for i in 0..shapes {
        // which mirror the piece stands on, and how far out it reaches
        let axis = if i < 2 { i as i32 } else { draw(0, 1) } * half;
        let outer = match i {
            0 => r,
            1 => draw(r * 3 / 4, r),
            _ => draw(r / 6, r * 19 / 20),
        };
        let inner = draw(outer / 8, outer * 3 / 4);
        // the third corner, somewhere across the wedge
        let across = draw(half / 4, half);
        let side = polar(center, draw(inner, outer), (axis - across).abs());
        let (p, q) = (polar(center, outer, axis), polar(center, inner, axis));
        match draw(0, 5) {
            // a kite, sometimes shaded: straight sides from the mirror to the corner
            0..=2 => {
                out.extend([(p, side), (side, q)]);
                if i < SHADED && draw(0, 2) > 0 {
                    out.extend(shade(p, side, q));
                }
            }
            // a petal: the same, bent
            3..=4 => {
                let bend = |k: i32| {
                    let (u, n2) = (steps - k, steps * steps);
                    let f = |a: i32, c: i32, b: i32| (u * u * a + 2 * u * k * c + k * k * b + n2 / 2).div_euclid(n2);
                    (f(p.0, side.0, q.0), f(p.1, side.1, q.1))
                };
                out.extend((0..steps).map(|k| (bend(k), bend(k + 1))));
            }
            // a splinter from one mirror to the other, which joins up into a ring
            _ => {
                let far = polar(center, draw(inner, outer), half - axis);
                out.extend([(p, far), (far, q)]);
            }
        }
    }
    out
}

/// Lines square to the mirror side `p`-`q` of the triangle `p`, `side`, `q`,
/// from the mirror to the nearer of the other two sides.
fn shade(p: Pt, side: Pt, q: Pt) -> Vec<Seg> {
    let (ux, uy) = ((p.0 - q.0) as i64, (p.1 - q.1) as i64);
    let len2 = (ux * ux + uy * uy).max(1);
    let len = isqrt(len2 as u64) as i64;
    // foot and height of the corner, along and across the mirror (in pixels)
    let (dx, dy) = ((side.0 - q.0) as i64, (side.1 - q.1) as i64);
    let foot = (dx * ux + dy * uy) / len.max(1);
    let height = (dy * ux - dx * uy) / len.max(1);
    if foot <= 0 || foot >= len {
        return Vec::new();
    }
    (1..len / SHADE_GAP as i64)
        .map(|k| {
            let t = k * SHADE_GAP as i64;
            let h = if t < foot { height * t / foot } else { height * (len - t) / (len - foot) };
            let at = |h: i64| {
                (q.0 + ((ux * t - uy * h) / len) as i32, q.1 + ((uy * t + ux * h) / len) as i32)
            };
            (at(0), at(h))
        })
        .collect()
}

/// Mirror a point across the horizontal line through `center` (exact).
pub fn mirror_x(p: Pt, center: Pt) -> Pt { (p.0, 2 * center.1 - p.1) }

/// Apply `folds`-fold rotation plus mirror symmetry to the seed segments:
/// `2 * folds` copies of each.
pub fn kaleidoscope(seed_segs: &[Seg], center: Pt, folds: i32) -> Vec<Seg> {
    let mut all = Vec::with_capacity(seed_segs.len() * 2 * folds.max(0) as usize);
    for seg in seed_segs {
        for k in 0..folds {
            let ang = step_angle(k, folds);
            let rot = |p: Pt| rotate(p, center, ang);
            all.push((rot(seg.0), rot(seg.1)));
            all.push((rot(mirror_x(seg.0, center)), rot(mirror_x(seg.1, center))));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Pt = (168, 220);

    fn deg(p: Pt) -> f64 { ((p.1 - C.1) as f64).atan2((p.0 - C.0) as f64).to_degrees() }

    fn near(a: Pt, b: Pt, tol: i32) -> bool { (a.0 - b.0).abs() <= tol && (a.1 - b.1).abs() <= tol }

    fn endpoints(segs: &[Seg]) -> Vec<Pt> { segs.iter().flat_map(|s| [s.0, s.1]).collect() }

    /// Audit: for 6-fold, 12 shapes, seed 42, 85 of 144 segments collapsed to the centre.
    #[test]
    fn default_pattern_has_no_collapsed_segments() {
        let seed = generate_seed(42, C, 160, 12, 6);
        let all = kaleidoscope(&seed, C, 6);
        assert_eq!(all.len(), seed.len() * 12);
        let collapsed = all.iter().filter(|s| s.0 == s.1).count();
        assert!(collapsed * 50 <= all.len(), "{collapsed} collapsed");
        let far = all.iter().filter(|s| (s.0 .0 - C.0).abs().max((s.0 .1 - C.1).abs()) > 60).count();
        assert!(far > 50, "segments should spread across the disc, {far}");
    }

    /// Audit: seeds always spanned 0..45 degrees regardless of folds.
    #[test]
    fn seeds_fill_exactly_the_half_sector_for_every_fold_count() {
        for folds in MIN_FOLDS..=MAX_FOLDS {
            let half = 180.0 / folds as f64;
            let pts = endpoints(&generate_seed(7, C, 150, 400, folds));
            let mut max_a = 0.0f64;
            for p in pts {
                if (p.0 - C.0).abs().max((p.1 - C.1).abs()) < 30 {
                    continue; // rounding dominates near the centre
                }
                let a = deg(p);
                assert!(a > -1.5 && a < half + 1.5, "folds {folds}: angle {a} outside 0..{half}");
                max_a = max_a.max(a);
            }
            assert!(max_a > half * 0.9, "folds {folds}: wedge only filled to {max_a} of {half}");
        }
    }

    /// Audit: `sector = 1024 / folds` truncated, leaving up to a 1.4 degree seam.
    #[test]
    fn rotation_steps_are_even_with_no_seam() {
        for folds in MIN_FOLDS..=MAX_FOLDS {
            let exact = TURN as f64 / folds as f64;
            let mut prev = 0;
            for k in 1..=folds {
                let a = step_angle(k, folds);
                assert!(((a - prev) as f64 - exact).abs() < 1.0, "folds {folds} step {k}");
                prev = a;
            }
            assert_eq!(prev, TURN);
        }
    }

    #[test]
    fn pattern_is_invariant_under_one_sector_rotation() {
        for folds in [3, 5, 6, 7, 8, 11, 12, 16] {
            let all = kaleidoscope(&generate_seed(99, C, 150, 10, folds), C, folds);
            let pts = endpoints(&all);
            let step = step_angle(1, folds);
            for &p in &pts {
                let q = rotate(p, C, step);
                assert!(pts.iter().any(|&r| near(q, r, 3)), "folds {folds}: {p:?} rotated to {q:?} has no partner");
            }
        }
    }

    #[test]
    fn pattern_is_invariant_under_the_mirror() {
        for folds in [3, 4, 6, 9, 12] {
            let all = kaleidoscope(&generate_seed(5, C, 150, 10, folds), C, folds);
            let pts = endpoints(&all);
            for &p in &pts {
                let q = mirror_x(p, C);
                assert!(pts.iter().any(|&r| near(q, r, 3)), "folds {folds}: {p:?} mirrors to {q:?} with no partner");
            }
            // and across the axis half a sector away
            let half = wedge_units(folds);
            for &p in &pts {
                let q = rotate(mirror_x(rotate(p, C, -half), C), C, half);
                assert!(pts.iter().any(|&r| near(q, r, 4)), "folds {folds}: second axis broken");
            }
        }
    }

    /// Playtest: many seeds left the outer third of the circle empty, or a wide
    /// gap at one side, so patterns looked lopsided and small.
    #[test]
    fn every_pattern_fills_its_circle_and_stays_light() {
        for seed in 0..80 {
            for folds in [3, 6, 16] {
                let segs = kaleidoscope(&generate_seed(seed, C, 160, 40, folds), C, folds);
                assert!(segs.len() < 8000, "{} segments", segs.len());
                let few = kaleidoscope(&generate_seed(seed, C, 160, 3, folds), C, folds);
                let reach = endpoints(&few).iter().map(|p| (p.0 - C.0).pow(2) + (p.1 - C.1).pow(2)).max().unwrap();
                assert!(reach >= 158 * 158, "seed {seed} folds {folds} reaches only {reach}");
            }
        }
    }

    #[test]
    fn segment_counts_and_determinism() {
        let a = generate_seed(1, C, 100, 7, 5);
        assert!(a.len() >= 7 * 2);
        assert_eq!(kaleidoscope(&a, C, 5).len(), a.len() * 10);
        assert_eq!(a, generate_seed(1, C, 100, 7, 5));
        assert_ne!(a, generate_seed(2, C, 100, 7, 5));
    }

    #[test]
    fn all_points_stay_within_the_radius() {
        let all = kaleidoscope(&generate_seed(3, C, 120, 30, 16), C, 16);
        for p in endpoints(&all) {
            let d = (((p.0 - C.0).pow(2) + (p.1 - C.1).pow(2)) as f64).sqrt();
            assert!(d <= 121.5, "{d}");
        }
    }
}
