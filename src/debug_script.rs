//! Desktop-only automation for screenshots / smoke tests.
//!
//! EMBERFALL_SCRIPT="30 shot title; 40 tap 0.5 0.52; 120 tile 1 10; 140 shot selected"
//!   <frame> shot <name>      save <EMBERFALL_SHOT_DIR>/<name>.png
//!   <frame> tap <fx> <fy>    tap at a fraction of the screen
//!   <frame> tile <x> <y>     tap the centre of a map tile
//!   <frame> rec <name> <n>   save the next <n> frames as <name>_00000.png.. (with
//!                            EMBERFALL_FIXED_FPS=30 they play back smoothly at 30 fps)
//!   <frame> win              defeat every enemy in the current battle
//!   <frame> endturn          end the next player phase (safe to send during the enemy's)
//!   <frame> quit

use macroquad::prelude::*;

use crate::ui::widgets::{inject_tap, Layout};

/// Set by the `win` command; the battle screen consumes it.
pub static WIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `endturn`: ends the next player phase (waits for it if the enemy is moving).
pub static END_TURN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `lose`: every player unit falls (tests defeat screens).
pub static LOSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub struct Script {
    steps: Vec<(u64, String)>,
    frame: u64,
    dir: String,
    /// Recording: file prefix, first frame, frames left.
    rec: Option<(String, u64, u64)>,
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
        Some(Script { steps, frame: 0, dir, rec: None })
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
                ["rec", name, n] => self.rec = Some((name.to_string(), self.frame, n.parse().unwrap_or(0))),
                ["endturn"] => END_TURN.store(true, std::sync::atomic::Ordering::Relaxed),
                ["win"] => WIN.store(true, std::sync::atomic::Ordering::Relaxed),
                ["lose"] => LOSE.store(true, std::sync::atomic::Ordering::Relaxed),
                ["quit"] => return false,
                _ => {}
            }
        }
        true
    }

    /// Runs after drawing, before presenting.
    pub fn after(&mut self) {
        crate::ui::widgets::clear_injected();
        if let Some((name, start, left)) = self.rec.as_mut() {
            get_screen_data().export_png(&format!("{}/{}_{:05}.png", self.dir, name, self.frame - *start));
            *left = left.saturating_sub(1);
            if *left == 0 {
                self.rec = None;
            }
        }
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
/// With `EMBERFALL_MAP_UNITS=0` the maps are drawn empty (terrain only).
pub async fn render_all_maps(dir: &str) {
    let units = std::env::var("EMBERFALL_MAP_UNITS").map_or(true, |v| v != "0");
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
            for u in b.units.iter().filter(|u| u.alive && units) {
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
        for u in b.units.iter().filter(|u| u.alive && units) {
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

/// `EMBERFALL_SPRITE_DIR=<dir>`: saves every class's map sprite for each team
/// (blue player, red enemy, green ally) as `<dir>/<class>_<team>.png` on a magenta
/// key colour (made transparent afterwards by scripts/key-sprites.py), then exits.
pub async fn render_sprite_files(dir: &str) {
    use crate::logic::items::ItemId;
    use crate::logic::unit::{Class, Team, WeaponKind};
    use crate::ui::gfx::{self, UnitLook};
    let classes = Class::all();
    let teams = [(Team::Player, "player"), (Team::Enemy, "enemy"), (Team::Ally, "ally")];
    let s = (screen_height() / (teams.len() as f32 + 0.5)).min(screen_width() / 9.0).floor().min(160.0);
    let per_row = (screen_width() / s).floor() as usize;
    // Draw in batches that fit the window; grab each cell from the screenshot.
    let mut k0 = 0;
    while k0 < classes.len() {
        let batch: Vec<Class> = classes.iter().copied().skip(k0).take(per_row).collect();
        let draw = || {
            clear_background(Color::from_rgba(255, 0, 255, 255));
            for (i, c) in batch.iter().enumerate() {
                for (row, (team, _)) in teams.iter().enumerate() {
                    let item = match c.info().kinds.first() {
                        Some(WeaponKind::Lance) => ItemId::IronLance,
                        Some(WeaponKind::Axe) => ItemId::IronAxe,
                        Some(WeaponKind::Bow) => ItemId::ShortBow,
                        Some(WeaponKind::Magic) => ItemId::Ember,
                        Some(WeaponKind::Staff) => ItemId::Mend,
                        _ => ItemId::IronSword,
                    };
                    let u = crate::logic::unit::Unit::generic(c.name(), *c, *team, 5, &[item], crate::logic::Pos::new(0, 0));
                    gfx::draw_unit(UnitLook::of(&u), i as f32 * s, row as f32 * s, s, false, 1.0, false);
                }
            }
        };
        for _ in 0..3 {
            draw();
            next_frame().await;
        }
        draw();
        let shot = get_screen_data();
        let (sw, sh) = (shot.width as f32, shot.height as f32);
        // The screenshot may be at a different scale than logical pixels (HiDPI).
        let scale = sw / screen_width();
        for (i, c) in batch.iter().enumerate() {
            for (row, (_, tname)) in teams.iter().enumerate() {
                let x = (i as f32 * s * scale).round();
                // Screen data rows run bottom-up.
                let y = (sh - (row as f32 + 1.0) * s * scale).round();
                let cell = shot.sub_image(Rect::new(x, y.max(0.0), (s * scale).round(), (s * scale).round()));
                let name = c.name().to_lowercase().replace(' ', "_");
                cell.export_png(&format!("{}/{}_{}.png", dir, name, tname));
            }
        }
        next_frame().await;
        k0 += per_row;
    }
}

/// `EMBERFALL_EXTRA_MAPS=<dir>`: renders the maps that aren't story chapters, terrain
/// only: the arena (with its floor and crowd), sample skirmish maps (early and late
/// army) and today's Daily Challenge at a few chapters. Then exits.
pub async fn render_extra_maps(dir: &str) {
    use crate::logic::campaign::{Campaign, Difficulty, CHAPTER_COUNT};
    use crate::logic::map::Map;
    use crate::ui::gfx;
    let army_at = |n: usize| {
        let mut c = Campaign::new_with(false, Difficulty::Normal);
        for k in 0..=n.min(CHAPTER_COUNT - 1) {
            c.chapter = k;
            c.begin_chapter();
        }
        c
    };
    let mut jobs: Vec<(String, Map, crate::logic::terrain::Biome, bool)> = Vec::new();
    jobs.push(("arena".into(), crate::logic::campaign::arena_map(), crate::logic::terrain::Biome::Desert, true));
    for (label, n) in [("early", 3), ("late", 14)] {
        let c = army_at(n);
        for k in 1..=2u64 {
            let b = c.skirmish(1000 * k + n as u64);
            jobs.push((format!("skirmish_{}_{}", label, k), b.map.clone(), b.biome, false));
        }
    }
    let day = crate::ui::storage::today();
    for n in [3usize, 10, 18] {
        let mut c = army_at(n);
        if let Some(b) = c.start_daily(day) {
            jobs.push((format!("daily_today_ch{:02}", n + 1), b.map.clone(), b.biome, false));
        }
    }
    for (name, map, biome, arena) in jobs {
        gfx::set_biome(biome);
        let (mw, mh) = (map.width, map.height);
        let tile = (screen_width() / mw as f32).min(screen_height() / mh as f32).floor();
        let (ox, oy) = ((screen_width() - tile * mw as f32) / 2.0, (screen_height() - tile * mh as f32) / 2.0);
        let rect = |x: i32, y: i32| Rect::new(ox + x as f32 * tile, oy + y as f32 * tile, tile, tile);
        let draw = || {
            clear_background(Color::from_rgba(16, 16, 30, 255));
            gfx::draw_terrain_map(mw, mh, (0, 0, mw - 1, mh - 1), |x, y| map.at(crate::logic::Pos::new(x, y)), rect, |_, _| false, 0.0);
            if arena {
                crate::ui::battle_screen::paint_arena(&map, (0, 0, mw - 1, mh - 1), rect, 0.3, false);
            }
        };
        for _ in 0..3 {
            draw();
            next_frame().await;
        }
        draw();
        get_screen_data().export_png(&format!("{}/{}.png", dir, name));
        next_frame().await;
    }
}

/// `EMBERFALL_CLASS_MAP=<file.png>`: draws chapter 1's terrain at the normal in-game zoom
/// with every class standing on it (base class on top, its promotion right below;
/// player rows first, then enemy rows), so their sizes can be compared on a real map.
pub async fn render_class_map(path: &str) {
    use crate::logic::campaign::{Campaign, Difficulty};
    use crate::logic::items::ItemId;
    use crate::logic::unit::{Class, Team, WeaponKind};
    use crate::ui::gfx::{self, UnitLook};
    let cols: [(Option<Class>, Class); 15] = [
        (Some(Class::Lord), Class::Highlord), (Some(Class::Mercenary), Class::Hero), (Some(Class::Lancer), Class::Halberdier),
        (Some(Class::Soldier), Class::Halberdier), (Some(Class::Fighter), Class::Warrior), (Some(Class::Brigand), Class::Warrior),
        (Some(Class::Knight), Class::General), (Some(Class::Archer), Class::Sniper), (Some(Class::Mage), Class::Sage),
        (Some(Class::Cleric), Class::Bishop), (Some(Class::Cavalier), Class::Paladin), (Some(Class::PegasusKnight), Class::FalconKnight),
        (Some(Class::Thief), Class::Rogue), (None, Class::Warlord), (None, Class::Sorcerer),
    ];
    let mut c = Campaign::new_with(false, Difficulty::Normal);
    c.chapter = 0;
    c.begin_chapter();
    let b = c.battle(1);
    gfx::set_biome(b.biome);
    let (mw, mh) = (b.map.width, b.map.height);
    // Same tile size as the battle screen's default zoom in landscape (11 rows visible).
    let tile = (screen_height() / 11.0).floor();
    let (vc, vr) = ((screen_width() / tile).ceil() as i32, 11);
    let item = |k: Class| match k.info().kinds.first() {
        Some(WeaponKind::Lance) => ItemId::IronLance,
        Some(WeaponKind::Axe) => ItemId::IronAxe,
        Some(WeaponKind::Bow) => ItemId::ShortBow,
        Some(WeaponKind::Magic) => ItemId::Ember,
        Some(WeaponKind::Staff) => ItemId::Mend,
        _ => ItemId::IronSword,
    };
    let x0 = ((vc - cols.len() as i32) / 2).max(0);
    let draw = || {
        clear_background(Color::from_rgba(16, 16, 30, 255));
        gfx::draw_terrain_map(vc, vr, (0, 0, vc - 1, vr - 1), |x, y| if [1, 3, 6, 8].contains(&y) { crate::logic::terrain::Terrain::Plains } else { b.map.at(crate::logic::Pos::new(x.rem_euclid(mw), y.rem_euclid(mh))) }, |x, y| Rect::new(x as f32 * tile, y as f32 * tile, tile, tile), |_, _| false, 0.0);
        for (team, r0) in [(Team::Player, 1), (Team::Enemy, 6)] {
            for (i, (base, promo)) in cols.iter().enumerate() {
                let x = (x0 + i as i32) as f32 * tile;
                for (k, row) in [(*base, r0), (Some(*promo), r0 + 2)] {
                    if let Some(k) = k.filter(|k| !(*k == Class::Lord && team == Team::Enemy)) {
                        let u = crate::logic::unit::Unit::generic(if k == Class::Lord && team == Team::Player { "Kael" } else { "x" }, k, team, 5, &[item(k)], crate::logic::Pos::new(0, 0));
                        gfx::draw_unit(UnitLook::of(&u), x, row as f32 * tile, tile, false, 1.0, false);
                    }
                }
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

/// `EMBERFALL_HERO_CHECK=<file.png>`: Rhea (from the real Chapter 13 battle) with her
/// sword and with her Hand Axe, as an enemy and after joining, and Khadra with a Sand
/// Rider (Chapter 14 allies), each in every pose at fight-scene size, then exits.
pub async fn render_hero_check(path: &str) {
    use crate::logic::campaign::{Campaign, Difficulty};
    use crate::logic::unit::Team;
    use crate::ui::gfx::{self, UnitLook};
    use crate::ui::sprites::Pose;
    let b13 = Campaign::test_start(12, false, Difficulty::Normal).battle(1);
    let b14 = Campaign::test_start(13, false, Difficulty::Normal).battle(1);
    let find = |b: &crate::logic::battle::Battle, n: &str| b.units.iter().find(|u| u.name == n).cloned().unwrap_or_else(|| panic!("{n} not in battle"));
    let rhea = find(&b13, "Rhea");
    let mut rhea_axe = rhea.clone();
    if let Some(i) = rhea_axe.items.iter().position(|it| it.id == crate::logic::items::ItemId::HandAxe) {
        let it = rhea_axe.items.remove(i);
        rhea_axe.items.insert(0, it);
    }
    let rhea_axe_copy = rhea_axe.clone();
    let mut rhea_joined = rhea_axe.clone();
    rhea_joined.team = Team::Player;
    let rows: Vec<(String, crate::logic::unit::Unit)> = vec![
        ("Rhea (enemy) sword".into(), rhea.clone()),
        ("Rhea (enemy) axe".into(), rhea_axe),
        ("Rhea (joined) axe".into(), rhea_joined),
        ("Hero (male) sword".into(), { let mut m = rhea.clone(); m.name = "Hero".into(); m.look = 3; m }),
        ("Hero (male) axe".into(), { let mut m = rhea_axe_copy.clone(); m.name = "Hero".into(); m.look = 3; m }),
        ("Khadra (ally)".into(), find(&b14, "Khadra")),
        ("Sand Rider (ally)".into(), find(&b14, "Sand Rider")),
    ];
    let poses = [("idle", Pose::Idle), ("attack .3", Pose::Attack(0.3)), ("attack .6", Pose::Attack(0.6)), ("crit .5", Pose::Crit(0.5)), ("crit .8", Pose::Crit(0.8)), ("hit", Pose::Hit)];
    let rh = screen_height() / rows.len() as f32;
    let cw = (screen_width() - 260.0) / poses.len() as f32;
    let size = (rh * 0.95).min(cw).floor();
    let draw = || {
        clear_background(Color::from_rgba(96, 120, 90, 255));
        for (r, (label, un)) in rows.iter().enumerate() {
            let y = r as f32 * rh;
            draw_text(label, 8.0, y + rh / 2.0, 22.0, WHITE);
            let w = un.weapon().map(|w| format!("{:?}", w.kind)).unwrap_or_default();
            draw_text(&w, 8.0, y + rh / 2.0 + 22.0, 20.0, YELLOW);
            let look = UnitLook::of(un);
            for (k, (_, pose)) in poses.iter().enumerate() {
                let x = 260.0 + k as f32 * cw;
                draw_rectangle_lines(x, y, cw, rh, 1.0, Color::from_rgba(60, 80, 60, 255));
                gfx::draw_unit_posed(look, x + (cw - size) / 2.0, y + rh - size, size, false, 1.0, false, false, *pose);
            }
        }
        for (k, (name, _)) in poses.iter().enumerate() {
            draw_text(name, 260.0 + k as f32 * cw + 6.0, 18.0, 20.0, WHITE);
        }
    };
    for _ in 0..3 {
        draw();
        next_frame().await;
    }
    draw();
    get_screen_data().export_png(path);
}

/// `EMBERFALL_TRANSFORM=<file.png>`: Korrath's Transform effect on a map tile at six
/// moments (human form before the flash, dragon after), side by side, then exits.
pub async fn render_transform(path: &str) {
    use crate::logic::unit::{Team, WeaponKind};
    use crate::ui::sprites::{self, Pose};
    let moments = [0.1f32, 0.3, 0.42, 0.5, 0.7, 0.9];
    let cell = screen_width() / moments.len() as f32;
    let tile = (cell * 0.4).floor();
    let draw = || {
        clear_background(Color::from_rgba(70, 60, 55, 255));
        for (n, p) in moments.iter().enumerate() {
            let r = Rect::new(n as f32 * cell + (cell - tile) / 2.0, screen_height() * 0.55, tile, tile);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::from_rgba(120, 110, 100, 255));
            let key = if *p < crate::ui::battle_screen::TRANSFORM_SWAP { "hero_korrath" } else { "hero_korrath_dragon" };
            let inset = r.w * 0.06;
            sprites::draw(key, Team::Player, WeaponKind::Dragon, Pose::Idle, 0.0, r.x + inset, r.y + inset * 1.5, r.w - inset * 2.0, false, false, 1.0);
            crate::ui::battle_screen::draw_transform(r, *p, 1.0 + *p);
            draw_text(format!("p={:.2}", p), r.x, screen_height() * 0.95, 24.0, WHITE);
        }
    };
    for _ in 0..3 {
        draw();
        next_frame().await;
    }
    draw();
    get_screen_data().export_png(path);
}

/// `EMBERFALL_BREATH=<file.png>`: Korrath's dragon breath at the fight close-up's real
/// spacing, normal attack (top half) and critical (bottom half), saved as
/// `<file>_1.png`.. for five moments of the strike, then exits.
pub async fn render_breath(path: &str) {
    use crate::logic::unit::{Team, WeaponKind};
    use crate::ui::sprites::{self, Pose};
    let w = screen_width();
    let hh = screen_height() / 2.0;
    let size = (hh * 0.36).floor();
    let impact = 0.5 / 1.15;
    let stem = path.trim_end_matches(".png");
    for (n, k) in [0.22f32, 0.29, 0.36, 0.43, 0.5].iter().enumerate() {
        let k = *k;
        let draw = || {
            clear_background(Color::from_rgba(70, 100, 70, 255));
            for row in 0..2 {
                let crit = row == 1;
                let gy = row as f32 * hh + hh * 0.78;
                let base_y = gy - size * 0.92;
                let (lx, rx) = (w * 0.34 - size, w * 0.66);
                let pose_p = (k / (impact + 0.25)).min(0.999);
                let pose = if crit { Pose::Crit(pose_p) } else { Pose::Attack(pose_p) };
                draw_line(0.0, gy, w, gy, 2.0, Color::from_rgba(40, 60, 40, 255));
                sprites::draw("class_knight", Team::Enemy, WeaponKind::Lance, Pose::Idle, 0.0, lx, base_y, size, false, false, 1.0);
                sprites::draw("hero_korrath_dragon", Team::Player, WeaponKind::Dragon, pose, 0.0, rx, base_y, size, true, false, 1.0);
                let start = (impact + 0.25) / 3.0 - 0.03;
                let end = impact + 0.14;
                if k > start && k < end {
                    let head = ((k - start) / (impact - start)).min(1.0);
                    let tail = ((k - impact) / (end - impact)).max(0.0);
                    let mouth = crate::ui::battle_screen::breath_mouth(rx, base_y, size, true, crit);
                    crate::ui::battle_screen::draw_breath(mouth, vec2(lx + size * 0.5, base_y + size * 0.45), head, tail, 1.0 + k, size, crit);
                }
                let label = format!("{} k={:.2}", if crit { "crit" } else { "attack" }, k);
                draw_text(&label, 10.0, row as f32 * hh + 24.0, 24.0, WHITE);
            }
        };
        for _ in 0..3 {
            draw();
            next_frame().await;
        }
        draw();
        get_screen_data().export_png(&format!("{}_{}.png", stem, n + 1));
        next_frame().await;
    }
}

/// `EMBERFALL_PROJECTILES=<file.png>`: every flying shot in the fight close-up (arrow,
/// then fire, thunder, wind, light and dark bolts), each at three points of its flight.
pub async fn render_projectiles(path: &str) {
    use crate::logic::unit::{Element, Team, WeaponKind};
    use crate::ui::sprites::{self, Pose};
    use std::f32::consts::PI;
    let w = screen_width();
    let rows = 6;
    let rh = screen_height() / rows as f32;
    let size = (rh * 0.9).floor();
    let draw = || {
        clear_background(Color::from_rgba(96, 150, 200, 255));
        for row in 0..rows {
            let gy = row as f32 * rh + rh * 0.95;
            let base_y = gy - size * 0.92;
            let (lx, rx) = (w * 0.30 - size, w * 0.70);
            draw_rectangle(0.0, gy, w, rh * 0.05, Color::from_rgba(80, 130, 60, 255));
            let (key, weapon) = if row == 0 { ("class_archer", WeaponKind::Bow) } else { ("class_mage", WeaponKind::Magic) };
            sprites::draw("class_knight", Team::Enemy, WeaponKind::Lance, Pose::Idle, 0.0, lx, base_y, size, false, false, 1.0);
            sprites::draw(key, Team::Player, weapon, Pose::Idle, 0.0, rx, base_y, size, true, false, 1.0);
            let from = rx + size * 0.5;
            let to = lx + size * 0.5;
            for (i, p) in [0.2f32, 0.5, 0.8].iter().enumerate() {
                let x = from + (to - from) * p;
                if row == 0 {
                    let arc = size * 0.35;
                    let y = base_y + size * 0.45 - (p * PI).sin() * arc;
                    let heading = (-(p * PI).cos() * PI * arc).atan2(to - from);
                    crate::ui::battle_screen::draw_arrow(x, y, heading, size);
                } else {
                    let el = [Element::Fire, Element::Thunder, Element::Wind, Element::Light, Element::Dark][row - 1];
                    crate::ui::battle_screen::draw_spell_bolt(el, x, base_y + size * 0.45, -1.0, 1.0 + i as f32 * 0.37, size);
                }
            }
            let label = ["arrow", "fire", "thunder", "wind", "light", "dark"][row];
            draw_text(label, 8.0, row as f32 * rh + 20.0, 20.0, WHITE);
        }
    };
    for _ in 0..3 {
        draw();
        next_frame().await;
    }
    draw();
    get_screen_data().export_png(path);
}
