//! Emberfall's own pixel font: 95 printable ASCII glyphs on a 5x9 grid (7 rows above the
//! baseline, 2 for descenders), plus accented letters for other languages, drawn from one
//! cached atlas texture. All text passes through `i18n::tr` here.
//! Hand-made for this game; no external font files.

use std::cell::RefCell;

use macroquad::prelude::*;

const ROWS: usize = 9;
const CELL: usize = 6; // atlas cell width (5 + 1 spacing)
const BASELINE: f32 = 7.0;

/// Glyphs for ' '..='~'. Each is 9 rows; '#' is ink. Width is trimmed to the inked columns.
const GLYPHS: [[&str; ROWS]; 95] = [
    ["...", "...", "...", "...", "...", "...", "...", "...", "..."], // space
    ["#", "#", "#", "#", "#", ".", "#", ".", "."],                    // !
    ["#.#", "#.#", "...", "...", "...", "...", "...", "...", "..."],  // "
    [".#.#.", "#####", ".#.#.", ".#.#.", "#####", ".#.#.", ".....", ".....", "....."], // #
    ["..#..", ".####", "#.#..", ".###.", "..#.#", "####.", "..#..", ".....", "....."], // $
    ["##..#", "##.#.", "...#.", "..#..", ".#...", ".#.##", "#..##", ".....", "....."], // %
    [".##..", "#..#.", "#.#..", ".#...", "#.#.#", "#..#.", ".##.#", ".....", "....."], // &
    ["#", "#", ".", ".", ".", ".", ".", ".", "."],                    // '
    [".#", "#.", "#.", "#.", "#.", "#.", ".#", "..", ".."],           // (
    ["#.", ".#", ".#", ".#", ".#", ".#", "#.", "..", ".."],           // )
    [".....", "#.#.#", ".###.", "#####", ".###.", "#.#.#", ".....", ".....", "....."], // *
    [".....", "..#..", "..#..", "#####", "..#..", "..#..", ".....", ".....", "....."], // +
    ["..", "..", "..", "..", "..", ".#", ".#", "#.", ".."],           // ,
    ["....", "....", "....", "####", "....", "....", "....", "....", "...."], // -
    [".", ".", ".", ".", ".", ".", "#", ".", "."],                    // .
    ["....#", "...#.", "...#.", "..#..", ".#...", ".#...", "#....", ".....", "....."], // /
    [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###.", ".....", "....."], // 0
    ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.", ".....", "....."], // 1
    [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####", ".....", "....."], // 2
    ["####.", "....#", "....#", ".###.", "....#", "....#", "####.", ".....", "....."], // 3
    ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.", ".....", "....."], // 4
    ["#####", "#....", "####.", "....#", "....#", "#...#", ".###.", ".....", "....."], // 5
    [".###.", "#....", "#....", "####.", "#...#", "#...#", ".###.", ".....", "....."], // 6
    ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...", ".....", "....."], // 7
    [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.", ".....", "....."], // 8
    [".###.", "#...#", "#...#", ".####", "....#", "....#", ".###.", ".....", "....."], // 9
    [".", "#", ".", ".", ".", "#", ".", ".", "."],                    // :
    ["..", ".#", "..", "..", "..", ".#", ".#", "#.", ".."],           // ;
    ["...#", "..#.", ".#..", "#...", ".#..", "..#.", "...#", "....", "...."], // <
    [".....", ".....", "#####", ".....", "#####", ".....", ".....", ".....", "....."], // =
    ["#...", ".#..", "..#.", "...#", "..#.", ".#..", "#...", "....", "...."], // >
    [".###.", "#...#", "....#", "...#.", "..#..", ".....", "..#..", ".....", "....."], // ?
    [".###.", "#...#", "#.###", "#.#.#", "#.###", "#....", ".###.", ".....", "....."], // @
    [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", ".....", "....."], // A
    ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####.", ".....", "....."], // B
    [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###.", ".....", "....."], // C
    ["####.", "#...#", "#...#", "#...#", "#...#", "#...#", "####.", ".....", "....."], // D
    ["#####", "#....", "#....", "####.", "#....", "#....", "#####", ".....", "....."], // E
    ["#####", "#....", "#....", "####.", "#....", "#....", "#....", ".....", "....."], // F
    [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####", ".....", "....."], // G
    ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", ".....", "....."], // H
    ["###", ".#.", ".#.", ".#.", ".#.", ".#.", "###", "...", "..."],  // I
    ["..###", "...#.", "...#.", "...#.", "#..#.", "#..#.", ".##..", ".....", "....."], // J
    ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#", ".....", "....."], // K
    ["#....", "#....", "#....", "#....", "#....", "#....", "#####", ".....", "....."], // L
    ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#", ".....", "....."], // M
    ["#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", "#...#", ".....", "....."], // N
    [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.", ".....", "....."], // O
    ["####.", "#...#", "#...#", "####.", "#....", "#....", "#....", ".....", "....."], // P
    [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#", ".....", "....."], // Q
    ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#", ".....", "....."], // R
    [".####", "#....", "#....", ".###.", "....#", "....#", "####.", ".....", "....."], // S
    ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", ".....", "....."], // T
    ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.", ".....", "....."], // U
    ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#..", ".....", "....."], // V
    ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#", ".....", "....."], // W
    ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#", ".....", "....."], // X
    ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#..", ".....", "....."], // Y
    ["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####", ".....", "....."], // Z
    ["##", "#.", "#.", "#.", "#.", "#.", "##", "..", ".."],           // [
    ["#....", ".#...", ".#...", "..#..", "...#.", "...#.", "....#", ".....", "....."], // backslash
    ["##", ".#", ".#", ".#", ".#", ".#", "##", "..", ".."],           // ]
    ["..#..", ".#.#.", "#...#", ".....", ".....", ".....", ".....", ".....", "....."], // ^
    [".....", ".....", ".....", ".....", ".....", ".....", ".....", "#####", "....."], // _
    ["#.", ".#", "..", "..", "..", "..", "..", "..", ".."],           // `
    [".....", ".....", ".###.", "....#", ".####", "#...#", ".####", ".....", "....."], // a
    ["#....", "#....", "####.", "#...#", "#...#", "#...#", "####.", ".....", "....."], // b
    [".....", ".....", ".###.", "#....", "#....", "#....", ".###.", ".....", "....."], // c
    ["....#", "....#", ".####", "#...#", "#...#", "#...#", ".####", ".....", "....."], // d
    [".....", ".....", ".###.", "#...#", "#####", "#....", ".###.", ".....", "....."], // e
    ["..##", ".#..", "###.", ".#..", ".#..", ".#..", ".#..", "....", "...."], // f
    [".....", ".....", ".####", "#...#", "#...#", "#...#", ".####", "....#", ".###."], // g
    ["#....", "#....", "####.", "#...#", "#...#", "#...#", "#...#", ".....", "....."], // h
    [".#.", "...", "##.", ".#.", ".#.", ".#.", "###", "...", "..."],  // i
    ["..#", "...", ".##", "..#", "..#", "..#", "..#", "#.#", ".#."],  // j
    ["#....", "#....", "#..#.", "#.#..", "##...", "#.#..", "#..#.", ".....", "....."], // k
    ["##.", ".#.", ".#.", ".#.", ".#.", ".#.", "###", "...", "..."],  // l
    [".....", ".....", "##.#.", "#.#.#", "#.#.#", "#.#.#", "#.#.#", ".....", "....."], // m
    [".....", ".....", "####.", "#...#", "#...#", "#...#", "#...#", ".....", "....."], // n
    [".....", ".....", ".###.", "#...#", "#...#", "#...#", ".###.", ".....", "....."], // o
    [".....", ".....", "####.", "#...#", "#...#", "#...#", "####.", "#....", "#...."], // p
    [".....", ".....", ".####", "#...#", "#...#", "#...#", ".####", "....#", "....#"], // q
    [".....", ".....", "#.##.", "##..#", "#....", "#....", "#....", ".....", "....."], // r
    [".....", ".....", ".####", "#....", ".###.", "....#", "####.", ".....", "....."], // s
    [".#...", ".#...", "####.", ".#...", ".#...", ".#..#", "..##.", ".....", "....."], // t
    [".....", ".....", "#...#", "#...#", "#...#", "#...#", ".####", ".....", "....."], // u
    [".....", ".....", "#...#", "#...#", "#...#", ".#.#.", "..#..", ".....", "....."], // v
    [".....", ".....", "#...#", "#...#", "#.#.#", "#.#.#", ".#.#.", ".....", "....."], // w
    [".....", ".....", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", ".....", "....."], // x
    [".....", ".....", "#...#", "#...#", "#...#", "#...#", ".####", "....#", ".###."], // y
    [".....", ".....", "#####", "...#.", "..#..", ".#...", "#####", ".....", "....."], // z
    ["..#", ".#.", ".#.", "#..", ".#.", ".#.", "..#", "...", "..."],  // {
    ["#", "#", "#", "#", "#", "#", "#", "#", "#"],                    // |
    ["#..", ".#.", ".#.", "..#", ".#.", ".#.", "#..", "...", "..."],  // }
    [".....", ".....", ".#...", "#.#.#", "...#.", ".....", ".....", ".....", "....."], // ~
];

/// Rows of empty space above each atlas cell, so capitals can carry accents (Á, É, Ñ).
const PAD: usize = 3;
/// Atlas cell height: the 9 glyph rows plus the accent headroom.
const CELL_H: usize = ROWS + PAD;

/// Letters made from a base glyph plus a mark: (letter, base, mark).
/// Covers Spanish, plus the accents French, Portuguese, German and Italian need.
const ACCENTED: [(char, char, Mark); 48] = [
    ('á', 'a', Mark::Acute), ('é', 'e', Mark::Acute), ('í', 'i', Mark::Acute), ('ó', 'o', Mark::Acute), ('ú', 'u', Mark::Acute),
    ('à', 'a', Mark::Grave), ('è', 'e', Mark::Grave), ('ì', 'i', Mark::Grave), ('ò', 'o', Mark::Grave), ('ù', 'u', Mark::Grave),
    ('â', 'a', Mark::Circumflex), ('ê', 'e', Mark::Circumflex), ('î', 'i', Mark::Circumflex), ('ô', 'o', Mark::Circumflex), ('û', 'u', Mark::Circumflex),
    ('ä', 'a', Mark::Diaeresis), ('ë', 'e', Mark::Diaeresis), ('ï', 'i', Mark::Diaeresis), ('ö', 'o', Mark::Diaeresis), ('ü', 'u', Mark::Diaeresis),
    ('ã', 'a', Mark::Tilde), ('õ', 'o', Mark::Tilde), ('ñ', 'n', Mark::Tilde), ('ç', 'c', Mark::Cedilla),
    ('Á', 'A', Mark::Acute), ('É', 'E', Mark::Acute), ('Í', 'I', Mark::Acute), ('Ó', 'O', Mark::Acute), ('Ú', 'U', Mark::Acute),
    ('À', 'A', Mark::Grave), ('È', 'E', Mark::Grave), ('Ì', 'I', Mark::Grave), ('Ò', 'O', Mark::Grave), ('Ù', 'U', Mark::Grave),
    ('Â', 'A', Mark::Circumflex), ('Ê', 'E', Mark::Circumflex), ('Î', 'I', Mark::Circumflex), ('Ô', 'O', Mark::Circumflex), ('Û', 'U', Mark::Circumflex),
    ('Ä', 'A', Mark::Diaeresis), ('Ë', 'E', Mark::Diaeresis), ('Ï', 'I', Mark::Diaeresis), ('Ö', 'O', Mark::Diaeresis), ('Ü', 'U', Mark::Diaeresis),
    ('Ã', 'A', Mark::Tilde), ('Õ', 'O', Mark::Tilde), ('Ñ', 'N', Mark::Tilde), ('Ç', 'C', Mark::Cedilla),
];

/// Whole extra glyphs (9 rows like the ASCII ones): Spanish's opening marks, German ß,
/// French œ.
const EXTRA: [(char, [&str; ROWS]); 5] = [
    ('¡', [".", ".", "#", ".", "#", "#", "#", "#", "#"]),
    ('¿', ["..#..", ".....", "..#..", ".#...", "#....", "#...#", ".###.", ".....", "....."]),
    ('ß', [".##..", "#..#.", "#..#.", "#.#..", "#..#.", "#...#", "#.##.", "#....", "....."]),
    ('œ', [".....", ".....", ".#.#.", "#.#.#", "#.###", "#.#..", ".#.##", ".....", "....."]),
    ('Œ', [".####", "#.#..", "#.#..", "#.###", "#.#..", "#.#..", ".####", ".....", "....."]),
];

#[derive(Clone, Copy)]
enum Mark {
    Acute,
    Grave,
    Circumflex,
    Diaeresis,
    Tilde,
    Cedilla,
}

impl Mark {
    /// The mark's pixel rows (centred over the letter).
    fn rows(self) -> &'static [&'static str] {
        match self {
            Mark::Acute => &["..#", ".#."],
            Mark::Grave => &["#..", ".#."],
            Mark::Circumflex => &[".#.", "#.#"],
            Mark::Diaeresis => &["#.#"],
            Mark::Tilde => &[".#.#", "#.#."],
            Mark::Cedilla => &[".#.", "#.."],
        }
    }
}

#[cfg(test)]
const GLYPH_COUNT: usize = 95 + ACCENTED.len() + EXTRA.len();

/// Every glyph as CELL_H rows of '#'/'.', all PAD-shifted, built once.
fn build_glyphs() -> Vec<Vec<Vec<bool>>> {
    let ascii = |g: &[&str; ROWS]| -> Vec<Vec<bool>> {
        let w = g[0].len();
        let mut rows = vec![vec![false; w]; CELL_H];
        for (y, row) in g.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                rows[y + PAD][x] = ch == '#';
            }
        }
        rows
    };
    let mut out: Vec<Vec<Vec<bool>>> = GLYPHS.iter().map(ascii).collect();
    for (_, base, mark) in ACCENTED {
        let mut g = ascii(&GLYPHS[glyph_index(base)]);
        let w = g[PAD].len();
        let lower = base.is_ascii_lowercase();
        if base == 'i' {
            // Dotless i under the mark.
            for row in g.iter_mut().take(PAD + 2) {
                row.iter_mut().for_each(|p| *p = false);
            }
        }
        let rows = mark.rows();
        let mw = rows[0].len();
        let x0 = w.saturating_sub(mw) / 2;
        // Lowercase: in the two free rows above the x-height. Capitals: in the headroom,
        // one blank row above the letter. Cedilla: below the baseline.
        let y0 = match mark {
            Mark::Cedilla => PAD + BASELINE as usize,
            Mark::Diaeresis if lower => PAD + 1,
            Mark::Diaeresis => PAD - 2,
            _ if lower => PAD,
            _ => PAD - 3,
        };
        for (dy, row) in rows.iter().enumerate() {
            for (dx, ch) in row.chars().enumerate() {
                if ch == '#' && x0 + dx < w {
                    g[y0 + dy][x0 + dx] = true;
                }
            }
        }
        out.push(g);
    }
    for (_, g) in EXTRA.iter() {
        out.push(ascii(g));
    }
    out
}

struct Atlas {
    tex: Texture2D,
    widths: Vec<u8>,
}

thread_local! {
    static ATLAS: RefCell<Option<Atlas>> = const { RefCell::new(None) };
}

fn glyph_index(c: char) -> usize {
    let code = c as u32;
    if (32..127).contains(&code) {
        return (code - 32) as usize;
    }
    if let Some(i) = ACCENTED.iter().position(|a| a.0 == c) {
        return 95 + i;
    }
    if let Some(i) = EXTRA.iter().position(|e| e.0 == c) {
        return 95 + ACCENTED.len() + i;
    }
    ('?' as u32 - 32) as usize
}

/// True when the font can draw `c` (anything else shows as '?'). Checked by the
/// language-file test.
#[cfg(test)]
pub fn has_glyph(c: char) -> bool {
    c == '?' || glyph_index(c) != glyph_index('?')
}

/// Inked width of each glyph (space is 3).
fn widths() -> Vec<u8> {
    build_glyphs().iter().map(|g| g[0].len() as u8).collect()
}

const COLS: usize = 16;

fn with_atlas<R>(f: impl FnOnce(&Atlas) -> R) -> R {
    ATLAS.with(|a| {
        if a.borrow().is_none() {
            let glyphs = build_glyphs();
            let rows = glyphs.len().div_ceil(COLS);
            let (aw, ah) = (COLS * CELL, rows * CELL_H);
            let mut px = vec![0u8; aw * ah * 4];
            for (i, g) in glyphs.iter().enumerate() {
                let (cx, cy) = ((i % COLS) * CELL, (i / COLS) * CELL_H);
                for (y, row) in g.iter().enumerate() {
                    for (x, ink) in row.iter().enumerate() {
                        if *ink {
                            let o = ((cy + y) * aw + cx + x) * 4;
                            px[o..o + 4].copy_from_slice(&[255, 255, 255, 255]);
                        }
                    }
                }
            }
            let tex = Texture2D::from_rgba8(aw as u16, ah as u16, &px);
            tex.set_filter(FilterMode::Nearest);
            *a.borrow_mut() = Some(Atlas { tex, widths: glyphs.iter().map(|g| g[0].len() as u8).collect() });
        }
        f(a.borrow().as_ref().unwrap())
    })
}

/// Pixel scale for a requested text size (about the old TrueType size).
pub fn scale(size: f32) -> f32 {
    // Half-steps, so text that must shrink to fit loses a little, not a whole size.
    ((size / 10.0) * 2.0).round().max(2.0) / 2.0
}

/// Width in screen pixels of `s` (in the player's language) at `size`.
pub fn width(s: &str, size: f32) -> f32 {
    raw_width(&super::i18n::tr(s), size)
}

/// Width of `s` exactly as written (no translation).
fn raw_width(s: &str, size: f32) -> f32 {
    let k = scale(size);
    let mut w = 0.0;
    WIDTHS.with(|ws| {
        for c in s.chars() {
            w += (ws[glyph_index(c)] as f32 + 1.0) * k;
        }
    });
    (w - k).max(0.0)
}

thread_local! {
    static WIDTHS: Vec<u8> = widths();
}

/// Draws `s` (in the player's language) with its baseline at `y` (like macroquad's draw_text).
pub fn draw(s: &str, x: f32, y: f32, size: f32, c: Color) {
    draw_raw(&super::i18n::tr(s), x, y, size, c);
}

/// Draws `s` exactly as given: for text already translated and cut short (the story's
/// letter-by-letter reveal), which must not be looked up again.
pub fn draw_raw(s: &str, x: f32, y: f32, size: f32, c: Color) {
    let k = scale(size);
    let x0 = x.round();
    let top = (y - (BASELINE + PAD as f32) * k).round();
    with_atlas(|a| {
        let mut cx = x0;
        for ch in s.chars() {
            let i = glyph_index(ch);
            let gw = a.widths[i] as f32;
            if ch != ' ' {
                let (sx, sy) = (((i % COLS) * CELL) as f32, ((i / COLS) * CELL_H) as f32);
                draw_texture_ex(
                    &a.tex,
                    cx,
                    top,
                    c,
                    DrawTextureParams { dest_size: Some(vec2(gw * k, CELL_H as f32 * k)), source: Some(Rect::new(sx, sy, gw, CELL_H as f32)), ..Default::default() },
                );
            }
            cx += (gw + 1.0) * k;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_well_formed() {
        for (i, g) in GLYPHS.iter().enumerate() {
            let w = g[0].len();
            assert!(w > 0 && w <= 5, "glyph {} width {}", (i as u8 + 32) as char, w);
            for row in g {
                assert_eq!(row.len(), w, "glyph {:?} has ragged rows", (i as u8 + 32) as char);
                assert!(row.chars().all(|c| c == '#' || c == '.'));
            }
            if i != 0 {
                assert!(g.iter().any(|r| r.contains('#')), "glyph {:?} is empty", (i as u8 + 32) as char);
            }
        }
        for (c, g) in EXTRA.iter() {
            assert!(g.iter().all(|r| r.len() == g[0].len()), "glyph {:?} has ragged rows", c);
        }
        assert_eq!(build_glyphs().len(), GLYPH_COUNT);
    }

    #[test]
    fn widths_follow_glyphs() {
        assert_eq!(widths()[glyph_index('i')], 3);
        assert_eq!(widths()[glyph_index('M')], 5);
        assert_eq!(glyph_index('→'), glyph_index('?'), "unknown characters show as ?");
    }

    #[test]
    fn accented_letters_have_their_own_glyphs() {
        let g = build_glyphs();
        for c in "áéíóúñüÁÉÍÓÚÑÜ¡¿çÇãõâêôàßœŒäöÄÖèìòù".chars() {
            let i = glyph_index(c);
            assert!(i >= 95, "{} falls back to ?", c);
        }
        // The mark adds ink above the base letter; the letter itself is unchanged below.
        let (a, aa) = (&g[glyph_index('a')], &g[glyph_index('á')]);
        assert!(aa[PAD].iter().any(|p| *p) && !a[PAD].iter().any(|p| *p));
        assert_eq!(a[PAD + 2..], aa[PAD + 2..]);
        // Capital marks sit in the headroom, clear of the letter.
        let ea = &g[glyph_index('É')];
        assert!(ea[..PAD].iter().flatten().any(|p| *p));
        assert_eq!(ea[PAD..], g[glyph_index('E')][PAD..]);
        // í loses the dot of i (row 0, middle column) under its accent.
        assert!(g[glyph_index('i')][PAD][1]);
        assert!(!g[glyph_index('í')][PAD][1]);
    }
}
