//! Hand-made character portraits, bundled into the binary (works on Android and web).
//!
//! Art lives in `assets/portraits/<name>.png` (cleaned with `scripts/clean-portraits.py`).
//! Characters without a file fall back to the portrait painted in code.

use std::cell::RefCell;
use std::collections::HashMap;

use macroquad::prelude::*;

macro_rules! art {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../../assets/portraits/", $name, ".png")) as &[u8])),*]
    };
}

/// Lower-case character name -> PNG bytes.
const ART: &[(&str, &[u8])] = art![
    "kael", "brenna", "tamsin", "orrin", "liese", "holt", "dain", "sera", "garrett", "pip", "ilse", "wren", "maeve", "skye",
    "aldous", "bram", "corvin", "rhea", "toma", "seren", "nadira", "leofric", "halvard",
    // Legendary heroes
    "ren", "korrath", "hilde",
    // Villains
    "varga", "grell", "hask", "oskar", "vorn", "draven", "sken", "thorne", "vex", "corva", "kreth", "sandmaw", "malek", "morvaine", "grimhal", "captain_hrolf", "ushar", "ysolde", "vaelith",
    // Ally leaders
    "captain_marta", "khadra",
    // Camp characters
    "arena_master", "merchant",
];

thread_local! {
    static TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// The portrait texture for a character, if one exists.
pub fn get(name: &str) -> Option<Texture2D> {
    let key = name.to_ascii_lowercase().replace(' ', "_");
    let (n, bytes) = ART.iter().find(|(n, _)| *n == key)?;
    Some(TEX.with(|t| {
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

/// Common faces for generic units, one per class (`assets/portraits/class/<class>.png`),
/// drawn with blue clothes and recoloured per team like the class sprites. Classes
/// without a file yet keep the face drawn in code. (Filled in as the art arrives.)
const CLASS_ART: &[(&str, &[u8])] = &[
    ("lancer", include_bytes!("../../assets/portraits/class/lancer.png")),
    ("soldier", include_bytes!("../../assets/portraits/class/soldier.png")),
    ("fighter", include_bytes!("../../assets/portraits/class/fighter.png")),
    ("brigand", include_bytes!("../../assets/portraits/class/brigand.png")),
    ("mercenary", include_bytes!("../../assets/portraits/class/mercenary.png")),
    ("archer", include_bytes!("../../assets/portraits/class/archer.png")),
    ("thief", include_bytes!("../../assets/portraits/class/thief.png")),
    ("knight", include_bytes!("../../assets/portraits/class/knight.png")),
    ("mage", include_bytes!("../../assets/portraits/class/mage.png")),
    ("cleric", include_bytes!("../../assets/portraits/class/cleric.png")),
    ("cavalier", include_bytes!("../../assets/portraits/class/cavalier.png")),
    ("pegasus_knight", include_bytes!("../../assets/portraits/class/pegasus_knight.png")),
    ("hero", include_bytes!("../../assets/portraits/class/hero.png")),
    ("halberdier", include_bytes!("../../assets/portraits/class/halberdier.png")),
    ("warrior", include_bytes!("../../assets/portraits/class/warrior.png")),
    ("sniper", include_bytes!("../../assets/portraits/class/sniper.png")),
    ("general", include_bytes!("../../assets/portraits/class/general.png")),
    ("sage", include_bytes!("../../assets/portraits/class/sage.png")),
    ("bishop", include_bytes!("../../assets/portraits/class/bishop.png")),
    ("paladin", include_bytes!("../../assets/portraits/class/paladin.png")),
    ("falcon_knight", include_bytes!("../../assets/portraits/class/falcon_knight.png")),
    ("rogue", include_bytes!("../../assets/portraits/class/rogue.png")),
    ("warlord", include_bytes!("../../assets/portraits/class/warlord.png")),
    ("sorcerer", include_bytes!("../../assets/portraits/class/sorcerer.png")),
];

thread_local! {
    static CLASS_TEX: RefCell<HashMap<(&'static str, u8), Texture2D>> = RefCell::new(HashMap::new());
}

/// The common face for a generic unit of `class` on `team`, if there is one.
pub fn class_face(class: crate::logic::unit::Class, team: crate::logic::unit::Team) -> Option<Texture2D> {
    use crate::logic::unit::Team;
    let key = format!("{:?}", class).to_ascii_lowercase();
    // Soldiers share the Lancer's face and Brigands the Fighter's unless they have their own.
    let fallback = match class {
        crate::logic::unit::Class::Soldier => Some("lancer"),
        crate::logic::unit::Class::Brigand => Some("fighter"),
        _ => None,
    };
    let (n, bytes) = CLASS_ART.iter().find(|(n, _)| *n == key).or_else(|| fallback.and_then(|f| CLASS_ART.iter().find(|(n, _)| *n == f)))?;
    let (tag, hue) = match team {
        Team::Player => (0u8, None),
        Team::Enemy => (1, Some(2.0)),
        Team::Ally => (2, Some(125.0)),
    };
    Some(CLASS_TEX.with(|t| {
        t.borrow_mut()
            .entry((n, tag))
            .or_insert_with(|| {
                let mut img = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).expect("class portrait");
                if let Some(h) = hue {
                    super::sprites::retint(&mut img, h);
                }
                let tex = Texture2D::from_image(&img);
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_portrait_is_a_valid_png_for_a_real_character() {
        use crate::logic::campaign::{chapter, setup, starting_army, CHAPTER_COUNT};
        let mut cast: Vec<String> = starting_army().into_iter().map(|u| u.name.to_ascii_lowercase()).collect();
        for n in 0..CHAPTER_COUNT {
            cast.extend(chapter(n).joins.into_iter().map(|u| u.name.to_ascii_lowercase()));
            cast.extend(setup(n).enemies.into_iter().map(|u| u.name.to_ascii_lowercase().replace(' ', "_")));
            cast.extend(setup(n).allies.into_iter().map(|u| u.name.to_ascii_lowercase().replace(' ', "_")));
        }
        cast.extend(["arena_master".to_string(), "merchant".to_string()]);
        cast.extend(crate::logic::campaign::LEGENDS.iter().map(|n| n.to_ascii_lowercase()));
        for (name, bytes) in ART {
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{} is not a PNG", name);
            assert!(cast.iter().any(|c| c == name), "{} is not a character in the story", name);
        }
    }
}

/// Hand-made scene backgrounds (shop, tavern). Drawn to cover the whole rect.
const BACKGROUNDS: &[(&str, &[u8])] = &[
    ("shop", include_bytes!("../../assets/backgrounds/shop.png")),
    ("tavern", include_bytes!("../../assets/backgrounds/tavern.png")),
    ("camp", include_bytes!("../../assets/backgrounds/camp.png")),
    ("title", include_bytes!("../../assets/backgrounds/title.png")),
    // The game's title logo (transparent), drawn on the title screen.
    ("logo", include_bytes!("../../assets/backgrounds/logo.png")),
    // Fight close-up backdrops, one per region (`fight_<region>`); regions without one
    // keep the backdrop drawn in code. The horizon sits at 60% of the image height.
    ("fight_meadow", include_bytes!("../../assets/backgrounds/fight_meadow.png")),
    ("fight_autumn", include_bytes!("../../assets/backgrounds/fight_autumn.png")),
    ("fight_snow", include_bytes!("../../assets/backgrounds/fight_snow.png")),
    ("fight_marsh", include_bytes!("../../assets/backgrounds/fight_marsh.png")),
    ("fight_ash", include_bytes!("../../assets/backgrounds/fight_ash.png")),
    ("fight_desert", include_bytes!("../../assets/backgrounds/fight_desert.png")),
    ("fight_castle", include_bytes!("../../assets/backgrounds/fight_castle.png")),
];

thread_local! {
    static BG: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// Draws image `name` as large as fits inside `r` (keeping its shape), centred
/// horizontally and resting on `r`'s bottom edge. False if missing.
pub fn draw_image_fit(name: &str, r: Rect) -> bool {
    let Some((n, bytes)) = BACKGROUNDS.iter().find(|(n, _)| *n == name) else { return false };
    let tex = BG.with(|t| t.borrow_mut().entry(n).or_insert_with(|| Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))).clone());
    let k = (r.w / tex.width()).min(r.h / tex.height());
    let (dw, dh) = (tex.width() * k, tex.height() * k);
    draw_texture_ex(&tex, r.x + (r.w - dw) / 2.0, r.y + r.h - dh, WHITE, DrawTextureParams { dest_size: Some(vec2(dw, dh)), ..Default::default() });
    true
}

/// Draws background `name` across the whole screen with its horizon (`horizon`, share of
/// the image height) on screen line `gy`, scaled to cover the screen. False if missing.
pub fn draw_background_at_horizon(name: &str, horizon: f32, gy: f32) -> bool {
    let Some((n, bytes)) = BACKGROUNDS.iter().find(|(n, _)| *n == name) else { return false };
    let tex = BG.with(|t| t.borrow_mut().entry(n).or_insert_with(|| Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))).clone());
    let (sw, sh) = (screen_width(), screen_height());
    let (tw, th) = (tex.width(), tex.height());
    // Big enough to cover the screen from the horizon both up and down.
    let k = (sw / tw).max(gy / (th * horizon)).max((sh - gy) / (th * (1.0 - horizon)));
    let (dw, dh) = (tw * k, th * k);
    let (x, y) = ((sw - dw) / 2.0, gy - th * horizon * k);
    draw_texture_ex(&tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(dw, dh)), ..Default::default() });
    true
}

/// Draws background `name` scaled to cover `r` (cropping the overflow). Returns false if missing.
pub fn draw_background(name: &str, r: Rect) -> bool {
    let Some((n, bytes)) = BACKGROUNDS.iter().find(|(n, _)| *n == name) else { return false };
    let tex = BG.with(|t| t.borrow_mut().entry(n).or_insert_with(|| Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png))).clone());
    let (tw, th) = (tex.width(), tex.height());
    let k = (r.w / tw).max(r.h / th);
    let (sw, sh) = (r.w / k, r.h / k);
    let src = Rect::new((tw - sw) / 2.0, (th - sh) / 2.0, sw, sh);
    draw_texture_ex(&tex, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), source: Some(src), ..Default::default() });
    true
}
