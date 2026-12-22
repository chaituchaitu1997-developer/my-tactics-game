//! The loading screen shown at start-up while the music is synthesised and the sounds are
//! loaded (a few seconds on the web, less on a phone): the title painting, the logo, a
//! gold progress bar and "Loading...".

use macroquad::prelude::*;

use super::gfx::rgb;

/// Draws one loading frame at `progress` (0..1) and waits for the next frame.
pub async fn frame(progress: f32) {
    draw(progress);
    // Desktop check: EMBERFALL_LOADING_SHOT=<file.png> saves the screen once, halfway.
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    if progress >= 0.5 {
        if let Ok(path) = std::env::var("EMBERFALL_LOADING_SHOT") {
            if !SHOT.with(|s| s.replace(true)) {
                get_screen_data().export_png(&path);
            }
        }
    }
    next_frame().await;
}

fn draw(progress: f32) {
    let (w, h) = (screen_width(), screen_height());
    clear_background(rgb(16, 16, 30));
    // The very first frame stays plain: decoding the painting takes a moment, and the
    // player should see something at once.
    let first = FIRST.with(|f| f.replace(false));
    let u = (h / 22.0).min(w / 30.0);
    if !first {
        if super::portraits::draw_background("title", Rect::new(0.0, 0.0, w, h)) {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.03, 0.03, 0.08, 0.55));
        }
        let lw = (w * 0.8).min(u * 24.0);
        let logo = Rect::new((w - lw) / 2.0, h * 0.12, lw, h * 0.42);
        super::portraits::draw_image_fit("logo", logo);
    }
    // Progress bar: dark frame, gold fill.
    let bw = (w * 0.6).min(u * 20.0);
    let bh = (u * 0.9).max(8.0).floor();
    let (bx, by) = (((w - bw) / 2.0).floor(), (h * 0.7).floor());
    draw_rectangle(bx - 3.0, by - 3.0, bw + 6.0, bh + 6.0, Color::new(0.02, 0.02, 0.05, 0.9));
    draw_rectangle_lines(bx - 3.0, by - 3.0, bw + 6.0, bh + 6.0, 2.0, rgb(236, 194, 76));
    let p = progress.clamp(0.0, 1.0);
    draw_rectangle(bx, by, (bw * p).floor(), bh, rgb(236, 194, 76));
    draw_rectangle(bx, by, (bw * p).floor(), (bh * 0.35).floor(), rgb(252, 230, 150));
    let size = (u * 1.1).max(16.0);
    let msg = "Loading...";
    let tw = super::font::width(msg, size);
    super::font::draw(msg, (w - tw) / 2.0, by + bh + size * 1.6, size, rgb(236, 194, 76));
}

thread_local! {
    static SHOT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}
