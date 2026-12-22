//! Emberfall Tactics — an original retro tactical RPG.
//!
//! `logic` holds the rules (pure Rust, unit-tested); `ui` renders with macroquad.

#[cfg(not(target_os = "android"))]
mod debug_script;
mod logic;
mod ui;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    // EMBERFALL_WINDOW=1600x720 (desktop testing): try other screen shapes.
    let (ww, wh) = std::env::var("EMBERFALL_WINDOW")
        .ok()
        .and_then(|v| v.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))))
        .unwrap_or((1280, 720));
    Conf {
        window_title: "Emberfall Tactics".to_owned(),
        window_width: ww,
        window_height: wh,
        high_dpi: true,
        window_resizable: true,
        fullscreen: cfg!(target_os = "android"),
        ..Default::default()
    }
}

/// Android entry point for the Gradle build (android/native builds this file as a library).
/// miniquad's Java activity calls `quad_main` once the app starts; cargo-quad-apk generates
/// the same function itself, so it exists only with the `android-lib` feature.
#[cfg(feature = "android-lib")]
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

#[macroquad::main(window_conf)]
async fn main() {
    // We read touches directly; don't also synthesize mouse clicks from them.
    simulate_mouse_with_touch(false);
    // The loading screen at once (plain first frame, then the title painting).
    ui::loading::frame(0.0).await;
    #[cfg(not(target_os = "android"))]
    if let Ok(path) = std::env::var("EMBERFALL_SPRITES") {
        debug_script::render_sprite_sheet(&path).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(dir) = std::env::var("EMBERFALL_EXTRA_MAPS") {
        debug_script::render_extra_maps(&dir).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(dir) = std::env::var("EMBERFALL_SPRITE_DIR") {
        debug_script::render_sprite_files(&dir).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(path) = std::env::var("EMBERFALL_PROJECTILES") {
        debug_script::render_projectiles(&path).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(path) = std::env::var("EMBERFALL_HERO_CHECK") {
        debug_script::render_hero_check(&path).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(path) = std::env::var("EMBERFALL_TRANSFORM") {
        debug_script::render_transform(&path).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(path) = std::env::var("EMBERFALL_BREATH") {
        debug_script::render_breath(&path).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(path) = std::env::var("EMBERFALL_CLASS_MAP") {
        debug_script::render_class_map(&path).await;
        return;
    }
    #[cfg(not(target_os = "android"))]
    if let Ok(dir) = std::env::var("EMBERFALL_MAPS") {
        debug_script::render_all_maps(&dir).await;
        return;
    }
    let profile = ui::storage::load_profile();
    // The loading screen speaks the player's language.
    ui::i18n::set(ui::i18n::Lang::from_code(&profile.language));
    ui::loading::frame(0.0).await;
    let (music, sfx) = ui::App::music_enabled(&profile);
    ui::audio::init(music, sfx).await;
    ui::clock::init();
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    if ui::clock::trailer() {
        ui::ads::set_backend(ui::ads::Backend::Off);
    }
    let mut app = ui::App::new(profile);
    #[cfg(not(target_os = "android"))]
    let mut script = debug_script::Script::from_env();
    loop {
        #[cfg(not(target_os = "android"))]
        if let Some(s) = script.as_mut() {
            if !s.before() {
                break;
            }
        }
        ui::clock::tick();
        app.frame();
        ui::audio::update();
        #[cfg(not(target_arch = "wasm32"))]
        ui::clock::pace(app.calm());
        #[cfg(not(target_os = "android"))]
        if let Some(s) = script.as_mut() {
            s.after();
        }
        next_frame().await;
    }
}
