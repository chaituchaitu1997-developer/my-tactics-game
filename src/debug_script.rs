//! Desktop-only automation for screenshots / smoke tests.
//!
//! EMBERFALL_SCRIPT="30 shot title; 40 tap 0.5 0.52; 120 tile 1 10; 140 shot selected"
//!   <frame> shot <name>      save <EMBERFALL_SHOT_DIR>/<name>.png
//!   <frame> tap <fx> <fy>    tap at a fraction of the screen
//!   <frame> tile <x> <y>     tap the centre of a map tile
//!   <frame> win              defeat every enemy in the current battle
//!   <frame> quit

use macroquad::prelude::*;

use crate::ui::widgets::{inject_tap, Layout};

/// Set by the `win` command; the battle screen consumes it.
pub static WIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct Script {
    steps: Vec<(u64, String)>,
    frame: u64,
    dir: String,
}

impl Script {
    pub fn from_env() -> Option<Script> {
        let raw = std::env::var("EMBERFALL_SCRIPT").ok()?;
        let dir = std::env::var("EMBERFALL_SHOT_DIR").unwrap_or_else(|_| ".".into());
        let steps = raw
            .split(';')
            .filter_map(|s| {
                let s = s.trim();
                let (f, rest) = s.split_once(' ')?;
                Some((f.parse().ok()?, rest.to_string()))
            })
            .collect();
        Some(Script { steps, frame: 0, dir })
    }

    /// Runs before the frame's update. Returns false to quit.
    pub fn before(&mut self) -> bool {
        self.frame += 1;
        for (f, cmd) in &self.steps {
            if *f != self.frame {
                continue;
            }
            let parts: Vec<&str> = cmd.split_whitespace().collect();
            match parts.as_slice() {
                ["tap", x, y] => inject_tap(vec2(x.parse::<f32>().unwrap() * screen_width(), y.parse::<f32>().unwrap() * screen_height())),
                ["tile", x, y] => {
                    let l = Layout::compute(16, 12, 1, Vec2::ZERO);
                    let r = l.tile_rect(x.parse().unwrap(), y.parse().unwrap());
                    inject_tap(r.center());
                }
                ["win"] => WIN.store(true, std::sync::atomic::Ordering::Relaxed),
                ["quit"] => return false,
                _ => {}
            }
        }
        true
    }

    /// Runs after drawing, before presenting.
    pub fn after(&self) {
        for (f, cmd) in &self.steps {
            if *f == self.frame {
                if let Some(name) = cmd.strip_prefix("shot ") {
                    get_screen_data().export_png(&format!("{}/{}.png", self.dir, name.trim()));
                }
            }
        }
    }
}

/// `EMBERFALL_MAPS=<dir>`: renders every chapter's map with its starting units to
/// `<dir>/chapter_NN.png` (the army as it stands at that point in the story), then exits.
pub async fn render_all_maps(dir: &str) {
    use crate::logic::campaign::{Campaign, CHAPTER_COUNT};
    use crate::ui::gfx::{self, UnitLook};
    let mut c = Campaign::new_with(false, crate::logic::campaign::Difficulty::Normal);
    for n in 0..CHAPTER_COUNT {
        c.chapter = n;
        c.begin_chapter();
        let b = c.battle(1);
        gfx::set_biome(b.biome);
        let (mw, mh) = (b.map.width, b.map.height);
        let tile = (screen_width() / mw as f32).min(screen_height() / mh as f32).floor();
        let (ox, oy) = ((screen_width() - tile * mw as f32) / 2.0, (screen_height() - tile * mh as f32) / 2.0);
        for _ in 0..3 {
            clear_background(Color::from_rgba(16, 16, 30, 255));
            gfx::draw_terrain_map(mw, mh, (0, 0, mw - 1, mh - 1), |x, y| b.map.at(crate::logic::Pos::new(x, y)), |x, y| Rect::new(ox + x as f32 * tile, oy + y as f32 * tile, tile, tile), |_, _| false, 0.0);
            for u in b.units.iter().filter(|u| u.alive) {
                let (x, y) = (ox + u.pos.x as f32 * tile, oy + u.pos.y as f32 * tile);
                gfx::draw_unit(UnitLook::of(u), x, y, tile, false, 1.0, false);
                if u.is_boss {
                    draw_rectangle_lines(x + 1.0, y + 1.0, tile - 2.0, tile - 2.0, 3.0, Color::from_rgba(255, 200, 60, 255));
                }
            }
            next_frame().await;
        }
        // Draw once more and grab it before presenting.
        clear_background(Color::from_rgba(16, 16, 30, 255));
        gfx::draw_terrain_map(mw, mh, (0, 0, mw - 1, mh - 1), |x, y| b.map.at(crate::logic::Pos::new(x, y)), |x, y| Rect::new(ox + x as f32 * tile, oy + y as f32 * tile, tile, tile), |_, _| false, 0.0);
        for u in b.units.iter().filter(|u| u.alive) {
            let (x, y) = (ox + u.pos.x as f32 * tile, oy + u.pos.y as f32 * tile);
            gfx::draw_unit(UnitLook::of(u), x, y, tile, false, 1.0, false);
            if u.is_boss {
                draw_rectangle_lines(x + 1.0, y + 1.0, tile - 2.0, tile - 2.0, 3.0, Color::from_rgba(255, 200, 60, 255));
            }
        }
        get_screen_data().export_png(&format!("{}/chapter_{:02}.png", dir, n + 1));
        next_frame().await;
    }
}

/// `EMBERFALL_SPRITES=<file.png>`: draws every class for both teams on one sheet, then exits.
pub async fn render_sprite_sheet(path: &str) {
    use crate::logic::unit::{Class, Team};
    use crate::ui::gfx::{self, UnitLook};
    use crate::logic::items::ItemId;
    let classes = [
        Class::Lord, Class::Mercenary, Class::Lancer, Class::Soldier, Class::Fighter, Class::Brigand, Class::Knight, Class::Archer, Class::Mage,
        Class::Cleric, Class::Cavalier, Class::PegasusKnight, Class::Thief, Class::Highlord, Class::Hero, Class::Halberdier, Class::Warrior,
        Class::General, Class::Sniper, Class::Sage, Class::Bishop, Class::Paladin, Class::FalconKnight, Class::Rogue, Class::Warlord, Class::Sorcerer,
    ];
    let names = ["Kael", "Dain", "Brenna", "Grunt", "Holt", "Raider", "Sera", "Tamsin", "Orrin", "Liese", "Garrett", "Skye", "Pip", "Kael", "Rhea", "Maeve", "Toma", "Bram", "Corvin", "Seren", "Aldous", "Garrett", "Skye", "Pip", "Varga", "Morvaine"];
    let s = (screen_width() / 14.0).floor();
    let draw = || {
        clear_background(Color::from_rgba(70, 120, 60, 255));
        for (k, c) in classes.iter().enumerate() {
            for (row, team) in [Team::Player, Team::Enemy].iter().enumerate() {
                let item = match c.info().kinds.first() {
                    Some(crate::logic::unit::WeaponKind::Lance) => ItemId::IronLance,
                    Some(crate::logic::unit::WeaponKind::Axe) => ItemId::IronAxe,
                    Some(crate::logic::unit::WeaponKind::Bow) => ItemId::ShortBow,
                    Some(crate::logic::unit::WeaponKind::Magic) => ItemId::Ember,
                    Some(crate::logic::unit::WeaponKind::Staff) => ItemId::Mend,
                    _ => ItemId::IronSword,
                };
                let u = crate::logic::unit::Unit::generic(names[k], *c, *team, 5, &[item], crate::logic::Pos::new(0, 0));
                let x = (k % 13) as f32 * s + s * 0.3;
                let y = ((k / 13) * 2 + row) as f32 * s * 1.05 + s * 0.2;
                gfx::draw_unit(UnitLook::of(&u), x, y, s, false, 1.0, false);
            }
        }
    };
    for _ in 0..3 {
        draw();
        next_frame().await;
    }
    draw();
    get_screen_data().export_png(path);
}
