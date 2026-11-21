//! Keys -> core, and drawing: a settings menu, a preset gallery and the
//! pattern as batched, clipped line segments.

use gam::GlyphStyle;
use kaleidoscope_core::model::{Model, Outcome, Screen as View};
use precursor_appkit::keys::Key;
use precursor_appkit::rng::Trng;
use precursor_appkit::screen::Screen;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    trng: Trng,
    model: Model,
    status: String,
}

impl App {
    pub fn new(screen: Screen, trng: Trng) -> Self {
        Self { screen, trng, model: Model::new(), status: String::new() }
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    pub fn on_key(&mut self, key: Key) -> Action {
        self.status.clear();
        match self.model.on_key(key) {
            Outcome::Leave => return Action::Leave,
            Outcome::NewSeed => match self.trng.try_u32() {
                Ok(s) => self.model.reseed(s),
                Err(_) => self.status = "TRNG unavailable: seed unchanged".to_string(),
            },
            Outcome::Stay => {}
        }
        Action::Stay
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.draw();
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        match self.model.screen {
            View::Menu => self.draw_menu(),
            View::Viewing => self.draw_viewing(),
            View::Gallery => self.draw_gallery(),
        }
        self.screen.flush();
    }

    fn draw_menu(&mut self) {
        let top = self.screen.header("Kaleidoscope");
        let bottom = self.screen.footer("↑↓ field · ←→ change · ⏎ select · ⌫ back");
        let line = self.screen.line_height(GlyphStyle::Small);
        let note = if self.status.is_empty() { "Random uses the hardware TRNG for the seed." } else { &self.status };
        self.screen.text(bottom - line, GlyphStyle::Small, note);
        let labels = self.model.menu_labels();
        let rows = self.screen.list(top, bottom - line, &labels, &self.model.menu);
        self.model.set_visible(rows);
    }

    fn draw_gallery(&mut self) {
        let top = self.screen.header("Gallery");
        let bottom = self.screen.footer("↑↓ browse · ⏎ show · ⌫ back");
        let labels = self.model.gallery_labels();
        let rows = self.screen.list(top, bottom, &labels, &self.model.gallery);
        self.model.set_visible(rows);
    }

    fn draw_viewing(&mut self) {
        let size = self.screen.size();
        let w = size.x as i32;
        // Same geometry as Screen::header / Screen::footer.
        let top = self.screen.line_height(GlyphStyle::Bold) + 8;
        let bottom = size.y - self.screen.line_height(GlyphStyle::Small) - 6;
        let h = (bottom - top).max(1) as i32;
        let dy = top as i32;
        let segs = self.model.figure(w, h);
        self.screen.lines(
            segs.iter().map(|&((x0, y0), (x1, y1))| ((x0, y0 + dy), (x1, y1 + dy))),
            ((0, dy), (w - 1, dy + h - 1)),
            1,
        );
        self.screen.header(&self.model.title());
        let hint = if self.status.is_empty() {
            "↑↓ folds · ←→ seed · R random · ⌫ back"
        } else {
            &self.status
        };
        self.screen.footer(hint);
    }
}
