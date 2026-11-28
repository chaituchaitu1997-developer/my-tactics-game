//! Player preferences that the drawing and battle code read every frame.

use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Faster unit movement and effects.
    pub fast: bool,
    /// Skip the close-up battle scene for enemy-phase fights.
    pub skip_enemy_scenes: bool,
    /// Bigger text and buttons.
    pub large_text: bool,
    /// Phone vibration on hits, crits and level-ups.
    pub vibration: bool,
    /// End the player phase as soon as every unit has acted.
    pub auto_end: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { fast: false, skip_enemy_scenes: false, large_text: false, vibration: true, auto_end: true }
    }
}

thread_local! {
    static CURRENT: Cell<Settings> = Cell::new(Settings::default());
}

pub fn get() -> Settings {
    CURRENT.with(|c| c.get())
}

pub fn set(s: Settings) {
    CURRENT.with(|c| c.set(s));
}

/// Multiplier for all UI sizes.
pub fn ui_scale() -> f32 {
    if get().large_text {
        1.18
    } else {
        1.0
    }
}
