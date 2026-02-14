//! UI rendering for Kaleidoscope.

extern crate alloc;
use alloc::format;
use alloc::string::String;

use gam::{Gam, Point, Line, TextView, TextBounds, GlyphStyle};

use crate::app::{KaleidoscopeApp, AppState, MenuField, PRESETS};

const SCREEN_W: i16 = 336;
const HEADER_H: i16 = 30;
const FOOTER_Y: i16 = 490;

fn draw_header(gam: &Gam, title: &str) {
    gam.draw_rectangle(Point::new(0, 0), Point::new(SCREEN_W, HEADER_H)).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, 2), Point::new(SCREEN_W - 8, HEADER_H)),
    );
    tv.style = GlyphStyle::Bold;
    tv.invert = true;
    tv.text = String::from(title);
    gam.post_textview(&mut tv).ok();
}

fn draw_footer(gam: &Gam, text: &str) {
    gam.draw_line(Line::new(Point::new(0, FOOTER_Y), Point::new(SCREEN_W, FOOTER_Y))).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, FOOTER_Y + 4), Point::new(SCREEN_W - 8, FOOTER_Y + 40)),
    );
    tv.style = GlyphStyle::Small;
    tv.text = String::from(text);
    gam.post_textview(&mut tv).ok();
}

pub fn draw(gam: &Gam, app: &KaleidoscopeApp) {
    gam.clear().ok();

    match app.state {
        AppState::Menu => draw_menu(gam, app),
        AppState::Viewing => draw_viewing(gam, app),
        AppState::Gallery => draw_gallery(gam, app),
    }

    gam.redraw().ok();
}

fn draw_menu(gam: &Gam, app: &KaleidoscopeApp) {
    draw_header(gam, "Kaleidoscope");

    let fields: [(MenuField, String); 6] = [
        (MenuField::Folds, format!("Folds:  < {} >", app.folds)),
        (MenuField::Shapes, format!("Shapes: < {} >", app.shapes)),
        (MenuField::Seed, format!("Seed:   < {} >", app.seed)),
        (MenuField::Generate, String::from("[ Generate ]")),
        (MenuField::Random, String::from("[ Random Pattern ]")),
        (MenuField::Gallery, String::from("[ Gallery ]")),
    ];

    let start_y: i16 = 60;
    let line_h: i16 = 36;

    for (i, (field, label)) in fields.iter().enumerate() {
        let y = start_y + (i as i16) * line_h;
        let selected = app.menu_field == *field;

        if selected {
            gam.draw_rectangle(
                Point::new(4, y - 2),
                Point::new(SCREEN_W - 4, y + line_h - 6),
            ).ok();
        }

        let mut tv = TextView::new(
            TextBounds::BoundingBox(
                Point::new(12, y),
                Point::new(SCREEN_W - 12, y + line_h),
            ),
        );
        tv.style = GlyphStyle::Regular;
        if selected { tv.invert = true; }
        tv.text = label.clone();
        gam.post_textview(&mut tv).ok();
    }

    let info_y = start_y + 6 * line_h + 10;
    let mut tv = TextView::new(
        TextBounds::BoundingBox(
            Point::new(12, info_y),
            Point::new(SCREEN_W - 12, info_y + 60),
        ),
    );
    tv.style = GlyphStyle::Small;
    tv.text = String::from("Arrows: adjust  Enter: generate\nRandom uses hardware TRNG seed");
    gam.post_textview(&mut tv).ok();

    draw_footer(gam, "Kaleidoscope v0.1");
}

fn draw_viewing(gam: &Gam, app: &KaleidoscopeApp) {
    let title = format!("{}-fold  {} shapes  seed={}",
        app.folds, app.shapes, app.seed);
    draw_header(gam, &title);

    for seg in &app.segments {
        if seg.y0 >= HEADER_H && seg.y1 >= HEADER_H
           && seg.y0 < FOOTER_Y && seg.y1 < FOOTER_Y
           && seg.x0 >= 0 && seg.x1 >= 0
           && seg.x0 < SCREEN_W && seg.x1 < SCREEN_W
        {
            gam.draw_line(Line::new(
                Point::new(seg.x0, seg.y0),
                Point::new(seg.x1, seg.y1),
            )).ok();
        }
    }

    draw_footer(gam, "Enter/Left/Menu: back to menu");
}

fn draw_gallery(gam: &Gam, app: &KaleidoscopeApp) {
    draw_header(gam, "Gallery — Presets");

    let start_y: i16 = 40;
    let line_h: i16 = 36;
    let visible = 11;

    let scroll = if app.gallery_cursor >= visible {
        app.gallery_cursor - visible + 1
    } else {
        0
    };

    for i in 0..PRESETS.len().min(visible) {
        let idx = scroll + i;
        if idx >= PRESETS.len() { break; }

        let preset = &PRESETS[idx];
        let y = start_y + (i as i16) * line_h;
        let selected = idx == app.gallery_cursor;

        if selected {
            gam.draw_rectangle(
                Point::new(4, y - 2),
                Point::new(SCREEN_W - 4, y + line_h - 6),
            ).ok();
        }

        let label = format!("{} ({}-fold, {}s)",
            preset.name, preset.folds, preset.shapes);

        let mut tv = TextView::new(
            TextBounds::BoundingBox(
                Point::new(12, y),
                Point::new(SCREEN_W - 12, y + line_h),
            ),
        );
        tv.style = GlyphStyle::Regular;
        if selected { tv.invert = true; }
        tv.text = label;
        gam.post_textview(&mut tv).ok();
    }

    draw_footer(gam, "Up/Down: browse  Enter: generate  Left: back");
}
