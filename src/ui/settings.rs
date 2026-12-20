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
    /// Shade every tile an enemy can reach (the battle menu's Range: On / Off), kept
    /// between battles.
    pub enemy_range: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { fast: false, skip_enemy_scenes: false, large_text: false, vibration: true, auto_end: true, enemy_range: false }
    }
}

thread_local! {
    static CURRENT: Cell<Settings> = Cell::new(Settings::default());
    static PANEL: Cell<bool> = const { Cell::new(false) };
    /// Set when the panel opens: the tap that opened it must not also act on it.
    static FRESH: Cell<bool> = const { Cell::new(false) };
}

/// Opens the shared Settings panel (title screen, camp and battle all use this).
pub fn open_panel() {
    PANEL.with(|p| p.set(true));
    FRESH.with(|f| f.set(true));
}

/// True once, on the frame the panel opened (its input is ignored that frame).
pub fn take_fresh() -> bool {
    FRESH.with(|f| f.replace(false))
}

pub fn panel_open() -> bool {
    PANEL.with(|p| p.get())
}

pub fn close_panel() {
    PANEL.with(|p| p.set(false));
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
