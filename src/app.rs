//! Keys -> core, and drawing: the glass over the whole screen, words along the
//! bottom while somebody is there to read them, and the shelf.

use gam::menu::Point;
use gam::{GlyphStyle, PixelColor};
use kaleidoscope_core::glass::Mirrors;
use kaleidoscope_core::calm::Calm;
use kaleidoscope_core::model::{Model, Outcome, View, ON_SHELF, SHELF_COLUMNS};
use kaleidoscope_core::raster::Raster;
use precursor_appkit::date::Date;
use precursor_appkit::keys::Key;
use precursor_appkit::rng::Trng;
use precursor_appkit::screen::{Screen, MARGIN};

/// Height of the words along the bottom.
const WORDS: isize = 60;
/// Room for a name under each pattern on the shelf.
const NAME: isize = 16;
/// Milliseconds between two frames, on top of the 200 or so that one takes.
pub const FRAME_MS: usize = 250;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

pub struct App {
    screen: Screen,
    trng: Trng,
    model: Model,
    picture: Raster,
    /// The picture as it is on the screen, and how many rows of it.
    shown: Raster,
    shown_rows: isize,
    clock: ticktimer_server::Ticktimer,
    calm: Calm,
    /// A picture waits because showing it now would flash.
    waiting: bool,
    /// The patterns on the shelf, drawn once.
    shelf: Vec<Raster>,
    status: &'static str,
}

fn today() -> Option<(i32, u32, u32)> {
    let ms = llio::LocalTime::new().get_local_time_ms()?;
    let d = Date::from_epoch_ms(ms);
    Some((d.year, d.month as u32, d.day as u32))
}

impl App {
    pub fn new(screen: Screen, trng: Trng) -> Self {
        let size = screen.size();
        let picture = Raster::new(size.x as usize, size.y as usize);
        Self { screen, trng, model: Model::new(today()), picture, shown: Raster::default(), shown_rows: 0, clock: ticktimer_server::Ticktimer::new().unwrap(), calm: Calm::default(), waiting: false, shelf: Vec::new(), status: "" }
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    /// The pump runs only while the glass moves.
    pub fn animating(&self) -> bool { self.waiting || self.model.animating() }

    pub fn on_tick(&mut self) {
        if self.animating() {
            if self.model.animating() {
                self.model.tick();
            }
            self.draw_changes();
        }
    }

    pub fn on_key(&mut self, key: Key) -> Action {
        self.status = "";
        match self.model.on_key(key) {
            Outcome::Leave => return Action::Leave,
            Outcome::NewNumber => match self.trng.try_u32() {
                Ok(n) => self.model.shake(n),
                Err(_) => self.status = "It won't shake just now. Try again.",
            },
            Outcome::Stay => {}
        }
        Action::Stay
    }

    pub fn on_foreground(&mut self) { self.screen.refresh_size(); }

    pub fn draw(&mut self) {
        self.screen.clear();
        self.shown_rows = 0;
        match self.model.view {
            View::Looking => self.draw_looking(),
            View::Shelf => self.draw_shelf(),
        }
        self.screen.flush();
    }

    /// Work out the picture. If it would make the screen flash, the last one stays for now.
    fn render(&mut self) {
        self.model.render(&mut self.picture);
        let first = self.shown.width() != self.picture.width();
        self.waiting = !self.calm.allow(&self.picture, self.clock.elapsed_ms()) && !first;
        if self.waiting {
            self.picture.clone_from(&self.shown);
        }
    }

    /// Rows of the picture that can be seen.
    fn rows(&self) -> isize { self.screen.size().y - if self.model.words() { WORDS } else { 0 } }

    /// The next frame: only what is different from the last one.
    fn draw_changes(&mut self) {
        if self.rows() != self.shown_rows {
            return self.draw();
        }
        self.render();
        for y in 0..(self.shown_rows as usize).min(self.picture.height()) {
            let run = |(x, n): (usize, usize)| {
                (Point::new(x as isize, y as isize), Point::new((x + n) as isize - 1, y as isize))
            };
            for (dark, ink) in [(false, PixelColor::Light), (true, PixelColor::Dark)] {
                self.screen.fill_rects(self.picture.new_runs(&self.shown, y, dark).map(run), ink);
            }
        }
        self.screen.flush();
        self.shown.clone_from(&self.picture);
    }

    fn put(&self, r: &Raster, at: Point, rows: usize) {
        for y in 0..rows.min(r.height()) {
            let row = at.y + y as isize;
            let run = |(x, n): (usize, usize)| {
                (Point::new(at.x + x as isize, row), Point::new(at.x + (x + n) as isize - 1, row))
            };
            self.screen.fill_rects(r.runs(y).map(run), PixelColor::Dark);
        }
    }

    fn draw_looking(&mut self) {
        self.render();
        let size = self.screen.size();
        let top = self.rows();
        self.put(&self.picture, Point::new(0, 0), top as usize);
        self.shown.clone_from(&self.picture);
        self.shown_rows = top;
        if !self.model.words() {
            return;
        }
        self.screen.line(Point::new(0, top), Point::new(size.x - 1, top));
        let line = |y: isize, style, text: &str| {
            self.screen.text_in(Point::new(MARGIN, top + y), Point::new(size.x - MARGIN, top + y + 18), style, text);
        };
        self.screen.text_in(Point::new(MARGIN, top + 4), Point::new(170, top + 22), GlyphStyle::Bold, &self.model.title());
        if self.model.typing() {
            line(25, GlyphStyle::Small, "Every number has its own pattern. Try a birthday.");
            line(42, GlyphStyle::Small, "⏎ show it · Backspace erase");
            return;
        }
        self.screen.text_right(Point::new(size.x - MARGIN, top + 6), 160, GlyphStyle::Small, &self.model.about());
        let arrows = match self.model.pattern.mirrors {
            Mirrors::Star(_) => "↑↓ points",
            _ => "↑↓ mirrors",
        };
        let hold = if self.model.held { "⏎ let go" } else { "⏎ hold" };
        let first = format!("space shake · {arrows} · ←→ turn · {hold} · m tiles");
        line(25, GlyphStyle::Small, if self.status.is_empty() { &first } else { self.status });
        line(42, GlyphStyle::Small, ", . pieces · type any number · Backspace the shelf");
    }

    fn draw_shelf(&mut self) {
        let top = self.screen.header("The shelf");
        let bottom = self.screen.footer("arrows choose · ⏎ look inside · Backspace leave");
        let (cols, rows) = (SHELF_COLUMNS as isize, ON_SHELF.div_ceil(SHELF_COLUMNS) as isize);
        let cell = Point::new(self.screen.size().x / cols, (bottom - top) / rows);
        let (w, h) = ((cell.x - 12) as usize, (cell.y - NAME - 8) as usize);
        if self.shelf.len() != ON_SHELF {
            self.shelf = (0..ON_SHELF)
                .map(|i| {
                    let mut r = Raster::new(w, h);
                    self.model.render_shelf(i, &mut r);
                    r
                })
                .collect();
        }
        for (i, r) in self.shelf.iter().enumerate() {
            let at = Point::new(i as isize % cols * cell.x + 6, top + i as isize / cols * cell.y + 5);
            self.put(r, at, h);
            let end = Point::new(at.x + w as isize - 1, at.y + h as isize - 1);
            let (a, b, width) = if i == self.model.shelf {
                (Point::new(at.x - 4, at.y - 4), Point::new(end.x + 4, end.y + 4), 3)
            } else {
                (Point::new(at.x - 1, at.y - 1), Point::new(end.x + 1, end.y + 1), 1)
            };
            self.screen.frame(a, b, width);
            let name = Point::new(at.x, end.y + 5);
            self.screen.text_centered(name, Point::new(end.x, name.y + 13), GlyphStyle::Small, self.model.shelf_name(i));
        }
    }
}
