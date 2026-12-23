//! Pieces of glass tumbling between mirrors. Where each piece is follows from
//! the number of the pattern and the time alone, so any moment can be shown
//! again. A piece that crosses a mirror meets its own reflection coming the
//! other way, as in the real thing.

use precursor_appkit_core::entropy::{below, SimRng};
use precursor_appkit_core::fixed::{cos, mul, polar, sin, step_angle, ONE, QUARTER, TURN};

use crate::raster::{Raster, SUB};

pub const MIN_FOLDS: i32 = 3;
pub const MAX_FOLDS: i32 = 16;
pub const MIN_PIECES: usize = 3;
pub const MAX_PIECES: usize = 24;

type Pt = (i32, i32);

/// How the mirrors stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mirrors {
    /// Two, at an angle: a star with this many points.
    Star(i32),
    /// Three or four, closed into a tube: they mirror each other, and the
    /// pattern goes on for ever.
    Triangle,
    Square,
    Hexagon,
}

#[derive(Debug, Clone, Copy)]
struct Piece {
    /// Distance from the middle and how far it swings, in 1/1024 of the reach.
    r: i32,
    swing: i32,
    phase: i32,
    pace: i32,
    /// Direction, and how fast it goes round, in 1/16 angle units a step.
    at: i32,
    drift: i32,
    /// The same for the piece about its own middle.
    face: i32,
    spin: i32,
    /// In 1/1024 of the reach.
    size: i32,
    shape: u32,
    tinted: bool,
}

/// What is in the tube.
#[derive(Debug, Clone)]
pub struct Glass {
    pieces: Vec<Piece>,
}

/// One mirror image: turned (or mirrored) and moved.
struct Copy {
    c: i32,
    s: i32,
    flip: bool,
    to: Pt,
}

impl Copy {
    fn put(&self, p: Pt) -> Pt {
        let y = if self.flip { -p.1 } else { p.1 };
        let x = (p.0 * self.c - y * self.s) >> 14;
        let y = (p.0 * self.s + y * self.c) >> 14;
        (x + self.to.0, y + self.to.1)
    }
}

impl Glass {
    /// The pieces of pattern `seed`: `count` of them, cut to suit `mirrors`.
    pub fn new(seed: u32, count: usize, mirrors: Mirrors) -> Self {
        let mut rng = SimRng::new(seed);
        let mut draw = |lo: i32, hi: i32| lo + below(&mut rng, (hi - lo + 1) as u32).unwrap_or(0) as i32;
        let n = count.clamp(MIN_PIECES, MAX_PIECES) as i32;
        let pieces = (0..n)
            .map(|i| {
                // Rings of equal area, so the glass lies evenly.
                let ring = isqrt(((i * 1024 + draw(200, 824)) * (1024 / n)) as u32) as i32;
                // The first is close to the middle, where every copy of it meets.
                let r = if i == 0 { draw(50, 150) } else { ring.min(1000) };
                // Near the middle, and between many mirrors, there is less room.
                let room = match mirrors {
                    Mirrors::Star(f) => (r * 6 / f).clamp(70, 330),
                    _ => 330,
                };
                let way = |v: i32, d: i32| if d == 0 { v } else { -v };
                Piece {
                    r,
                    swing: draw(20, 90),
                    phase: draw(0, TURN - 1),
                    pace: draw(6, 18),
                    at: draw(0, TURN - 1),
                    drift: { let v = draw(10, 40); way(v, draw(0, 1)) },
                    face: draw(0, TURN - 1),
                    spin: { let v = draw(30, 150); way(v, draw(0, 1)) },
                    size: room * draw(55, 125) / 100,
                    shape: draw(0, 7) as u32,
                    tinted: draw(0, 3) == 0 && i * 3 > n,
                }
            })
            .collect();
        Self { pieces }
    }

    /// Fill `out` with what is seen at time `t`; `tint` is a scratch picture.
    pub fn draw(&self, mirrors: Mirrors, t: u32, out: &mut Raster, tint: &mut Raster) {
        let (w, h) = (out.width() as i32 * SUB, out.height() as i32 * SUB);
        let mid = (w / 2, h / 2);
        // As far as the corners for a star, one tile for the others.
        let reach = match mirrors {
            Mirrors::Star(_) => isqrt((mid.0 * mid.0 + mid.1 * mid.1) as u32) as i32,
            Mirrors::Triangle => w * 30 / 100,
            Mirrors::Square => w * 32 / 100,
            Mirrors::Hexagon => w * 30 / 100,
        };
        let copies = copies(mirrors, mid, w);
        out.clear();
        tint.clear();
        let mut there: Vec<Pt> = Vec::new();
        let t = (t & 0xffff) as i32;
        let turn = |start: i32, speed: i32| start + ((t * speed) >> 4);
        for p in &self.pieces {
            let r = p.r + mul(p.swing, sin(turn(p.phase, p.pace)));
            let at = polar((0, 0), (r * reach) >> 10, turn(p.at, p.drift));
            let size = ((p.size * reach) >> 10).max(3 * SUB);
            let outline = outline(p.shape, size, at, turn(p.face, p.spin));
            let onto = if p.tinted { &mut *tint } else { &mut *out };
            for c in &copies {
                let m = c.put(at);
                if m.0 < -size || m.1 < -size || m.0 > w + size || m.1 > h + size {
                    continue;
                }
                there.clear();
                there.extend(outline.iter().map(|&q| c.put(q)));
                onto.shape(&there);
            }
        }
        out.fill();
        tint.fill();
        out.flip_rows(tint, 2);
    }
}

/// The corners of a piece, no further than `size` from its middle.
fn outline(shape: u32, size: i32, at: Pt, face: i32) -> Vec<Pt> {
    let round = |n: i32, near: &[i32]| -> Vec<Pt> {
        (0..n).map(|k| polar(at, size * near[k as usize % near.len()] / 16, face + step_angle(k, n))).collect()
    };
    match shape {
        0 => round(3, &[16]),
        1 => round(4, &[16]),
        // a kite, a sliver
        2 => round(4, &[16, 8, 9, 8]),
        3 => round(4, &[16, 3]),
        // a disc, a star, a petal
        4 => round(16, &[12]),
        5 => round(10, &[16, 7]),
        6 => (0..16)
            .map(|k| {
                let a = step_angle(k, 16);
                let p = (mul(size, cos(a)), mul(size * 6 / 16, mul(sin(a), sin(a).abs()).clamp(-ONE, ONE)));
                let (c, s) = (cos(face), sin(face));
                (at.0 + mul(p.0, c) - mul(p.1, s), at.1 + mul(p.0, s) + mul(p.1, c))
            })
            .collect(),
        // half a disc
        _ => (0..=8).map(|k| polar(at, size * 14 / 16, face + step_angle(k, 16))).collect(),
    }
}

/// Every mirror image that can be seen from the middle `mid` of a picture `w` wide.
fn copies(mirrors: Mirrors, mid: Pt, w: i32) -> Vec<Copy> {
    // (points, size of a tile, the second side of the tile as an angle, its slant)
    let (folds, tile) = match mirrors {
        Mirrors::Star(f) => (f.clamp(MIN_FOLDS, MAX_FOLDS), None),
        Mirrors::Triangle => (3, Some((w * 54 / 100, TURN / 3))),
        Mirrors::Square => (4, Some((w * 46 / 100, QUARTER))),
        Mirrors::Hexagon => (6, Some((w * 54 / 100, TURN / 3))),
    };
    let mut to = vec![mid];
    if let Some((side, corner)) = tile {
        let (u, v) = (polar((0, 0), side, -QUARTER), polar((0, 0), side, corner - QUARTER));
        to.clear();
        for i in -5..=5 {
            for j in -5..=5 {
                let p = (mid.0 + i * u.0 + j * v.0, mid.1 + i * u.1 + j * v.1);
                if p.0 > -side && p.1 > -side && p.0 < 2 * mid.0 + side && p.1 < 2 * mid.1 + side {
                    to.push(p);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(to.len() * 2 * folds as usize);
    for to in to {
        for k in 0..folds {
            // A point straight up, for every number of them.
            let a = step_angle(k, folds) - QUARTER;
            for flip in [false, true] {
                out.push(Copy { c: cos(a) >> 2, s: sin(a) >> 2, flip, to });
            }
        }
    }
    out
}

fn isqrt(n: u32) -> u32 { precursor_appkit_core::fixed::isqrt(n as u64) as u32 }
