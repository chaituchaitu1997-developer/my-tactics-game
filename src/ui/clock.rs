//! The game's clock. Normally macroquad's frame time; with `EMBERFALL_FIXED_FPS=<n>`
//! (desktop trailer recording) every frame advances exactly 1/n s, so frames saved one by
//! one play back smoothly at n fps however long each save takes.

use std::cell::Cell;

use macroquad::prelude::{get_frame_time, get_time};

thread_local! {
    static FIXED: Cell<Option<f32>> = const { Cell::new(None) };
    static FRAMES: Cell<u64> = const { Cell::new(0) };
}

/// Reads `EMBERFALL_FIXED_FPS` once at start (absent on web / Android: real time).
pub fn init() {
    let fps = std::env::var("EMBERFALL_FIXED_FPS").ok().and_then(|v| v.parse::<f32>().ok()).filter(|f| *f > 0.0);
    FIXED.with(|f| f.set(fps.map(|f| 1.0 / f)));
}

/// `EMBERFALL_TRAILER=1` (desktop recording): no demo ads or store, no TEST BUILD tag.
pub fn trailer() -> bool {
    std::env::var("EMBERFALL_TRAILER").is_ok_and(|v| v == "1")
}

/// Battery saving (Android and desktop): after `QUIET` s with no touch, mouse or key while
/// the screen is calm, frames are stretched to 1/30 s by sleeping; any input or animation
/// brings 60 fps back at once. Not on the web (a browser can't sleep; it already slows
/// hidden tabs) and not with a fixed clock (recording).
#[cfg(not(target_arch = "wasm32"))]
pub fn pace(calm: bool) {
    use macroquad::prelude::*;
    const QUIET: f64 = 2.0;
    const SLOW: f32 = 1.0 / 30.0;
    thread_local! {
        static LAST_INPUT: Cell<f64> = const { Cell::new(0.0) };
        static LAST_MOUSE: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
        static PREV: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
    }
    let prev = PREV.with(|p| p.get());
    let done = || PREV.with(|p| p.set(Some(std::time::Instant::now())));
    let t = get_time();
    let mouse = mouse_position();
    let input = !touches().is_empty()
        || is_mouse_button_down(MouseButton::Left)
        || is_mouse_button_down(MouseButton::Right)
        || mouse_wheel() != (0.0, 0.0)
        || !get_keys_down().is_empty()
        || LAST_MOUSE.with(|m| m.replace(mouse)) != mouse;
    if input {
        LAST_INPUT.with(|l| l.set(t));
    }
    if !calm || FIXED.with(|f| f.get()).is_some() || t - LAST_INPUT.with(|l| l.get()) < QUIET {
        done();
        return;
    }
    // Stretch the whole frame (since the last call) to just under 1/30 s; with vsync the
    // buffer swap then lands on the next refresh.
    if let Some(prev) = prev {
        let rest = SLOW - 0.002 - prev.elapsed().as_secs_f32();
        if rest > 0.001 {
            std::thread::sleep(std::time::Duration::from_secs_f32(rest));
        }
    }
    done();
}

/// Called once per frame by the main loop.
pub fn tick() {
    FRAMES.with(|f| f.set(f.get() + 1));
}

/// Seconds since the last frame.
pub fn dt() -> f32 {
    FIXED.with(|f| f.get()).unwrap_or_else(get_frame_time)
}

/// Seconds since start (for looping animations).
pub fn now() -> f64 {
    match FIXED.with(|f| f.get()) {
        Some(step) => FRAMES.with(|f| f.get()) as f64 * step as f64,
        None => get_time(),
    }
}
