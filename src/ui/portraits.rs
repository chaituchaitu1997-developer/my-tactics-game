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
    "aldous", "bram", "corvin", "rhea", "toma", "seren",
];

thread_local! {
    static TEX: RefCell<HashMap<&'static str, Texture2D>> = RefCell::new(HashMap::new());
}

/// The portrait texture for a character, if one exists.
pub fn get(name: &str) -> Option<Texture2D> {
    let key = name.to_ascii_lowercase();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_portrait_is_a_valid_png_for_a_real_character() {
        use crate::logic::campaign::{chapter, setup, starting_army, CHAPTER_COUNT};
        let mut cast: Vec<String> = starting_army().into_iter().map(|u| u.name.to_ascii_lowercase()).collect();
        for n in 0..CHAPTER_COUNT {
            cast.extend(chapter(n).joins.into_iter().map(|u| u.name.to_ascii_lowercase()));
            cast.extend(setup(n).enemies.into_iter().map(|u| u.name.to_ascii_lowercase()));
        }
        for (name, bytes) in ART {
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{} is not a PNG", name);
            assert!(cast.iter().any(|c| c == name), "{} is not a character in the story", name);
        }
    }
}
