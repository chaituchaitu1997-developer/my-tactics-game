//! Pixel art drawn in code. Sprites and tiles are painted once into small
//! RGBA canvases (32x32 for map tiles and units, 48x48 for portraits),
//! outlined and shaded, then cached as nearest-filtered textures.

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::prelude::*;

use crate::logic::terrain::Terrain;
use crate::logic::unit::{Class, Team, Unit, WeaponKind};

pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn shade(c: Color, k: f32) -> Color {
    Color::new((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), c.a)
}

fn hash(x: i32, y: i32, k: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ (k as u32).wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

// ---------------------------------------------------------------- biomes

use crate::logic::terrain::Biome;

thread_local! {
    static BIOME: std::cell::Cell<Biome> = const { std::cell::Cell::new(Biome::Meadow) };
}

/// Sets the region palette used by the terrain painters.
pub fn set_biome(b: Biome) {
    BIOME.with(|c| c.set(b));
}

fn biome() -> Biome {
    BIOME.with(|c| c.get())
}

struct Pal {
    grass: Color,
    speck: Color,
    trees: [Color; 3],
    mtn: (Color, Color, Color),
    cap: Color,
    water: Color,
}

fn pal() -> Pal {
    match biome() {
        Biome::Meadow => Pal {
            grass: rgb(104, 170, 72),
            speck: rgb(250, 240, 160),
            trees: [rgb(58, 140, 62), rgb(66, 150, 58), rgb(50, 128, 70)],
            mtn: (rgb(204, 178, 136), rgb(160, 132, 98), rgb(108, 86, 66)),
            cap: rgb(248, 248, 252),
            water: rgb(56, 108, 200),
        },
        Biome::Autumn => Pal {
            grass: rgb(146, 160, 74),
            speck: rgb(214, 120, 52),
            trees: [rgb(212, 124, 46), rgb(190, 70, 42), rgb(222, 176, 64)],
            mtn: (rgb(196, 170, 140), rgb(150, 124, 100), rgb(104, 84, 70)),
            cap: rgb(240, 236, 230),
            water: rgb(60, 104, 176),
        },
        Biome::Snow => Pal {
            grass: rgb(226, 234, 244),
            speck: rgb(180, 196, 220),
            trees: [rgb(40, 96, 76), rgb(34, 86, 70), rgb(46, 104, 84)],
            mtn: (rgb(244, 248, 255), rgb(196, 208, 228), rgb(130, 146, 176)),
            cap: rgb(255, 255, 255),
            water: rgb(84, 140, 204),
        },
        Biome::Desert => Pal {
            grass: rgb(226, 194, 122),
            speck: rgb(196, 156, 92),
            trees: [rgb(120, 148, 62), rgb(104, 132, 56), rgb(138, 156, 70)],
            mtn: (rgb(226, 150, 96), rgb(186, 110, 70), rgb(132, 72, 52)),
            cap: rgb(240, 196, 140),
            water: rgb(48, 140, 190),
        },
        Biome::Marsh => Pal {
            grass: rgb(98, 132, 74),
            speck: rgb(150, 170, 90),
            trees: [rgb(52, 98, 58), rgb(66, 104, 50), rgb(44, 88, 62)],
            mtn: (rgb(160, 156, 128), rgb(122, 118, 96), rgb(84, 82, 70)),
            cap: rgb(200, 204, 190),
            water: rgb(64, 112, 104),
        },
        Biome::Ash => Pal {
            grass: rgb(108, 98, 96),
            speck: rgb(220, 96, 40),
            trees: [rgb(70, 62, 60), rgb(84, 74, 70), rgb(60, 54, 54)],
            mtn: (rgb(116, 104, 104), rgb(80, 70, 72), rgb(46, 40, 44)),
            cap: rgb(236, 110, 44),
            water: rgb(66, 64, 110),
        },
    }
}

// ---------------------------------------------------------------- canvas

struct Canvas {
    w: i32,
    h: i32,
    px: Vec<Option<Color>>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Canvas {
        Canvas { w, h, px: vec![None; (w * h) as usize] }
    }

    fn set(&mut self, x: i32, y: i32, c: Color) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = Some(c);
        }
    }

    fn get(&self, x: i32, y: i32) -> Option<Color> {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize]
        } else {
            None
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    /// Rect with highlight on the left and shadow on the right/bottom.
    fn shaded(&mut self, x: i32, y: i32, w: i32, h: i32, base: Color) {
        self.rect(x, y, w, h, base);
        self.rect(x, y, 1, h, shade(base, 1.25));
        self.rect(x + w - 1, y, 1, h, shade(base, 0.7));
        if w > 3 {
            self.rect(x + w - 2, y + 1, 1, h - 1, shade(base, 0.85));
        }
        self.rect(x, y + h - 1, w, 1, shade(base, 0.75));
    }

    fn disc(&mut self, cx: f32, cy: f32, r: f32, c: Color) {
        let (x0, x1) = ((cx - r).floor() as i32, (cx + r).ceil() as i32);
        let (y0, y1) = ((cy - r).floor() as i32, (cy + r).ceil() as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                if dx * dx + dy * dy <= r * r {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// Ball lit from the top-left.
    fn ball(&mut self, cx: f32, cy: f32, r: f32, base: Color) {
        self.disc(cx, cy, r, shade(base, 0.72));
        self.disc(cx - r * 0.12, cy - r * 0.12, r * 0.85, base);
        self.disc(cx - r * 0.35, cy - r * 0.35, r * 0.4, shade(base, 1.22));
    }

    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Color) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.set((x0 as f32 + (x1 - x0) as f32 * t).round() as i32, (y0 as f32 + (y1 - y0) as f32 * t).round() as i32, c);
        }
    }

    /// Dark outline around everything painted so far.
    fn outline(&mut self, c: Color) {
        let mut add = Vec::new();
        for y in 0..self.h {
            for x in 0..self.w {
                if self.get(x, y).is_none() && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| self.get(x + dx, y + dy).is_some_and(|p| p.a > 0.5)) {
                    add.push((x, y));
                }
            }
        }
        for (x, y) in add {
            self.set(x, y, c);
        }
    }

    fn texture(&self, grey: bool) -> Texture2D {
        let mut bytes = Vec::with_capacity((self.w * self.h * 4) as usize);
        for p in &self.px {
            let c = p.unwrap_or(Color::new(0.0, 0.0, 0.0, 0.0));
            let c = if grey && c.a > 0.0 {
                let l = c.r * 0.3 + c.g * 0.59 + c.b * 0.11;
                let l = l * 0.7 + 0.08;
                Color::new(l, l, (l * 1.08).min(1.0), c.a)
            } else {
                c
            };
            bytes.extend_from_slice(&[(c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8, (c.a * 255.0) as u8]);
        }
        let t = Texture2D::from_rgba8(self.w as u16, self.h as u16, &bytes);
        t.set_filter(FilterMode::Nearest);
        t
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Tile(u8, u8, u8, u8),
    Unit(UnitLook, bool, bool),
    Portrait(UnitLook),
}

thread_local! {
    static CACHE: RefCell<HashMap<Key, Texture2D>> = RefCell::new(HashMap::new());
}

fn cached(key: Key, make: impl FnOnce() -> Texture2D) -> Texture2D {
    CACHE.with(|c| {
        if let Some(t) = c.borrow().get(&key) {
            return t.clone();
        }
        let t = make();
        c.borrow_mut().insert(key, t.clone());
        t
    })
}

fn blit(tex: &Texture2D, x: f32, y: f32, w: f32, h: f32, flip: bool, alpha: f32) {
    // Round both edges so neighbouring tiles always meet exactly.
    let (x0, y0) = (x.round(), y.round());
    let (x1, y1) = ((x + w).round(), (y + h).round());
    draw_texture_ex(
        tex,
        x0,
        y0,
        Color::new(1.0, 1.0, 1.0, alpha),
        DrawTextureParams { dest_size: Some(vec2(x1 - x0, y1 - y0)), flip_x: flip, ..Default::default() },
    );
}

// --------------------------------------------------------------- terrain

const T: i32 = 32;

fn grass(cv: &mut Canvas, v: u8, darker: f32) {
    let pl = pal();
    let base = shade(pl.grass, darker);
    for y in 0..T {
        for x in 0..T {
            let h = hash(x + v as i32 * 57, y, 3) % 100;
            let c = if h < 10 {
                shade(base, 1.12)
            } else if h < 18 {
                shade(base, 0.9)
            } else {
                base
            };
            cv.set(x, y, c);
        }
    }
    for k in 0..6 {
        let h = hash(v as i32, k, 11);
        let x = (h % 28) as i32 + 2;
        let y = ((h >> 8) % 28) as i32 + 2;
        let d = shade(base, 0.72);
        cv.set(x, y, d);
        cv.set(x + 1, y - 1, d);
        cv.set(x + 2, y, d);
        if k == 0 && v.is_multiple_of(2) {
            cv.set(x + 6, y + 3, pl.speck);
            cv.set(x + 9, y + 5, if biome() == Biome::Meadow { rgb(240, 160, 180) } else { pl.speck });
        }
        if k < 3 && biome() != Biome::Meadow {
            cv.set(x + 3, y + 4, shade(pl.speck, 0.95));
        }
    }
    // Tall grass tufts: little V shapes, light tips on dark stems.
    let tufts = if biome() == Biome::Desert || biome() == Biome::Ash { 1 } else { 3 };
    for k in 0..tufts {
        let h = hash(v as i32 * 13, k, 17);
        let x = (h % 26) as i32 + 3;
        let y = ((h >> 7) % 22) as i32 + 6;
        let dark = shade(base, 0.68);
        let lit = shade(base, 1.25);
        cv.set(x, y, dark);
        cv.set(x - 1, y - 1, dark);
        cv.set(x - 2, y - 2, lit);
        cv.set(x + 1, y - 1, dark);
        cv.set(x + 2, y - 2, lit);
        cv.set(x, y - 2, lit);
        cv.set(x, y - 1, dark);
    }
    // Flower clusters on meadows, pebbles elsewhere.
    if v == 1 || v == 3 {
        let h = hash(v as i32, 99, 23);
        let (x, y) = ((h % 20) as i32 + 6, ((h >> 6) % 18) as i32 + 7);
        match biome() {
            Biome::Meadow | Biome::Autumn => {
                let petal = [rgb(250, 250, 250), rgb(250, 210, 90), rgb(240, 130, 160), rgb(170, 150, 250)][(h >> 12) as usize % 4];
                for (dx, dy) in [(0, 0), (3, 1), (1, 3), (5, 3), (-2, 2)] {
                    cv.set(x + dx, y + dy, petal);
                    cv.set(x + dx, y + dy + 1, shade(base, 0.7));
                }
            }
            _ => {
                for (dx, dy) in [(0, 0), (2, 1), (-1, 2)] {
                    cv.set(x + dx, y + dy, rgb(150, 144, 136));
                    cv.set(x + dx + 1, y + dy, rgb(96, 90, 86));
                }
            }
        }
    }
}

fn tree(cv: &mut Canvas, cx: f32, cy: f32, r: f32, base: Color) {
    let trunk = rgb(102, 68, 40);
    cv.disc(cx + 1.0, cy + r * 1.2, r * 0.8, shade(pal().grass, 0.6));
    cv.rect(cx as i32 - 1, (cy + r * 0.5) as i32, 3, (r * 0.9) as i32 + 1, trunk);
    cv.set(cx as i32 + 1, (cy + r * 0.5) as i32 + 1, shade(trunk, 0.7));
    cv.disc(cx, cy, r + 1.0, shade(base, 0.45));
    cv.ball(cx, cy, r, base);
    cv.disc(cx - r * 0.5, cy + r * 0.1, r * 0.45, base);
    cv.disc(cx - r * 0.45, cy - r * 0.45, r * 0.22, shade(base, 1.35));
}

fn cobble(cv: &mut Canvas, v: u8, base: Color) {
    cv.rect(0, 0, T, T, shade(base, 0.7));
    for row in 0..5 {
        let y = row * 7;
        let off = if row % 2 == 0 { 0 } else { 4 };
        let mut x = -off;
        while x < T {
            let h = hash(x + v as i32 * 3, y, 5);
            let w = 6 + (h % 3) as i32;
            let c = shade(base, 0.92 + (h % 20) as f32 / 100.0);
            cv.rect(x + 1, y + 1, w - 1, 5, c);
            cv.rect(x + 1, y + 1, w - 1, 1, shade(c, 1.15));
            x += w;
        }
    }
}

fn stone_wall(cv: &mut Canvas, v: u8) {
    let base = rgb(118, 116, 130);
    cv.rect(0, 0, T, T, shade(base, 0.55));
    for row in 0..6 {
        let y = row * 5 + 4;
        let off = if (row + v as i32) % 2 == 0 { 0 } else { 5 };
        let mut x = -off;
        while x < T {
            let h = hash(x, y + v as i32, 9);
            let c = shade(base, 0.9 + (h % 20) as f32 / 100.0);
            cv.rect(x + 1, y + 1, 9, 4, c);
            cv.rect(x + 1, y + 1, 9, 1, shade(c, 1.2));
            x += 10;
        }
    }
    cv.rect(0, 0, T, 5, shade(base, 1.1));
    for k in 0..4 {
        cv.rect(k * 8 + 5, 0, 3, 3, shade(base, 0.55));
    }
    cv.rect(0, 4, T, 1, shade(base, 0.45));
}

fn water(cv: &mut Canvas, frame: u8) {
    let base = pal().water;
    for y in 0..T {
        for x in 0..T {
            let h = hash(x, y, 21) % 100;
            cv.set(x, y, if h < 8 { shade(base, 1.08) } else { base });
        }
    }
    let light = rgb(140, 190, 245);
    for k in 0..5 {
        let h = hash(k, 0, 31);
        let y = (k * 6 + (h % 3) as i32) % T;
        let x = ((h >> 4) % 32) as i32 + frame as i32 * 2;
        for d in 0..5 {
            cv.set((x + d) % T, y, light);
        }
        cv.set((x + 5) % T, y + 1, shade(base, 0.8));
    }
}

fn paint_tile(t: Terrain, v: u8, frame: u8, alt: bool) -> Canvas {
    let mut cv = Canvas::new(T, T);
    match t {
        Terrain::Plains => grass(&mut cv, v, 1.0),
        Terrain::Forest => {
            grass(&mut cv, v, 0.9);
            let g = [rgb(58, 140, 62), rgb(66, 150, 58), rgb(50, 128, 70)][(v % 3) as usize];
            if v.is_multiple_of(2) {
                tree(&mut cv, 9.0, 10.0, 7.0, g);
                tree(&mut cv, 23.0, 13.0, 7.5, shade(g, 0.95));
                tree(&mut cv, 14.0, 22.0, 7.0, shade(g, 1.05));
            } else {
                tree(&mut cv, 11.0, 12.0, 9.0, g);
                tree(&mut cv, 24.0, 21.0, 6.5, shade(g, 1.05));
            }
        }
        Terrain::Mountain => {
            grass(&mut cv, v, 0.85);
            let rock = rgb(150, 124, 92);
            let dark = rgb(98, 78, 60);
            let light = rgb(196, 172, 132);
            let peak = 13 + (v % 3) as i32 * 2;
            for row in 0..26 {
                let y = 4 + row;
                let half = (row as f32 * 0.62 + 1.0) as i32;
                cv.rect(peak - half, y, half, 1, light);
                cv.rect(peak, y, half, 1, rock);
                cv.rect(peak + half - 2, y, 2, 1, dark);
            }
            for k in 0..6 {
                let h = hash(v as i32, k, 41);
                let x = peak - 6 + (h % 12) as i32;
                let y = 14 + ((h >> 6) % 12) as i32;
                cv.rect(x, y, 3, 1, dark);
            }
            cv.rect(peak - 2, 4, 4, 2, rgb(245, 245, 250));
            cv.rect(peak - 3, 6, 3, 2, rgb(230, 232, 240));
            cv.rect(0, 30, T, 2, shade(dark, 0.8));
        }
        Terrain::Fort => {
            grass(&mut cv, v, 1.0);
            let st = rgb(176, 172, 180);
            let ink = rgb(40, 36, 44);
            cv.rect(3, 5, 26, 25, ink);
            cv.shaded(4, 10, 24, 19, st);
            for k in 0..5 {
                cv.shaded(4 + k * 5, 6, 3, 5, st);
            }
            cv.rect(4, 17, 24, 1, shade(st, 0.6));
            cv.rect(12, 18, 8, 11, rgb(70, 46, 30));
            cv.rect(13, 19, 6, 10, rgb(110, 74, 42));
            cv.rect(15, 19, 1, 10, rgb(70, 46, 30));
            cv.rect(15, 0, 1, 7, rgb(80, 60, 40));
            cv.rect(16, 0, 6, 4, rgb(214, 70, 50));
        }
        Terrain::Water => water(&mut cv, frame),
        Terrain::Bridge => {
            water(&mut cv, frame);
            let wood = rgb(164, 112, 64);
            cv.rect(0, 5, T, 22, wood);
            for k in 0..8 {
                cv.rect(k * 4 + 3, 5, 1, 22, shade(wood, 0.65));
                cv.rect(k * 4, 5, 1, 22, shade(wood, 1.15));
            }
            cv.rect(0, 4, T, 2, rgb(100, 66, 36));
            cv.rect(0, 26, T, 2, rgb(100, 66, 36));
        }
        Terrain::Village if HOUSE_SPRITES => {
            grass(&mut cv, v, 1.0);
            // trodden earth around the house
            cv.rect(6, 22, 20, 8, rgb(150, 124, 86));
            cv.rect(8, 21, 16, 1, rgb(130, 106, 72));
        }
        Terrain::Village => {
            grass(&mut cv, v, 1.0);
            let wall = rgb(232, 214, 170);
            let roof = if alt { rgb(120, 104, 90) } else { rgb(196, 150, 70) };
            cv.rect(3, 4, 26, 25, rgb(50, 36, 30));
            grass_patch(&mut cv, v);
            cv.shaded(6, 15, 20, 13, wall);
            for k in 0..9 {
                let w = 26 - k * 2;
                cv.rect(16 - w / 2, 14 - k, w, 1, if k % 2 == 0 { roof } else { shade(roof, 0.88) });
            }
            cv.rect(4, 14, 24, 2, shade(roof, 0.7));
            let door = if alt { rgb(60, 50, 44) } else { rgb(120, 76, 40) };
            cv.rect(14, 20, 5, 8, door);
            cv.rect(8, 18, 4, 4, rgb(110, 170, 220));
            cv.rect(21, 18, 4, 4, rgb(110, 170, 220));
            cv.rect(9, 19, 1, 1, rgb(220, 240, 255));
            cv.rect(23, 6, 3, 5, rgb(150, 90, 70));
        }
        Terrain::Floor => cobble(&mut cv, v, rgb(138, 144, 160)),
        Terrain::Wall => stone_wall(&mut cv, v),
        Terrain::Pillar => {
            cobble(&mut cv, v, rgb(138, 144, 160));
            let col = rgb(196, 194, 206);
            cv.disc(17.0, 28.0, 8.0, rgb(80, 84, 96));
            cv.shaded(10, 3, 12, 26, col);
            cv.rect(13, 3, 2, 26, shade(col, 1.2));
            cv.shaded(8, 2, 16, 3, col);
            cv.shaded(8, 27, 16, 3, col);
        }
        Terrain::Throne => {
            cobble(&mut cv, v, rgb(138, 144, 160));
            cv.rect(6, 0, 20, T, rgb(150, 30, 44));
            cv.rect(7, 0, 1, T, rgb(210, 170, 60));
            cv.rect(24, 0, 1, T, rgb(210, 170, 60));
            let gold = rgb(222, 180, 64);
            cv.shaded(9, 3, 14, 18, gold);
            cv.rect(11, 5, 10, 11, rgb(120, 24, 64));
            cv.shaded(8, 18, 16, 6, gold);
            cv.rect(15, 1, 2, 2, rgb(255, 240, 150));
        }
        Terrain::Door => {
            stone_wall(&mut cv, v);
            cv.rect(5, 6, 22, 26, rgb(36, 26, 22));
            cv.rect(6, 7, 20, 25, rgb(140, 92, 50));
            for x in [10, 15, 20] {
                cv.rect(x, 7, 1, 25, rgb(100, 64, 34));
            }
            for y in [11, 24] {
                cv.rect(6, y, 20, 2, rgb(70, 70, 84));
            }
            cv.rect(14, 16, 5, 5, rgb(214, 180, 70));
            cv.rect(16, 18, 1, 2, rgb(30, 20, 20));
        }
        Terrain::Chest => {
            cobble(&mut cv, v, rgb(138, 144, 160));
            let wood = rgb(150, 92, 44);
            let gold = rgb(226, 186, 70);
            cv.rect(5, 13, 22, 15, rgb(40, 26, 20));
            if alt {
                // opened: lid tipped back, glinting inside
                cv.shaded(6, 18, 20, 9, wood);
                cv.rect(6, 9, 20, 6, shade(wood, 0.8));
                cv.rect(7, 16, 18, 3, rgb(60, 40, 26));
                cv.rect(9, 16, 3, 2, rgb(255, 230, 120));
                cv.rect(16, 17, 2, 1, rgb(255, 230, 120));
            } else {
                cv.shaded(6, 14, 20, 13, wood);
                cv.rect(6, 14, 20, 4, shade(wood, 1.15));
                cv.rect(6, 18, 20, 1, rgb(60, 40, 26));
                cv.rect(6, 14, 2, 13, gold);
                cv.rect(24, 14, 2, 13, gold);
                cv.rect(14, 17, 4, 4, gold);
                cv.set(16, 19, rgb(30, 20, 20));
            }
        }
        Terrain::Gate => {
            stone_wall(&mut cv, v);
            cv.rect(6, 7, 20, 25, rgb(40, 30, 26));
            cv.rect(7, 8, 18, 24, rgb(122, 80, 44));
            cv.rect(16, 8, 1, 24, rgb(70, 46, 26));
            for y in [12, 20, 28] {
                cv.rect(7, y, 18, 1, rgb(80, 74, 90));
            }
            cv.set(14, 20, rgb(230, 200, 90));
            cv.set(18, 20, rgb(230, 200, 90));
        }
    }
    cv
}

/// Re-grass the area around a building after its outline block.
fn grass_patch(cv: &mut Canvas, v: u8) {
    let mut g = Canvas::new(T, T);
    grass(&mut g, v, 1.0);
    for y in 0..T {
        for x in 0..T {
            let inside = (4..28).contains(&x) && (5..28).contains(&y);
            if !inside {
                if let Some(c) = g.get(x, y) {
                    cv.set(x, y, c);
                }
            }
        }
    }
}

/// `alt` marks a visited village.
#[allow(clippy::too_many_arguments)]
/// Hand-made art for this region's tile `kind` ("ground", "forest", "water_3"...), if any.
/// Regions without their own art borrow Meadow's where it fits: the fort and bridge
/// everywhere, and the mountain, village and water in Autumn and Marsh.
/// True when the current region has its own art for `kind` (not borrowed).
fn region_has(kind: &str) -> bool {
    super::sprites::tile(&format!("{}_{}", region_name(), kind)).is_some()
}

fn region_name() -> &'static str {
    match biome() {
        Biome::Meadow => "meadow",
        Biome::Autumn => "autumn",
        Biome::Snow => "snow",
        Biome::Desert => "desert",
        Biome::Marsh => "marsh",
        Biome::Ash => "ash",
    }
}

fn art_tile(kind: &str) -> Option<Texture2D> {
    let region = match biome() {
        Biome::Meadow => "meadow",
        Biome::Autumn => "autumn",
        Biome::Snow => "snow",
        Biome::Desert => "desert",
        Biome::Marsh => "marsh",
        Biome::Ash => "ash",
    };
    if let Some(t) = super::sprites::tile(&format!("{}_{}", region, kind)) {
        return Some(t);
    }
    let base = kind.split('_').next().unwrap_or(kind);
    let borrow = matches!(base, "fort" | "bridge") || (matches!(biome(), Biome::Autumn | Biome::Marsh) && matches!(base, "mountain" | "village" | "water"));
    if borrow {
        super::sprites::tile(&format!("meadow_{}", kind))
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
/// Hand-made cottage for the village at (`x`, `y`): one of two designs, chosen by position
/// so a village always looks the same; `visited` gives the dark, smokeless version.
fn village_art(x: i32, y: i32, visited: bool) -> Option<Texture2D> {
    let suffix = if visited { "_visited" } else { "" };
    // The second design only where this region has one of its own (never mix in another
    // region's cottage).
    let own_b = region_has("village_b");
    if own_b && !hash(x, y, 7).is_multiple_of(2) {
        if let Some(t) = art_tile(&format!("village_b{}", suffix)) {
            return Some(t);
        }
    }
    art_tile(&format!("village{}", suffix))
}

/// Draws a whole-tile texture turned clockwise by `quarter` quarter-turns.
fn blit_turned(tex: &Texture2D, r: Rect, quarter: i32) {
    draw_texture_ex(
        tex,
        r.x.round(),
        r.y.round(),
        WHITE,
        DrawTextureParams { dest_size: Some(vec2(r.w.round(), r.h.round())), rotation: quarter.rem_euclid(4) as f32 * std::f32::consts::FRAC_PI_2, ..Default::default() },
    );
}

/// Draws a hand-made object (pillar, chest...) standing on the bottom of the tile box.
fn blit_object(tex: &Texture2D, x: f32, y: f32, size: f32, scale: f32) {
    let w = size * scale * tex.width() / 96.0;
    let h = size * scale * tex.height() / 96.0;
    blit(tex, x + (size - w) / 2.0, y + size - h - size * 0.02, w, h, false, 1.0);
}

#[allow(clippy::too_many_arguments)]
pub fn draw_terrain(t: Terrain, x: f32, y: f32, size: f32, tx: i32, ty: i32, time: f32, alt: bool) {
    // Castle and indoor tiles: hand-made floor and wall, objects standing on the floor.
    if matches!(t, Terrain::Floor | Terrain::Wall | Terrain::Pillar | Terrain::Throne | Terrain::Chest | Terrain::Door | Terrain::Gate) {
        if let (Some(floor), Some(wall)) = (super::sprites::tile("castle_floor"), super::sprites::tile("castle_wall")) {
            if t == Terrain::Wall {
                blit(&wall, x, y, size, size, false, 1.0);
                return;
            }
            blit(&floor, x, y, size, size, false, 1.0);
            let object = match t {
                Terrain::Pillar => Some(("castle_pillar", 1.0)),
                Terrain::Throne => Some(("castle_throne", 1.0)),
                Terrain::Chest => Some((if alt { "castle_chest_open" } else { "castle_chest" }, 0.8)),
                Terrain::Door => Some(("castle_door", 1.0)),
                Terrain::Gate => Some(("castle_gate", 1.0)),
                _ => None,
            };
            if let Some(tex) = object.and_then(|(n, s)| super::sprites::tile(n).map(|t| (t, s))) {
                if t == Terrain::Throne {
                    if let Some(c) = super::sprites::tile("castle_carpet") {
                        blit(&c, x + size * 0.18, y, size * 0.64, size, false, 1.0);
                    }
                }
                blit_object(&tex.0, x, y, size, tex.1);
            }
            return;
        }
    }
    if t == Terrain::Plains {
        if let Some(tex) = art_tile("ground") {
            blit(&tex, x, y, size, size, false, 1.0);
            return;
        }
    }
    if matches!(t, Terrain::Water | Terrain::Bridge) {
        if let Some(tex) = art_tile(&format!("water_{}", ((time * 3.0) as i32).rem_euclid(8))) {
            blit(&tex, x, y, size, size, false, 1.0);
            if t == Terrain::Bridge {
                if let Some(b) = art_tile("bridge") {
                    blit(&b, x, y, size, size, false, 1.0);
                }
            }
            return;
        }
    }
    let v = (hash(tx, ty, 1) % 4) as u8;
    let frame = if matches!(t, Terrain::Water | Terrain::Bridge) { ((time * 2.5) as i32).rem_euclid(4) as u8 } else { 0 };
    let tex = cached(Key::Tile(t as u8, v, frame + if alt { 8 } else { 0 }, biome() as u8), || paint_tile(t, v, frame, alt).texture(false));
    blit(&tex, x, y, size, size, false, 1.0);
}

// ------------------------------------------------------- layered map terrain

/// Villages are drawn as tall house sprites in the depth pass (off for single-tile icons).
const HOUSE_SPRITES: bool = true;

/// One tile as a stand-alone icon (terrain info box), including its house/tree/mountain sprite.
#[allow(clippy::too_many_arguments)]
pub fn draw_terrain_icon(t: Terrain, x: f32, y: f32, size: f32, tx: i32, ty: i32, time: f32, alt: bool) {
    draw_terrain(t, x, y, size, tx, ty, time, alt);
    let v = (hash(tx, ty, 1) % 4) as u8;
    let tex = match t {
        Terrain::Village if HOUSE_SPRITES => Some(village_art(tx, ty, alt).unwrap_or_else(|| cached(Key::Tile(202, v, alt as u8, biome() as u8), || paint_house(v, alt).texture(false)))),
        Terrain::Fort => art_tile("fort"),
        Terrain::Forest => Some(art_tile("forest").unwrap_or_else(|| cached(Key::Tile(200, v, 0, biome() as u8), || paint_trees(v).texture(false)))),
        Terrain::Mountain => Some(art_tile("mountain").unwrap_or_else(|| cached(Key::Tile(201, v, 0, biome() as u8), || paint_mountain(v).texture(false)))),
        _ => None,
    };
    if let Some(tex) = tex {
        blit(&tex, x, y, size, size, false, 1.0);
    }
}

/// A timber-framed cottage (40x40) that rises above its tile. `alt` = already visited.
fn paint_house(v: u8, alt: bool) -> Canvas {
    let mut cv = Canvas::new(40, 40);
    let roof = if alt {
        rgb(118, 104, 96)
    } else {
        [rgb(176, 70, 52), rgb(70, 96, 150), rgb(176, 120, 56), rgb(96, 120, 70)][(v % 4) as usize]
    };
    let (roof_l, roof_d) = (shade(roof, 1.2), shade(roof, 0.72));
    let wall = rgb(236, 222, 186);
    let wall_d = rgb(196, 178, 140);
    let timber = rgb(102, 66, 40);
    // walls
    cv.rect(8, 20, 24, 16, wall);
    cv.rect(26, 20, 6, 16, wall_d);
    for x in [8, 19, 31] {
        cv.rect(x, 20, 1, 16, timber);
    }
    cv.rect(8, 27, 24, 1, timber);
    cv.rect(8, 35, 24, 1, timber);
    // roof: steep gable with shingle rows
    for k in 0..13 {
        let y = 7 + k;
        let half = 4 + k + k / 3;
        for x in (20 - half)..(20 + half) {
            let c = if x < 20 { roof_l } else { roof };
            cv.set(x, y, if (y + x / 3) % 3 == 0 { roof_d } else { c });
        }
    }
    cv.rect(2, 20, 36, 2, roof_d);
    // chimney with smoke puffs
    cv.rect(26, 6, 4, 7, rgb(150, 96, 76));
    cv.rect(26, 5, 4, 1, rgb(90, 60, 50));
    if !alt {
        cv.disc(29.0, 2.5, 1.6, rgb(220, 220, 228));
        cv.disc(32.0, 0.8, 1.2, rgb(236, 236, 240));
    }
    // door and windows with shutters
    let door = if alt { rgb(70, 58, 52) } else { rgb(122, 76, 42) };
    cv.rect(17, 28, 6, 8, door);
    cv.set(21, 32, rgb(230, 190, 80));
    for wx in [11, 25] {
        cv.rect(wx, 22, 4, 4, if alt { rgb(70, 80, 96) } else { rgb(250, 220, 130) });
        cv.rect(wx - 1, 22, 1, 4, timber);
        cv.rect(wx + 4, 22, 1, 4, timber);
        cv.rect(wx, 24, 4, 1, timber);
    }
    // flower box and doorstep
    cv.rect(10, 26, 6, 1, rgb(90, 140, 60));
    cv.set(11, 25, rgb(240, 110, 140));
    cv.set(14, 25, rgb(250, 230, 100));
    cv.rect(16, 36, 8, 1, rgb(150, 144, 136));
    cv.outline(rgb(40, 26, 22));
    cv
}

/// Big mountain sprite (48x48) drawn over 1.5 tiles so neighbouring peaks overlap into ranges.
fn paint_mountain(v: u8) -> Canvas {
    let n = 48;
    let mut cv = Canvas::new(n, n);
    let pl = pal();
    let (light, rock, dark) = pl.mtn;
    let deep = shade(dark, 0.72);
    let peak_x = 20 + (v % 3) as i32 * 4;
    let top = 6 + (v % 2) as i32 * 3;
    for y in top..n - 4 {
        let k = (y - top) as f32 / (n - 4 - top) as f32;
        let left = (peak_x as f32 - k * (peak_x as f32 - 2.0)) as i32;
        let right = (peak_x as f32 + k * (n as f32 - 3.0 - peak_x as f32)) as i32;
        for x in left..=right {
            let c = if x < peak_x - 1 { light } else if x < peak_x + 2 { rock } else { dark };
            cv.set(x, y, c);
        }
        // Ridge lines
        if y % 5 == 0 {
            let rx = peak_x + ((y - top) / 3);
            cv.set(rx, y, deep);
            cv.set(rx - ((y - top) / 2), y, shade(light, 0.86));
        }
    }
    // Second, smaller shoulder peak for variety
    let sx = if v.is_multiple_of(2) { 34 } else { 10 };
    for y in 20..n - 4 {
        let k = (y - 20) as f32 / (n - 24) as f32;
        let half = (k * 12.0) as i32;
        for x in sx - half..=sx + half {
            if cv.get(x, y).is_none() || y > 30 {
                let c = if x < sx { shade(light, 0.96) } else { shade(dark, 1.05) };
                if cv.get(x, y).is_none() {
                    cv.set(x, y, c);
                }
            }
        }
    }
    // Snow cap
    for y in top..top + 6 {
        let half = y - top;
        for x in peak_x - half..=peak_x + half {
            cv.set(x, y, if x <= peak_x { pl.cap } else { shade(pl.cap, 0.86) });
        }
    }
    // Rocks at the foot
    for k in 0..5 {
        let h = hash(v as i32, k, 77);
        cv.set(6 + (h % 34) as i32, 34 + ((h >> 6) % 8) as i32, deep);
    }
    if biome() == Biome::Ash {
        // lava seams
        for k in 0..3 {
            let h = hash(v as i32, k, 91);
            let x = 12 + (h % 24) as i32;
            for d in 0..6 {
                cv.set(x + d / 2, 22 + k * 6 + d, rgb(250, 120, 40));
            }
        }
    }
    cv.outline(shade(dark, 0.45));
    cv
}

/// Tree clump sprite (40x40) drawn over 1.25 tiles so woods read as one canopy.
fn pine(cv: &mut Canvas, cx: i32, base: i32, h: i32, c: Color, snow: bool) {
    cv.rect(cx - 1, base - 3, 3, 4, rgb(86, 58, 40));
    for tier in 0..3 {
        let top = base - 3 - h + tier * h / 4;
        let rows = h / 2;
        for r in 0..rows {
            let half = (r as f32 * 0.55) as i32 + 1;
            let y = top + r;
            for x in cx - half..=cx + half {
                let col = if x < cx { shade(c, 1.15) } else { c };
                cv.set(x, y, col);
            }
            if snow && r < 2 {
                cv.set(cx - half + 1, y, rgb(240, 246, 255));
                cv.set(cx, y, rgb(250, 252, 255));
            }
        }
        if snow {
            let y = top + rows - 1;
            let half = (rows as f32 * 0.55) as i32;
            for x in cx - half..=cx {
                cv.set(x, y, rgb(232, 240, 252));
            }
        }
    }
}

fn dead_tree(cv: &mut Canvas, cx: i32, base: i32, h: i32, c: Color) {
    cv.rect(cx - 1, base - h, 3, h, c);
    cv.line(cx, base - h + 4, cx - 6, base - h - 2, c);
    cv.line(cx, base - h + 7, cx + 6, base - h + 1, c);
    cv.line(cx - 4, base - h, cx - 6, base - h - 5, shade(c, 1.2));
    cv.set(cx + 2, base - h + 9, rgb(240, 110, 40));
}

fn paint_trees(v: u8) -> Canvas {
    let mut cv = Canvas::new(40, 40);
    let pl = pal();
    match biome() {
        Biome::Snow => {
            pine(&mut cv, 12, 30, 22, pl.trees[0], true);
            pine(&mut cv, 27, 26, 20, pl.trees[1], true);
            pine(&mut cv, 20, 38, 18, pl.trees[2], true);
            cv.outline(rgb(20, 40, 44));
            return cv;
        }
        Biome::Ash => {
            dead_tree(&mut cv, 12, 34, 20, pl.trees[0]);
            dead_tree(&mut cv, 28, 30, 18, pl.trees[1]);
            dead_tree(&mut cv, 21, 39, 14, pl.trees[2]);
            cv.outline(rgb(30, 26, 28));
            return cv;
        }
        Biome::Desert => {
            // Dry scrub and a palm
            cv.rect(26, 12, 3, 24, rgb(150, 110, 60));
            for k in 0..5 {
                let a = k as f32 * 1.25 - 2.5;
                for d in 0..9 {
                    cv.set(27 + (a.cos() * d as f32) as i32, 12 + (a.sin() * d as f32 * 0.6 + d as f32 * 0.2) as i32, if d < 2 { pl.trees[1] } else { pl.trees[0] });
                }
            }
            tree(&mut cv, 11.0, 28.0, 6.0, pl.trees[2]);
            tree(&mut cv, 19.0, 34.0, 4.5, pl.trees[1]);
            cv.outline(rgb(70, 60, 30));
            return cv;
        }
        _ => {}
    }
    let g = pl.trees[(v % 3) as usize];
    let spots: [(f32, f32, f32); 4] = match v % 4 {
        0 => [(12.0, 13.0, 9.0), (28.0, 15.0, 9.5), (19.0, 27.0, 10.0), (32.0, 29.0, 7.0)],
        1 => [(14.0, 12.0, 10.5), (29.0, 20.0, 9.0), (13.0, 29.0, 8.5), (27.0, 32.0, 6.5)],
        2 => [(20.0, 11.0, 9.5), (10.0, 24.0, 9.0), (30.0, 25.0, 9.5), (20.0, 32.0, 7.0)],
        _ => [(11.0, 16.0, 8.5), (26.0, 11.0, 9.0), (25.0, 27.0, 10.5), (9.0, 31.0, 6.0)],
    };
    for (i, (x, y, r)) in spots.iter().enumerate() {
        // trunk
        cv.rect(*x as i32 - 1, (*y + r * 0.6) as i32, 3, 4, rgb(96, 62, 38));
        tree(&mut cv, *x, *y, *r, shade(g, 0.94 + i as f32 * 0.04));
    }
    cv.outline(shade(g, 0.35));
    cv
}

fn smooth_noise(x: f32, y: f32, k: i32) -> f32 {
    let (x0, y0) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let s = |a: f32| a * a * (3.0 - 2.0 * a);
    let v = |xx: i32, yy: i32| (hash(xx, yy, k) % 1000) as f32 / 1000.0;
    let top = v(x0, y0) + (v(x0 + 1, y0) - v(x0, y0)) * s(fx);
    let bot = v(x0, y0 + 1) + (v(x0 + 1, y0 + 1) - v(x0, y0 + 1)) * s(fx);
    top + (bot - top) * s(fy)
}

fn is_wet(t: Terrain) -> bool {
    matches!(t, Terrain::Water | Terrain::Bridge)
}

fn is_outdoor(t: Terrain) -> bool {
    matches!(t, Terrain::Plains | Terrain::Forest | Terrain::Mountain | Terrain::Village | Terrain::Fort)
}

/// Draws a whole map region with depth: ground tiles, meadow shading, shorelines,
/// then forests and mountains as overlapping sprites (back to front).
/// `at(x, y)` gives the terrain (None outside the map), `rect(x, y)` the screen rect,
/// `alt(x, y)` whether a village/chest there is used up.
pub fn draw_terrain_map(
    cols: i32,
    rows: i32,
    view: (i32, i32, i32, i32),
    at: impl Fn(i32, i32) -> Terrain,
    rect: impl Fn(i32, i32) -> Rect,
    alt: impl Fn(i32, i32) -> bool,
    time: f32,
) {
    let (x0, y0, x1, y1) = view;
    let get = |x: i32, y: i32| if x >= 0 && y >= 0 && x < cols && y < rows { Some(at(x, y)) } else { None };
    // 1. Ground
    for y in y0..=y1 {
        for x in x0..=x1 {
            let t = at(x, y);
            let r = rect(x, y);
            // Hand-made villages and forts stand on the hand-made grass.
            let on_grass = matches!(t, Terrain::Village | Terrain::Fort) && art_tile(if t == Terrain::Fort { "fort" } else { "village" }).is_some();
            let ground = if matches!(t, Terrain::Forest | Terrain::Mountain) || on_grass { Terrain::Plains } else { t };
            // A bridge runs between the land on either side: turn it when the land is above and below.
            let wet = |dx: i32, dy: i32| get(x + dx, y + dy).is_none_or(is_wet);
            if t == Terrain::Bridge && wet(-1, 0) && wet(1, 0) && !(wet(0, -1) && wet(0, 1)) {
                if let (Some(w), Some(b)) = (art_tile(&format!("water_{}", ((time * 3.0) as i32).rem_euclid(8))), art_tile("bridge")) {
                    blit(&w, r.x, r.y, r.w, r.h, false, 1.0);
                    draw_texture_ex(&b, r.x.round(), r.y.round(), WHITE, DrawTextureParams { dest_size: Some(vec2(r.w.round(), r.h.round())), rotation: std::f32::consts::FRAC_PI_2, ..Default::default() });
                    continue;
                }
            }
            draw_terrain(ground, r.x, r.y, r.w, x, y, time, alt(x, y));
            // Battlements along the top edge of a castle wall.
            if t == Terrain::Wall && !matches!(get(x, y - 1), Some(Terrain::Wall | Terrain::Door | Terrain::Gate)) {
                if let (Some(top), Some(floor)) = (super::sprites::tile("castle_wall_top"), super::sprites::tile("castle_floor")) {
                    blit(&floor, r.x, r.y, r.w, r.h, false, 1.0);
                    blit(&top, r.x, r.y, r.w, r.h, false, 1.0);
                }
            }
        }
    }
    // 2. Ground shading: soft light/dark patches spanning several tiles, in the region's colours.
    let g = pal().grass;
    let (lit, dim) = match biome() {
        Biome::Snow => (Color::new(1.0, 1.0, 1.0, 1.0), Color::new(0.55, 0.64, 0.8, 1.0)),
        Biome::Ash => (Color::new(0.62, 0.5, 0.46, 1.0), Color::new(0.16, 0.13, 0.14, 1.0)),
        Biome::Desert => (Color::new(1.0, 0.9, 0.66, 1.0), Color::new(0.66, 0.5, 0.3, 1.0)),
        _ => (Color::new((g.r * 1.35).min(1.0), (g.g * 1.2).min(1.0), (g.b * 0.9).min(1.0), 1.0), Color::new(g.r * 0.45, g.g * 0.6, g.b * 0.5, 1.0)),
    };
    const SUB: i32 = 8;
    for y in y0..=y1 {
        for x in x0..=x1 {
            if !is_outdoor(at(x, y)) {
                continue;
            }
            let r = rect(x, y);
            let q = r.w / SUB as f32;
            for sy in 0..SUB {
                for sx in 0..SUB {
                    let wx = x as f32 + (sx as f32 + 0.5) / SUB as f32;
                    let wy = y as f32 + (sy as f32 + 0.5) / SUB as f32;
                    let n = smooth_noise(wx / 3.4, wy / 3.4, 5) * 0.75 + smooth_noise(wx / 1.4, wy / 1.4, 9) * 0.25;
                    let (c, a) = if n > 0.6 {
                        (lit, ((n - 0.6) * 0.75).min(0.2))
                    } else if n < 0.36 {
                        (dim, ((0.36 - n) * 0.7).min(0.17))
                    } else {
                        continue;
                    };
                    let x0p = (r.x + sx as f32 * q).floor();
                    let y0p = (r.y + sy as f32 * q).floor();
                    let x1p = (r.x + (sx + 1) as f32 * q).floor();
                    let y1p = (r.y + (sy + 1) as f32 * q).floor();
                    draw_rectangle(x0p, y0p, x1p - x0p, y1p - y0p, Color::new(c.r, c.g, c.b, a));
                }
            }
        }
    }
    // 3. Shorelines on water tiles bordering land.
    for y in y0..=y1 {
        for x in x0..=x1 {
            if at(x, y) != Terrain::Water {
                continue;
            }
            let r = rect(x, y);
            let b = (r.w * 0.12).max(2.0);
            let line = (r.w * 0.03).max(1.0);
            let sand = Color::new(0.84, 0.78, 0.56, 1.0);
            let edge = Color::new(0.16, 0.2, 0.34, 1.0);
            let foam = Color::new(0.78, 0.9, 1.0, 0.85);
            let land = |dx: i32, dy: i32| get(x + dx, y + dy).is_some_and(|t| !is_wet(t));
            let sides = [(0, -1), (1, 0), (0, 1), (-1, 0)];
            for (dx, dy) in sides {
                if !land(dx, dy) {
                    continue;
                }
                let (sx, sy, sw, sh) = match (dx, dy) {
                    (0, -1) => (r.x, r.y, r.w, b),
                    (1, 0) => (r.x + r.w - b, r.y, b, r.h),
                    (0, 1) => (r.x, r.y + r.h - b, r.w, b),
                    _ => (r.x, r.y, b, r.h),
                };
                draw_rectangle(sx, sy, sw, sh, sand);
                let (fx, fy, fw, fh) = match (dx, dy) {
                    (0, -1) => (r.x, r.y + b, r.w, line),
                    (1, 0) => (r.x + r.w - b - line, r.y, line, r.h),
                    (0, 1) => (r.x, r.y + r.h - b - line, r.w, line),
                    _ => (r.x + b, r.y, line, r.h),
                };
                draw_rectangle(fx, fy, fw, fh, edge);
                let wave = ((time * 2.0 + (x + y) as f32 * 0.7).sin() * 0.5 + 0.5) * b * 0.4;
                let (ox, oy) = match (dx, dy) {
                    (0, -1) => (0.0, b + line + wave),
                    (1, 0) => (-(b + line * 2.0 + wave), 0.0),
                    (0, 1) => (0.0, -(b + line * 2.0 + wave)),
                    _ => (b + line + wave, 0.0),
                };
                if dy != 0 {
                    draw_rectangle(r.x, (if dy < 0 { r.y } else { r.y + r.h }) + oy, r.w, line, foam);
                } else {
                    draw_rectangle((if dx < 0 { r.x } else { r.x + r.w }) + ox, r.y, line, r.h, foam);
                }
                let _ = (ox, oy);
            }
            // Inner corners: land only diagonally.
            for (dx, dy) in [(1, -1), (1, 1), (-1, 1), (-1, -1)] {
                if land(dx, dy) && !land(dx, 0) && !land(0, dy) {
                    let cx = if dx > 0 { r.x + r.w - b } else { r.x };
                    let cy = if dy > 0 { r.y + r.h - b } else { r.y };
                    draw_rectangle(cx, cy, b, b, sand);
                }
            }
        }
    }
    // 3b. Settlements and castles: roads, village squares, fences, carpets, banners.
    draw_settlements(cols, rows, view, &at, &rect, time);
    // 4. Forests and mountains, back to front so lower rows overlap upper ones.
    for y in (y0 - 1).max(0)..=(y1 + 1).min(rows - 1) {
        for x in (x0 - 1).max(0)..=(x1 + 1).min(cols - 1) {
            let t = at(x, y);
            let v = (hash(x, y, 1) % 4) as u8;
            let r = rect(x, y);
            match t {
                Terrain::Forest => {
                    // Up to three tree designs per region, picked by position.
                    let pick = ["forest", "forest_b", "forest_c"][(hash(x, y, 11) % 3) as usize];
                    if let Some(tex) = art_tile(pick).or_else(|| art_tile("forest")) {
                        // Hand-made trees: a little taller than the tile, mirrored on some tiles for variety.
                        let s = r.w * 1.15;
                        let hgt = s * tex.height() / tex.width();
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - hgt + r.h * 0.04, s, hgt, v % 2 == 1, 1.0);
                    } else {
                        let tex = cached(Key::Tile(200, v, 0, biome() as u8), || paint_trees(v).texture(false));
                        let s = r.w * 1.25;
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - s + r.h * 0.06, s, s, false, 1.0);
                    }
                }
                Terrain::Village if HOUSE_SPRITES => {
                    let used = alt(x, y);
                    if let Some(tex) = village_art(x, y, used) {
                        // Feet of the cottage on the tile's lower edge, a little wider than the tile.
                        let s = r.w * 1.1;
                        let hgt = s * tex.height() / tex.width();
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - hgt + r.h * 0.02, s, hgt, false, 1.0);
                    } else {
                        let tex = cached(Key::Tile(202, v, used as u8, biome() as u8), || paint_house(v, used).texture(false));
                        let s = r.w * 1.25;
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - s + r.h * 0.02, s, s, false, 1.0);
                    }
                }
                Terrain::Fort => {
                    if let Some(tex) = art_tile("fort") {
                        let s = r.w * 1.05;
                        let hgt = s * tex.height() / tex.width();
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - hgt + r.h * 0.03, s, hgt, false, 1.0);
                    }
                }
                Terrain::Mountain => {
                    if let Some(tex) = art_tile("mountain") {
                        let s = r.w * 1.3;
                        let hgt = s * tex.height() / tex.width();
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - hgt + r.h * 0.08, s, hgt, v % 2 == 1, 1.0);
                    } else {
                        let tex = cached(Key::Tile(201, v, 0, biome() as u8), || paint_mountain(v).texture(false));
                        let s = r.w * 1.5;
                        blit(&tex, r.x - (s - r.w) / 2.0, r.y + r.h - s + r.h * 0.1, s, s, false, 1.0);
                    }
                }
                _ => {}
            }
        }
    }
}

// ----------------------------------------------------------------- units

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Hair {
    Short,
    Long,
    Bearded,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UnitLook {
    pub class: Class,
    pub team: Team,
    pub weapon: WeaponKind,
    pub boss: bool,
    /// Icy palette for the Pale Sovereign's army.
    pub pale: bool,
    pub hair: u8,
    pub skin: u8,
    pub style: Hair,
    /// Hand-made sprite sheet (see `sprites`), used instead of the painted sprite.
    pub hero: Option<&'static str>,
}

impl UnitLook {
    /// Drawn with a female class sheet (a woman of the story or a female generic soldier).
    pub fn female(&self) -> bool {
        self.hero.is_some_and(|h| h.starts_with("class_") && h.ends_with("_f"))
    }
}

const LONG_HAIR: [&str; 14] = ["Tamsin", "Liese", "Ilse", "Wren", "Maeve", "Rhea", "Seren", "Skye", "Toma", "Ysolde", "Vex", "Nadira", "Khadra", "Sandmaw"];
const BEARDS: [&str; 11] = ["Malek", "Varga", "Grell", "Thorne", "Aldous", "Toma", "Hrolf", "Hask", "Oskar", "Kreth", "Halvard"];

impl UnitLook {
    pub fn plain(class: Class, team: Team, weapon: WeaponKind) -> UnitLook {
        UnitLook { class, team, weapon, boss: false, pale: false, hair: 0, skin: 0, style: Hair::Short, hero: super::sprites::for_class(class) }
    }

    pub fn of(u: &Unit) -> UnitLook {
        let weapon = u.weapon().map(|w| w.kind).or_else(|| u.staff().map(|w| w.kind)).unwrap_or(match u.class.info().kinds.first() {
            Some(k) => *k,
            None => WeaponKind::Sword,
        });
        let h = u.name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
        let style = if BEARDS.contains(&u.name.as_str()) {
            Hair::Bearded
        } else if LONG_HAIR.contains(&u.name.as_str()) {
            Hair::Long
        } else {
            Hair::Short
        };
        // Named heroes match their portraits (assets/portraits); generic soldiers vary by name.
        // Hair: 0 brown, 1 black, 2 blonde, 3 red, 4 silver, 5 navy, 6 green, 7 ice blue, 8 ash, 9 blue.
        // Named characters are listed below; everyone else is a generic soldier.
        let mut generic = false;
        let (hair, skin) = match u.name.as_str() {
            "Kael" => (0, 1),
            "Brenna" => (3, 0),
            "Tamsin" => (2, 0),
            "Orrin" => (0, 0),
            "Liese" => (2, 0),
            "Holt" => (3, 0),
            "Dain" => (0, 1),
            "Sera" => (0, 0),
            "Garrett" => (2, 0),
            "Pip" => (0, 1),
            "Ilse" => (6, 0),
            "Wren" => (0, 0),
            "Maeve" => (3, 0),
            "Skye" => (7, 1),
            "Aldous" => (4, 0),
            "Bram" => (4, 0),
            "Corvin" => (8, 0),
            "Rhea" => (2, 0),
            "Toma" => (0, 1),
            "Seren" => (4, 0),
            "Nadira" => (0, 2),
            "Leofric" => (8, 1),
            "Halvard" => (0, 1),
            "Captain Marta" => (4, 0),
            "Khadra" => (1, 2),
            "Varga" => (8, 1),
            "Grell" => (3, 0),
            "Hask" => (1, 1),
            "Oskar" => (0, 1),
            "Vorn" => (1, 0),
            "Draven" => (8, 0),
            "Sken" => (0, 0),
            "Thorne" => (1, 2),
            "Vex" => (2, 0),
            "Corva" => (5, 0),
            "Kreth" => (1, 1),
            "Sandmaw" => (1, 2),
            "Malek" => (4, 1),
            "Grimhal" => (0, 1),
            "Captain Hrolf" => (3, 1),
            "Ushar" => (8, 1),
            "Ysolde" => (4, 0),
            "Morvaine" => (1, 0),
            "Vaelith" => (4, 0),
            _ => {
                generic = true;
                ((h % 6) as u8, ((h >> 4) % 4) as u8)
            }
        };
        let pale = u.name.starts_with("Pale") || u.name == "Vaelith" || u.name == "Ysolde";
        // Generic soldiers sharing a hero's name (none today) would not borrow the sheet:
        // only player-side heroes use hand-made art.
        let hero = if u.team != Team::Enemy { super::sprites::has(&u.name) } else { None }.or_else(|| super::sprites::for_unit(u.class, &u.name));
        // About one generic soldier in three is a woman, where the class has a female sheet.
        let hero = if generic && u.look % 3 == 1 { super::sprites::female_for_class(u.class).or(hero) } else { hero };
        // Korrath in dragon form.
        let hero = if u.dragon_turns > 0 && u.class.is_legend() { Some("hero_korrath_dragon") } else { hero };
        UnitLook { class: u.class, team: u.team, weapon, boss: u.is_boss, pale, hair, skin, style, hero }
    }
}

pub fn team_colors(team: Team, boss: bool) -> (Color, Color) {
    match (team, boss) {
        (Team::Player, _) => (rgb(64, 116, 222), rgb(32, 58, 140)),
        (Team::Enemy, false) => (rgb(204, 60, 50), rgb(120, 30, 30)),
        (Team::Enemy, true) => (rgb(150, 52, 140), rgb(84, 24, 80)),
        (Team::Ally, _) => (rgb(58, 156, 74), rgb(28, 84, 40)),
    }
}

fn palette(l: &UnitLook) -> Color {
    if l.team == Team::Player {
        rgb(62, 112, 222)
    } else if l.team == Team::Ally {
        rgb(52, 150, 70)
    } else if l.class == Class::Sorcerer {
        rgb(70, 40, 96)
    } else if l.pale {
        rgb(150, 170, 200)
    } else if l.boss {
        rgb(148, 50, 140)
    } else {
        rgb(204, 56, 48)
    }
}

const SKINS: [(u8, u8, u8); 4] = [(250, 212, 172), (236, 184, 140), (196, 140, 98), (140, 94, 64)];
const HAIRS: [(u8, u8, u8); 10] = [
    (120, 70, 36),
    (44, 36, 40),
    (232, 200, 110),
    (196, 76, 40),
    (210, 214, 224),
    (60, 70, 120),
    (60, 128, 84),
    (150, 206, 232),
    (150, 140, 132),
    (70, 112, 206),
];

fn skin_of(l: &UnitLook) -> Color {
    if l.pale {
        return rgb(212, 222, 236);
    }
    let (r, g, b) = SKINS[l.skin as usize % 4];
    rgb(r, g, b)
}

fn hair_of(l: &UnitLook) -> Color {
    let (r, g, b) = HAIRS[l.hair as usize % HAIRS.len()];
    rgb(r, g, b)
}

/// Paints a 32x32 map sprite facing right (3/4 view). `up` lifts the upper body one pixel (idle bob).
fn paint_unit(l: &UnitLook, up: bool) -> Canvas {
    let mut cv = Canvas::new(32, 32);
    let sorcerer = l.class == Class::Sorcerer;
    let class = if sorcerer { Class::Mage } else { l.class.base_look() };
    let promoted = l.class.is_promoted();
    if matches!(class, Class::Cavalier | Class::PegasusKnight) {
        return paint_rider(l, class, promoted, up);
    }
    let b = if up { -1 } else { 0 };
    let main = palette(l);
    let (main_l, main_d) = (shade(main, 1.28), shade(main, 0.66));
    let skin = skin_of(l);
    let skin_d = shade(skin, 0.8);
    let hair = hair_of(l);
    let (hair_l, hair_d) = (shade(hair, 1.3), shade(hair, 0.68));
    let metal = if l.pale { rgb(186, 200, 222) } else { rgb(204, 210, 224) };
    let (metal_l, metal_d) = (shade(metal, 1.15), shade(metal, 0.66));
    let gold = rgb(232, 190, 76);
    let gold_d = rgb(170, 122, 40);
    let leather = rgb(132, 86, 52);
    let leather_d = rgb(86, 54, 34);
    let white = rgb(240, 238, 230);
    let white_d = rgb(186, 186, 200);
    let ink = rgb(22, 16, 26);

    let robed = matches!(class, Class::Mage | Class::Cleric);
    let armored = class == Class::Knight;
    let heavy = armored || matches!(l.class, Class::General | Class::Warlord);
    let bare = matches!(class, Class::Brigand | Class::Fighter);
    let plated_chest = armored || matches!(class, Class::Soldier | Class::Lancer) || matches!(l.class, Class::General | Class::Halberdier);
    let caped = class == Class::Lord || promoted || l.boss;

    // Row-filled shape helper: (y, x_from, x_to) with left highlight / right shadow.
    let band = |cv: &mut Canvas, y: i32, x0: i32, x1: i32, base: Color, lit: Color, dark: Color| {
        for x in x0..=x1 {
            let c = if x <= x0 { lit } else if x >= x1 - 1 { dark } else { base };
            cv.set(x, y, c);
        }
    };

    // ---- behind the body: long hair, cape
    if l.style == Hair::Long && !armored {
        for y in 7..19 {
            let w = if y < 16 { 5 } else { 4 };
            band(&mut cv, y + b, 10, 10 + w, hair_d, hair, hair_d);
        }
    }
    if caped {
        let cape = if l.team == Team::Player { shade(main, 0.78) } else { main_d };
        for y in 14..29 {
            let spread = (y - 14) / 3;
            band(&mut cv, y + b.min(0) * (y < 22) as i32, 9 - spread, 21, cape, shade(cape, 1.2), shade(cape, 0.75));
        }
        if promoted {
            cv.rect(5, 28, 15, 1, gold);
        }
    }

    // ---- legs and feet (not bobbing)
    if robed {
        let robe = if class == Class::Cleric { white } else { main };
        let (rl, rd) = if class == Class::Cleric { (rgb(255, 255, 250), white_d) } else { (main_l, main_d) };
        for (k, y) in (21..30).enumerate() {
            let half = 6 + (k as i32) / 2;
            band(&mut cv, y, 16 - half, 16 + half - 1, robe, rl, rd);
        }
        let trim = if class == Class::Cleric { main } else { gold };
        cv.rect(10, 29, 12, 1, trim);
        cv.rect(16, 21, 1, 8, shade(trim, 0.9));
        cv.rect(12, 30, 3, 1, leather_d);
        cv.rect(18, 30, 3, 1, leather_d);
    } else {
        let (leg, leg_l, leg_d) = if heavy { (metal, metal_l, metal_d) } else if bare { (main_d, main, shade(main_d, 0.75)) } else { (shade(main_d, 0.9), main_d, shade(main_d, 0.7)) };
        for y in 22..27 {
            band(&mut cv, y, 12, 15, leg, leg_l, leg_d);
            band(&mut cv, y, 17, 20, leg, leg_l, leg_d);
        }
        // boots (toes forward to the right)
        let (boot, boot_d) = if heavy { (metal_d, shade(metal_d, 0.7)) } else { (leather, leather_d) };
        for (x0, x1) in [(11, 16), (17, 22)] {
            cv.rect(x0, 27, x1 - x0, 2, boot);
            cv.rect(x0 + 1, 29, x1 - x0, 1, boot_d);
            cv.set(x0 + 1, 27, shade(boot, 1.25));
        }
    }

    // ---- back arm (left, in shadow)
    let sleeve = if bare { skin } else if heavy { metal } else if robed && class == Class::Cleric { white } else { main };
    for y in 15..21 {
        band(&mut cv, y + b, 7, 9, shade(sleeve, 0.78), shade(sleeve, 0.9), shade(sleeve, 0.62));
    }
    cv.rect(7, 21 + b, 3, 2, skin_d);

    // ---- torso: shoulders taper to the waist
    let rows: [(i32, i32); 9] = [(10, 22), (9, 23), (9, 23), (10, 22), (10, 22), (11, 21), (11, 21), (11, 21), (11, 21)];
    let (body, body_l, body_d) = if bare {
        (skin, shade(skin, 1.12), skin_d)
    } else if robed && class == Class::Cleric {
        (white, rgb(255, 255, 250), white_d)
    } else {
        (main, main_l, main_d)
    };
    for (k, (x0, x1)) in rows.iter().enumerate() {
        band(&mut cv, 13 + k as i32 + b, *x0, *x1, body, body_l, body_d);
    }
    if plated_chest {
        // breastplate with team-coloured tabard down the middle
        for (k, (x0, x1)) in rows.iter().take(6).enumerate() {
            band(&mut cv, 13 + k as i32 + b, x0 + 1, x1 - 1, metal, metal_l, metal_d);
        }
        cv.rect(14, 15 + b, 4, 8, main);
        cv.rect(14, 15 + b, 1, 8, main_l);
        cv.rect(12, 14 + b, 2, 2, metal_l);
    }
    match class {
        Class::Mercenary | Class::Archer => {
            // leather vest + strap
            for k in 1..8 {
                cv.set(11 + k, 13 + k + b, leather);
                cv.set(12 + k, 13 + k + b, leather_d);
            }
        }
        Class::Thief => {
            for (k, (x0, x1)) in rows.iter().enumerate() {
                band(&mut cv, 13 + k as i32 + b, *x0, *x1, shade(leather, 0.75), leather, leather_d);
            }
            cv.rect(10, 13 + b, 13, 2, main_d); // scarf
            cv.rect(9, 14 + b, 2, 4, main_d);
        }
        Class::Brigand | Class::Fighter => {
            // diagonal strap and fur
            for k in 0..9 {
                cv.set(10 + k, 13 + k + b, leather_d);
                cv.set(11 + k, 13 + k + b, leather);
            }
            cv.rect(10, 13 + b, 4, 2, if class == Class::Brigand { rgb(120, 96, 70) } else { rgb(170, 150, 110) });
            cv.set(15, 17 + b, skin_d);
            cv.set(18, 17 + b, skin_d);
        }
        Class::Mage => {
            cv.rect(15, 13 + b, 2, 9, gold);
            cv.rect(13, 13 + b, 6, 1, gold);
        }
        Class::Cleric => {
            cv.rect(15, 14 + b, 2, 8, main);
            cv.rect(13, 16 + b, 6, 2, main);
        }
        Class::Lord => {
            cv.rect(13, 13 + b, 7, 1, gold);
            cv.rect(16, 14 + b, 1, 7, gold_d);
        }
        _ => {}
    }
    if !robed {
        cv.rect(11, 21 + b, 11, 1, leather_d);
        cv.rect(15, 21 + b, 2, 1, gold);
    }
    if heavy || l.class == Class::Warlord || l.boss {
        let pad = if l.class == Class::Warlord || (l.boss && !robed) { gold } else { metal };
        cv.ball(10.0, 14.5 + b as f32, 3.2, pad);
        cv.ball(22.0, 14.5 + b as f32, 3.2, pad);
    } else if promoted && !robed {
        cv.rect(9, 13 + b, 3, 2, gold);
        cv.rect(21, 13 + b, 3, 2, gold);
    }

    // ---- head (round, 3/4 view facing right)
    cv.rect(15, 12 + b, 3, 2, skin_d); // neck
    for (y, x0, x1) in [(4, 14, 19), (5, 13, 20), (6, 12, 21), (7, 12, 21), (8, 12, 21), (9, 12, 21), (10, 13, 21), (11, 14, 20)] {
        for x in x0..=x1 {
            cv.set(x, y + b, if x <= x0 + 1 { skin_d } else { skin });
        }
    }
    cv.set(21, 9 + b, skin_d);
    cv.set(13, 8 + b, skin_d); // ear
    cv.set(13, 9 + b, shade(skin_d, 0.85));
    // eyes with a glint
    for ex in [17, 20] {
        cv.set(ex, 7 + b, ink);
        cv.set(ex, 8 + b, ink);
        cv.set(ex, 7 + b, rgb(30, 30, 60));
    }
    cv.set(17, 7 + b, rgb(250, 250, 255));
    cv.set(20, 7 + b, rgb(250, 250, 255));
    cv.set(19, 10 + b, shade(skin, 0.7)); // mouth
    cv.set(21, 8 + b, shade(skin, 0.9));
    if l.style == Hair::Bearded {
        for (y, x0, x1) in [(9, 15, 21), (10, 14, 21), (11, 14, 20), (12, 15, 19)] {
            band(&mut cv, y + b, x0, x1, hair, hair_l, hair_d);
        }
        cv.set(19, 10 + b, hair_d);
    }

    // ---- hair or headgear
    let helm = metal;
    let hair_cap = |cv: &mut Canvas| {
        for (y, x0, x1) in [(1, 14, 19), (2, 12, 21), (3, 11, 22), (4, 11, 22), (5, 11, 21)] {
            band(cv, y + b, x0, x1, hair, hair_l, hair_d);
        }
        // bangs: jagged fringe over the forehead
        for (x, len) in [(14, 2), (15, 3), (16, 2), (17, 1), (18, 2), (19, 1), (20, 2), (21, 1)] {
            for d in 0..len {
                cv.set(x, 6 + d + b, if d == len - 1 { hair_d } else { hair });
            }
        }
        // sideburn / back of head
        cv.rect(11, 6 + b, 2, 5, hair);
        cv.rect(11, 6 + b, 1, 5, hair_d);
        cv.rect(14, 2 + b, 4, 1, hair_l);
        cv.set(13, 3 + b, hair_l);
    };
    match class {
        Class::Lancer | Class::Soldier => {
            for (y, x0, x1) in [(1, 14, 19), (2, 12, 21), (3, 11, 22), (4, 11, 22), (5, 10, 23)] {
                band(&mut cv, y + b, x0, x1, helm, metal_l, metal_d);
            }
            cv.rect(10, 6 + b, 2, 4, metal_d); // neck guard
            cv.rect(15, b - 1, 3, 2, main); // plume
            cv.set(14, b, main_l);
            cv.rect(13, 3 + b, 4, 1, metal_l);
        }
        Class::Knight => {
            for (y, x0, x1) in [(1, 14, 19), (2, 12, 21), (3, 11, 22), (4, 11, 22), (5, 11, 22), (6, 11, 22), (7, 11, 22), (8, 11, 22), (9, 11, 22), (10, 12, 21), (11, 13, 20)] {
                band(&mut cv, y + b, x0, x1, helm, metal_l, metal_d);
            }
            cv.rect(15, 7 + b, 7, 1, ink); // visor slit
            cv.rect(16, 9 + b, 1, 2, metal_d);
            cv.rect(18, 9 + b, 1, 2, metal_d);
            cv.rect(15, b - 2, 2, 4, if promoted { gold } else { main });
            cv.rect(13, b - 1, 2, 3, if promoted { gold_d } else { main_d });
        }
        Class::Archer => {
            hair_cap(&mut cv);
            let hood = if l.team == Team::Player { rgb(68, 128, 78) } else { main_d };
            for (y, x0, x1) in [(1, 13, 19), (2, 11, 21), (3, 10, 22), (4, 10, 22)] {
                band(&mut cv, y + b, x0, x1, hood, shade(hood, 1.25), shade(hood, 0.7));
            }
            cv.rect(9, 5 + b, 3, 9, hood);
            cv.rect(9, 5 + b, 1, 9, shade(hood, 0.7));
            cv.line(14, 1 + b, 10, b - 3, white); // feather
            cv.set(10, b - 3, rgb(200, 60, 60));
        }
        Class::Mage => {
            let hat = if sorcerer { rgb(44, 22, 60) } else { main };
            cv.rect(11, 6 + b, 2, 4, hair);
            cv.rect(8, 4 + b, 17, 2, shade(hat, 0.78));
            cv.rect(8, 4 + b, 17, 1, shade(hat, 1.1));
            for k in 0..7 {
                band(&mut cv, 3 - k + b, 12 + k / 2, 20 - k, hat, shade(hat, 1.25), shade(hat, 0.7));
            }
            cv.rect(19, b - 4, 3, 1, hat);
            cv.set(22, b - 3, hat);
            cv.rect(12, 3 + b, 8, 1, if sorcerer { rgb(200, 60, 200) } else { gold });
            if sorcerer {
                cv.set(17, 7 + b, rgb(255, 70, 70));
                cv.set(20, 7 + b, rgb(255, 70, 70));
            }
        }
        Class::Cleric => {
            for (y, x0, x1) in [(1, 14, 19), (2, 12, 21), (3, 11, 22), (4, 11, 21), (5, 11, 13)] {
                band(&mut cv, y + b, x0, x1, white, rgb(255, 255, 250), white_d);
            }
            cv.rect(10, 5 + b, 3, 10, white);
            cv.rect(10, 5 + b, 1, 10, white_d);
            cv.rect(14, 5 + b, 7, 1, hair);
            if l.class == Class::Bishop {
                for k in 0..5 {
                    band(&mut cv, 1 - k + b, 13 + k / 2, 19 - k / 2, white, rgb(255, 255, 250), white_d);
                }
                cv.rect(16, b - 4, 1, 5, gold);
                cv.rect(15, b - 2, 3, 1, gold);
            } else {
                cv.rect(12, 3 + b, 10, 1, main);
            }
        }
        Class::Thief => {
            let hood = shade(main, 0.5);
            for (y, x0, x1) in [(1, 13, 19), (2, 11, 21), (3, 10, 22), (4, 10, 22), (5, 10, 13)] {
                band(&mut cv, y + b, x0, x1, hood, shade(hood, 1.3), shade(hood, 0.7));
            }
            cv.rect(10, 5 + b, 3, 8, hood);
            cv.rect(15, 9 + b, 7, 3, shade(main, 0.42)); // face mask
            cv.rect(14, 5 + b, 7, 1, hair);
        }
        Class::Brigand | Class::Fighter => {
            hair_cap(&mut cv);
            let bandana = if class == Class::Brigand { main } else { rgb(214, 200, 160) };
            cv.rect(11, 4 + b, 12, 2, bandana);
            cv.rect(11, 4 + b, 12, 1, shade(bandana, 1.25));
            cv.rect(8, 5 + b, 3, 1, bandana); // knot tails
            cv.rect(7, 6 + b, 3, 1, shade(bandana, 0.7));
        }
        _ => {
            if l.class == Class::Warlord {
                for (y, x0, x1) in [(1, 14, 19), (2, 12, 21), (3, 11, 22), (4, 11, 22), (5, 11, 22)] {
                    band(&mut cv, y + b, x0, x1, rgb(76, 70, 86), rgb(110, 104, 120), rgb(50, 46, 58));
                }
                cv.line(12, 3 + b, 8, b - 2, white);
                cv.line(12, 4 + b, 9, b - 1, white_d);
                cv.line(21, 3 + b, 25, b - 2, white);
                cv.line(21, 4 + b, 24, b - 1, white_d);
                cv.rect(11, 6 + b, 2, 4, hair);
            } else {
                hair_cap(&mut cv);
                if class == Class::Lord {
                    cv.rect(13, 4 + b, 9, 1, gold);
                    cv.set(17, 4 + b, rgb(110, 220, 255));
                    cv.set(16, 3 + b, gold_d);
                }
                if class == Class::Mercenary {
                    cv.rect(11, 5 + b, 11, 1, rgb(226, 214, 190));
                    cv.rect(8, 6 + b, 3, 1, rgb(196, 184, 160));
                }
            }
        }
    }

    // ---- front arm and weapon hand
    for y in 15..20 {
        band(&mut cv, y + b, 21, 23, sleeve, shade(sleeve, 1.15), shade(sleeve, 0.72));
    }
    if heavy {
        cv.rect(21, 19 + b, 3, 1, metal_d);
    }
    cv.rect(22, 20 + b, 3, 2, skin);
    cv.set(24, 21 + b, skin_d);

    // ---- weapon
    let wood = rgb(140, 92, 50);
    let wood_d = rgb(92, 60, 34);
    let steel = rgb(232, 236, 246);
    let steel_d = rgb(150, 160, 182);
    match l.weapon {
        WeaponKind::Sword if class == Class::Thief => {
            cv.rect(25, 13 + b, 2, 8, steel);
            cv.rect(26, 13 + b, 1, 8, steel_d);
            cv.set(25, 12 + b, steel);
            cv.rect(23, 21 + b, 5, 1, gold);
            cv.rect(25, 22 + b, 2, 2, leather);
        }
        WeaponKind::Sword => {
            cv.rect(25, 3 + b, 2, 18, steel);
            cv.rect(26, 3 + b, 1, 18, steel_d);
            cv.set(25, 2 + b, steel);
            cv.rect(25, 5 + b, 1, 12, rgb(255, 255, 255));
            cv.rect(22, 20 + b, 7, 2, gold);
            cv.rect(22, 21 + b, 7, 1, gold_d);
            cv.rect(25, 22 + b, 2, 3, leather);
            cv.set(25, 25 + b, gold);
        }
        WeaponKind::Lance => {
            cv.rect(25, 6 + b, 2, 24, wood);
            cv.rect(26, 6 + b, 1, 24, wood_d);
            for k in 0..6 {
                let half = (k + 1) / 2;
                cv.rect(26 - half, k + b, 1 + half * 2 - 1, 1, if k < 3 { steel } else { steel_d });
            }
            cv.set(25, b.max(0), steel);
            cv.rect(24, 6 + b, 4, 1, gold);
            cv.rect(22, 7 + b, 3, 3, main); // pennant
            cv.set(22, 7 + b, shade(main, 1.25));
        }
        WeaponKind::Axe => {
            cv.rect(25, 5 + b, 2, 22, wood);
            cv.rect(26, 5 + b, 1, 22, wood_d);
            let head = if l.class == Class::Warlord { rgb(176, 176, 198) } else { steel };
            for (k, (x0, x1)) in [(27, 28), (27, 30), (27, 31), (27, 31), (27, 31), (27, 30), (27, 28)].iter().enumerate() {
                for x in *x0..=*x1 {
                    cv.set(x, 4 + k as i32 + b, if x == *x1 { shade(head, 0.7) } else { head });
                }
            }
            cv.rect(23, 6 + b, 2, 3, shade(head, 0.85));
            cv.rect(25, 4 + b, 2, 1, gold_d);
        }
        WeaponKind::Bow => {
            for y in 0..23 {
                let dy = y as f32 - 11.0;
                let x = 29 - (dy * dy / 34.0) as i32;
                cv.rect(x, 2 + y + b, 2, 1, if y % 7 == 0 { gold } else { wood });
            }
            cv.rect(26, 3 + b, 1, 21, rgb(240, 240, 240));
            // quiver behind the shoulder
            cv.rect(8, 9 + b, 2, 7, leather);
            cv.set(8, 8 + b, white);
            cv.set(9, 7 + b, white);
        }
        WeaponKind::Magic => {
            let tome = if sorcerer {
                rgb(64, 22, 86)
            } else if l.team == Team::Player {
                rgb(186, 54, 44)
            } else {
                rgb(86, 42, 126)
            };
            cv.rect(22, 16 + b, 7, 6, tome);
            cv.rect(22, 16 + b, 7, 1, gold);
            cv.rect(22, 21 + b, 7, 1, shade(tome, 0.6));
            cv.rect(23, 17 + b, 5, 4, white);
            cv.rect(25, 17 + b, 1, 4, shade(tome, 0.8));
            let glow = if sorcerer { rgb(186, 100, 255) } else { rgb(255, 206, 96) };
            cv.disc(27.0, 12.0 + b as f32, 2.4, shade(glow, 0.8));
            cv.disc(27.0, 12.0 + b as f32, 1.4, glow);
            cv.set(26, 11 + b, rgb(255, 255, 240));
        }
        WeaponKind::Staff => {
            cv.rect(25, 4 + b, 2, 26, wood);
            cv.rect(26, 4 + b, 1, 26, wood_d);
            cv.disc(26.0, 3.0 + b as f32, 3.0, gold_d);
            cv.disc(26.0, 3.0 + b as f32, 2.0, gold);
            cv.set(26, 3 + b, rgb(130, 220, 255));
            cv.set(25, 2 + b, rgb(255, 255, 255));
        }
        // Legendary heroes always have hand-made sheets; the painted fallback is bare-handed.
        WeaponKind::Fist | WeaponKind::Dragon | WeaponKind::Siege => {}
    }

    cv.outline(rgb(20, 14, 24));
    cv
}

/// Horse or pegasus rider (32x32, facing right).
fn paint_rider(l: &UnitLook, class: Class, promoted: bool, up: bool) -> Canvas {
    let mut cv = Canvas::new(32, 32);
    let main = palette(l);
    let (main_l, main_d) = (shade(main, 1.28), shade(main, 0.66));
    let skin = skin_of(l);
    let hair = hair_of(l);
    let metal = if l.pale { rgb(186, 200, 222) } else { rgb(204, 210, 224) };
    let (metal_l, metal_d) = (shade(metal, 1.15), shade(metal, 0.66));
    let gold = rgb(232, 190, 76);
    let leather = rgb(110, 70, 40);
    let ink = rgb(22, 16, 26);
    let pegasus = class == Class::PegasusKnight;
    let coat = if pegasus { rgb(244, 244, 252) } else if l.pale { rgb(176, 184, 204) } else { rgb(156, 102, 60) };
    let (coat_l, coat_d) = (shade(coat, 1.12), shade(coat, 0.74));
    let mane = if pegasus { rgb(170, 200, 240) } else { rgb(64, 40, 24) };
    let b = if up { -1 } else { 0 };
    let gallop = if up { 1 } else { 0 };
    let band = |cv: &mut Canvas, y: i32, x0: i32, x1: i32, base: Color, lit: Color, dark: Color| {
        for x in x0..=x1 {
            cv.set(x, y, if x <= x0 { lit } else if x >= x1 { dark } else { base });
        }
    };

    // ---- far wing (pegasus), feathered
    if pegasus {
        for k in 0..9 {
            let y = 4 + k + b;
            let x0 = 4 + k / 3;
            let x1 = 15 - k / 2;
            for x in x0..=x1 {
                let feather = (x + k) % 3 == 0;
                cv.set(x, y, if feather { rgb(206, 214, 238) } else { rgb(236, 240, 252) });
            }
        }
        cv.rect(3, 6 + b, 2, 4, rgb(214, 222, 244));
    }
    // ---- tail
    for k in 0..7 {
        cv.set(4 - k / 3, 15 + k, mane);
        cv.set(5 - k / 3, 15 + k, shade(mane, 1.2));
    }
    // ---- far legs (darker)
    for (x, d) in [(9, -gallop), (21, gallop)] {
        cv.rect(x, 23 + d.max(0), 2, 6 - d.abs(), coat_d);
        cv.rect(x, 29, 3, 1, ink);
    }
    // ---- barrel of the body, rounded
    for (y, x0, x1) in [(15, 7, 24), (16, 6, 25), (17, 5, 25), (18, 5, 25), (19, 5, 25), (20, 6, 25), (21, 6, 24), (22, 7, 23), (23, 8, 22)] {
        band(&mut cv, y, x0, x1, coat, coat_l, coat_d);
    }
    cv.rect(8, 15, 14, 1, coat_l);
    cv.rect(9, 23, 12, 1, coat_d);
    // ---- near legs with hooves
    for (x, d) in [(7, gallop), (12, -gallop), (19, -gallop), (23, gallop)] {
        cv.rect(x, 23 + d.min(0), 3, 5 - d.abs(), coat);
        cv.rect(x, 23 + d.min(0), 1, 5 - d.abs(), coat_l);
        cv.rect(x, 28, 3, 1, if pegasus { rgb(230, 220, 180) } else { coat_d });
        cv.rect(x, 29, 3, 1, ink);
    }
    // ---- neck and head (facing right)
    for (y, x0, x1) in [(9, 23, 26), (10, 22, 26), (11, 22, 27), (12, 22, 27), (13, 21, 27), (14, 21, 26)] {
        band(&mut cv, y, x0, x1, coat, coat_l, coat_d);
    }
    for (y, x0, x1) in [(6, 25, 28), (7, 24, 30), (8, 24, 31), (9, 26, 31), (10, 28, 31)] {
        band(&mut cv, y, x0, x1, coat, coat_l, coat_d);
    }
    cv.set(25, 5, coat); // ear
    cv.set(25, 4, coat_d);
    cv.set(28, 7, ink); // eye
    cv.set(31, 9, coat_d); // nostril
    // mane along the neck
    for k in 0..8 {
        cv.set(22 - k / 4, 7 + k, mane);
        cv.set(23 - k / 4, 7 + k, shade(mane, 1.25));
    }
    // ---- tack: bridle, reins, saddle cloth in team colours
    cv.rect(27, 9, 1, 2, leather);
    cv.line(27, 10, 20, 12 + b, leather);
    for (y, x0, x1) in [(14, 11, 19), (15, 10, 20), (16, 10, 20), (17, 11, 19), (18, 11, 19)] {
        band(&mut cv, y, x0, x1, main, main_l, main_d);
    }
    cv.rect(10, 18, 11, 1, gold);
    cv.rect(13, 14, 5, 1, leather);
    // ---- rider: leg, torso, head
    cv.rect(15, 16 + b, 3, 4, if promoted || !pegasus { metal } else { main_d });
    cv.rect(15, 19 + b, 3, 1, leather);
    for (y, x0, x1) in [(8, 13, 18), (9, 12, 19), (10, 12, 19), (11, 12, 19), (12, 13, 18), (13, 13, 18), (14, 13, 18)] {
        let (c, cl, cd) = if pegasus { (main, main_l, main_d) } else { (metal, metal_l, metal_d) };
        band(&mut cv, y + b, x0, x1, c, cl, cd);
    }
    if !pegasus {
        cv.rect(15, 9 + b, 2, 5, main); // tabard stripe
    } else {
        cv.rect(13, 8 + b, 6, 2, metal); // light breastplate
    }
    if promoted {
        cv.rect(11, 8 + b, 2, 7, shade(main, 0.75)); // cape
        cv.rect(12, 8 + b, 7, 1, gold);
    }
    // head
    for (y, x0, x1) in [(2, 14, 17), (3, 13, 18), (4, 13, 18), (5, 13, 18), (6, 14, 18), (7, 15, 17)] {
        for x in x0..=x1 {
            cv.set(x, y + b, if x <= x0 { shade(skin, 0.82) } else { skin });
        }
    }
    cv.set(17, 4 + b, ink);
    cv.set(17, 3 + b, rgb(250, 250, 255));
    if pegasus || l.style == Hair::Long {
        for (y, x0, x1) in [(0, 14, 17), (1, 13, 18), (2, 12, 18)] {
            band(&mut cv, y + b, x0, x1, hair, shade(hair, 1.3), shade(hair, 0.7));
        }
        cv.rect(12, 3 + b, 2, 7, hair); // ponytail / long hair
        cv.rect(11, 8 + b, 2, 3, shade(hair, 0.8));
        cv.set(16, 3 + b, hair);
    } else {
        for (y, x0, x1) in [(0, 14, 17), (1, 13, 18), (2, 12, 19), (3, 12, 13)] {
            band(&mut cv, y + b, x0, x1, metal, metal_l, metal_d);
        }
        cv.rect(15, b - 2, 2, 3, main); // plume
        cv.set(14, b - 1, main_l);
    }
    // arm holding the weapon
    cv.rect(18, 10 + b, 3, 2, if pegasus { main } else { metal });
    cv.rect(20, 11 + b, 2, 2, skin);

    // ---- near wing over the body (pegasus)
    if pegasus {
        for k in 0..7 {
            let y = 10 + k + b;
            for x in 6 + k / 2..=13 - k / 3 {
                cv.set(x, y, if (x + k) % 3 == 0 { rgb(210, 218, 240) } else { rgb(248, 250, 255) });
            }
        }
        cv.rect(5, 12 + b, 2, 3, rgb(226, 232, 250));
    }

    // ---- weapon: couched lance, raised sword or axe
    let wood = rgb(140, 92, 50);
    let steel = rgb(232, 236, 246);
    match l.weapon {
        WeaponKind::Sword => {
            cv.rect(21, 1 + b, 2, 11, steel);
            cv.rect(22, 1 + b, 1, 11, rgb(150, 160, 182));
            cv.rect(19, 11 + b, 6, 1, gold);
        }
        WeaponKind::Axe => {
            cv.rect(21, 3 + b, 2, 10, wood);
            for (k, w) in [2, 4, 4, 4, 2].iter().enumerate() {
                cv.rect(23, 2 + k as i32 + b, *w, 1, steel);
            }
        }
        _ => {
            cv.line(13, 16 + b, 31, 3 + b, wood);
            cv.line(13, 17 + b, 31, 4 + b, shade(wood, 0.75));
            cv.rect(29, 1 + b, 3, 3, steel);
            cv.set(28, 4 + b, gold);
            cv.rect(25, 5 + b, 2, 2, main); // pennant
        }
    }
    cv.outline(rgb(20, 14, 24));
    cv
}

/// Draws a unit sprite in a tile-sized box. `bob` = idle animation frame.
/// Player units face right, enemies face left.
pub fn draw_unit(look: UnitLook, x: f32, y: f32, size: f32, done: bool, alpha: f32, bob: bool) {
    draw_unit_facing(look, x, y, size, done, alpha, bob, look.team == Team::Enemy);
}

/// Like `draw_unit` but with explicit facing (`face_left`).
#[allow(clippy::too_many_arguments)]
pub fn draw_unit_facing(look: UnitLook, x: f32, y: f32, size: f32, done: bool, alpha: f32, bob: bool, face_left: bool) {
    draw_unit_posed(look, x, y, size, done, alpha, bob, face_left, super::sprites::Pose::Idle);
}

/// Like `draw_unit_facing`, with a pose for heroes that have hand-made sprites
/// (painted units ignore it).
#[allow(clippy::too_many_arguments)]
pub fn draw_unit_posed(look: UnitLook, x: f32, y: f32, size: f32, done: bool, alpha: f32, bob: bool, face_left: bool, pose: super::sprites::Pose) {
    if let Some(key) = look.hero {
        // A hero's own sheet shows the base class: once promoted, the hero switches to the
        // promoted class's common sheet (if there is one) or the painted look.
        let key = if look.class.is_promoted() && !key.starts_with("class_") && !key.starts_with("hero_") { super::sprites::for_class(look.class) } else { Some(key) };
        if let Some(key) = key {
            super::sprites::draw(key, look.team, look.weapon, pose, super::clock::now() as f32, x, y, size, face_left, done, alpha);
            return;
        }
    }
    draw_ellipse(x + size * 0.5, y + size * 0.93, size * 0.3, size * 0.07, 0.0, Color::new(0.0, 0.0, 0.0, 0.28 * alpha));
    let tex = cached(Key::Unit(look, bob, done), || paint_unit(&look, bob).texture(done));
    blit(&tex, x, y, size, size, face_left, alpha);
}

// ------------------------------------------------------------- portraits

fn paint_portrait(l: &UnitLook) -> Canvas {
    let mut cv = Canvas::new(48, 48);
    let main = palette(l);
    let skin = skin_of(l);
    let hair = hair_of(l);
    let class = if l.class == Class::Sorcerer { Class::Mage } else { l.class.base_look() };
    let metal = rgb(196, 202, 216);
    let gold = rgb(226, 184, 70);
    let white = rgb(238, 236, 228);
    let ink = rgb(30, 22, 30);

    if l.style == Hair::Long {
        cv.rect(11, 12, 26, 26, shade(hair, 0.8));
    }
    // Shoulders / outfit
    let outfit = match class {
        Class::Cleric => white,
        Class::Knight | Class::Lancer | Class::Soldier => metal,
        Class::Brigand | Class::Fighter => rgb(150, 108, 66),
        _ => main,
    };
    for k in 0..12 {
        let w = 30 + k;
        cv.rect(24 - w / 2, 36 + k, w, 1, outfit);
    }
    cv.rect(4, 40, 40, 8, outfit);
    cv.rect(4, 40, 3, 8, shade(outfit, 1.2));
    cv.rect(40, 40, 4, 8, shade(outfit, 0.75));
    cv.rect(18, 36, 12, 6, shade(outfit, 0.8));
    if class == Class::Lord || l.class.is_promoted() {
        cv.rect(12, 38, 4, 10, gold);
        cv.rect(32, 38, 4, 10, gold);
    }
    // Neck and face
    cv.rect(19, 32, 10, 6, shade(skin, 0.82));
    cv.rect(14, 12, 20, 22, skin);
    cv.rect(15, 33, 18, 2, skin);
    cv.rect(17, 35, 14, 1, shade(skin, 0.9));
    cv.rect(14, 12, 2, 20, shade(skin, 1.06));
    cv.rect(31, 13, 3, 20, shade(skin, 0.86));
    cv.rect(12, 20, 2, 6, shade(skin, 0.9));
    cv.rect(34, 20, 2, 6, shade(skin, 0.82));
    // Eyes and brows
    let iris = if l.pale { rgb(140, 200, 255) } else { rgb(70, 110, 160) };
    for ex in [18, 27] {
        cv.rect(ex, 21, 4, 3, white);
        cv.rect(ex + 1, 21, 2, 3, iris);
        cv.set(ex + 1, 22, ink);
        cv.set(ex + 2, 22, ink);
        cv.rect(ex - 1, 18, 6, 1, shade(hair, 0.7));
        cv.rect(ex, 20, 4, 1, ink);
    }
    if l.class == Class::Sorcerer {
        cv.rect(19, 22, 2, 1, rgb(255, 70, 70));
        cv.rect(28, 22, 2, 1, rgb(255, 70, 70));
    }
    // Nose and mouth
    cv.rect(24, 24, 1, 4, shade(skin, 0.8));
    cv.rect(23, 28, 3, 1, shade(skin, 0.78));
    cv.rect(21, 30, 7, 1, rgb(160, 80, 80));
    if l.style == Hair::Bearded {
        cv.rect(15, 27, 18, 8, hair);
        cv.rect(17, 34, 14, 3, shade(hair, 0.85));
        cv.rect(21, 30, 7, 1, shade(hair, 0.6));
    }
    // Hair / headgear
    match class {
        Class::Lancer | Class::Soldier | Class::Knight => {
            cv.rect(11, 6, 26, 10, metal);
            cv.rect(11, 6, 26, 2, shade(metal, 1.2));
            cv.rect(11, 14, 4, 14, metal);
            cv.rect(33, 14, 4, 14, shade(metal, 0.8));
            cv.rect(22, 3, 4, 4, main);
        }
        Class::Archer => {
            let hood = if l.team == Team::Player { rgb(70, 130, 80) } else { shade(main, 0.8) };
            cv.rect(10, 6, 28, 10, hood);
            cv.rect(10, 14, 5, 22, hood);
            cv.rect(33, 14, 5, 22, shade(hood, 0.8));
            cv.rect(14, 15, 20, 2, hair);
        }
        Class::Mage => {
            let hat = if l.class == Class::Sorcerer { rgb(40, 20, 56) } else { main };
            cv.rect(6, 13, 36, 3, shade(hat, 0.8));
            for k in 0..11 {
                cv.rect(13 + k, 12 - k, 22 - k * 2, 1, hat);
            }
            cv.rect(15, 16, 18, 2, hair);
            if l.class == Class::Sorcerer {
                for k in 0..5 {
                    cv.rect(13 + k * 5, 6, 2, 7, gold);
                }
            }
        }
        Class::Cleric => {
            cv.rect(10, 7, 28, 9, white);
            cv.rect(10, 14, 5, 22, white);
            cv.rect(33, 14, 5, 22, shade(white, 0.85));
            cv.rect(12, 9, 24, 1, gold);
            cv.rect(15, 15, 18, 2, hair);
        }
        Class::Warlord => {
            cv.rect(11, 6, 26, 9, rgb(70, 66, 80));
            cv.line(11, 9, 5, 0, white);
            cv.line(12, 9, 6, 0, white);
            cv.line(36, 9, 42, 0, white);
            cv.line(35, 9, 41, 0, white);
        }
        _ => {
            cv.rect(12, 7, 24, 7, hair);
            cv.rect(11, 10, 4, 12, hair);
            cv.rect(33, 10, 4, 10, shade(hair, 0.85));
            cv.rect(16, 13, 8, 3, hair);
            cv.rect(26, 13, 6, 2, hair);
            cv.rect(15, 8, 10, 2, shade(hair, 1.25));
            if class == Class::Lord {
                cv.rect(14, 12, 20, 1, gold);
                cv.rect(23, 11, 2, 2, rgb(120, 220, 255));
            }
            if class == Class::Brigand || class == Class::Fighter {
                cv.rect(12, 11, 24, 2, if class == Class::Brigand { main } else { rgb(200, 190, 160) });
            }
        }
    }
    cv.outline(ink);
    cv
}

/// Character portrait for dialogue: a framed face bust.
/// Portrait frame for a named character: hand-made art when available, else painted.
pub fn draw_portrait_of(name: &str, look: Option<UnitLook>, x: f32, y: f32, size: f32) {
    let main = look.map(|l| team_colors(l.team, l.boss).0).unwrap_or(rgb(70, 120, 230));
    if let Some(tex) = super::portraits::get(name) {
        draw_rectangle(x, y, size, size, rgb(54, 60, 96));
        draw_rectangle(x, y + size * 0.55, size, size * 0.45, rgb(44, 48, 80));
        blit(&tex, x + size * 0.03, y + size * 0.03, size * 0.94, size * 0.94, false, 1.0);
        draw_rectangle_lines(x, y, size, size, 3.0, main);
    } else if let Some(tex) = look.and_then(|l| super::portraits::class_face(l.class, l.team, l.female())) {
        // Generic unit: its class's common face in team colours.
        draw_rectangle(x, y, size, size, rgb(54, 60, 96));
        draw_rectangle(x, y + size * 0.55, size, size * 0.45, rgb(44, 48, 80));
        blit(&tex, x + size * 0.03, y + size * 0.03, size * 0.94, size * 0.94, false, 1.0);
        draw_rectangle_lines(x, y, size, size, 3.0, main);
    } else if let Some(l) = look {
        draw_portrait(l, x, y, size);
    }
}

pub fn draw_portrait(look: UnitLook, x: f32, y: f32, size: f32) {
    let (main, _) = team_colors(look.team, look.boss);
    draw_rectangle(x, y, size, size, rgb(54, 60, 96));
    draw_rectangle(x, y + size * 0.55, size, size * 0.45, rgb(44, 48, 80));
    let mut key = look;
    key.weapon = WeaponKind::Sword; // portraits don't depend on the weapon
    let tex = cached(Key::Portrait(key), || paint_portrait(&key).texture(false));
    blit(&tex, x + size * 0.04, y + size * 0.04, size * 0.92, size * 0.92, false, 1.0);
    draw_rectangle_lines(x, y, size, size, 3.0, main);
}

// ------------------------------------------------------------- tavern / arena

/// A tavern interior (the arena's pub): plank floor, timber wall with a doorway,
/// flickering torches, tables with stools, barrels and banners. Fills `r`.
pub fn draw_tavern(r: Rect, time: f32) {
    if super::portraits::draw_background("tavern", r) {
        // warm flicker over the painted tavern
        let fl = (time * 6.0).sin() * 0.015;
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.6, 0.25, 0.03 + fl));
        return;
    }
    let tile = (r.h / 9.0).floor().max(8.0);
    let wall_h = (r.h * 0.34).floor();
    // Back wall: vertical timber boards
    let board = (tile * 0.5).max(4.0);
    let mut x = r.x;
    let mut k = 0;
    while x < r.x + r.w {
        let c = if k % 2 == 0 { rgb(112, 74, 46) } else { rgb(100, 66, 40) };
        draw_rectangle(x, r.y, board, wall_h, c);
        draw_rectangle(x, r.y, 2.0, wall_h, rgb(76, 48, 30));
        x += board;
        k += 1;
    }
    // Beams
    draw_rectangle(r.x, r.y + wall_h * 0.12, r.w, tile * 0.35, rgb(70, 44, 28));
    draw_rectangle(r.x, r.y + wall_h - tile * 0.3, r.w, tile * 0.3, rgb(58, 36, 22));
    // Doorway (arched, dark) in the middle
    let dw = tile * 1.6;
    let dx = r.x + r.w / 2.0 - dw / 2.0;
    draw_rectangle(dx - 4.0, r.y + wall_h * 0.28 - 4.0, dw + 8.0, wall_h * 0.72 + 4.0, rgb(150, 120, 70));
    draw_rectangle(dx, r.y + wall_h * 0.28, dw, wall_h * 0.72, rgb(18, 12, 10));
    draw_circle(dx + dw / 2.0, r.y + wall_h * 0.28, dw / 2.0, rgb(18, 12, 10));
    // Torches with flicker
    for f in [0.2, 0.38, 0.62, 0.8] {
        let tx = r.x + r.w * f;
        let ty = r.y + wall_h * 0.45;
        draw_rectangle(tx - 2.0, ty, 4.0, tile * 0.5, rgb(60, 40, 26));
        let fl = (time * 9.0 + f * 31.0).sin() * 0.5 + 0.5;
        draw_circle(tx, ty - tile * 0.1, tile * (0.9 + fl * 0.2), Color::new(1.0, 0.6, 0.2, 0.12));
        draw_circle(tx, ty - tile * 0.05, tile * 0.22, rgb(255, 140, 40));
        draw_circle(tx, ty - tile * 0.12, tile * 0.12, rgb(255, 230, 140));
    }
    // Banners
    for (f, c) in [(0.1, rgb(160, 40, 40)), (0.9, rgb(40, 70, 150))] {
        let bx = r.x + r.w * f - tile * 0.4;
        let by = r.y + wall_h * 0.22;
        draw_rectangle(bx, by, tile * 0.8, tile * 1.6, c);
        draw_triangle(vec2(bx, by + tile * 1.6), vec2(bx + tile * 0.8, by + tile * 1.6), vec2(bx + tile * 0.4, by + tile * 1.95), c);
        draw_rectangle(bx + tile * 0.3, by + tile * 0.4, tile * 0.2, tile * 0.7, rgb(230, 190, 80));
    }
    // Floor planks
    let fy = r.y + wall_h;
    let plank = (tile * 0.42).max(4.0);
    let mut y = fy;
    let mut row = 0;
    while y < r.y + r.h {
        let c = if row % 2 == 0 { rgb(150, 104, 62) } else { rgb(138, 94, 56) };
        draw_rectangle(r.x, y, r.w, plank, c);
        draw_rectangle(r.x, y + plank - 2.0, r.w, 2.0, rgb(96, 62, 38));
        let off = if row % 2 == 0 { 0.0 } else { tile * 1.3 };
        let mut sx = r.x + off;
        while sx < r.x + r.w {
            draw_rectangle(sx, y, 2.0, plank, rgb(104, 68, 42));
            sx += tile * 2.6;
        }
        y += plank;
        row += 1;
    }
    // Wall shadow on the floor
    draw_rectangle(r.x, fy, r.w, tile * 0.3, Color::new(0.0, 0.0, 0.0, 0.25));
    // Tables with stools, and barrels
    let table = |cx: f32, cy: f32| {
        draw_ellipse(cx, cy + tile * 0.45, tile * 0.95, tile * 0.25, 0.0, Color::new(0.0, 0.0, 0.0, 0.25));
        draw_rectangle(cx - tile * 0.8, cy - tile * 0.2, tile * 1.6, tile * 0.5, rgb(110, 70, 40));
        draw_rectangle(cx - tile * 0.8, cy - tile * 0.2, tile * 1.6, tile * 0.12, rgb(150, 100, 60));
        draw_rectangle(cx - tile * 0.7, cy + tile * 0.3, tile * 0.12, tile * 0.3, rgb(70, 44, 28));
        draw_rectangle(cx + tile * 0.58, cy + tile * 0.3, tile * 0.12, tile * 0.3, rgb(70, 44, 28));
        draw_circle(cx - tile * 0.3, cy - tile * 0.05, tile * 0.1, rgb(220, 210, 180)); // mug
        draw_circle(cx + tile * 0.25, cy - tile * 0.02, tile * 0.12, rgb(200, 170, 90)); // plate
        for sx in [-1.2, 1.2] {
            draw_circle(cx + tile * sx, cy + tile * 0.2, tile * 0.22, rgb(120, 78, 44));
            draw_circle(cx + tile * sx, cy + tile * 0.16, tile * 0.18, rgb(150, 100, 60));
        }
    };
    for (fx, fyr) in [(0.12, 0.55), (0.86, 0.6), (0.18, 0.86), (0.82, 0.9)] {
        table(r.x + r.w * fx, r.y + r.h * fyr);
    }
    for fx in [0.04, 0.96] {
        let bx = r.x + r.w * fx;
        let by = fy + tile * 0.4;
        draw_rectangle(bx - tile * 0.35, by, tile * 0.7, tile * 0.9, rgb(120, 78, 44));
        draw_rectangle(bx - tile * 0.35, by + tile * 0.15, tile * 0.7, tile * 0.08, rgb(60, 60, 66));
        draw_rectangle(bx - tile * 0.35, by + tile * 0.65, tile * 0.7, tile * 0.08, rgb(60, 60, 66));
    }
    // Fighting ring: rope square in the middle of the floor
    let ring = Rect::new(r.x + r.w * 0.3, fy + (r.h - wall_h) * 0.18, r.w * 0.4, (r.h - wall_h) * 0.62);
    draw_rectangle(ring.x, ring.y, ring.w, ring.h, Color::new(0.85, 0.75, 0.5, 0.18));
    draw_rectangle_lines(ring.x, ring.y, ring.w, ring.h, 4.0, rgb(210, 180, 110));
    for (px, py) in [(ring.x, ring.y), (ring.x + ring.w, ring.y), (ring.x, ring.y + ring.h), (ring.x + ring.w, ring.y + ring.h)] {
        draw_rectangle(px - 5.0, py - 12.0, 10.0, 16.0, rgb(90, 58, 34));
    }
    // Warm light
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.6, 0.25, 0.06));
}

/// The arena ring inside `draw_tavern`'s rect (where fighters stand).
pub fn tavern_ring(r: Rect) -> Rect {
    if r.w > 0.0 {
        // The painted tavern's fighting pit (right-centre of the image).
        return Rect::new(r.x + r.w * 0.47, r.y + r.h * 0.6, r.w * 0.36, r.h * 0.28);
    }
    let wall_h = (r.h * 0.34).floor();
    Rect::new(r.x + r.w * 0.3, r.y + wall_h + (r.h - wall_h) * 0.18, r.w * 0.4, (r.h - wall_h) * 0.62)
}

/// A merchant's shop: stone floor, shelves of goods, a weapon rack and a counter.
pub fn draw_shop(r: Rect, time: f32) {
    if super::portraits::draw_background("shop", r) {
        let _ = time;
        return;
    }
    let tile = (r.h / 9.0).floor().max(8.0);
    let wall_h = (r.h * 0.42).floor();
    // Plaster wall with timber frame
    draw_rectangle(r.x, r.y, r.w, wall_h, rgb(196, 170, 128));
    let mut x = r.x;
    while x < r.x + r.w {
        draw_rectangle(x, r.y, tile * 0.25, wall_h, rgb(104, 68, 42));
        x += tile * 3.0;
    }
    draw_rectangle(r.x, r.y + wall_h * 0.08, r.w, tile * 0.25, rgb(104, 68, 42));
    // Shelves with goods (potions, books, boxes)
    for (k, fx) in [0.06, 0.56].iter().enumerate() {
        let sx = r.x + r.w * fx;
        let sw = r.w * 0.36;
        for row in 0..3 {
            let sy = r.y + wall_h * (0.24 + row as f32 * 0.24);
            draw_rectangle(sx, sy + tile * 0.55, sw, tile * 0.14, rgb(92, 58, 34));
            let mut gx = sx + tile * 0.2;
            let mut i = 0;
            while gx < sx + sw - tile * 0.4 {
                let h = hash(i, row + k as i32 * 7, 51);
                let c = [rgb(190, 50, 50), rgb(60, 120, 200), rgb(80, 170, 90), rgb(220, 190, 80), rgb(150, 90, 170)][(h % 5) as usize];
                if h.is_multiple_of(3) {
                    // potion bottle
                    draw_rectangle(gx + tile * 0.1, sy + tile * 0.05, tile * 0.1, tile * 0.12, rgb(220, 220, 220));
                    draw_circle(gx + tile * 0.15, sy + tile * 0.38, tile * 0.18, c);
                    draw_circle(gx + tile * 0.1, sy + tile * 0.32, tile * 0.05, Color::new(1.0, 1.0, 1.0, 0.6));
                    gx += tile * 0.45;
                } else {
                    // book
                    let bh = tile * (0.35 + (h % 3) as f32 * 0.06);
                    draw_rectangle(gx, sy + tile * 0.55 - bh, tile * 0.16, bh, c);
                    draw_rectangle(gx, sy + tile * 0.55 - bh + tile * 0.05, tile * 0.16, tile * 0.03, rgb(230, 200, 100));
                    gx += tile * 0.2;
                }
                i += 1;
            }
        }
    }
    // Weapon rack in the middle: sword, lance, axe
    let cx = r.x + r.w * 0.5;
    draw_rectangle(cx - tile * 1.0, r.y + wall_h * 0.25, tile * 2.0, tile * 0.12, rgb(92, 58, 34));
    draw_rectangle(cx - tile * 0.7, r.y + wall_h * 0.2, tile * 0.1, wall_h * 0.7, rgb(200, 206, 220));
    draw_rectangle(cx - tile * 0.8, r.y + wall_h * 0.68, tile * 0.3, tile * 0.08, rgb(220, 180, 70));
    draw_rectangle(cx, r.y + wall_h * 0.12, tile * 0.08, wall_h * 0.8, rgb(130, 86, 46));
    draw_triangle(vec2(cx - tile * 0.1, r.y + wall_h * 0.14), vec2(cx + tile * 0.18, r.y + wall_h * 0.14), vec2(cx + tile * 0.04, r.y + wall_h * 0.04), rgb(210, 214, 226));
    draw_rectangle(cx + tile * 0.6, r.y + wall_h * 0.25, tile * 0.08, wall_h * 0.62, rgb(130, 86, 46));
    draw_rectangle(cx + tile * 0.68, r.y + wall_h * 0.27, tile * 0.32, tile * 0.42, rgb(196, 200, 214));
    // Floor: flagstones
    let fy = r.y + wall_h;
    let s = tile * 0.9;
    let mut y = fy;
    let mut row = 0;
    while y < r.y + r.h {
        let off = if row % 2 == 0 { 0.0 } else { s / 2.0 };
        let mut x = r.x - off;
        while x < r.x + r.w {
            let h = hash((x / s) as i32, row, 61);
            let v = 0.9 + (h % 10) as f32 * 0.012;
            draw_rectangle(x + 1.0, y + 1.0, s - 2.0, s * 0.6 - 2.0, Color::new(0.5 * v, 0.47 * v, 0.44 * v, 1.0));
            x += s;
        }
        y += s * 0.6;
        row += 1;
    }
    draw_rectangle(r.x, fy, r.w, tile * 0.3, Color::new(0.0, 0.0, 0.0, 0.3));
    // Counter
    let cy = fy + tile * 0.6;
    draw_rectangle(r.x + r.w * 0.2, cy, r.w * 0.6, tile * 1.1, rgb(120, 76, 42));
    draw_rectangle(r.x + r.w * 0.2, cy, r.w * 0.6, tile * 0.22, rgb(160, 106, 60));
    // Lantern glow
    let fl = (time * 5.0).sin() * 0.03;
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.75, 0.4, 0.06 + fl));
}


thread_local! {
    static ROADS: std::cell::RefCell<Option<(u64, RoadSet)>> = const { std::cell::RefCell::new(None) };
}

type RoadSet = std::rc::Rc<std::collections::HashSet<(i32, i32)>>;

/// Road tiles for the map (see `draw_settlements`), cached by a fingerprint of the map.
fn road_network(cols: i32, rows: i32, at: &impl Fn(i32, i32) -> Terrain) -> RoadSet {
    let mut key: u64 = 1469598103934665603;
    for y in 0..rows {
        for x in 0..cols {
            key = (key ^ at(x, y) as u64).wrapping_mul(1099511628211);
        }
    }
    key ^= (cols as u64) << 40 ^ (rows as u64) << 52;
    if let Some(hit) = ROADS.with(|r| r.borrow().as_ref().filter(|c| c.0 == key).map(|c| c.1.clone())) {
        return hit;
    }
    let inside = |x: i32, y: i32| x >= 0 && y >= 0 && x < cols && y < rows;
    let mut places = Vec::new();
    for y in 0..rows {
        for x in 0..cols {
            if matches!(at(x, y), Terrain::Village | Terrain::Fort) {
                places.push((x, y));
            }
            // Outer castle gates (open ground on one side) are road ends too.
            if at(x, y) == Terrain::Gate && [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| inside(x + dx, y + dy) && at(x + dx, y + dy) == Terrain::Plains) {
                places.push((x, y));
            }
        }
    }
    // Cost of walking a road over a tile (None = no road there).
    let cost = |x: i32, y: i32| -> Option<u32> {
        if !inside(x, y) {
            return None;
        }
        match at(x, y) {
            Terrain::Plains => Some(2),
            Terrain::Bridge => Some(1),
            Terrain::Forest => Some(7),
            Terrain::Village | Terrain::Fort | Terrain::Gate => Some(12),
            _ => None,
        }
    };
    let route = |a: (i32, i32), b: (i32, i32)| -> Option<Vec<(i32, i32)>> {
        use std::collections::{BinaryHeap, HashMap};
        let mut best: HashMap<(i32, i32), u32> = HashMap::new();
        let mut from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
        let mut heap = BinaryHeap::new();
        best.insert(a, 0);
        heap.push(std::cmp::Reverse((0u32, a)));
        let limit = 2 * 3 * ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as u32 + 24;
        while let Some(std::cmp::Reverse((d, p))) = heap.pop() {
            if p == b {
                let mut path = vec![p];
                let mut q = p;
                while let Some(&prev) = from.get(&q) {
                    path.push(prev);
                    q = prev;
                }
                return Some(path);
            }
            if d > limit || best.get(&p).is_some_and(|&v| d > v) {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (p.0 + dx, p.1 + dy);
                let c = if n == b { Some(1) } else { cost(n.0, n.1) };
                let Some(c) = c else { continue };
                // Places other than the two ends are not walked through.
                if n != b && matches!(at(n.0, n.1), Terrain::Village | Terrain::Fort | Terrain::Gate) {
                    continue;
                }
                // Slight preference for going straight on keeps the paths tidy.
                let turn = from.get(&p).map_or(0, |pp| if (p.0 - pp.0, p.1 - pp.1) != (dx, dy) { 1 } else { 0 });
                let nd = d + c + turn;
                if best.get(&n).is_none_or(|&v| nd < v) {
                    best.insert(n, nd);
                    from.insert(n, p);
                    heap.push(std::cmp::Reverse((nd, n)));
                }
            }
        }
        None
    };
    let dist = |a: &(i32, i32), b: &(i32, i32)| (a.0 - b.0).abs() + (a.1 - b.1).abs();
    let mut road = std::collections::HashSet::new();
    let mut joined = vec![false; places.len()];
    for start in 0..places.len() {
        if joined[start] {
            continue;
        }
        joined[start] = true;
        loop {
            let mut cands: Vec<(i32, usize, usize)> = Vec::new();
            for i in (0..places.len()).filter(|&i| joined[i]) {
                for j in (0..places.len()).filter(|&j| !joined[j]) {
                    let d = dist(&places[i], &places[j]);
                    if (2..=12).contains(&d) {
                        cands.push((d, i, j));
                    }
                }
            }
            cands.sort();
            let mut linked = false;
            for (_, i, j) in cands {
                if let Some(path) = route(places[i], places[j]) {
                    for p in path {
                        if at(p.0, p.1) == Terrain::Plains || at(p.0, p.1) == Terrain::Forest {
                            road.insert(p);
                        }
                    }
                    joined[j] = true;
                    linked = true;
                    break;
                }
            }
            if !linked {
                break;
            }
        }
    }
    let road = std::rc::Rc::new(road);
    ROADS.with(|r| *r.borrow_mut() = Some((key, road.clone())));
    road
}

/// Roads between nearby villages and forts, cobbled squares and fences around villages,
/// a red carpet leading to each throne and banners along castle walls.
fn draw_settlements(cols: i32, rows: i32, view: (i32, i32, i32, i32), at: &impl Fn(i32, i32) -> Terrain, rect: &impl Fn(i32, i32) -> Rect, time: f32) {
    let (x0, y0, x1, y1) = view;
    let inside = |x: i32, y: i32| x >= 0 && y >= 0 && x < cols && y < rows;
    let shown = |x: i32, y: i32| x >= x0 - 1 && x <= x1 + 1 && y >= y0 - 1 && y <= y1 + 1;
    let mut places = Vec::new();
    for y in 0..rows {
        for x in 0..cols {
            if matches!(at(x, y), Terrain::Village | Terrain::Fort) {
                places.push((x, y));
            }
        }
    }
    let dirt = Color::new(0.72, 0.6, 0.4, 1.0);
    let dirt_d = Color::new(0.56, 0.45, 0.3, 1.0);
    // Roads: a minimum spanning tree of villages, forts and castle gates (links up to 12
    // tiles), each link following the cheapest open route (around walls, water and
    // mountains; forests cost more). Cached per map, since it never changes in a battle.
    let road = road_network(cols, rows, at);
    let joins = |x: i32, y: i32| road.contains(&(x, y)) || (inside(x, y) && matches!(at(x, y), Terrain::Village | Terrain::Fort | Terrain::Bridge | Terrain::Gate));
    let grassy = matches!(biome(), Biome::Meadow | Biome::Autumn | Biome::Marsh);
    let road_art = |n: &str| if grassy { super::sprites::tile(n) } else { None };
    for &(x, y) in road.iter() {
        if !shown(x, y) || at(x, y) != Terrain::Plains {
            continue;
        }
        let r = rect(x, y);
        // Hand-made road pieces, chosen and turned by which neighbours join.
        let (n, e, s, w) = (joins(x, y - 1), joins(x + 1, y), joins(x, y + 1), joins(x - 1, y));
        let count = [n, e, s, w].iter().filter(|b| **b).count();
        let piece = match count {
            4 => Some(("road_cross", 0)),
            3 => Some(("road_t", if !n { 0 } else if !e { 1 } else if !s { 2 } else { 3 })),
            2 if (n && s) || (e && w) => Some(("road_straight", if n { 1 } else { 0 })),
            // corner art joins left and top; quarter-turns clockwise: N+E, E+S, S+W
            2 => Some(("road_corner", if n && w { 0 } else if n && e { 1 } else if e && s { 2 } else { 3 })),
            // dead end (art opens to the left): W, N, E, S
            1 => Some(("road_end", if w { 0 } else if n { 1 } else if e { 2 } else { 3 })),
            _ => None,
        };
        if let Some((name, q)) = piece {
            if let Some(tex) = road_art(name) {
                blit_turned(&tex, r, q);
                continue;
            }
        }
        let k = r.w * 0.32;
        let (cx, cy, cw) = (r.x + k, r.y + k, r.w - k * 2.0);
        draw_rectangle(cx, cy, cw, cw, dirt);
        if joins(x, y - 1) {
            draw_rectangle(cx, r.y, cw, k, dirt);
        }
        if joins(x, y + 1) {
            draw_rectangle(cx, cy + cw, cw, k + 1.0, dirt);
        }
        if joins(x - 1, y) {
            draw_rectangle(r.x, cy, k, cw, dirt);
        }
        if joins(x + 1, y) {
            draw_rectangle(cx + cw, cy, k + 1.0, cw, dirt);
        }
        for i in 0..3 {
            let h = hash(x * 7 + i, y, 83);
            draw_rectangle(cx + (h % 10) as f32 / 10.0 * cw, cy + ((h >> 4) % 10) as f32 / 10.0 * cw, r.w * 0.05, r.w * 0.05, dirt_d);
        }
    }
    // Village squares and fences.
    for &(vx, vy) in places.iter().filter(|p| at(p.0, p.1) == Terrain::Village) {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let (x, y) = (vx + dx, vy + dy);
            if !inside(x, y) || !shown(x, y) || at(x, y) != Terrain::Plains {
                continue;
            }
            let r = rect(x, y);
            if let (true, Some(p)) = (dx == 0 || dy == 0, super::sprites::tile("village_paving")) {
                blit(&p, r.x, r.y, r.w, r.h, false, 1.0);
                continue;
            }
            if let (false, Some(f)) = (dx == 0 || dy == 0, super::sprites::tile("fence")) {
                let fh = r.w * f.height() / f.width();
                let fy = if dy > 0 { r.y + r.h * 0.8 } else { r.y + r.h * 0.3 };
                blit(&f, r.x, fy - fh, r.w, fh, false, 1.0);
                continue;
            }
            if dx == 0 || dy == 0 {
                // cobbles
                let n = 4;
                let c = r.w / n as f32;
                for j in 0..n {
                    for i in 0..n {
                        let h = hash(x * 4 + i, y * 4 + j, 97);
                        let v = 0.78 + (h % 12) as f32 * 0.012;
                        draw_rectangle(r.x + i as f32 * c + 1.0, r.y + j as f32 * c + 1.0, c - 2.0, c - 2.0, Color::new(0.74 * v, 0.7 * v, 0.64 * v, 0.9));
                    }
                }
            } else {
                // wooden fence along the outer edges
                let wood = Color::new(0.5, 0.33, 0.18, 1.0);
                let t = (r.w * 0.06).max(2.0);
                let fy = if dy > 0 { r.y + r.h * 0.75 } else { r.y + r.h * 0.25 };
                draw_rectangle(r.x, fy, r.w, t, wood);
                draw_rectangle(r.x, fy - r.h * 0.12, r.w, t, wood);
                for k in 0..4 {
                    draw_rectangle(r.x + r.w * (0.1 + k as f32 * 0.27), fy - r.h * 0.22, t * 1.4, r.h * 0.3, Color::new(0.42, 0.27, 0.14, 1.0));
                }
            }
        }
    }
    // Waving flags on forts.
    for &(fx, fy) in places.iter().filter(|p| at(p.0, p.1) == Terrain::Fort) {
        if !shown(fx, fy) || art_tile("fort").is_some() {
            continue;
        }
        let r = rect(fx, fy);
        let (px, py) = (r.x + r.w * 0.5, r.y - r.h * 0.02);
        draw_line(px, py, px, py + r.h * 0.22, (r.w * 0.04).max(1.5), Color::new(0.3, 0.2, 0.12, 1.0));
        let wave = (time * 5.0 + fx as f32).sin();
        let fw = r.w * 0.26;
        let fh = r.h * 0.14;
        let tipy = py + fh * 0.5 + wave * fh * 0.25;
        draw_triangle(vec2(px, py), vec2(px, py + fh), vec2(px + fw, tipy), Color::new(0.85, 0.24, 0.18, 1.0));
        draw_triangle(vec2(px, py), vec2(px, py + fh * 0.45), vec2(px + fw * 0.8, tipy - fh * 0.15), Color::new(0.98, 0.42, 0.3, 1.0));
    }
    // Castle interiors.
    for y in y0.max(0)..=y1.min(rows - 1) {
        for x in x0.max(0)..=x1.min(cols - 1) {
            let t = at(x, y);
            let r = rect(x, y);
            if t == Terrain::Wall && inside(x, y + 1) && at(x, y + 1) == Terrain::Floor && (x + y) % 3 == 0 {
                // hanging banner
                let c = if (x / 3) % 2 == 0 { Color::new(0.68, 0.14, 0.16, 1.0) } else { Color::new(0.16, 0.24, 0.6, 1.0) };
                let sway = (time * 1.5 + x as f32).sin() * r.w * 0.02;
                draw_rectangle(r.x + r.w * 0.28, r.y + r.h * 0.12, r.w * 0.44, r.h * 0.7, c);
                draw_triangle(
                    vec2(r.x + r.w * 0.28, r.y + r.h * 0.82),
                    vec2(r.x + r.w * 0.72, r.y + r.h * 0.82),
                    vec2(r.x + r.w * 0.5 + sway, r.y + r.h * 1.0),
                    c,
                );
                draw_rectangle(r.x + r.w * 0.22, r.y + r.h * 0.1, r.w * 0.56, r.h * 0.06, Color::new(0.86, 0.7, 0.3, 1.0));
                draw_rectangle(r.x + r.w * 0.45, r.y + r.h * 0.3, r.w * 0.1, r.h * 0.3, Color::new(0.95, 0.8, 0.35, 1.0));
            }
            if t == Terrain::Floor {
                // carpet: floor tiles in a throne's column, below it, until something else
                let mut ty = y - 1;
                let mut on = false;
                while ty >= 0 {
                    match at(x, ty) {
                        Terrain::Throne => {
                            on = true;
                            break;
                        }
                        Terrain::Floor => ty -= 1,
                        _ => break,
                    }
                }
                if on && super::sprites::tile("castle_carpet").is_some() {
                    let c = super::sprites::tile("castle_carpet").unwrap();
                    blit(&c, r.x + r.w * 0.18, r.y, r.w * 0.64, r.h, false, 1.0);
                } else if on {
                    draw_rectangle(r.x + r.w * 0.18, r.y, r.w * 0.64, r.h, Color::new(0.62, 0.1, 0.12, 1.0));
                    draw_rectangle(r.x + r.w * 0.18, r.y, r.w * 0.06, r.h, Color::new(0.9, 0.72, 0.3, 1.0));
                    draw_rectangle(r.x + r.w * 0.76, r.y, r.w * 0.06, r.h, Color::new(0.9, 0.72, 0.3, 1.0));
                }
            }
        }
    }
}


// ------------------------------------------------------------------ icons

/// Small pixel icon for an item (weapon type, potion, key, seal).
pub fn draw_item_icon(id: crate::logic::items::ItemId, x: f32, y: f32, size: f32) {
    use crate::logic::items::{ItemKind, KeyKind};
    if let Some(tex) = super::sprites::item_icon(id) {
        // Hand-made icons are a little larger than the code-drawn ones fill.
        let s = size * 1.15;
        draw_texture_ex(&tex, (x - (s - size) / 2.0).round(), (y - (s - size) / 2.0).round(), WHITE, DrawTextureParams { dest_size: Some(vec2(s.round(), s.round())), ..Default::default() });
        return;
    }
    let kind = match id.info().kind {
        ItemKind::Weapon(w) => w.kind as u8,
        ItemKind::Heal(n) if n >= 99 => 20,
        ItemKind::Heal(_) => 21,
        ItemKind::Seal => 22,
        ItemKind::Key(KeyKind::Door) => 23,
        ItemKind::Key(KeyKind::Chest) => 24,
        ItemKind::Boost(..) => 25,
    };
    let tex = cached(Key::Tile(220, kind, 0, 0), || paint_icon(kind).texture(false));
    blit(&tex, x, y, size, size, false, 1.0);
}

/// A gold coin icon.
pub fn draw_coin(x: f32, y: f32, size: f32) {
    if let Some(tex) = super::sprites::icon_named("gold") {
        draw_texture_ex(&tex, x.round(), y.round(), WHITE, DrawTextureParams { dest_size: Some(vec2(size.round(), size.round())), ..Default::default() });
        return;
    }
    let tex = cached(Key::Tile(220, 30, 0, 0), || paint_icon(30).texture(false));
    blit(&tex, x, y, size, size, false, 1.0);
}

fn paint_icon(kind: u8) -> Canvas {
    let mut cv = Canvas::new(14, 14);
    let steel = rgb(226, 232, 244);
    let steel_d = rgb(140, 150, 172);
    let wood = rgb(150, 98, 52);
    let gold = rgb(240, 196, 76);
    match kind {
        0 => {
            // sword
            for k in 0..9 {
                cv.set(3 + k, 10 - k, steel);
                cv.set(4 + k, 10 - k, steel_d);
            }
            cv.line(1, 9, 5, 13, gold);
            cv.set(2, 12, wood);
            cv.set(1, 13, wood);
        }
        1 => {
            // lance
            cv.line(1, 13, 10, 4, wood);
            cv.line(2, 13, 11, 4, shade(wood, 0.75));
            cv.rect(10, 1, 3, 3, steel);
            cv.set(13, 0, steel);
            cv.set(9, 4, gold);
        }
        2 => {
            // axe
            cv.line(2, 13, 9, 3, wood);
            cv.disc(9.5, 4.5, 3.6, steel);
            cv.disc(8.0, 6.0, 2.0, steel_d);
            cv.line(2, 13, 9, 3, wood);
        }
        3 => {
            // bow
            for y in 0..13 {
                let dy = y as f32 - 6.0;
                cv.set(10 - (dy * dy / 9.0) as i32, y, wood);
            }
            cv.line(4, 0, 4, 12, rgb(240, 240, 240));
            cv.line(1, 6, 9, 6, rgb(200, 200, 210));
            cv.set(10, 6, steel);
        }
        4 => {
            // tome
            cv.rect(2, 2, 10, 11, rgb(176, 50, 44));
            cv.rect(2, 2, 1, 11, rgb(110, 30, 26));
            cv.rect(4, 4, 6, 1, gold);
            cv.rect(4, 10, 6, 1, gold);
            cv.disc(7.0, 7.5, 1.6, rgb(255, 210, 110));
        }
        5 => {
            // staff
            cv.line(3, 13, 9, 4, wood);
            cv.disc(10.0, 3.0, 2.6, gold);
            cv.set(10, 3, rgb(140, 220, 255));
        }
        20 | 21 => {
            // potion (elixir is larger and golden)
            let c = if kind == 20 { rgb(240, 190, 60) } else { rgb(200, 60, 80) };
            cv.rect(5, 1, 4, 3, rgb(210, 200, 180));
            cv.disc(7.0, 8.5, 4.3, c);
            cv.disc(5.5, 7.0, 1.2, Color::new(1.0, 1.0, 1.0, 0.7));
        }
        22 => {
            // master seal: medallion
            cv.disc(7.0, 7.0, 5.5, rgb(170, 120, 40));
            cv.disc(7.0, 7.0, 4.3, gold);
            cv.rect(6, 4, 2, 6, rgb(170, 120, 40));
            cv.rect(4, 6, 6, 2, rgb(170, 120, 40));
        }
        23 | 24 => {
            // keys (chest key silver, door key gold)
            let c = if kind == 23 { gold } else { steel };
            cv.disc(4.0, 4.0, 3.0, c);
            cv.disc(4.0, 4.0, 1.2, Color::new(0.0, 0.0, 0.0, 0.0));
            cv.px[(4 * 14 + 4) as usize] = None;
            cv.line(6, 6, 12, 12, c);
            cv.set(10, 12, c);
            cv.set(12, 10, c);
        }
        25 => {
            // stat booster: a cut gem on a gold ring
            cv.disc(7.0, 9.0, 4.0, gold);
            cv.disc(7.0, 9.0, 2.4, Color::new(0.0, 0.0, 0.0, 0.0));
            for (x, y, c) in [(7, 2, rgb(170, 230, 255)), (6, 3, rgb(120, 190, 255)), (7, 3, rgb(200, 240, 255)), (8, 3, rgb(90, 150, 240)), (5, 4, rgb(120, 190, 255)), (6, 4, rgb(150, 210, 255)), (7, 4, rgb(120, 190, 255)), (8, 4, rgb(90, 150, 240)), (9, 4, rgb(70, 120, 220)), (6, 5, rgb(90, 150, 240)), (7, 5, rgb(70, 120, 220)), (8, 5, rgb(60, 100, 200))] {
                cv.set(x, y, c);
            }
        }
        _ => {
            // gold coin
            cv.disc(7.0, 7.0, 6.0, rgb(180, 130, 30));
            cv.disc(7.0, 6.5, 5.0, gold);
            cv.rect(6, 4, 2, 6, rgb(200, 150, 40));
            cv.set(5, 4, rgb(255, 240, 170));
        }
    }
    cv.outline(rgb(30, 22, 26));
    cv
}
