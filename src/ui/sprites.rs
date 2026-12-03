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
    sprite_set!("class_fighter", true),
    sprite_set!("class_halberdier", true),
    sprite_set!("class_warrior", true),
    sprite_set!("class_archer", true),
];

/// Hero sheet for a character, if they have their own hand-made sprites.
pub fn has(name: &str) -> Option<&'static str> {
    let key = name.to_ascii_lowercase().replace(' ', "_");
    SETS.iter().find(|s| s.0 == key && !s.1).map(|s| s.0)
}

/// Common sheet for a class, if one exists (Soldiers share the Lancer's, Brigands the Fighter's).
pub fn for_class(class: crate::logic::unit::Class) -> Option<&'static str> {
    use crate::logic::unit::Class::*;
    let key = match class {
        Lancer | Soldier => "class_lancer",
        Fighter | Brigand => "class_fighter",
        Halberdier => "class_halberdier",
        Warrior => "class_warrior",
        Archer => "class_archer",
        Highlord => "class_highlord",
        _ => return None,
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
fn retint(img: &mut Image, hue: f32) {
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

/// Draws sheet `key` (team-coloured for class sets) in `pose` standing on the `size` x
/// `size` tile box at (`x`, `y`). Large draws (the fight close-up) use the detailed battle
/// set, small ones the map set. `time` drives the idle and walk cycles; `done` greys it out.
#[allow(clippy::too_many_arguments)]
pub fn draw(key: &'static str, team: crate::logic::unit::Team, pose: Pose, time: f32, x: f32, y: f32, size: f32, face_left: bool, done: bool, alpha: f32) {
    let Some(s) = set(key, team) else { return };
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
    let (tex, unit) = if big { (&s.battle[sheet], BATTLE_UNIT) } else { (&s.map[sheet.min(3)], MAP_UNIT) };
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
