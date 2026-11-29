//! Hand-made unit sprite sheets for the map and battle scenes (bundled into the binary).
//!
//! Each hero with art has `assets/units/<name>/`:
//! - `idle.png`   2 frames of 48x48 in a row (gentle breathing)
//! - `walk.png`   4 frames of 48x48
//! - `attack.png` 3 frames of 64x48 (wind-up, strike, follow-through)
//! - `hit.png`    1 frame of 48x48
//!
//! Frames face right; the game mirrors them to face left. Units without a sheet keep
//! the sprite painted in code.

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::prelude::*;

macro_rules! sheets {
    ($($name:literal),* $(,)?) => {
        &[$((
            $name,
            include_bytes!(concat!("../../assets/units/", $name, "/idle.png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/walk.png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/attack.png")) as &[u8],
            include_bytes!(concat!("../../assets/units/", $name, "/hit.png")) as &[u8],
        )),*]
    };
}

/// Lower-case hero name, then idle, walk, attack and hit PNG bytes.
type Sheet = (&'static str, &'static [u8], &'static [u8], &'static [u8], &'static [u8]);
const SHEETS: &[Sheet] = sheets!["kael"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    Idle,
    Walk,
    /// Attack with progress 0..1 through the swing.
    Attack(f32),
    Hit,
}

struct Set {
    idle: Texture2D,
    walk: Texture2D,
    attack: Texture2D,
    hit: Texture2D,
}

thread_local! {
    static TEX: RefCell<HashMap<&'static str, std::rc::Rc<Set>>> = RefCell::new(HashMap::new());
}

/// The sheet key for a character, if they have hand-made sprites.
pub fn has(name: &str) -> Option<&'static str> {
    let key = name.to_ascii_lowercase().replace(' ', "_");
    SHEETS.iter().find(|s| s.0 == key).map(|s| s.0)
}

fn set(key: &'static str) -> Option<std::rc::Rc<Set>> {
    let (_, idle, walk, attack, hit) = SHEETS.iter().find(|s| s.0 == key)?;
    Some(TEX.with(|t| {
        t.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let load = |b: &[u8]| {
                    let tex = Texture2D::from_file_with_format(b, Some(ImageFormat::Png));
                    tex.set_filter(FilterMode::Nearest);
                    tex
                };
                std::rc::Rc::new(Set { idle: load(idle), walk: load(walk), attack: load(attack), hit: load(hit) })
            })
            .clone()
    }))
}

/// Draws hero `key` in `pose` into the `size` x `size` tile box at (`x`, `y`).
/// `time` drives the idle and walk cycles; `done` greys the unit out.
#[allow(clippy::too_many_arguments)]
pub fn draw(key: &'static str, pose: Pose, time: f32, x: f32, y: f32, size: f32, face_left: bool, done: bool, alpha: f32) {
    let Some(s) = set(key) else { return };
    let (tex, frames, frame, wide) = match pose {
        Pose::Idle => (&s.idle, 2, ((time * 1.6) as usize) % 2, false),
        Pose::Walk => (&s.walk, 4, ((time * 8.0) as usize) % 4, false),
        Pose::Attack(p) => (&s.attack, 3, ((p.clamp(0.0, 0.999)) * 3.0) as usize, true),
        Pose::Hit => (&s.hit, 1, 0, false),
    };
    let fw = tex.width() / frames as f32;
    let fh = tex.height();
    // The art leaves margin inside its 48-px frame; draw it a quarter larger,
    // centred on the tile with the feet kept on the tile's ground line.
    const SCALE: f32 = 1.25;
    let sz = size * SCALE;
    let x = x - (sz - size) / 2.0;
    let y = y - (sz - size) * 0.9;
    let size = sz;
    // Wide attack frames keep the character where the 48-px frames put it.
    let dw = size * fw / fh;
    let dx = if wide { x - (dw - size) * 0.25 } else { x };
    let tint = if done { Color::new(0.55, 0.55, 0.6, alpha) } else { Color::new(1.0, 1.0, 1.0, alpha) };
    draw_texture_ex(
        tex,
        dx.round(),
        y.round(),
        tint,
        DrawTextureParams { dest_size: Some(vec2(dw.round(), size.round())), source: Some(Rect::new(frame as f32 * fw, 0.0, fw, fh)), flip_x: face_left, ..Default::default() },
    );
}

// ------------------------------------------------------------------ map tiles

/// Hand-made map tiles by name (`assets/tiles/<name>.png`), e.g. "meadow_ground".
/// Tiles without art keep the ones painted in code.
const TILES: &[(&str, &[u8])] = &[
    ("meadow_ground", include_bytes!("../../assets/tiles/meadow_ground.png")),
    ("meadow_forest", include_bytes!("../../assets/tiles/meadow_forest.png")),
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
