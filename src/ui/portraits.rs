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
    // Named lieutenants who speak in the story
    "sable", "ruk",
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
    // Female faces for generic soldiers drawn with a female class sprite (22 Dec).
    ("lancer_f", include_bytes!("../../assets/portraits/class/lancer_f.png")),
    ("halberdier_f", include_bytes!("../../assets/portraits/class/halberdier_f.png")),
    ("archer_f", include_bytes!("../../assets/portraits/class/archer_f.png")),
    ("sniper_f", include_bytes!("../../assets/portraits/class/sniper_f.png")),
    ("mage_f", include_bytes!("../../assets/portraits/class/mage_f.png")),
    ("sage_f", include_bytes!("../../assets/portraits/class/sage_f.png")),
    ("bishop_f", include_bytes!("../../assets/portraits/class/bishop_f.png")),
    ("hero_f", include_bytes!("../../assets/portraits/class/hero_f.png")),
    ("mercenary_f", include_bytes!("../../assets/portraits/class/mercenary_f.png")),
    ("paladin_f", include_bytes!("../../assets/portraits/class/paladin_f.png")),
];

thread_local! {
    static CLASS_TEX: RefCell<HashMap<(&'static str, u8), Texture2D>> = RefCell::new(HashMap::new());
}

/// File name for a class: "FalconKnight" -> "falcon_knight".
fn class_key(class: crate::logic::unit::Class) -> String {
    let mut k = String::new();
    for (i, ch) in format!("{:?}", class).chars().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 {
            k.push('_');
        }
        k.push(ch.to_ascii_lowercase());
    }
    k
}

/// The common face for a generic unit of `class` on `team`, if there is one. `female`
/// (a soldier drawn with the class's female sprite) prefers `<class>_f.png` when it exists.
pub fn class_face(class: crate::logic::unit::Class, team: crate::logic::unit::Team, female: bool) -> Option<Texture2D> {
    use crate::logic::unit::Team;
    let male = class_key(class);
    let female_key = format!("{}_f", male);
    let key = if female && CLASS_ART.iter().any(|(n, _)| *n == female_key) { female_key } else { male };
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

    /// Every unit the game can put on a map (army, joiners, enemies in every mode,
    /// reinforcements, allies, legends, and each player unit after promotion) gets real
    /// art: its own portrait or its class face, and its own or its class's sprites.
    #[test]
    fn every_female_class_sprite_has_a_female_face() {
        use crate::logic::unit::Class;
        for c in Class::all().iter().copied() {
            // Clerics and fliers are female in the base art already.
            if crate::ui::sprites::female_for_class(c).is_some() && !matches!(c, Class::Cleric | Class::PegasusKnight | Class::FalconKnight) {
                let key = format!("{}_f", class_key(c));
                assert!(CLASS_ART.iter().any(|(n, _)| *n == key), "no face {}", key);
            }
        }
    }

    #[test]
    fn every_unit_in_the_game_has_a_face_and_sprites() {
        use crate::logic::campaign::{chapter, legend_unit, Campaign, Difficulty, CHAPTER_COUNT, LEGENDS};
        use crate::logic::unit::{Class, Team, Unit};
        let face = |u: &Unit| {
            let fallback = match u.class {
                Class::Soldier => "lancer",
                Class::Brigand => "fighter",
                _ => "",
            };
            let key = u.name.to_ascii_lowercase().replace(' ', "_");
            ART.iter().any(|(n, _)| *n == key) || CLASS_ART.iter().any(|(n, _)| *n == class_key(u.class) || *n == fallback)
        };
        let sprite = |u: &Unit| super::super::sprites::has(&u.name).is_some() || super::super::sprites::for_class(u.class).is_some();
        let mut units: Vec<(String, Unit)> = Vec::new();
        for n in 0..CHAPTER_COUNT {
            for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
                for ng in [0, 1] {
                    let mut c = Campaign::test_start(n, false, d);
                    c.ng_plus = ng;
                    let b = c.battle(1);
                    let s = crate::logic::campaign::setup(n);
                    let all = b.units.iter().cloned().chain(s.reinforcements.into_iter().map(|(_, u)| u)).chain(s.allies);
                    for u in all {
                        units.push((format!("ch{} {:?} ng{}", n + 1, d, ng), u));
                    }
                }
            }
            for u in chapter(n).joins {
                units.push((format!("ch{} join", n + 1), u));
            }
        }
        for l in LEGENDS {
            units.push(("legend".into(), legend_unit(l).unwrap()));
        }
        // Player units after promotion.
        let promoted: Vec<(String, Unit)> = units
            .iter()
            .filter(|(_, u)| u.team == Team::Player)
            .filter_map(|(w, u)| {
                let mut p = u.clone();
                p.promote().map(|_| (format!("{} promoted", w), p))
            })
            .collect();
        units.extend(promoted);
        let mut bad: Vec<String> = units
            .iter()
            .filter(|(_, u)| !face(u) || !sprite(u))
            .map(|(_, u)| format!("{} ({:?}, {:?}) face:{} sprite:{}", u.name, u.class, u.team, face(u), sprite(u)))
            .collect();
        bad.sort();
        bad.dedup();
        let mut named: Vec<String> = units
            .iter()
            .filter(|(_, u)| u.team == Team::Player || u.is_boss)
            .filter(|(_, u)| !ART.iter().any(|(n, _)| *n == u.name.to_ascii_lowercase().replace(' ', "_")))
            .map(|(_, u)| format!("{} ({:?} {:?} boss:{})", u.name, u.class, u.team, u.is_boss))
            .collect();
        named.sort();
        named.dedup();
        println!("heroes/bosses on a class face: {:?}", named);
        // Every story speaker gets a face: their own portrait, or the class face of the
        // unit with that name in the chapter (e.g. lieutenants like Sable).
        let mut mute = Vec::new();
        for n in 0..CHAPTER_COUNT {
            let ch = chapter(n);
            let lines = ch.intro.iter().chain(ch.outro.iter()).chain(ch.talks.iter().flat_map(|(_, t)| t.iter()));
            for l in lines {
                if l.speaker.is_empty() || ART.iter().any(|(k, _)| *k == l.speaker.to_ascii_lowercase().replace(' ', "_")) {
                    continue;
                }
                if !units.iter().any(|(w, u)| u.name == l.speaker && w.starts_with(&format!("ch{} ", n + 1)) && face(u)) {
                    mute.push(format!("ch{} {}", n + 1, l.speaker));
                }
            }
        }
        mute.dedup();
        assert!(mute.is_empty(), "speakers with no face: {:?}", mute);
        println!("checked {} units", units.len());
        assert!(bad.is_empty(), "units without art:\n{}", bad.join("\n"));
    }

    #[test]
    fn two_word_classes_find_their_common_face() {
        use crate::logic::unit::Class;
        assert_eq!(class_key(Class::FalconKnight), "falcon_knight");
        assert_eq!(class_key(Class::PegasusKnight), "pegasus_knight");
        for (n, _) in CLASS_ART {
            let base = n.strip_suffix("_f").unwrap_or(n);
            let found = Class::all().iter().any(|c| class_key(*c) == base);
            assert!(found, "class face {} matches no class", n);
        }
    }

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
