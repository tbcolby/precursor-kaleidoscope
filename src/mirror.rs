//! Kaleidoscope mirror math.
//!
//! Generates seed shapes in one sector, then mirrors/rotates them
//! N-fold to create kaleidoscope symmetry.

extern crate alloc;
use alloc::vec::Vec;

/// A line segment to draw.
#[derive(Debug, Clone, Copy)]
pub struct Segment {
    pub x0: i16,
    pub y0: i16,
    pub x1: i16,
    pub y1: i16,
}

/// Fixed-point sine (1024 units per revolution, output × 1024).
fn sin_1k(angle: i32) -> i32 {
    let a = ((angle % 1024) + 1024) % 1024;
    let (idx, sign) = if a < 256 {
        (a, 1i32)
    } else if a < 512 {
        (512 - a, 1)
    } else if a < 768 {
        (a - 512, -1)
    } else {
        (1024 - a, -1)
    };
    let y = (4 * idx * (256 - idx)) as i64;
    (y * 1024 / (256 * 256) as i64) as i32 * sign
}

fn cos_1k(angle: i32) -> i32 {
    sin_1k(angle + 256)
}

/// Rotate a point around (cx, cy) by angle (in 1/1024 units).
fn rotate_point(px: i16, py: i16, cx: i16, cy: i16, angle: i32) -> (i16, i16) {
    let dx = px as i32 - cx as i32;
    let dy = py as i32 - cy as i32;
    let c = cos_1k(angle);
    let s = sin_1k(angle);
    let rx = (dx * c - dy * s) / 1024 + cx as i32;
    let ry = (dx * s + dy * c) / 1024 + cy as i32;
    (rx as i16, ry as i16)
}

/// Mirror a point across a line through (cx,cy) at given angle.
fn mirror_point(px: i16, py: i16, cx: i16, cy: i16, line_angle: i32) -> (i16, i16) {
    let dx = px as i32 - cx as i32;
    let dy = py as i32 - cy as i32;
    // Mirror across line at angle θ:
    // x' = x*cos(2θ) + y*sin(2θ)
    // y' = x*sin(2θ) - y*cos(2θ)
    let c2 = cos_1k(line_angle * 2);
    let s2 = sin_1k(line_angle * 2);
    let rx = (dx * c2 + dy * s2) / 1024 + cx as i32;
    let ry = (dx * s2 - dy * c2) / 1024 + cy as i32;
    (rx as i16, ry as i16)
}

/// Generate a random seed pattern within one sector.
/// Uses deterministic pseudo-random from a seed value.
pub fn generate_seed(seed: u32, cx: i16, cy: i16, radius: i16, num_shapes: usize) -> Vec<Segment> {
    let mut segs = Vec::new();
    let mut rng = seed;

    for _ in 0..num_shapes {
        // Simple LCG: rng = rng * 1103515245 + 12345
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let r1 = ((rng >> 16) & 0xFF) as i32;
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let a1 = ((rng >> 16) & 0xFF) as i32;
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let r2 = ((rng >> 16) & 0xFF) as i32;
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let a2 = ((rng >> 16) & 0xFF) as i32;

        // Points in first sector (0 to sector_width)
        // Map to polar coordinates within sector
        let rad1 = radius as i32 * r1 / 256;
        let ang1 = a1 * 128 / 256; // 0..128 = first sector for 8-fold
        let rad2 = radius as i32 * r2 / 256;
        let ang2 = a2 * 128 / 256;

        let x0 = cx as i32 + rad1 * cos_1k(ang1) / 1024;
        let y0 = cy as i32 + rad1 * sin_1k(ang1) / 1024;
        let x1 = cx as i32 + rad2 * cos_1k(ang2) / 1024;
        let y1 = cy as i32 + rad2 * sin_1k(ang2) / 1024;

        segs.push(Segment {
            x0: x0 as i16, y0: y0 as i16,
            x1: x1 as i16, y1: y1 as i16,
        });
    }

    segs
}

/// Apply N-fold kaleidoscope symmetry to seed segments.
/// Returns all segments including rotated and mirrored copies.
pub fn kaleidoscope(seed_segs: &[Segment], cx: i16, cy: i16, folds: i32) -> Vec<Segment> {
    let mut all = Vec::new();
    let sector = 1024 / folds;

    for seg in seed_segs {
        for k in 0..folds {
            let angle = k * sector;

            // Rotated copy
            let (rx0, ry0) = rotate_point(seg.x0, seg.y0, cx, cy, angle);
            let (rx1, ry1) = rotate_point(seg.x1, seg.y1, cx, cy, angle);
            all.push(Segment { x0: rx0, y0: ry0, x1: rx1, y1: ry1 });

            // Mirrored + rotated copy
            let mirror_line = angle + sector / 2;
            let (mx0, my0) = mirror_point(seg.x0, seg.y0, cx, cy, mirror_line);
            let (mx1, my1) = mirror_point(seg.x1, seg.y1, cx, cy, mirror_line);
            let (rmx0, rmy0) = rotate_point(mx0, my0, cx, cy, 0);
            let (rmx1, rmy1) = rotate_point(mx1, my1, cx, cy, 0);
            all.push(Segment { x0: rmx0, y0: rmy0, x1: rmx1, y1: rmy1 });
        }
    }

    all
}
