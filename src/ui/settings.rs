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
    /// How fast story and battle text types out: 0 Slow, 1 Normal, 2 Fast, 3 Instant.
    pub text_speed: u8,
    /// Team markers drawn with shapes as well as colours (colour-blind friendly): a circle
    /// for your army, a diamond for enemies, a square for allies.
    pub team_shapes: bool,
    /// Tapping a blue tile only marks it; a second tap on it moves the unit.
    pub confirm_move: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { fast: false, skip_enemy_scenes: false, large_text: false, vibration: true, auto_end: true, enemy_range: false, text_speed: 1, team_shapes: false, confirm_move: false }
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

/// Letters per second for the typewriter text (Settings > Text Speed).
pub fn text_cps() -> f32 {
    match get().text_speed {
        0 => 45.0,
        2 => 180.0,
        3 => 100_000.0,
        _ => 90.0,
    }
}

/// The Text Speed setting's name.
pub fn text_speed_name(k: u8) -> &'static str {
    match k {
        0 => "Slow",
        2 => "Fast",
        3 => "Instant",
        _ => "Normal",
    }
}
