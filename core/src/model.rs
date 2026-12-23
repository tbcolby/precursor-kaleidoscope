//! Menu / viewer / gallery state machine. The shell maps GAM keys to
//! [`Key`], supplies randomness when asked ([`Outcome::NewSeed`]), and draws
//! the segments from [`Model::figure`].

use precursor_appkit_core::keys::Key;
use precursor_appkit_core::layout::ListState;

use crate::mirror::{self, Seg, MAX_FOLDS, MIN_FOLDS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Viewing,
    Gallery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Folds,
    Shapes,
    Seed,
    Generate,
    Random,
    Gallery,
}

const FIELDS: [Field; 6] = [Field::Folds, Field::Shapes, Field::Seed, Field::Generate, Field::Random, Field::Gallery];

pub const MIN_SHAPES: usize = 3;
pub const MAX_SHAPES: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Stay,
    Leave,
    /// The shell should call [`Model::reseed`] with fresh randomness.
    NewSeed,
}

pub struct Preset {
    pub name: &'static str,
    pub folds: i32,
    pub shapes: usize,
    pub seed: u32,
}

pub const PRESETS: &[Preset] = &[
    Preset { name: "Snowflake", folds: 6, shapes: 12, seed: 42 },
    Preset { name: "Crystal", folds: 8, shapes: 8, seed: 137 },
    Preset { name: "Mandala", folds: 12, shapes: 15, seed: 256 },
    Preset { name: "Butterfly", folds: 4, shapes: 10, seed: 777 },
    Preset { name: "Star Burst", folds: 5, shapes: 8, seed: 1001 },
    Preset { name: "Web", folds: 8, shapes: 20, seed: 3141 },
    Preset { name: "Cathedral", folds: 6, shapes: 18, seed: 2718 },
    Preset { name: "Quilt", folds: 4, shapes: 25, seed: 1618 },
    Preset { name: "Frost", folds: 6, shapes: 6, seed: 9999 },
    Preset { name: "Chaos", folds: 3, shapes: 30, seed: 65535 },
];

/// (folds, shapes, seed, width, height)
type CacheKey = (i32, usize, u32, i32, i32);

pub struct Model {
    pub screen: Screen,
    pub menu: ListState,
    pub gallery: ListState,
    pub folds: i32,
    pub shapes: usize,
    pub seed: u32,
    visible: usize,
    cache: Option<(CacheKey, Vec<Seg>)>,
}

impl Default for Model {
    fn default() -> Self { Self::new() }
}

impl Model {
    pub fn new() -> Self {
        Self {
            screen: Screen::Menu,
            menu: ListState::default(),
            gallery: ListState::default(),
            folds: 6,
            shapes: 12,
            seed: 42,
            visible: 8,
            cache: None,
        }
    }

    /// Rows the current list can show (set by the shell after drawing).
    pub fn set_visible(&mut self, rows: usize) { self.visible = rows.max(1); }

    pub fn menu_labels(&self) -> Vec<String> {
        vec![
            format!("Folds: {}", self.folds),
            format!("Pieces: {}", self.shapes),
            format!("Pattern: {}", self.seed),
            "Look inside".to_string(),
            "Shake it".to_string(),
            "Gallery".to_string(),
        ]
    }

    pub fn gallery_labels(&self) -> Vec<String> {
        PRESETS.iter().map(|p| p.name.to_string()).collect()
    }

    pub fn title(&self) -> String { format!("{} folds, {} pieces · #{}", self.folds, self.shapes, self.seed) }

    /// Use a fresh seed (from the TRNG) and regenerate.
    pub fn reseed(&mut self, seed: u32) { self.seed = seed; }

    fn adjust_folds(&mut self, d: i32) { self.folds = (self.folds + d).clamp(MIN_FOLDS, MAX_FOLDS); }

    pub fn on_key(&mut self, key: Key) -> Outcome {
        match self.screen {
            Screen::Menu => return self.menu_key(key),
            Screen::Viewing => match key {
                Key::Up => self.adjust_folds(1),
                Key::Down => self.adjust_folds(-1),
                Key::Right => self.seed = self.seed.wrapping_add(1),
                Key::Left => self.seed = self.seed.wrapping_sub(1),
                Key::Char(' ') | Key::F(1) | Key::Char('r') | Key::Char('R') => return Outcome::NewSeed,
                Key::Enter => self.screen = Screen::Menu,
                k if k.is_back() => self.screen = Screen::Menu,
                _ => {}
            },
            Screen::Gallery => match key {
                Key::Up => self.gallery.step_wrapping(-1, PRESETS.len(), self.visible),
                Key::Down => self.gallery.step_wrapping(1, PRESETS.len(), self.visible),
                Key::Enter => {
                    let p = &PRESETS[self.gallery.selected];
                    self.folds = p.folds;
                    self.shapes = p.shapes;
                    self.seed = p.seed;
                    self.screen = Screen::Viewing;
                }
                Key::Left => self.screen = Screen::Menu,
                k if k.is_back() => self.screen = Screen::Menu,
                _ => {}
            },
        }
        Outcome::Stay
    }

    fn menu_key(&mut self, key: Key) -> Outcome {
        let field = FIELDS[self.menu.selected];
        match key {
            Key::Up => self.menu.step_wrapping(-1, FIELDS.len(), self.visible),
            Key::Down => self.menu.step_wrapping(1, FIELDS.len(), self.visible),
            Key::Left | Key::Right => {
                let d = if key == Key::Right { 1 } else { -1 };
                match field {
                    Field::Folds => self.adjust_folds(d),
                    Field::Shapes => {
                        self.shapes = (self.shapes as i32 + d).clamp(MIN_SHAPES as i32, MAX_SHAPES as i32) as usize
                    }
                    Field::Seed => self.seed = self.seed.wrapping_add_signed(d),
                    _ => {}
                }
            }
            Key::Enter => match field {
                // Enter on a number looks inside too: a row that ignores Enter feels broken.
                Field::Generate | Field::Folds | Field::Shapes | Field::Seed => self.screen = Screen::Viewing,
                Field::Random => {
                    self.screen = Screen::Viewing;
                    return Outcome::NewSeed;
                }
                Field::Gallery => self.screen = Screen::Gallery,
            },
            k if k.is_back() => return Outcome::Leave,
            _ => {}
        }
        Outcome::Stay
    }

    /// Segments for the current settings in a `w` x `h` area (origin at its
    /// top-left), cached until a setting or the size changes.
    pub fn figure(&mut self, w: i32, h: i32) -> &[Seg] {
        // the gallery shows the highlighted preset
        let (folds, shapes, seed) = match self.screen {
            Screen::Gallery => {
                let p = &PRESETS[self.gallery.selected];
                (p.folds, p.shapes, p.seed)
            }
            _ => (self.folds, self.shapes, self.seed),
        };
        let key = (folds, shapes, seed, w, h);
        if self.cache.as_ref().map(|c| c.0) != Some(key) {
            let center = (w / 2, h / 2);
            let radius = (w.min(h) / 2 - 4).max(8);
            let wedge = mirror::generate_seed(seed, (0, 0), radius, shapes, folds);
            // a quarter turn, so a mirror stands upright and odd folds look level
            let up = |p: mirror::Pt| (center.0 + p.1, center.1 - p.0);
            let segs = mirror::kaleidoscope(&wedge, (0, 0), folds);
            self.cache = Some((key, segs.into_iter().map(|(a, b)| (up(a), up(b))).filter(|s| s.0 != s.1).collect()));
        }
        &self.cache.as_ref().expect("just filled").1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_adjusts_and_clamps() {
        let mut m = Model::new();
        for _ in 0..30 {
            m.on_key(Key::Right);
        }
        assert_eq!(m.folds, MAX_FOLDS);
        for _ in 0..30 {
            m.on_key(Key::Left);
        }
        assert_eq!(m.folds, MIN_FOLDS);
        m.on_key(Key::Down);
        for _ in 0..60 {
            m.on_key(Key::Right);
        }
        assert_eq!(m.shapes, MAX_SHAPES);
        m.on_key(Key::Down);
        m.on_key(Key::Left);
        assert_eq!(m.seed, 41);
    }

    #[test]
    fn menu_wraps_and_back_leaves_only_from_the_menu() {
        let mut m = Model::new();
        m.on_key(Key::Up);
        assert_eq!(FIELDS[m.menu.selected], Field::Gallery);
        m.on_key(Key::Enter);
        assert_eq!(m.screen, Screen::Gallery);
        assert_eq!(m.on_key(Key::Backspace), Outcome::Stay);
        assert_eq!(m.screen, Screen::Menu);
        assert_eq!(m.on_key(Key::F(4)), Outcome::Leave);
    }

    #[test]
    fn enter_does_something_on_every_menu_row() {
        for row in 0..FIELDS.len() {
            let mut m = Model::new();
            m.menu.selected = row;
            m.on_key(Key::Enter);
            assert_ne!(m.screen, Screen::Menu, "row {row}");
        }
    }

    #[test]
    fn random_asks_for_a_seed_and_shows_the_pattern() {
        let mut m = Model::new();
        m.menu.selected = 4;
        assert_eq!(m.on_key(Key::Enter), Outcome::NewSeed);
        assert_eq!(m.screen, Screen::Viewing);
        m.reseed(777);
        assert_eq!(m.seed, 777);
        assert_eq!(m.on_key(Key::Char('r')), Outcome::NewSeed);
    }

    #[test]
    fn viewer_changes_folds_and_seed_in_place() {
        let mut m = Model::new();
        m.screen = Screen::Viewing;
        m.on_key(Key::Up);
        assert_eq!(m.folds, 7);
        m.on_key(Key::Right);
        assert_eq!(m.seed, 43);
        let a = m.figure(300, 300).to_vec();
        m.on_key(Key::Down);
        assert_ne!(a, m.figure(300, 300));
        assert_eq!(m.on_key(Key::Backspace), Outcome::Stay);
        assert_eq!(m.screen, Screen::Menu);
    }

    #[test]
    fn gallery_preset_loads_its_settings() {
        let mut m = Model::new();
        m.screen = Screen::Gallery;
        m.on_key(Key::Down);
        m.on_key(Key::Enter);
        assert_eq!((m.folds, m.shapes, m.seed), (8, 8, 137));
        assert_eq!(m.screen, Screen::Viewing);
    }

    #[test]
    fn figure_fits_the_area() {
        let mut m = Model::new();
        let (w, h) = (336, 440);
        let segs = m.figure(w, h).to_vec();
        assert!(segs.len() > 24 * 12);
        assert!(segs.iter().any(|s| s.0 == (168, 220 - 164)), "a point straight up at the rim");
        for (a, b) in segs {
            for p in [a, b] {
                assert!(p.0 >= 0 && p.0 < w && p.1 >= 0 && p.1 < h, "{p:?}");
            }
        }
    }
}
