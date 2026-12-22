//! Hand-made unit sprite sheets for the map and battle scenes (bundled into the binary).
//!
//! Each hero with art has `assets/units/<name>/` with two sets:
//! - map set (48-px frames): `idle.png` (2), `walk.png` (4), `attack.png` (3), `hit.png` (1)
//! - battle set in `battle/` (128-px frames) for the close-up fight: the same four plus
//!   `crit.png` (3, critical hits)
//!
//! Frames face right (the game mirrors them) and are placed by the feet: every sheet
//! knows where the feet are in its frames, so poses of any size line up. Units without
//! a sheet keep the sprite painted in code.

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Idle,
    /// The walk cycle. Not used at the moment (units keep their idle pose while moving,
    /// by the owner's choice); the walk sheets stay so it can come back.
    #[allow(dead_code)]
    Walk,
    /// Attack with progress 0..1 through the swing.
    Attack(f32),
    /// Critical strike, progress 0..1 (falls back to Attack without a crit sheet).
    Crit(f32),
    Hit,
}

/// Frames per sheet (idle, walk, attack, hit, crit) and where the feet are across a frame
/// (share of its width). The ground is 4/128 of a tile above the frame's bottom edge.
const FRAMES: [usize; 5] = [2, 4, 3, 1, 3];
const FEET_X: [f32; 5] = [0.5, 0.5, 80.0 / 224.0, 0.5, 80.0 / 224.0];
/// Frame height of one tile: 48 px in the map set, 128 px in the battle set.
const MAP_UNIT: f32 = 48.0;
const BATTLE_UNIT: f32 = 128.0;

macro_rules! sprite_set {
    ($name:literal, $tinted:expr) => {
        (
            $name,
            $tinted,
            [
                include_bytes!(concat!("../../assets/units/", $name, "/idle.png")) as &[u8],
                include_bytes!(concat!("../../assets/units/", $name, "/walk.png")),
                include_bytes!(concat!("../../assets/units/", $name, "/attack.png")),
                include_bytes!(concat!("../../assets/units/", $name, "/hit.png")),
            ],
            [
                include_bytes!(concat!("../../assets/units/", $name, "/battle/idle.png")) as &[u8],
                include_bytes!(concat!("../../assets/units/", $name, "/battle/walk.png")),
                include_bytes!(concat!("../../assets/units/", $name, "/battle/attack.png")),
                include_bytes!(concat!("../../assets/units/", $name, "/battle/hit.png")),
                include_bytes!(concat!("../../assets/units/", $name, "/battle/crit.png")),
            ],
        )
    };
}

/// Folder, team-tinted (class sets: blue cloth becomes red / green), map sheets
/// (idle, walk, attack, hit), battle sheets (+ crit).
type SpriteSet = (&'static str, bool, [&'static [u8]; 4], [&'static [u8]; 5]);
const SETS: &[SpriteSet] = &[
    // Heroes with their own look (player side only).
    sprite_set!("kael", false),
    // Kael as Highlord (only he can be one): his own colours, not tinted.
    sprite_set!("class_highlord", false),
    // Common class sets, drawn with blue cloth and recoloured per team.
    sprite_set!("class_lancer", true),
    // Female versions of class sets (same outfit), used by the women in `FEMALE`.
    sprite_set!("class_lancer_f", true),
    sprite_set!("class_archer_f", true),
    sprite_set!("class_halberdier_f", true),
    sprite_set!("class_sniper_f", true),
    sprite_set!("class_mage_f", true),
    sprite_set!("class_sage_f", true),
    sprite_set!("class_mercenary_f", true),
    sprite_set!("class_hero_f", true),
    sprite_set!("class_bishop_f", true),
    sprite_set!("class_paladin_f", true),
    sprite_set!("class_soldier", true),
    sprite_set!("class_brigand", true),
    sprite_set!("class_fighter", true),
    sprite_set!("class_halberdier", true),
    sprite_set!("class_warrior", true),
    sprite_set!("class_archer", true),
    sprite_set!("class_mage", true),
    sprite_set!("class_cleric", true),
    sprite_set!("class_mercenary", true),
    sprite_set!("class_knight", true),
    sprite_set!("class_cavalier", true),
    sprite_set!("class_pegasus_knight", true),
    sprite_set!("class_thief", true),
    sprite_set!("class_sniper", true),
    sprite_set!("class_hero", true),
    sprite_set!("class_general", true),
    sprite_set!("class_paladin", true),
    sprite_set!("class_falcon_knight", true),
    sprite_set!("class_sage", true),
    sprite_set!("class_bishop", true),
    sprite_set!("class_rogue", true),
    sprite_set!("class_sorcerer", true),
    sprite_set!("class_warlord", true),
    // Legendary heroes (their own colours; Korrath has a second set for dragon form).
    sprite_set!("hero_ren", false),
    sprite_set!("hero_korrath", false),
    sprite_set!("hero_korrath_dragon", false),
    sprite_set!("hero_hilde", false),
];

/// Extra weapon sheets: a class that can use more than one weapon type has its main
/// weapon in the set above and, per extra weapon, `attack_<weapon>.png` (map and battle)
/// and `battle/crit_<weapon>.png`. Shown for attacks with that weapon equipped; without
/// one, the main weapon's attack is used. Built with `scripts/class-sprite.py --weapon`.
macro_rules! weapon_set {
    ($name:literal, $kind:ident, $w:literal) => {
        (
            $name,
            crate::logic::unit::WeaponKind::$kind,
            include_bytes!(concat!("../../assets/units/", $name, "/attack_", $w, ".png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/battle/attack_", $w, ".png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/battle/crit_", $w, ".png")) as &[u8],
        )
    };
}

/// Set, weapon, map attack, battle attack, battle crit.
type WeaponSet = (&'static str, crate::logic::unit::WeaponKind, &'static [u8], &'static [u8], &'static [u8]);
const WEAPON_SETS: &[WeaponSet] = &[
    weapon_set!("class_hero", Axe, "axe"),
    weapon_set!("class_hero_f", Axe, "axe"),
    weapon_set!("class_highlord", Lance, "lance"),
    weapon_set!("class_cavalier", Sword, "sword"),
    weapon_set!("class_halberdier", Sword, "sword"),
    weapon_set!("class_halberdier_f", Sword, "sword"),
    weapon_set!("class_warrior", Bow, "bow"),
    weapon_set!("class_general", Axe, "axe"),
    weapon_set!("class_paladin", Sword, "sword"),
    weapon_set!("class_paladin", Axe, "axe"),
    weapon_set!("class_falcon_knight", Sword, "sword"),
    weapon_set!("class_warlord", Sword, "sword"),
];

/// Standing and hit poses holding an extra weapon (`idle_<weapon>.png`, 2 frames, and
/// `hit_<weapon>.png`, map and battle), so a unit holding that weapon shows it the whole
/// fight, not only while striking. Built with `scripts/class-sprite.py --stance`.
macro_rules! weapon_stance {
    ($name:literal, $kind:ident, $w:literal) => {
        (
            $name,
            crate::logic::unit::WeaponKind::$kind,
            include_bytes!(concat!("../../assets/units/", $name, "/idle_", $w, ".png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/battle/idle_", $w, ".png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/hit_", $w, ".png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/battle/hit_", $w, ".png")) as &[u8],
        )
    };
}

/// Set, weapon, map idle, battle idle, map hit, battle hit.
type WeaponStance = (&'static str, crate::logic::unit::WeaponKind, &'static [u8], &'static [u8], &'static [u8], &'static [u8]);
const WEAPON_STANCES: &[WeaponStance] = &[
    weapon_stance!("class_highlord", Lance, "lance"),
    weapon_stance!("class_hero", Axe, "axe"),
    weapon_stance!("class_hero_f", Axe, "axe"),
    weapon_stance!("class_general", Axe, "axe"),
    weapon_stance!("class_paladin", Sword, "sword"),
    weapon_stance!("class_paladin", Axe, "axe"),
    weapon_stance!("class_falcon_knight", Sword, "sword"),
    weapon_stance!("class_warlord", Sword, "sword"),
    weapon_stance!("class_warrior", Bow, "bow"),
    weapon_stance!("class_halberdier", Sword, "sword"),
    weapon_stance!("class_halberdier_f", Sword, "sword"),
    weapon_stance!("class_cavalier", Sword, "sword"),
];

/// Hero sheet for a character, if they have their own hand-made sprites.
pub fn has(name: &str) -> Option<&'static str> {
    let key = name.to_ascii_lowercase().replace(' ', "_");
    SETS.iter().find(|s| s.0 == key && !s.1).map(|s| s.0)
}

/// Common sheet for a class, if one exists.
/// Women of the story (heroes, allies, named enemies). Each uses her class's female sheet
/// (`class_<x>_f`) where one exists, else the common one; after promotion, the promoted
/// class's female sheet if there is one.
const FEMALE: &[&str] = &[
    "Brenna", "Maeve", "Tamsin", "Ilse", "Seren", "Corva", "Liese", "Wren", "Rhea", "Sable", "Khadra", "Sera", "Marta", "Captain Marta", "Ysolde", "Skye", "Nadira",
];

/// The class sheet for a unit called `name`: the female version for the women in `FEMALE`.
pub fn for_unit(class: crate::logic::unit::Class, name: &str) -> Option<&'static str> {
    let base = for_class(class)?;
    if FEMALE.contains(&name) {
        let female = format!("{}_f", base);
        if let Some(s) = SETS.iter().find(|s| s.0 == female) {
            return Some(s.0);
        }
    }
    Some(base)
}

/// The female sheet of a class, if one exists (for generic soldiers).
pub fn female_for_class(class: crate::logic::unit::Class) -> Option<&'static str> {
    let female = format!("{}_f", for_class(class)?);
    SETS.iter().find(|s| s.0 == female).map(|s| s.0)
}

pub fn for_class(class: crate::logic::unit::Class) -> Option<&'static str> {
    use crate::logic::unit::Class::*;
    let key = match class {
        Lancer => "class_lancer",
        Soldier => "class_soldier",
        Fighter => "class_fighter",
        Brigand => "class_brigand",
        Halberdier => "class_halberdier",
        Warrior => "class_warrior",
        Archer => "class_archer",
        Mage => "class_mage",
        Cleric => "class_cleric",
        Mercenary => "class_mercenary",
        Knight => "class_knight",
        Cavalier => "class_cavalier",
        PegasusKnight => "class_pegasus_knight",
        Thief => "class_thief",
        Sniper => "class_sniper",
        Hero => "class_hero",
        General => "class_general",
        Paladin => "class_paladin",
        FalconKnight => "class_falcon_knight",
        Sage => "class_sage",
        Bishop => "class_bishop",
        Rogue => "class_rogue",
        Sorcerer => "class_sorcerer",
        Warlord => "class_warlord",
        Highlord => "class_highlord",
        // Lord: only Kael, who uses his own sheet (see `has`).
        Lord => return None,
        Monk | Grandmaster => "hero_ren",
        Shapeshifter | Dragonlord => "hero_korrath",
        SiegeEngineer | SiegeMaster => "hero_hilde",
    };
    SETS.iter().find(|s| s.0 == key).map(|s| s.0)
}

struct Set {
    map: Vec<Texture2D>,
    battle: Vec<Texture2D>,
}

thread_local! {
    static TEX: RefCell<HashMap<(&'static str, u8), std::rc::Rc<Set>>> = RefCell::new(HashMap::new());
}

/// Swaps the blue cloth of a class sprite for the team colour: hue 195-265 with some
/// saturation becomes `hue` (red 2, green 125), keeping its brightness and shading.
pub(crate) fn retint(img: &mut Image, hue: f32) {
    for px in img.bytes.chunks_exact_mut(4) {
        if px[3] == 0 {
            continue;
        }
        let (r, g, b) = (px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0);
        let mx = r.max(g).max(b);
        let mn = r.min(g).min(b);
        let d = mx - mn;
        if mx <= 0.0 || d / mx < 0.25 {
            continue;
        }
        let h = if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 } * 60.0;
        if !(195.0..265.0).contains(&h) {
            continue;
        }
        let c = d;
        let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
        let m = mx - c;
        let (rr, gg, bb) = match (hue / 60.0) as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        px[0] = ((rr + m) * 255.0).round() as u8;
        px[1] = ((gg + m) * 255.0).round() as u8;
        px[2] = ((bb + m) * 255.0).round() as u8;
    }
}

/// The sheets of one extra weapon (attack: map attack, battle attack, battle crit;
/// stance: map idle, battle idle, map hit, battle hit).
type WeaponTex = std::rc::Rc<[Texture2D]>;

thread_local! {
    static WTEX: RefCell<HashMap<(&'static str, u8, u8), WeaponTex>> = RefCell::new(HashMap::new());
}

/// The extra-weapon attack sheets (map attack, battle attack, battle crit) of set `key`.
fn weapon_set(key: &'static str, weapon: crate::logic::unit::WeaponKind, team: crate::logic::unit::Team) -> Option<WeaponTex> {
    // A female set without its own weapon sheets borrows the male set's.
    let (k, _, m, b, c) = WEAPON_SETS.iter().find(|w| w.0 == key && w.1 == weapon).or_else(|| {
        let male = key.strip_suffix("_f")?;
        WEAPON_SETS.iter().find(|w| w.0 == male && w.1 == weapon)
    })?;
    Some(weapon_tex(k, weapon, 0, &[m, b, c], team))
}

/// The extra-weapon stance sheets (map idle, battle idle, map hit, battle hit) of set `key`.
fn weapon_stance(key: &'static str, weapon: crate::logic::unit::WeaponKind, team: crate::logic::unit::Team) -> Option<WeaponTex> {
    let (k, _, mi, bi, mh, bh) = WEAPON_STANCES.iter().find(|w| w.0 == key && w.1 == weapon).or_else(|| {
        let male = key.strip_suffix("_f")?;
        WEAPON_STANCES.iter().find(|w| w.0 == male && w.1 == weapon)
    })?;
    Some(weapon_tex(k, weapon, 1, &[mi, bi, mh, bh], team))
}

/// Loads (once per team colour) the sheets of an extra weapon; `part` tells attack and
/// stance sheets apart in the cache.
fn weapon_tex(key: &'static str, weapon: crate::logic::unit::WeaponKind, part: u8, sheets: &[&&'static [u8]], team: crate::logic::unit::Team) -> WeaponTex {
    use crate::logic::unit::Team;
    let tinted = SETS.iter().find(|s| s.0 == key).map(|s| s.1).unwrap_or(true);
    let (tag, hue) = match team {
        _ if !tinted => (0u8, None),
        Team::Player => (0, None),
        Team::Enemy => (1, Some(2.0)),
        Team::Ally => (2, Some(125.0)),
    };
    WTEX.with(|t| {
        t.borrow_mut()
            .entry((key, weapon as u8 * 2 + part, tag))
            .or_insert_with(|| {
                let load = |bytes: &[u8]| {
                    let mut img = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("weapon sheet");
                    if let Some(h) = hue {
                        retint(&mut img, h);
                    }
                    let tex = Texture2D::from_image(&img);
                    tex.set_filter(FilterMode::Nearest);
                    tex
                };
                std::rc::Rc::from(sheets.iter().map(|b| load(b)).collect::<Vec<_>>())
            })
            .clone()
    })
}

fn set(key: &'static str, team: crate::logic::unit::Team) -> Option<std::rc::Rc<Set>> {
    use crate::logic::unit::Team;
    let (_, tinted, map, battle) = SETS.iter().find(|s| s.0 == key)?;
    let hue = match team {
        _ if !tinted => None,
        Team::Player => None,
        Team::Enemy => Some(2.0),
        Team::Ally => Some(125.0),
    };
    let tag = match hue {
        None => 0,
        Some(h) if h < 60.0 => 1,
        Some(_) => 2,
    };
    Some(TEX.with(|t| {
        t.borrow_mut()
            .entry((key, tag))
            .or_insert_with(|| {
                let load = |b: &&[u8]| {
                    let mut img = Image::from_file_with_format(b, Some(ImageFormat::Png)).expect("sprite sheet");
                    if let Some(h) = hue {
                        retint(&mut img, h);
                    }
                    let tex = Texture2D::from_image(&img);
                    tex.set_filter(FilterMode::Nearest);
                    tex
                };
                std::rc::Rc::new(Set { map: map.iter().map(load).collect(), battle: battle.iter().map(load).collect() })
            })
            .clone()
    }))
}

thread_local! {
    static EXTENT: RefCell<HashMap<&'static str, (f32, f32)>> = RefCell::new(HashMap::new());
}

/// How far the visible art of sheet `key`'s standing frame reaches left and right of the
/// feet, as a share of the tile size it is drawn on (see `draw`). For lining units up with
/// even gaps between them whatever their shape (a pegasus is wider than a soldier).
pub fn extent(key: &'static str) -> Option<(f32, f32)> {
    if let Some(e) = EXTENT.with(|m| m.borrow().get(key).copied()) {
        return Some(e);
    }
    let (_, _, _, battle) = SETS.iter().find(|s| s.0 == key)?;
    let img = Image::from_file_with_format(battle[0], Some(ImageFormat::Png)).ok()?;
    let fw = img.width() / FRAMES[0];
    let (mut lo, mut hi) = (usize::MAX, 0usize);
    for y in 0..img.height() {
        for x in 0..fw {
            if img.get_pixel(x as u32, y as u32).a > 0.25 {
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
    }
    if lo > hi {
        return None;
    }
    // Same scale as `draw`: the frame is drawn 1.25 tiles per 128 px.
    let k = 1.25 / BATTLE_UNIT;
    let feet = fw as f32 * FEET_X[0];
    let e = ((feet - lo as f32) * k, (hi as f32 + 1.0 - feet) * k);
    EXTENT.with(|m| m.borrow_mut().insert(key, e));
    Some(e)
}

/// Draws sheet `key` (team-coloured for class sets) in `pose` standing on the `size` x
/// `size` tile box at (`x`, `y`). Large draws (the fight close-up) use the detailed battle
/// set, small ones the map set. `time` drives the idle and walk cycles; `done` greys it out.
#[allow(clippy::too_many_arguments)]
pub fn draw(key: &'static str, team: crate::logic::unit::Team, weapon: crate::logic::unit::WeaponKind, pose: Pose, time: f32, x: f32, y: f32, size: f32, face_left: bool, done: bool, alpha: f32) {
    let Some(s) = set(key, team) else { return };
    // Attacks with an extra weapon use that weapon's sheet, when there is one.
    let alt = if matches!(pose, Pose::Attack(_) | Pose::Crit(_)) { weapon_set(key, weapon, team) } else { None };
    // Standing and flinching with an extra weapon use its stance sheet, when there is one.
    let stance = if matches!(pose, Pose::Idle | Pose::Hit) { weapon_stance(key, weapon, team) } else { None };
    // The art leaves margin inside its frame: draw it a quarter larger than the tile.
    const SCALE: f32 = 1.25;
    let big = size * SCALE > 72.0;
    let (sheet, step) = match pose {
        Pose::Idle => (0, ((time * 1.25) as usize) % 2),
        Pose::Walk => (1, ((time * 8.0) as usize) % 4),
        Pose::Attack(p) => (2, (p.clamp(0.0, 0.999) * 3.0) as usize),
        Pose::Crit(p) if big => (4, (p.clamp(0.0, 0.999) * 3.0) as usize),
        Pose::Crit(p) => (2, (p.clamp(0.0, 0.999) * 3.0) as usize),
        Pose::Hit => (3, 0),
    };
    let (tex, unit) = match (&alt, &stance, big) {
        (_, Some(w), _) => (&w[if sheet == 0 { 0 } else { 2 } + usize::from(big)], if big { BATTLE_UNIT } else { MAP_UNIT }),
        (Some(w), _, true) if sheet == 2 => (&w[1], BATTLE_UNIT),
        (Some(w), _, true) if sheet == 4 => (&w[2], BATTLE_UNIT),
        (Some(w), _, false) => (&w[0], MAP_UNIT),
        (_, _, true) => (&s.battle[sheet], BATTLE_UNIT),
        (_, _, false) => (&s.map[sheet.min(3)], MAP_UNIT),
    };
    let frames = FRAMES[sheet];
    let fw = tex.width() / frames as f32;
    let fh = tex.height();
    let ground = fh - 4.0 * unit / 128.0;
    let k = size * SCALE / unit;
    // Feet go to the middle of the tile, just above its bottom edge.
    let (feet_x, feet_y) = (x + size / 2.0, y + size * 0.97);
    let fx = if face_left { fw * (1.0 - FEET_X[sheet]) } else { fw * FEET_X[sheet] };
    let dx = feet_x - fx * k;
    let dy = feet_y - ground * k;
    let tint = if done { Color::new(0.55, 0.55, 0.6, alpha) } else { Color::new(1.0, 1.0, 1.0, alpha) };
    let frame = |step: usize, tint: Color| {
        draw_texture_ex(
            tex,
            dx.round(),
            dy.round(),
            tint,
            DrawTextureParams {
                dest_size: Some(vec2((fw * k).round(), (fh * k).round())),
                source: Some(Rect::new(step.min(frames - 1) as f32 * fw, 0.0, fw, fh)),
                flip_x: face_left,
                ..Default::default()
            },
        );
    };
    // On the map (small draws) a dark outline keeps units readable on busy terrain.
    if !big && alpha > 0.0 {
        let o = (size / 40.0).max(1.0).round();
        let ink = Color::new(0.03, 0.03, 0.06, 0.85 * alpha);
        for (ox, oy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o)] {
            draw_texture_ex(
                tex,
                (dx + ox).round(),
                (dy + oy).round(),
                ink,
                DrawTextureParams {
                    dest_size: Some(vec2((fw * k).round(), (fh * k).round())),
                    source: Some(Rect::new(if sheet == 0 { 0.0 } else { step.min(frames - 1) as f32 * fw }, 0.0, fw, fh)),
                    flip_x: face_left,
                    ..Default::default()
                },
            );
        }
    }
    if sheet == 0 && frames > 1 {
        // Standing: breathe smoothly instead of snapping between the two frames - the
        // "breathing in" frame fades over the resting one and back. Each unit has its own
        // phase (from where it stands), so an army does not breathe in step.
        let phase = time * 1.6 + (x * 0.37 + y * 0.61).sin() * 3.0;
        let blend = 0.5 - 0.5 * phase.cos();
        frame(0, tint);
        frame(1, Color::new(tint.r, tint.g, tint.b, tint.a * blend));
    } else {
        frame(step, tint);
    }
}

// ------------------------------------------------------------------ map tiles

/// Hand-made map tiles by name (`assets/tiles/<name>.png`), e.g. "meadow_ground".
/// Tiles without art keep the ones painted in code.
const TILES: &[(&str, &[u8])] = &[
    ("meadow_ground", include_bytes!("../../assets/tiles/meadow_ground.png")),
    ("meadow_forest", include_bytes!("../../assets/tiles/meadow_forest.png")),
    ("meadow_mountain", include_bytes!("../../assets/tiles/meadow_mountain.png")),
    ("meadow_village", include_bytes!("../../assets/tiles/meadow_village.png")),
    ("meadow_village_visited", include_bytes!("../../assets/tiles/meadow_village_visited.png")),
    // A second cottage design, mixed in by map position.
    ("meadow_village_b", include_bytes!("../../assets/tiles/meadow_village_b.png")),
    ("meadow_village_b_visited", include_bytes!("../../assets/tiles/meadow_village_b_visited.png")),
    ("meadow_fort", include_bytes!("../../assets/tiles/meadow_fort.png")),
    ("meadow_bridge", include_bytes!("../../assets/tiles/meadow_bridge.png")),
    // Water: 8 frames of the same seamless texture, slowly drifting.
    ("meadow_water_0", include_bytes!("../../assets/tiles/meadow_water_0.png")),
    ("meadow_water_1", include_bytes!("../../assets/tiles/meadow_water_1.png")),
    ("meadow_water_2", include_bytes!("../../assets/tiles/meadow_water_2.png")),
    ("meadow_water_3", include_bytes!("../../assets/tiles/meadow_water_3.png")),
    ("meadow_water_4", include_bytes!("../../assets/tiles/meadow_water_4.png")),
    ("meadow_water_5", include_bytes!("../../assets/tiles/meadow_water_5.png")),
    ("meadow_water_6", include_bytes!("../../assets/tiles/meadow_water_6.png")),
    ("meadow_water_7", include_bytes!("../../assets/tiles/meadow_water_7.png")),
    // Snow region.
    ("snow_ground", include_bytes!("../../assets/tiles/snow_ground.png")),
    ("snow_forest", include_bytes!("../../assets/tiles/snow_forest.png")),
    ("snow_mountain", include_bytes!("../../assets/tiles/snow_mountain.png")),
    ("snow_village", include_bytes!("../../assets/tiles/snow_village.png")),
    ("snow_village_visited", include_bytes!("../../assets/tiles/snow_village_visited.png")),
    ("snow_bridge", include_bytes!("../../assets/tiles/snow_bridge.png")),
    ("snow_water_0", include_bytes!("../../assets/tiles/snow_water_0.png")),
    ("snow_water_1", include_bytes!("../../assets/tiles/snow_water_1.png")),
    ("snow_water_2", include_bytes!("../../assets/tiles/snow_water_2.png")),
    ("snow_water_3", include_bytes!("../../assets/tiles/snow_water_3.png")),
    ("snow_water_4", include_bytes!("../../assets/tiles/snow_water_4.png")),
    ("snow_water_5", include_bytes!("../../assets/tiles/snow_water_5.png")),
    ("snow_water_6", include_bytes!("../../assets/tiles/snow_water_6.png")),
    ("snow_water_7", include_bytes!("../../assets/tiles/snow_water_7.png")),
    // Autumn region (3 tree clusters, mixed by map position).
    ("autumn_ground", include_bytes!("../../assets/tiles/autumn_ground.png")),
    ("autumn_forest", include_bytes!("../../assets/tiles/autumn_forest.png")),
    ("autumn_forest_b", include_bytes!("../../assets/tiles/autumn_forest_b.png")),
    ("autumn_forest_c", include_bytes!("../../assets/tiles/autumn_forest_c.png")),
    ("autumn_village", include_bytes!("../../assets/tiles/autumn_village.png")),
    ("autumn_village_visited", include_bytes!("../../assets/tiles/autumn_village_visited.png")),
    // Roads, village paving and fences (every region; roads with grass edges
    // only in the grassy regions).
    ("village_paving", include_bytes!("../../assets/tiles/village_paving.png")),
    ("fence", include_bytes!("../../assets/tiles/fence.png")),
    ("road_straight", include_bytes!("../../assets/tiles/road_straight.png")),
    ("road_corner", include_bytes!("../../assets/tiles/road_corner.png")),
    ("road_t", include_bytes!("../../assets/tiles/road_t.png")),
    ("road_cross", include_bytes!("../../assets/tiles/road_cross.png")),
    ("road_end", include_bytes!("../../assets/tiles/road_end.png")),
    // Arena.
    ("arena_floor", include_bytes!("../../assets/tiles/arena_floor.png")),
    ("arena_post", include_bytes!("../../assets/tiles/arena_post.png")),
    ("arena_stand", include_bytes!("../../assets/tiles/arena_stand.png")),
    ("arena_torch", include_bytes!("../../assets/tiles/arena_torch.png")),
    ("arena_crowd_a", include_bytes!("../../assets/tiles/arena_crowd_a.png")),
    ("arena_crowd_b", include_bytes!("../../assets/tiles/arena_crowd_b.png")),
    // Marsh region.
    ("marsh_ground", include_bytes!("../../assets/tiles/marsh_ground.png")),
    ("marsh_forest", include_bytes!("../../assets/tiles/marsh_forest.png")),
    ("marsh_forest_b", include_bytes!("../../assets/tiles/marsh_forest_b.png")),
    ("marsh_village", include_bytes!("../../assets/tiles/marsh_village.png")),
    ("marsh_village_visited", include_bytes!("../../assets/tiles/marsh_village_visited.png")),
    // Ash region.
    ("ash_ground", include_bytes!("../../assets/tiles/ash_ground.png")),
    ("ash_forest", include_bytes!("../../assets/tiles/ash_forest.png")),
    ("ash_forest_b", include_bytes!("../../assets/tiles/ash_forest_b.png")),
    ("ash_forest_c", include_bytes!("../../assets/tiles/ash_forest_c.png")),
    ("ash_mountain", include_bytes!("../../assets/tiles/ash_mountain.png")),
    ("ash_village", include_bytes!("../../assets/tiles/ash_village.png")),
    ("ash_village_visited", include_bytes!("../../assets/tiles/ash_village_visited.png")),
    // Desert region.
    ("desert_ground", include_bytes!("../../assets/tiles/desert_ground.png")),
    ("desert_forest", include_bytes!("../../assets/tiles/desert_forest.png")),
    ("desert_forest_b", include_bytes!("../../assets/tiles/desert_forest_b.png")),
    ("desert_mountain", include_bytes!("../../assets/tiles/desert_mountain.png")),
    ("desert_village", include_bytes!("../../assets/tiles/desert_village.png")),
    ("desert_village_visited", include_bytes!("../../assets/tiles/desert_village_visited.png")),
    ("desert_water_0", include_bytes!("../../assets/tiles/desert_water_0.png")),
    ("desert_water_1", include_bytes!("../../assets/tiles/desert_water_1.png")),
    ("desert_water_2", include_bytes!("../../assets/tiles/desert_water_2.png")),
    ("desert_water_3", include_bytes!("../../assets/tiles/desert_water_3.png")),
    ("desert_water_4", include_bytes!("../../assets/tiles/desert_water_4.png")),
    ("desert_water_5", include_bytes!("../../assets/tiles/desert_water_5.png")),
    ("desert_water_6", include_bytes!("../../assets/tiles/desert_water_6.png")),
    ("desert_water_7", include_bytes!("../../assets/tiles/desert_water_7.png")),
    // Marsh water: the Meadow water tinted murky green.
    ("marsh_water_0", include_bytes!("../../assets/tiles/marsh_water_0.png")),
    ("marsh_water_1", include_bytes!("../../assets/tiles/marsh_water_1.png")),
    ("marsh_water_2", include_bytes!("../../assets/tiles/marsh_water_2.png")),
    ("marsh_water_3", include_bytes!("../../assets/tiles/marsh_water_3.png")),
    ("marsh_water_4", include_bytes!("../../assets/tiles/marsh_water_4.png")),
    ("marsh_water_5", include_bytes!("../../assets/tiles/marsh_water_5.png")),
    ("marsh_water_6", include_bytes!("../../assets/tiles/marsh_water_6.png")),
    ("marsh_water_7", include_bytes!("../../assets/tiles/marsh_water_7.png")),
    // Castle and indoor tiles (every region).
    ("castle_floor", include_bytes!("../../assets/tiles/castle_floor.png")),
    ("castle_wall", include_bytes!("../../assets/tiles/castle_wall.png")),
    ("castle_wall_top", include_bytes!("../../assets/tiles/castle_wall_top.png")),
    ("castle_carpet", include_bytes!("../../assets/tiles/castle_carpet.png")),
    ("castle_pillar", include_bytes!("../../assets/tiles/castle_pillar.png")),
    ("castle_throne", include_bytes!("../../assets/tiles/castle_throne.png")),
    ("castle_gate", include_bytes!("../../assets/tiles/castle_gate.png")),
    ("castle_door", include_bytes!("../../assets/tiles/castle_door.png")),
    ("castle_door_open", include_bytes!("../../assets/tiles/castle_door_open.png")),
    ("castle_chest", include_bytes!("../../assets/tiles/castle_chest.png")),
    ("castle_chest_open", include_bytes!("../../assets/tiles/castle_chest_open.png")),
];

thread_local! {
    static TILE_TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// The texture for map tile `name`, if it has hand-made art.
pub fn tile(name: &str) -> Option<Texture2D> {
    let (n, bytes) = TILES.iter().find(|(n, _)| *n == name)?;
    Some(TILE_TEX.with(|t| {
        t.borrow_mut()
            .entry(n)
            .or_insert_with(|| {
                let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    }))
}

// ------------------------------------------------------------------ item icons

/// Hand-made item icons (`assets/items/<name>.png`, 64 x 64). Items without one keep the
/// icon drawn in code.
const ITEM_ICONS: &[(&str, &[u8])] = &[
    ("iron_sword", include_bytes!("../../assets/items/iron_sword.png")),
    ("gauntlets", include_bytes!("../../assets/items/gauntlets.png")),
    ("dragon_heart", include_bytes!("../../assets/items/dragon_heart.png")),
    ("ballista", include_bytes!("../../assets/items/ballista.png")),
    ("steel_sword", include_bytes!("../../assets/items/steel_sword.png")),
    ("silver_sword", include_bytes!("../../assets/items/silver_sword.png")),
    ("keen_sword", include_bytes!("../../assets/items/keen_sword.png")),
    ("oathblade", include_bytes!("../../assets/items/oathblade.png")),
    ("armorslayer", include_bytes!("../../assets/items/armorslayer.png")),
    ("iron_lance", include_bytes!("../../assets/items/iron_lance.png")),
    ("steel_lance", include_bytes!("../../assets/items/steel_lance.png")),
    ("silver_lance", include_bytes!("../../assets/items/silver_lance.png")),
    ("javelin", include_bytes!("../../assets/items/javelin.png")),
    ("horseslayer", include_bytes!("../../assets/items/horseslayer.png")),
    ("wing_spear", include_bytes!("../../assets/items/wing_spear.png")),
    ("iron_axe", include_bytes!("../../assets/items/iron_axe.png")),
    ("steel_axe", include_bytes!("../../assets/items/steel_axe.png")),
    ("silver_axe", include_bytes!("../../assets/items/silver_axe.png")),
    ("hand_axe", include_bytes!("../../assets/items/hand_axe.png")),
    ("cleaver", include_bytes!("../../assets/items/cleaver.png")),
    ("hammer", include_bytes!("../../assets/items/hammer.png")),
    ("short_bow", include_bytes!("../../assets/items/short_bow.png")),
    ("steel_bow", include_bytes!("../../assets/items/steel_bow.png")),
    ("longbow", include_bytes!("../../assets/items/longbow.png")),
    ("wyvern_bow", include_bytes!("../../assets/items/wyvern_bow.png")),
    ("vulnerary", include_bytes!("../../assets/items/vulnerary.png")),
    ("elixir", include_bytes!("../../assets/items/elixir.png")),
    ("master_seal", include_bytes!("../../assets/items/master_seal.png")),
    ("door_key", include_bytes!("../../assets/items/door_key.png")),
    ("chest_key", include_bytes!("../../assets/items/chest_key.png")),
    ("gold", include_bytes!("../../assets/items/gold.png")),
    ("repair", include_bytes!("../../assets/items/repair.png")),
    ("seraph_robe", include_bytes!("../../assets/items/seraph_robe.png")),
    ("power_ring", include_bytes!("../../assets/items/power_ring.png")),
    ("secret_book", include_bytes!("../../assets/items/secret_book.png")),
    ("speedwing", include_bytes!("../../assets/items/speedwing.png")),
    ("goddess_icon", include_bytes!("../../assets/items/goddess_icon.png")),
    ("dragonshield", include_bytes!("../../assets/items/dragonshield.png")),
    ("talisman", include_bytes!("../../assets/items/talisman.png")),
    ("ember", include_bytes!("../../assets/items/ember.png")),
    ("blaze", include_bytes!("../../assets/items/blaze.png")),
    ("inferno", include_bytes!("../../assets/items/inferno.png")),
    ("spark", include_bytes!("../../assets/items/spark.png")),
    ("thunderbolt", include_bytes!("../../assets/items/thunderbolt.png")),
    ("stormcall", include_bytes!("../../assets/items/stormcall.png")),
    ("gale", include_bytes!("../../assets/items/gale.png")),
    ("lumen", include_bytes!("../../assets/items/lumen.png")),
    ("gloom", include_bytes!("../../assets/items/gloom.png")),
    ("umbra", include_bytes!("../../assets/items/umbra.png")),
    ("mend", include_bytes!("../../assets/items/mend.png")),
    ("renew", include_bytes!("../../assets/items/renew.png")),
];

thread_local! {
    static ICON_TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// File name of an item's icon: the item's name in snake case ("Iron Sword" -> "iron_sword").
fn icon_name(id: crate::logic::items::ItemId) -> String {
    let mut out = String::new();
    for (i, ch) in format!("{:?}", id).chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

/// The hand-made icon for an item, if there is one.
pub fn item_icon(id: crate::logic::items::ItemId) -> Option<Texture2D> {
    icon_named(&icon_name(id))
}

/// A hand-made icon by file name ("gold", "repair" or an item's name).
pub fn icon_named(name: &str) -> Option<Texture2D> {
    let (n, bytes) = ITEM_ICONS.iter().find(|(n, _)| *n == name)?;
    Some(ICON_TEX.with(|t| {
        t.borrow_mut()
            .entry(n)
            .or_insert_with(|| {
                let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    }))
}

// ------------------------------------------------------------------ interface icons

/// Hand-made interface icons (`assets/ui/icons/<name>.png`, 64 x 64): stats, weapon
/// types, rank badges, markers (crown, star, warning, flag...).
const UI_ICONS: &[(&str, &[u8])] = &[
    ("badge_a", include_bytes!("../../assets/ui/icons/badge_a.png")),
    ("badge_b", include_bytes!("../../assets/ui/icons/badge_b.png")),
    ("badge_c", include_bytes!("../../assets/ui/icons/badge_c.png")),
    ("badge_d", include_bytes!("../../assets/ui/icons/badge_d.png")),
    ("badge_s", include_bytes!("../../assets/ui/icons/badge_s.png")),
    ("continue", include_bytes!("../../assets/ui/icons/continue.png")),
    ("crown", include_bytes!("../../assets/ui/icons/crown.png")),
    ("cursor", include_bytes!("../../assets/ui/icons/cursor.png")),
    ("def", include_bytes!("../../assets/ui/icons/def.png")),
    ("flag", include_bytes!("../../assets/ui/icons/flag.png")),
    ("hp", include_bytes!("../../assets/ui/icons/hp.png")),
    ("lck", include_bytes!("../../assets/ui/icons/lck.png")),
    ("mag", include_bytes!("../../assets/ui/icons/mag.png")),
    ("medal_bronze", include_bytes!("../../assets/ui/icons/medal_bronze.png")),
    ("medal_gold", include_bytes!("../../assets/ui/icons/medal_gold.png")),
    ("medal_silver", include_bytes!("../../assets/ui/icons/medal_silver.png")),
    ("mov", include_bytes!("../../assets/ui/icons/mov.png")),
    ("res", include_bytes!("../../assets/ui/icons/res.png")),
    ("skl", include_bytes!("../../assets/ui/icons/skl.png")),
    ("spd", include_bytes!("../../assets/ui/icons/spd.png")),
    ("star", include_bytes!("../../assets/ui/icons/star.png")),
    ("str", include_bytes!("../../assets/ui/icons/str.png")),
    ("w_axe", include_bytes!("../../assets/ui/icons/w_axe.png")),
    ("w_bow", include_bytes!("../../assets/ui/icons/w_bow.png")),
    ("w_lance", include_bytes!("../../assets/ui/icons/w_lance.png")),
    ("w_staff", include_bytes!("../../assets/ui/icons/w_staff.png")),
    ("w_sword", include_bytes!("../../assets/ui/icons/w_sword.png")),
    ("w_tome", include_bytes!("../../assets/ui/icons/w_tome.png")),
    ("w_fist", include_bytes!("../../assets/ui/icons/w_fist.png")),
    ("w_dragon", include_bytes!("../../assets/ui/icons/w_dragon.png")),
    ("w_siege", include_bytes!("../../assets/ui/icons/w_siege.png")),
    ("warning", include_bytes!("../../assets/ui/icons/warning.png")),
];

thread_local! {
    static UI_ICON_TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// An interface icon by name, e.g. "crown", "w_sword", "badge_a".
pub fn ui_icon(name: &str) -> Option<Texture2D> {
    let (n, bytes) = UI_ICONS.iter().find(|(n, _)| *n == name)?;
    Some(UI_ICON_TEX.with(|t| {
        t.borrow_mut()
            .entry(n)
            .or_insert_with(|| {
                let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    }))
}

/// The icon for a stat label ("HP", "Str", "Mag", "Skl", "Spd", "Lck", "Def", "Res", "Mov").
pub fn stat_icon(label: &str) -> Option<&'static str> {
    Some(match label {
        "HP" => "hp",
        "Str" => "str",
        "Mag" => "mag",
        "Skl" => "skl",
        "Spd" => "spd",
        "Lck" => "lck",
        "Def" => "def",
        "Res" => "res",
        "Mov" => "mov",
        _ => return None,
    })
}

/// Draws interface icon `name` in the square (`x`, `y`, `size`); false if there is none.
pub fn draw_ui_icon(name: &str, x: f32, y: f32, size: f32, tint: Color) -> bool {
    let Some(tex) = ui_icon(name) else { return false };
    draw_texture_ex(&tex, x.round(), y.round(), tint, DrawTextureParams { dest_size: Some(vec2(size.round(), size.round())), ..Default::default() });
    true
}

// ------------------------------------------------------------------ battle effects

/// Hand-made effect strips (`assets/fx/<name>.png`): square frames side by side.
const FX: &[(&str, &[u8])] = &[
    ("slash", include_bytes!("../../assets/fx/slash.png")),
    ("thrust", include_bytes!("../../assets/fx/thrust.png")),
    ("chop", include_bytes!("../../assets/fx/chop.png")),
    ("arrow_hit", include_bytes!("../../assets/fx/arrow_hit.png")),
    ("crit", include_bytes!("../../assets/fx/crit.png")),
    ("fire", include_bytes!("../../assets/fx/fire.png")),
    ("thunder", include_bytes!("../../assets/fx/thunder.png")),
    ("wind", include_bytes!("../../assets/fx/wind.png")),
    ("light", include_bytes!("../../assets/fx/light.png")),
    ("dark", include_bytes!("../../assets/fx/dark.png")),
    ("heal", include_bytes!("../../assets/fx/heal.png")),
    ("levelup", include_bytes!("../../assets/fx/levelup.png")),
    ("defeat", include_bytes!("../../assets/fx/defeat.png")),
    ("arrival", include_bytes!("../../assets/fx/arrival.png")),
    ("punch", include_bytes!("../../assets/fx/punch.png")),
    ("claw", include_bytes!("../../assets/fx/claw.png")),
    ("blast", include_bytes!("../../assets/fx/blast.png")),
];

thread_local! {
    static FX_TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// Draws effect `name` at progress `p` (0..1 through the animation), centred on (`cx`,
/// `cy`), `size` wide, mirrored when `flip`. Returns false if there is no such effect.
pub fn draw_fx(name: &str, p: f32, cx: f32, cy: f32, size: f32, flip: bool, alpha: f32) -> bool {
    let Some((n, bytes)) = FX.iter().find(|(n, _)| *n == name) else { return false };
    let tex = FX_TEX.with(|t| {
        t.borrow_mut()
            .entry(n)
            .or_insert_with(|| {
                let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    });
    let frames = (tex.width() / tex.height()).round().max(1.0) as usize;
    let f = ((p.clamp(0.0, 0.999)) * frames as f32) as usize;
    let fh = tex.height();
    draw_texture_ex(
        &tex,
        (cx - size / 2.0).round(),
        (cy - size / 2.0).round(),
        Color::new(1.0, 1.0, 1.0, alpha),
        DrawTextureParams { dest_size: Some(vec2(size.round(), size.round())), source: Some(Rect::new(f as f32 * fh, 0.0, fh, fh)), flip_x: flip, ..Default::default() },
    );
    true
}

// ------------------------------------------------------------------ interface

/// Hand-made interface pieces (`assets/ui/<name>.png`), stretched with fixed corners.
const UI: &[(&str, &[u8])] = &[
    ("window", include_bytes!("../../assets/ui/window.png")),
    ("inner_box", include_bytes!("../../assets/ui/inner_box.png")),
    ("dialogue", include_bytes!("../../assets/ui/dialogue.png")),
    ("name_plate", include_bytes!("../../assets/ui/name_plate.png")),
    ("button", include_bytes!("../../assets/ui/button.png")),
    ("button_pressed", include_bytes!("../../assets/ui/button_pressed.png")),
    ("button_primary", include_bytes!("../../assets/ui/button_primary.png")),
    ("button_disabled", include_bytes!("../../assets/ui/button_disabled.png")),
    ("tab_active", include_bytes!("../../assets/ui/tab_active.png")),
    ("tab_inactive", include_bytes!("../../assets/ui/tab_inactive.png")),
    ("row_highlight", include_bytes!("../../assets/ui/row_highlight.png")),
    ("price_tag", include_bytes!("../../assets/ui/price_tag.png")),
    ("bar_frame", include_bytes!("../../assets/ui/bar_frame.png")),
    ("bar_green", include_bytes!("../../assets/ui/bar_green.png")),
    ("bar_gold", include_bytes!("../../assets/ui/bar_gold.png")),
    ("bar_red", include_bytes!("../../assets/ui/bar_red.png")),
];

thread_local! {
    static UI_TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// True unless the classic code-drawn interface was asked for (EMBERFALL_UI=classic,
/// desktop only; used to compare the two looks).
pub fn ui_art_on() -> bool {
    thread_local! {
        static ON: bool = std::env::var("EMBERFALL_UI").map_or(true, |v| v != "classic");
    }
    ON.with(|o| *o)
}

fn ui_tex(name: &str) -> Option<Texture2D> {
    if !ui_art_on() {
        return None;
    }
    let (n, bytes) = UI.iter().find(|(n, _)| *n == name)?;
    Some(UI_TEX.with(|t| {
        t.borrow_mut()
            .entry(n)
            .or_insert_with(|| {
                let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    }))
}

/// Draws interface piece `name` stretched over `r`: the four corners (`src` pixels of the
/// image, drawn `dst` pixels on screen) stay fixed, the edges and middle stretch.
/// Returns false if there is no such piece.
pub fn nine_slice(name: &str, r: Rect, src: f32, dst: f32, tint: Color) -> bool {
    let Some(tex) = ui_tex(name) else { return false };
    let (tw, th) = (tex.width(), tex.height());
    let d = dst.min(r.w / 2.0).min(r.h / 2.0).floor();
    let sx = [0.0, src, tw - src, tw];
    let sy = [0.0, src, th - src, th];
    let dx = [r.x.round(), (r.x + d).round(), (r.x + r.w - d).round(), (r.x + r.w).round()];
    let dy = [r.y.round(), (r.y + d).round(), (r.y + r.h - d).round(), (r.y + r.h).round()];
    for j in 0..3 {
        for i in 0..3 {
            let (w, h) = (dx[i + 1] - dx[i], dy[j + 1] - dy[j]);
            if w <= 0.0 || h <= 0.0 {
                continue;
            }
            draw_texture_ex(
                &tex,
                dx[i],
                dy[j],
                tint,
                DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(Rect::new(sx[i], sy[j], sx[i + 1] - sx[i], sy[j + 1] - sy[j])), ..Default::default() },
            );
        }
    }
    true
}

/// Draws interface piece `name` stretched to fill `r` (no fixed corners).
pub fn ui_stretch(name: &str, r: Rect, tint: Color) -> bool {
    let Some(tex) = ui_tex(name) else { return false };
    draw_texture_ex(&tex, r.x.round(), r.y.round(), tint, DrawTextureParams { dest_size: Some(vec2(r.w.round().max(1.0), r.h.round().max(1.0))), ..Default::default() });
    true
}

/// A tab (shop, Status screen): hand-made when available. Returns false to fall back.
pub fn ui_tab(r: Rect, active: bool) -> bool {
    nine_slice(if active { "tab_active" } else { "tab_inactive" }, r, 18.0, (r.h * 0.3).clamp(5.0, 12.0), WHITE)
}

#[cfg(test)]
mod female_tests {
    use super::*;
    use crate::logic::unit::Class;

    #[test]
    fn women_use_the_female_class_sheet_where_one_exists() {
        assert_eq!(for_unit(Class::Lancer, "Brenna"), Some("class_lancer_f"));
        assert_eq!(for_unit(Class::Lancer, "Maeve"), Some("class_lancer_f"));
        assert_eq!(for_unit(Class::Archer, "Tamsin"), Some("class_archer_f"));
        // Men, and generic soldiers, keep the common sheet.
        assert_eq!(for_unit(Class::Lancer, "Garrett"), Some("class_lancer"));
        assert_eq!(for_unit(Class::Halberdier, "Brenna"), Some("class_halberdier_f"));
        assert_eq!(for_unit(Class::Sniper, "Tamsin"), Some("class_sniper_f"));
        assert_eq!(for_unit(Class::Mage, "Ilse"), Some("class_mage_f"));
        assert_eq!(for_unit(Class::Sage, "Seren"), Some("class_sage_f"));
        assert_eq!(for_unit(Class::Mercenary, "Sable"), Some("class_mercenary_f"));
        assert_eq!(for_unit(Class::Hero, "Rhea"), Some("class_hero_f"));
        assert_eq!(for_unit(Class::Bishop, "Liese"), Some("class_bishop_f"));
        assert_eq!(for_unit(Class::Bishop, "Aldous"), Some("class_bishop"));
        assert_eq!(for_unit(Class::Paladin, "Khadra"), Some("class_paladin_f"));
        assert_eq!(for_unit(Class::Paladin, "Sand Rider"), Some("class_paladin"));
        assert_eq!(female_for_class(Class::Lancer), Some("class_lancer_f"));
        assert_eq!(female_for_class(Class::Knight), None);
        // The female Hero has her own axe stance (21 Dec), not the male one borrowed.
        assert!(WEAPON_STANCES.iter().any(|w| w.0 == "class_hero_f" && w.1 == crate::logic::unit::WeaponKind::Axe));
        // No female General sheet: Ysolde keeps the common one.
        assert_eq!(for_unit(Class::General, "Ysolde"), Some("class_general"));
        // Every female sheet is a tinted class set next to its male one.
        for s in SETS.iter().filter(|s| s.0.ends_with("_f")) {
            assert!(s.1, "{} must be team-tinted", s.0);
            assert!(SETS.iter().any(|m| m.0 == &s.0[..s.0.len() - 2]), "{} has no male set", s.0);
        }
    }
}
