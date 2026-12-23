//! What the keys do. The shell maps GAM keys to [`Key`], supplies randomness
//! when asked ([`Outcome::NewNumber`]) and today's date, and shows [`Model::render`].

use precursor_appkit_core::entropy::{below, SimRng};
use precursor_appkit_core::keys::Key;

use crate::glass::{Glass, Mirrors, MAX_FOLDS, MAX_PIECES, MIN_FOLDS, MIN_PIECES};
use crate::raster::Raster;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Looking into the tube.
    Looking,
    /// Twelve patterns side by side.
    Shelf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Leave,
    /// The shell should call [`Model::shake`] with a fresh random number.
    NewNumber,
}

/// Everything that makes a pattern, apart from the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pattern {
    pub number: u32,
    pub mirrors: Mirrors,
    pub pieces: usize,
}

impl Pattern {
    /// The pattern that belongs to a number: the same on every device.
    pub fn of(number: u32) -> Self {
        // Mixed well, or tomorrow's pattern would look like today's.
        let mixed = (number ^ 0x6b61_6c65).wrapping_mul(0x9e37_79b1);
        let mut rng = SimRng::new((mixed ^ mixed >> 15).wrapping_mul(0x85eb_ca77));
        let mut draw = |n: u32| below(&mut rng, n).unwrap_or(0);
        let mirrors = match draw(16) {
            0 => Mirrors::Triangle,
            1 | 2 => Mirrors::Square,
            3 => Mirrors::Hexagon,
            n => Mirrors::Star([5, 6, 6, 6, 7, 7, 8, 8, 8, 9, 10, 12][n as usize - 4]),
        };
        let pieces = if matches!(mirrors, Mirrors::Star(_)) { 7 + draw(6) } else { 4 + draw(3) };
        Self { number, mirrors, pieces: pieces as usize }
    }
}

pub struct Named {
    pub name: &'static str,
    pub pattern: Pattern,
}

const fn named(name: &'static str, mirrors: Mirrors, pieces: usize, number: u32) -> Named {
    Named { name, pattern: Pattern { number, mirrors, pieces } }
}

/// The shelf, after today's pattern.
pub const SHELF: [Named; 11] = [
    named("Snowflake", Mirrors::Star(6), 12, 42),
    named("Crystal", Mirrors::Star(8), 8, 137),
    named("Mandala", Mirrors::Star(12), 12, 256),
    named("Butterfly", Mirrors::Star(4), 10, 777),
    named("Star burst", Mirrors::Star(5), 8, 1001),
    named("Quilt", Mirrors::Square, 5, 1618),
    named("Cathedral", Mirrors::Star(16), 9, 2718),
    named("Honeycomb", Mirrors::Hexagon, 5, 9999),
    named("Tent", Mirrors::Star(3), 9, 65535),
    named("Tiles", Mirrors::Triangle, 6, 3141),
    named("Rosette", Mirrors::Star(9), 7, 55),
];
/// Patterns on the shelf, three to a row.
pub const ON_SHELF: usize = SHELF.len() + 1;
pub const SHELF_COLUMNS: usize = 3;

/// Frames without a key before the words go, and before the glass comes to rest.
const QUIET: u32 = 24;
const REST: u32 = 3000;
/// Time steps for one press of an arrow, and what a shake adds to the first frames.
const BY_HAND: u32 = 6;
const SHAKEN: u32 = 4;
/// As many figures as always fit a number.
const FIGURES: usize = 9;

pub struct Model {
    pub view: View,
    pub pattern: Pattern,
    /// Where the glass is.
    pub time: u32,
    /// Stopped by hand.
    pub held: bool,
    pub shelf: usize,
    /// Today as year, month and day; 0 if the clock isn't set.
    today: u32,
    /// Figures typed so far.
    typed: String,
    rush: u32,
    quiet: u32,
    glass: Glass,
    tint: Raster,
}

impl Model {
    /// Opens on today's pattern. `today` is `(year, month, day)`, if known.
    pub fn new(today: Option<(i32, u32, u32)>) -> Self {
        let today = today.map_or(0, |(y, m, d)| y.max(0) as u32 * 10_000 + m * 100 + d);
        let pattern = if today == 0 { SHELF[0].pattern } else { Pattern::of(today) };
        Self {
            view: View::Looking,
            glass: Glass::new(pattern.number, pattern.pieces, pattern.mirrors),
            pattern,
            time: 0,
            held: false,
            shelf: 0,
            today,
            typed: String::new(),
            rush: 0,
            quiet: 0,
            tint: Raster::default(),
        }
    }

    pub fn on_shelf(&self, i: usize) -> Pattern {
        match i.checked_sub(1) {
            Some(i) => SHELF[i % SHELF.len()].pattern,
            None if self.today == 0 => Pattern::of(1),
            None => Pattern::of(self.today),
        }
    }

    pub fn shelf_name(&self, i: usize) -> &'static str {
        match i.checked_sub(1) {
            Some(i) => SHELF[i % SHELF.len()].name,
            None if self.today == 0 => "Number one",
            None => "Today",
        }
    }

    /// "Today", "Snowflake", or the number.
    pub fn title(&self) -> String {
        if !self.typed.is_empty() {
            return format!("Number {}_", self.typed);
        }
        match (0..ON_SHELF).find(|&i| self.on_shelf(i) == self.pattern) {
            Some(0) if self.today != 0 => "Today's pattern".into(),
            Some(i) => self.shelf_name(i).into(),
            None => format!("Number {}", self.pattern.number),
        }
    }

    pub fn about(&self) -> String {
        let how = match self.pattern.mirrors {
            Mirrors::Star(n) => format!("{n} points"),
            Mirrors::Triangle => "three mirrors".into(),
            Mirrors::Square => "a square of mirrors".into(),
            Mirrors::Hexagon => "a narrow wedge".into(),
        };
        format!("{how}, {} pieces", self.pattern.pieces)
    }

    pub fn typing(&self) -> bool { !self.typed.is_empty() }

    /// Show the words along the bottom? They go when nobody has pressed a key for a while.
    pub fn words(&self) -> bool { self.held || self.quiet < QUIET }

    pub fn animating(&self) -> bool { self.view == View::Looking && !self.held && self.quiet < REST }

    pub fn tick(&mut self) {
        self.quiet = self.quiet.saturating_add(1);
        self.time = self.time.wrapping_add(1 + self.rush);
        self.rush = self.rush * 3 / 4;
    }

    /// The glass as it is now.
    pub fn render(&mut self, out: &mut Raster) {
        if (self.tint.width(), self.tint.height()) != (out.width(), out.height()) {
            self.tint = Raster::new(out.width(), out.height());
        }
        self.glass.draw(self.pattern.mirrors, self.time, out, &mut self.tint);
    }

    /// Pattern `i` of the shelf, small.
    pub fn render_shelf(&self, i: usize, out: &mut Raster) {
        let p = self.on_shelf(i);
        let mut tint = Raster::new(out.width(), out.height());
        Glass::new(p.number, p.pieces, p.mirrors).draw(p.mirrors, 0, out, &mut tint);
    }

    fn show(&mut self, pattern: Pattern) {
        self.pattern = pattern;
        self.time = 0;
        self.cut();
    }

    /// New pieces for the pattern as it is set now.
    fn cut(&mut self) {
        let p = self.pattern;
        self.glass = Glass::new(p.number, p.pieces, p.mirrors);
    }

    /// Shake the tube: another number, and the glass settles.
    pub fn shake(&mut self, random: u32) {
        self.show(Pattern::of(random % 1_000_000));
        self.rush = SHAKEN;
        self.held = false;
    }

    fn step_mirrors(&mut self, d: i32) {
        self.pattern.mirrors = match self.pattern.mirrors {
            Mirrors::Star(n) => Mirrors::Star((n + d).clamp(MIN_FOLDS, MAX_FOLDS)),
            m => {
                let all = [Mirrors::Triangle, Mirrors::Square, Mirrors::Hexagon];
                let at = all.iter().position(|&a| a == m).unwrap_or(0) as i32;
                all[(at + d).rem_euclid(3) as usize]
            }
        };
        self.cut();
    }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        let asleep = !self.held && self.quiet >= REST;
        self.quiet = 0;
        match self.view {
            View::Looking => self.looking(key, asleep),
            View::Shelf => self.browsing(key),
        }
    }

    fn looking(&mut self, key: Key, asleep: bool) -> Outcome {
        if self.typing() {
            match key {
                Key::Char(c @ '0'..='9') if self.typed.len() < FIGURES => self.typed.push(c),
                Key::Char('0'..='9') => {}
                Key::Backspace => drop(self.typed.pop()),
                Key::Enter => {
                    let n = self.typed.parse().unwrap_or(0);
                    self.typed.clear();
                    self.show(Pattern::of(n));
                    self.rush = SHAKEN;
                    self.held = false;
                }
                _ => self.typed.clear(),
            }
            return Outcome::Stay;
        }
        match key {
            Key::Up => self.step_mirrors(1),
            Key::Down => self.step_mirrors(-1),
            Key::Right => self.time = self.time.wrapping_add(BY_HAND),
            Key::Left => self.time = self.time.wrapping_sub(BY_HAND),
            Key::Char(' ' | 'r' | 'R') | Key::F(1) => return Outcome::NewNumber,
            // At rest it only wakes up.
            Key::Enter => self.held = !self.held && !asleep,
            Key::Char('m' | 'M') => {
                let tiled = !matches!(self.pattern.mirrors, Mirrors::Star(_));
                self.pattern.mirrors = if tiled { Mirrors::Star(6) } else { Mirrors::Square };
                self.pattern.pieces = if tiled { 9 } else { 5 };
                self.cut();
            }
            Key::Char('.' | '>' | '+') => {
                self.pattern.pieces = (self.pattern.pieces + 1).min(MAX_PIECES);
                self.cut();
            }
            Key::Char(',' | '<' | '-') => {
                self.pattern.pieces = (self.pattern.pieces - 1).max(MIN_PIECES);
                self.cut();
            }
            Key::Char(c @ '0'..='9') => self.typed.push(c),
            k if k.is_back() => self.view = View::Shelf,
            _ => {}
        }
        Outcome::Stay
    }

    fn browsing(&mut self, key: Key) -> Outcome {
        let step = |d: usize| (self.shelf + d) % ON_SHELF;
        match key {
            Key::Right => self.shelf = step(1),
            Key::Left => self.shelf = step(ON_SHELF - 1),
            Key::Down => self.shelf = step(SHELF_COLUMNS),
            Key::Up => self.shelf = step(ON_SHELF - SHELF_COLUMNS),
            Key::Enter | Key::Char(' ') => {
                self.show(self.on_shelf(self.shelf));
                self.held = false;
                self.view = View::Looking;
            }
            k if k.is_back() => return Outcome::Leave,
            _ => {}
        }
        Outcome::Stay
    }
}
