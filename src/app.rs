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
                Err(_) => self.status = "No random numbers just now: same pattern.".to_string(),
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
        let bottom = self.screen.footer("↑↓ choose · ←→ change · ⏎ go · Backspace leave");
        let labels = self.model.menu_labels();
        let end = self.list_bottom(top, bottom, labels.len());
        let rows = self.screen.list(top, end, &labels, &self.model.menu);
        self.model.set_visible(rows);
        self.draw_figure(end + 6, bottom);
        if !self.status.is_empty() {
            self.screen.text(end + 4, GlyphStyle::Small, &self.status);
        }
    }

    fn draw_gallery(&mut self) {
        let top = self.screen.header("Gallery");
        let bottom = self.screen.footer("↑↓ choose · ⏎ show · Backspace back");
        let labels = self.model.gallery_labels();
        let end = self.list_bottom(top, bottom, labels.len());
        let rows = self.screen.list(top, end, &labels, &self.model.gallery);
        self.model.set_visible(rows);
        self.draw_figure(end + 6, bottom);
    }

    fn draw_viewing(&mut self) {
        let ((_, top), (_, bottom)) = self.screen.content_area();
        self.draw_figure(top as isize, bottom as isize);
        self.screen.header(&self.model.title());
        let hint = if self.status.is_empty() {
            "↑↓ folds · ←→ turn · Space shake · Backspace"
        } else {
            &self.status
        };
        self.screen.footer(hint);
    }

    /// Lists take the rows they need, and the pattern gets the rest.
    fn list_bottom(&self, top: isize, bottom: isize, rows: usize) -> isize {
        (top + rows as isize * (self.screen.line_height(GlyphStyle::Regular) + 4)).min(bottom)
    }

    /// The current pattern, fitted between rows `top` and `bottom`.
    fn draw_figure(&mut self, top: isize, bottom: isize) {
        let w = self.screen.size().x as i32;
        let (dy, h) = (top as i32, (bottom - top) as i32);
        if h < 60 {
            return;
        }
        let segs = self.model.figure(w, h);
        self.screen.lines(
            segs.iter().map(|&((x0, y0), (x1, y1))| ((x0, y0 + dy), (x1, y1 + dy))),
            ((0, dy), (w - 1, dy + h - 1)),
            1,
        );
    }
}
