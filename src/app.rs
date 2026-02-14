//! State machine for Kaleidoscope.
//!
//! States:
//!   Menu      — choose fold count and seed
//!   Viewing   — display the pattern
//!   Gallery   — preset seeds with names

extern crate alloc;
use alloc::vec::Vec;
use alloc::format;

use crate::mirror::{self, Segment};

const KEY_UP: char = '\u{F700}';
const KEY_DOWN: char = '\u{F701}';
const KEY_LEFT: char = '\u{F702}';
const KEY_RIGHT: char = '\u{F703}';
const KEY_ENTER: char = '\u{000D}';
const KEY_MENU: char = '\u{2234}';

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Menu,
    Viewing,
    Gallery,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenuField {
    Folds,
    Shapes,
    Seed,
    Generate,
    Random,
    Gallery,
}

pub struct Preset {
    pub name: &'static str,
    pub folds: i32,
    pub shapes: usize,
    pub seed: u32,
}

pub const PRESETS: &[Preset] = &[
    Preset { name: "Snowflake",      folds: 6,  shapes: 12, seed: 42 },
    Preset { name: "Crystal",        folds: 8,  shapes: 8,  seed: 137 },
    Preset { name: "Mandala",        folds: 12, shapes: 15, seed: 256 },
    Preset { name: "Butterfly",      folds: 4,  shapes: 10, seed: 777 },
    Preset { name: "Star Burst",     folds: 5,  shapes: 8,  seed: 1001 },
    Preset { name: "Web",            folds: 8,  shapes: 20, seed: 3141 },
    Preset { name: "Cathedral",      folds: 6,  shapes: 18, seed: 2718 },
    Preset { name: "Quilt",          folds: 4,  shapes: 25, seed: 1618 },
    Preset { name: "Frost",          folds: 6,  shapes: 6,  seed: 9999 },
    Preset { name: "Chaos",          folds: 3,  shapes: 30, seed: 65535 },
];

pub struct KaleidoscopeApp {
    pub state: AppState,
    pub needs_redraw: bool,

    pub menu_field: MenuField,
    pub folds: i32,
    pub shapes: usize,
    pub seed: u32,

    // Rendered segments
    pub segments: Vec<Segment>,

    pub gallery_cursor: usize,

    // TRNG seed for random generation
    pub trng_seed: u32,
}

impl KaleidoscopeApp {
    pub fn new() -> Self {
        Self {
            state: AppState::Menu,
            needs_redraw: true,
            menu_field: MenuField::Folds,
            folds: 6,
            shapes: 12,
            seed: 42,
            segments: Vec::new(),
            gallery_cursor: 0,
            trng_seed: 0,
        }
    }

    fn compute_pattern(&mut self) {
        let cx: i16 = 168;
        let cy: i16 = 260;
        let radius: i16 = 160;
        let seed_segs = mirror::generate_seed(self.seed, cx, cy, radius, self.shapes);
        self.segments = mirror::kaleidoscope(&seed_segs, cx, cy, self.folds);
    }

    pub fn handle_key(&mut self, key: char) -> bool {
        self.needs_redraw = true;
        match self.state {
            AppState::Menu => self.handle_menu(key),
            AppState::Viewing => self.handle_viewing(key),
            AppState::Gallery => self.handle_gallery(key),
        }
    }

    fn handle_menu(&mut self, key: char) -> bool {
        match key {
            KEY_MENU => return false,
            KEY_UP => {
                self.menu_field = match self.menu_field {
                    MenuField::Folds => MenuField::Gallery,
                    MenuField::Shapes => MenuField::Folds,
                    MenuField::Seed => MenuField::Shapes,
                    MenuField::Generate => MenuField::Seed,
                    MenuField::Random => MenuField::Generate,
                    MenuField::Gallery => MenuField::Random,
                };
            }
            KEY_DOWN => {
                self.menu_field = match self.menu_field {
                    MenuField::Folds => MenuField::Shapes,
                    MenuField::Shapes => MenuField::Seed,
                    MenuField::Seed => MenuField::Generate,
                    MenuField::Generate => MenuField::Random,
                    MenuField::Random => MenuField::Gallery,
                    MenuField::Gallery => MenuField::Folds,
                };
            }
            KEY_LEFT | KEY_RIGHT => {
                let delta = if key == KEY_RIGHT { 1i32 } else { -1 };
                match self.menu_field {
                    MenuField::Folds => {
                        self.folds = (self.folds + delta).max(3).min(16);
                    }
                    MenuField::Shapes => {
                        self.shapes = ((self.shapes as i32 + delta).max(3).min(40)) as usize;
                    }
                    MenuField::Seed => {
                        self.seed = self.seed.wrapping_add(delta as u32);
                    }
                    _ => {}
                }
            }
            KEY_ENTER => match self.menu_field {
                MenuField::Generate => {
                    self.compute_pattern();
                    self.state = AppState::Viewing;
                }
                MenuField::Random => {
                    self.seed = self.trng_seed;
                    self.compute_pattern();
                    self.state = AppState::Viewing;
                }
                MenuField::Gallery => {
                    self.state = AppState::Gallery;
                }
                _ => {}
            },
            _ => {}
        }
        true
    }

    fn handle_viewing(&mut self, key: char) -> bool {
        match key {
            KEY_MENU | KEY_LEFT | KEY_ENTER => {
                self.state = AppState::Menu;
            }
            _ => {}
        }
        true
    }

    fn handle_gallery(&mut self, key: char) -> bool {
        match key {
            KEY_MENU | KEY_LEFT => {
                self.state = AppState::Menu;
            }
            KEY_UP => {
                if self.gallery_cursor > 0 {
                    self.gallery_cursor -= 1;
                }
            }
            KEY_DOWN => {
                if self.gallery_cursor < PRESETS.len() - 1 {
                    self.gallery_cursor += 1;
                }
            }
            KEY_ENTER => {
                let preset = &PRESETS[self.gallery_cursor];
                self.folds = preset.folds;
                self.shapes = preset.shapes;
                self.seed = preset.seed;
                self.compute_pattern();
                self.state = AppState::Viewing;
            }
            _ => {}
        }
        true
    }

    pub fn set_trng_seed(&mut self, val: u32) {
        self.trng_seed = val;
    }
}
