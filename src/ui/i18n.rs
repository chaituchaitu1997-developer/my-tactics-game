//! Languages. The game's text is written in English in the code; every other language is
//! a plain text file in `assets/lang/` that maps English lines to translated ones:
//!
//! ```text
//! Settings => Ajustes
//! Music: {} => Música: {}
//! ```
//!
//! `{}` stands for a number or name filled in by the game. Whatever fills it is translated
//! too when the file has a line for it ("On" => "Sí"); names and numbers are kept. A
//! translation can reorder the gaps with `{1}`, `{2}`... Lines starting with `#` are notes.
//!
//! The font translates every string it draws or measures, so nothing in the menus needs
//! to call this itself. Text that is missing from a file simply shows in English.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Spanish,
    Portuguese,
    French,
    German,
    Italian,
}

/// Every language, in the order the Settings button cycles through them.
pub const ALL: [Lang; 6] = [Lang::English, Lang::Spanish, Lang::Portuguese, Lang::French, Lang::German, Lang::Italian];

impl Lang {
    /// Short code kept in the profile ("en", "es").
    pub fn code(self) -> &'static str {
        match self {
            Lang::English => "en",
            Lang::Spanish => "es",
            Lang::Portuguese => "pt",
            Lang::French => "fr",
            Lang::German => "de",
            Lang::Italian => "it",
        }
    }

    /// The language's name in that language (shown in Settings).
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::Spanish => "Español",
            Lang::Portuguese => "Português",
            Lang::French => "Français",
            Lang::German => "Deutsch",
            Lang::Italian => "Italiano",
        }
    }

    pub fn from_code(code: &str) -> Lang {
        ALL.into_iter().find(|l| l.code() == code).unwrap_or(Lang::English)
    }

    /// The next language in the Settings cycle.
    pub fn next(self) -> Lang {
        let i = ALL.iter().position(|l| *l == self).unwrap_or(0);
        ALL[(i + 1) % ALL.len()]
    }

    fn source(self) -> Option<&'static str> {
        match self {
            Lang::English => None,
            Lang::Spanish => Some(include_str!("../../assets/lang/es.txt")),
            Lang::Portuguese => Some(include_str!("../../assets/lang/pt.txt")),
            Lang::French => Some(include_str!("../../assets/lang/fr.txt")),
            Lang::German => Some(include_str!("../../assets/lang/de.txt")),
            Lang::Italian => Some(include_str!("../../assets/lang/it.txt")),
        }
    }
}

/// One language file, parsed.
#[derive(Default)]
struct Table {
    exact: HashMap<String, String>,
    /// Lines with gaps: the English split at each `{}`, and the translation.
    /// Most specific (longest fixed text) first.
    patterns: Vec<(Vec<String>, String)>,
}

impl Table {
    fn parse(src: &str) -> Table {
        let mut t = Table::default();
        for line in src.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((en, tr)) = line.split_once("=>") else { continue };
            let (en, tr) = (en.trim(), tr.trim());
            if en.is_empty() || tr.is_empty() {
                continue;
            }
            if en.contains("{}") {
                let parts: Vec<String> = en.split("{}").map(str::to_string).collect();
                // Two gaps side by side can't be told apart; such lines are skipped.
                if parts[1..parts.len() - 1].iter().any(|p| p.is_empty()) {
                    continue;
                }
                t.patterns.push((parts, tr.to_string()));
            } else {
                t.exact.insert(en.to_string(), tr.to_string());
            }
        }
        t.patterns.sort_by_key(|(parts, _)| std::cmp::Reverse(parts.iter().map(|p| p.len()).sum::<usize>()));
        t
    }

    /// The translation of `s`, or None when the file has nothing for it.
    fn translate(&self, s: &str, depth: u8) -> Option<String> {
        if let Some(t) = self.exact.get(s) {
            return Some(t.clone());
        }
        // " (in battle)" and similar pieces: translate the words, keep the spacing.
        let core = s.trim();
        if core.len() != s.len() && !core.is_empty() {
            let t = self.translate(core, depth)?;
            let lead = &s[..s.len() - s.trim_start().len()];
            let trail = &s[s.trim_end().len()..];
            return Some(format!("{}{}{}", lead, t, trail));
        }
        if depth > 2 {
            return None;
        }
        for (parts, out) in &self.patterns {
            // A gap may hold several words ("Iron Sword 30/45"): of all the ways to split the
            // text, keep the one where the most gaps have a translation of their own.
            let best = splits(parts, s).into_iter().enumerate().max_by_key(|(i, caps)| {
                let known = caps.iter().filter(|c| self.translate(c, depth + 1).is_some()).count();
                // Ties go to the first split found (shortest early gaps).
                (known, std::cmp::Reverse(*i))
            });
            if let Some((_, caps)) = best {
                let caps: Vec<String> = caps.iter().map(|c| self.translate(c, depth + 1).unwrap_or_else(|| c.to_string())).collect();
                return Some(fill(out, &caps));
            }
        }
        None
    }
}

/// Every way to split `s` along a pattern's fixed parts (each gap non-empty), at most 64.
fn splits<'a>(parts: &[String], s: &'a str) -> Vec<Vec<&'a str>> {
    let (first, last) = (&parts[0], &parts[parts.len() - 1]);
    if !s.starts_with(first.as_str()) || !s.ends_with(last.as_str()) || s.len() < first.len() + last.len() {
        return Vec::new();
    }
    let body = &s[first.len()..s.len() - last.len()];
    let mut out = Vec::new();
    fill_splits(&parts[1..parts.len() - 1], body, &mut Vec::new(), &mut out);
    out
}

fn fill_splits<'a>(mids: &[String], rest: &'a str, caps: &mut Vec<&'a str>, out: &mut Vec<Vec<&'a str>>) {
    if out.len() >= 64 {
        return;
    }
    let Some((mid, more)) = mids.split_first() else {
        if !rest.is_empty() {
            let mut done = caps.clone();
            done.push(rest);
            out.push(done);
        }
        return;
    };
    // The gap holds at least one character; try each later place the fixed part appears.
    let mut from = match rest.chars().next() {
        Some(c) => c.len_utf8(),
        None => return,
    };
    while let Some(at) = rest[from..].find(mid.as_str()).map(|i| i + from) {
        caps.push(&rest[..at]);
        fill_splits(more, &rest[at + mid.len()..], caps, out);
        caps.pop();
        from = at + rest[at..].chars().next().map_or(1, |c| c.len_utf8());
    }
}

/// Puts the gap contents into a translation: `{}` in order, or `{1}`, `{2}`... by number.
fn fill(out: &str, caps: &[String]) -> String {
    let mut s = String::with_capacity(out.len() + 16);
    let mut next = 0;
    let mut rest = out;
    while let Some(open) = rest.find('{') {
        s.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) if after[..close].chars().all(|c| c.is_ascii_digit()) => {
                let idx = if close == 0 {
                    next += 1;
                    next - 1
                } else {
                    after[..close].parse::<usize>().unwrap_or(1).saturating_sub(1)
                };
                s.push_str(caps.get(idx).map(String::as_str).unwrap_or(""));
                rest = &after[close + 1..];
            }
            _ => {
                s.push('{');
                rest = after;
            }
        }
    }
    s.push_str(rest);
    s
}

thread_local! {
    static LANG: Cell<Lang> = const { Cell::new(Lang::English) };
    static TABLE: RefCell<Table> = RefCell::new(Table::default());
    /// Results so far (None = shown as written), so each frame's text is looked up once.
    static CACHE: RefCell<HashMap<String, Option<String>>> = RefCell::new(HashMap::new());
}

pub fn current() -> Lang {
    LANG.with(|l| l.get())
}

/// Switches the game's language (from the profile at start, or the Settings button).
pub fn set(lang: Lang) {
    if current() == lang {
        return;
    }
    LANG.with(|l| l.set(lang));
    TABLE.with(|t| *t.borrow_mut() = lang.source().map(Table::parse).unwrap_or_default());
    CACHE.with(|c| c.borrow_mut().clear());
}

/// `s` in the player's language (unchanged in English or when there is no translation).
pub fn tr(s: &str) -> Cow<'_, str> {
    if current() == Lang::English || !s.bytes().any(|b| b.is_ascii_alphabetic()) {
        return Cow::Borrowed(s);
    }
    let hit = CACHE.with(|c| c.borrow().get(s).cloned());
    let found = match hit {
        Some(f) => f,
        None => {
            let f = TABLE.with(|t| t.borrow().translate(s, 0));
            CACHE.with(|c| {
                let mut c = c.borrow_mut();
                // Changing numbers (HP, gold) make new strings; keep the cache bounded.
                if c.len() > 4000 {
                    c.clear();
                }
                c.insert(s.to_string(), f.clone());
            });
            f
        }
    };
    match found {
        Some(t) => Cow::Owned(t),
        None => Cow::Borrowed(s),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        Table::parse(
            "# notes\nOn => Sí\nOff => No\nMusic: {} => Música: {}\n{} took {} => {2} lo tomó {1}\n Now using {}. => Ahora usa {}.\nTurn {} - {} => Turno {} - {}\n",
        )
    }

    #[test]
    fn exact_lines_and_gaps() {
        let t = table();
        assert_eq!(t.translate("On", 0).as_deref(), Some("Sí"));
        assert_eq!(t.translate("Music: Off", 0).as_deref(), Some("Música: No"), "the gap is translated too");
        assert_eq!(t.translate("Music: 3", 0).as_deref(), Some("Música: 3"), "numbers are kept");
        assert_eq!(t.translate("Kael took Vulnerary", 0).as_deref(), Some("Vulnerary lo tomó Kael"), "numbered gaps reorder");
        assert_eq!(t.translate("Turn 4 - Player Phase", 0).as_deref(), Some("Turno 4 - Player Phase"));
        assert_eq!(t.translate("Nothing here", 0), None);
    }

    #[test]
    fn names_with_spaces_fill_one_gap() {
        let t = Table::parse("Iron Sword => Espada de hierro\n{} {}/{} => {} {}/{}\n");
        assert_eq!(t.translate("Iron Sword 30/45", 0).as_deref(), Some("Espada de hierro 30/45"));
    }

    #[test]
    fn spacing_around_pieces_is_kept() {
        let t = table();
        assert_eq!(t.translate("  On", 0).as_deref(), Some("  Sí"));
        assert_eq!(t.translate(" Now using Iron Axe.", 0).as_deref(), Some(" Ahora usa Iron Axe."));
    }

    #[test]
    fn the_whole_story_is_in_every_language() {
        use crate::logic::{campaign, stories, supports};
        let mut text: Vec<&str> = Vec::new();
        for n in 0..campaign::CHAPTER_COUNT {
            let def = campaign::chapter(n);
            text.push(def.title);
            text.extend(def.intro.iter().chain(def.outro.iter()).map(|l| l.text));
            text.extend(def.talks.iter().flat_map(|(_, ls)| ls.iter().map(|l| l.text)));
        }
        for talk in stories::base_talks() {
            text.push(talk.title);
            text.extend(talk.lines.iter().map(|l| l.text));
        }
        for pair in supports::pairs() {
            text.extend(pair.talks.iter().flatten().map(|l| l.text));
        }
        for name in campaign::all_hero_names() {
            text.extend(stories::bio(&name));
            text.push(stories::ending(&name));
        }
        for lang in ALL {
            let Some(src) = lang.source() else { continue };
            let t = Table::parse(src);
            let missing: Vec<&&str> = text.iter().filter(|s| !s.is_empty() && t.translate(s, 0).is_none()).collect();
            assert!(missing.is_empty(), "{}: {} story lines have no translation yet: {:#?}", lang.code(), missing.len(), missing);
        }
    }

    #[test]
    fn every_language_file_reads_cleanly() {
        for lang in ALL {
            let Some(src) = lang.source() else { continue };
            let mut seen = std::collections::HashSet::new();
            for (n, line) in src.lines().enumerate() {
                let l = line.trim();
                if l.is_empty() || l.starts_with('#') {
                    continue;
                }
                let (en, tr) = l.split_once("=>").unwrap_or_else(|| panic!("{}: line {} has no =>", lang.code(), n + 1));
                let (en, tr) = (en.trim(), tr.trim());
                assert!(!tr.is_empty(), "{}: line {} has no translation", lang.code(), n + 1);
                assert!(seen.insert(en.to_string()), "{}: line {} repeats {:?}", lang.code(), n + 1, en);
                let gaps_en = en.matches("{}").count();
                let gaps_tr = tr.matches('{').count();
                assert_eq!(gaps_en, gaps_tr, "{}: line {} ({:?}) has a different number of gaps", lang.code(), n + 1, en);
                assert!(!en.contains("{}{}"), "{}: line {} has two gaps side by side", lang.code(), n + 1);
                // Every letter must exist in the game's font.
                for c in tr.chars() {
                    assert!(super::super::font::has_glyph(c), "{}: line {} uses {:?}, which the font can't draw", lang.code(), n + 1, c);
                }
            }
        }
    }
}
