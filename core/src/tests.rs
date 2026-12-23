use precursor_appkit_core::keys::Key;

use crate::glass::*;
use crate::model::*;
use crate::raster::*;

const W: usize = 336;
const H: usize = 503;

fn seen(p: Pattern, t: u32, w: usize, h: usize) -> Raster {
    let (mut out, mut tint) = (Raster::new(w, h), Raster::new(w, h));
    Glass::new(p.number, p.pieces, p.mirrors).draw(p.mirrors, t, &mut out, &mut tint);
    out
}

fn dark(r: &Raster) -> usize { (0..r.height()).map(|y| r.runs(y).map(|(_, n)| n).sum::<usize>()).sum() }

#[test]
fn a_square_covers_the_pixels_whose_middle_it_covers() {
    let mut r = Raster::new(70, 20);
    let s = SUB;
    r.shape(&[(30 * s, 5 * s), (40 * s, 5 * s), (40 * s, 9 * s), (30 * s, 9 * s)]);
    // and one that overlaps it, half outside
    r.shape(&[(38 * s, 0), (90 * s, 0), (90 * s, 90 * s), (38 * s, 90 * s)]);
    r.shape(&[(-30 * s, -9 * s), (2 * s, -9 * s), (2 * s, s), (-30 * s, s)]);
    r.fill();
    for y in 0..20 {
        for x in 0..70 {
            let a = (30..40).contains(&x) && (5..9).contains(&y);
            let c = x < 2 && y < 1;
            assert_eq!(r.dot(x, y), a ^ (x >= 38) ^ c, "{x},{y}");
        }
    }
}

#[test]
fn runs_turn_the_old_picture_into_the_new_one() {
    let p = SHELF[0].pattern;
    let (old, new) = (seen(p, 0, 101, 60), seen(p, 9, 101, 60));
    for y in 0..60 {
        let mut row: Vec<bool> = (0..101).map(|x| old.dot(x, y)).collect();
        for on in [true, false] {
            for (x, n) in new.new_runs(&old, y, on) {
                row[x..x + n].iter_mut().for_each(|c| *c = on);
            }
        }
        assert!((0..101).all(|x| row[x] == new.dot(x, y)));
    }
}

/// Mirror images in one-bit pixels differ by a pixel along the edges, no more.
#[test]
fn both_sides_are_mirror_images_at_any_moment() {
    for named in &SHELF {
        for t in [0, 77, 5000] {
            let r = seen(named.pattern, t, W, H);
            let wrong = (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).filter(|&(x, y)| r.dot(x, y) != r.dot(W - 1 - x, y));
            let n = wrong.count();
            assert!(n * 12 < W * H, "{} at {t}: {n} dots", named.name);
        }
    }
}

#[test]
fn every_number_gives_a_full_screen_that_is_neither_black_nor_white() {
    for n in 0..150 {
        let p = Pattern::of(n * 7919);
        let r = seen(p, n * 31, W, H);
        let share = dark(&r) * 100 / (W * H);
        assert!((15..=70).contains(&share), "{p:?}: {share} %");
        // it reaches the corners, not only the circle in the middle
        let corner = |x: usize, y: usize| !(60..W - 60).contains(&x) && !(60..H - 60).contains(&y);
        let some = (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).filter(|&(x, y)| corner(x, y) && r.dot(x, y)).count();
        assert!(some > 400, "{p:?} has empty corners: {some}");
    }
}

#[test]
fn the_glass_moves_without_jumps() {
    // even where the clock of the pattern comes round
    for t in [0, 100, 65535] {
        let p = Pattern::of(20261223);
        let (a, b) = (seen(p, t, W, H), seen(p, t.wrapping_add(1), W, H));
        let moved = (0..H).flat_map(|y| (0..W).map(move |x| (x, y))).filter(|&(x, y)| a.dot(x, y) != b.dot(x, y)).count();
        assert!((200..W * H / 4).contains(&moved), "{moved} at {t}");
    }
}

#[test]
fn extreme_settings_draw() {
    for m in [Mirrors::Star(3), Mirrors::Star(16), Mirrors::Triangle, Mirrors::Square, Mirrors::Hexagon] {
        for pieces in [MIN_PIECES, MAX_PIECES] {
            for (w, h) in [(W, H), (96, 84), (1, 1), (33, 7)] {
                seen(Pattern { number: u32::MAX, mirrors: m, pieces }, u32::MAX, w, h);
            }
        }
    }
}

#[test]
fn it_opens_on_the_pattern_of_the_day() {
    let m = Model::new(Some((2026, 12, 23)));
    assert_eq!(m.pattern, Pattern::of(20261223));
    assert_eq!(m.title(), "Today's pattern");
    assert!(m.animating() && m.words());
    let m = Model::new(None);
    assert_eq!(m.title(), "Snowflake");
}

#[test]
fn typing_a_number_shows_its_pattern() {
    let mut m = Model::new(None);
    for c in "19790x2".chars() {
        m.on_key(Key::Char(c));
    }
    assert_eq!(m.title(), "Number 2_", "a letter drops what was typed");
    m.on_key(Key::Backspace);
    assert!(!m.typing());
    "123456789012".chars().for_each(|c| {
        m.on_key(Key::Char(c));
    });
    m.on_key(Key::Enter);
    assert_eq!(m.pattern, Pattern::of(123_456_789));
    assert_eq!(m.view, View::Looking);
}

#[test]
fn keys_change_what_they_say() {
    let mut m = Model::new(None);
    m.on_key(Key::Up);
    assert_eq!(m.pattern.mirrors, Mirrors::Star(7));
    (0..30).for_each(|_| {
        m.on_key(Key::Down);
    });
    assert_eq!(m.pattern.mirrors, Mirrors::Star(3));
    m.on_key(Key::Char('m'));
    assert_eq!(m.pattern.mirrors, Mirrors::Square);
    m.on_key(Key::Up);
    assert_eq!(m.pattern.mirrors, Mirrors::Hexagon);
    (0..30).for_each(|_| {
        m.on_key(Key::Char(','));
    });
    assert_eq!(m.pattern.pieces, MIN_PIECES);
    assert_eq!(m.on_key(Key::Char(' ')), Outcome::NewNumber);
    m.shake(5);
    assert_eq!((m.pattern, m.title().as_str()), (Pattern::of(5), "Number 5"));
    m.on_key(Key::Enter);
    assert!(m.held && !m.animating() && m.words());
    let t = m.time;
    m.on_key(Key::Right);
    m.on_key(Key::Left);
    assert_eq!(m.time, t);
    assert_eq!(m.on_key(Key::Backspace), Outcome::Stay);
    assert_eq!(m.view, View::Shelf);
    m.on_key(Key::Right);
    m.on_key(Key::Enter);
    assert_eq!((m.title().as_str(), m.view), ("Snowflake", View::Looking));
    m.on_key(Key::Backspace);
    assert_eq!(m.on_key(Key::Backspace), Outcome::Leave);
}

#[test]
fn left_alone_the_words_go_and_later_the_glass_rests() {
    let mut m = Model::new(None);
    (0..100).for_each(|_| m.tick());
    assert!(!m.words() && m.animating());
    (0..3000).for_each(|_| m.tick());
    assert!(!m.animating());
    m.on_key(Key::Enter);
    assert!(m.animating() && m.words() && !m.held, "a key wakes it");
}

#[test]
fn neighbouring_days_look_different() {
    let kinds: Vec<_> = (20261201..20261231).map(|n| Pattern::of(n).mirrors).collect();
    let same = kinds.windows(2).filter(|w| w[0] == w[1]).count();
    assert!(same < 12, "{same} of 29");
}
