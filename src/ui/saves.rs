//! The Save / Load screen: three manual slots, shared by camp, battle and title.

use macroquad::prelude::*;

use super::storage::{self, SLOTS};
use super::widgets::*;
use crate::logic::campaign::{Campaign, CHAPTER_COUNT};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SaveMode {
    Save,
    Load,
}

pub enum SaveResult {
    Stay,
    Close,
    /// Load this slot's campaign.
    Load(Box<Campaign>),
    /// Camp only: leave to the title screen.
    Quit,
    /// Save to this slot; the caller builds the snapshot (mid-battle saves).
    SaveTo(usize),
}

pub struct SaveMenu {
    pub mode: SaveMode,
    /// Saving is possible here (false on the title screen).
    can_save: bool,
    /// Offer "Quit to Title" (camp).
    quit: bool,
    /// Slot waiting for a second tap to overwrite / load over unsaved progress.
    confirm: Option<usize>,
    msg: Option<(String, f32)>,
    /// What each slot holds (read once, refreshed after a save).
    infos: Vec<Option<storage::SlotInfo>>,
}

impl SaveMenu {
    pub fn new(mode: SaveMode, can_save: bool, quit: bool) -> SaveMenu {
        SaveMenu { mode, can_save, quit, confirm: None, msg: None, infos: read_infos() }
    }

    /// Shows the result of a save.
    pub fn report(&mut self, n: usize, ok: bool) {
        self.infos = read_infos();
        self.msg = Some((if ok { format!("Saved to slot {}.", n + 1) } else { "Could not save on this device.".into() }, 2.5));
    }

    /// Draws the screen. `current` is what Save would write (the campaign, with the
    /// battle in progress when saving mid-battle).
    pub fn draw(&mut self, input: &mut Input, current: Option<&Campaign>) -> SaveResult {
        let (w, h) = (screen_width(), screen_height());
        let u = ui_unit();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.02, 0.03, 0.1, 0.8));
        let pw = (u * 30.0).min(w - u * 2.0);
        let bh = (u * 2.2).floor();
        let gap = (u * 0.4).floor();
        let rows = SLOTS as f32 + 2.0 + if self.quit { 1.0 } else { 0.0 };
        let ph = u * 4.2 + rows * (bh + gap) + SLOTS as f32 * u * 0.8 + u * 0.6;
        let panel = Rect::new((w - pw) / 2.0, ((h - ph) / 2.0).max(u * 0.4), pw, ph.min(h - u * 0.8));
        window(panel, 0.98);
        let x = panel.x + u * 1.2;
        let iw = panel.w - u * 2.4;
        let mut y = panel.y + u * 1.0;
        // Save / Load tabs.
        let half = ((iw - gap) / 2.0).floor();
        if self.can_save {
            let st = |on: bool| if on { ButtonStyle::Primary } else { ButtonStyle::Normal };
            if button(input, Rect::new(x, y, half, bh), "Save", st(self.mode == SaveMode::Save), u * 0.95) {
                self.mode = SaveMode::Save;
                self.confirm = None;
            }
            if button(input, Rect::new(x + half + gap, y, half, bh), "Load", st(self.mode == SaveMode::Load), u * 0.95) {
                self.mode = SaveMode::Load;
                self.confirm = None;
            }
        } else {
            text_centered("Load Game", panel.x + panel.w / 2.0, y + bh * 0.7, u * 1.1, ACCENT);
        }
        y += bh + gap;
        let hint = match (self.mode, self.confirm) {
            (SaveMode::Save, Some(_)) => "Tap the slot again to overwrite it.",
            (SaveMode::Load, Some(_)) => "Tap again to load. Unsaved progress here is lost.",
            (SaveMode::Save, None) => "Choose a slot to save to.",
            (SaveMode::Load, None) => "Choose a save to load.",
        };
        let (hint, hc) = match &self.msg {
            Some((m, _)) => (m.as_str(), GOOD),
            None => (hint, DIM),
        };
        text(hint, x, y + u * 0.9, u * 0.72, hc);
        y += u * 1.6;
        let mut out = SaveResult::Stay;
        for n in 0..SLOTS {
            let r = Rect::new(x, y, iw, bh);
            let info = self.infos.get(n).cloned().flatten();
            let label = match &info {
                Some(i) => {
                    let where_ = match i.turn {
                        Some(t) => format!("battle, turn {}", t),
                        None => "camp".to_string(),
                    };
                    format!("{}. Ch {}/{} {} ({})", n + 1, i.chapter + 1, CHAPTER_COUNT, i.title, where_)
                }
                None => format!("{}. Empty", n + 1),
            };
            let style = match (self.mode, &info) {
                (SaveMode::Load, None) => ButtonStyle::Disabled,
                _ if self.confirm == Some(n) => ButtonStyle::Danger,
                _ => ButtonStyle::Normal,
            };
            if button(input, r, &label, style, u * 0.8) {
                match self.mode {
                    SaveMode::Save => {
                        if info.is_some() && self.confirm != Some(n) {
                            self.confirm = Some(n);
                        } else {
                            self.confirm = None;
                            match current {
                                Some(c) => {
                                    let ok = storage::save_slot(n, c);
                                    self.report(n, ok);
                                }
                                None => out = SaveResult::SaveTo(n),
                            }
                        }
                    }
                    SaveMode::Load => {
                        if self.can_save && self.confirm != Some(n) {
                            self.confirm = Some(n);
                        } else if let Some(c) = storage::load_slot(n) {
                            out = SaveResult::Load(Box::new(c));
                        }
                    }
                }
            }
            if let Some(i) = &info {
                text_right(&format!("Saved {}", storage::format_time(i.saved_at)), r.x + r.w, r.y + r.h + u * 0.75, u * 0.6, DIM);
            }
            y += bh + gap + u * 0.8;
        }
        if self.quit {
            if button(input, Rect::new(x, y, iw, bh), "Quit to Title", ButtonStyle::Normal, u * 0.95) {
                out = SaveResult::Quit;
            }
            y += bh + gap;
        }
        if button(input, Rect::new(x, y, iw, bh), "Back", ButtonStyle::Normal, u * 0.95) {
            out = SaveResult::Close;
        }
        if let Some((_, t)) = &mut self.msg {
            *t -= get_frame_time();
            if *t <= 0.0 {
                self.msg = None;
            }
        }
        out
    }
}

fn read_infos() -> Vec<Option<storage::SlotInfo>> {
    (0..SLOTS).map(storage::slot_info).collect()
}
