//! Emberfall's own pixel font: 95 printable ASCII glyphs on a 5x9 grid (7 rows above the
//! baseline, 2 for descenders), plus accented letters for other languages, drawn from one
//! cached atlas texture. All text passes through `i18n::tr` here.
//! Hand-made for this game. Japanese and Chinese, which need thousands of characters, come
//! from small atlases baked by `scripts/cjk-font.py` (Fusion Pixel Font 12px, SIL OFL 1.1,
//! see `assets/fonts/OFL.txt`): only the characters the language files use.

use std::cell::RefCell;
use std::collections::HashMap;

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
const EXTRA: [(char, [&str; ROWS]); 7] = [
    ('¡', [".", ".", "#", ".", "#", "#", "#", "#", "#"]),
    ('¿', ["..#..", ".....", "..#..", ".#...", "#....", "#...#", ".###.", ".....", "....."]),
    ('ß', [".##..", "#..#.", "#..#.", "#.#..", "#..#.", "#...#", "#.##.", "#....", "....."]),
    ('œ', [".....", ".....", ".#.#.", "#.#.#", "#.###", "#.#..", ".#.##", ".....", "....."]),
    ('Œ', [".####", "#.#..", "#.#..", "#.###", "#.#..", "#.#..", ".####", ".....", "....."]),
    // Russian quotes.
    ('«', ["....", "....", ".#.#", "#.#.", ".#.#", "....", "....", "....", "...."]),
    ('»', ["....", "....", "#.#.", ".#.#", "#.#.", "....", "....", "....", "...."]),
];

/// Russian: every Cyrillic letter except Ё/ё and Й/й (built from a base + a mark below).
const CYRILLIC: [(char, [&str; ROWS]); 62] = [
    ('А', [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", ".....", "....."]),
    ('Б', ["#####", "#....", "#....", "####.", "#...#", "#...#", "####.", ".....", "....."]),
    ('В', ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####.", ".....", "....."]),
    ('Г', ["#####", "#....", "#....", "#....", "#....", "#....", "#....", ".....", "....."]),
    ('Д', [".###.", ".#.#.", ".#.#.", ".#.#.", ".#.#.", "#####", "#...#", ".....", "....."]),
    ('Е', ["#####", "#....", "#....", "####.", "#....", "#....", "#####", ".....", "....."]),
    ('Ж', ["#.#.#", "#.#.#", ".###.", "..#..", ".###.", "#.#.#", "#.#.#", ".....", "....."]),
    ('З', [".###.", "#...#", "....#", "..##.", "....#", "#...#", ".###.", ".....", "....."]),
    ('И', ["#...#", "#...#", "#..##", "#.#.#", "##..#", "#...#", "#...#", ".....", "....."]),
    ('К', ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#", ".....", "....."]),
    ('Л', ["..###", ".#..#", ".#..#", ".#..#", ".#..#", ".#..#", "#...#", ".....", "....."]),
    ('М', ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#", ".....", "....."]),
    ('Н', ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", ".....", "....."]),
    ('О', [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.", ".....", "....."]),
    ('П', ["#####", "#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".....", "....."]),
    ('Р', ["####.", "#...#", "#...#", "####.", "#....", "#....", "#....", ".....", "....."]),
    ('С', [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###.", ".....", "....."]),
    ('Т', ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", ".....", "....."]),
    ('У', ["#...#", "#...#", "#...#", ".####", "....#", "#...#", ".###.", ".....", "....."]),
    ('Ф', ["..#..", ".###.", "#.#.#", "#.#.#", ".###.", "..#..", "..#..", ".....", "....."]),
    ('Х', ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#", ".....", "....."]),
    ('Ц', ["#..#.", "#..#.", "#..#.", "#..#.", "#..#.", "#..#.", "#####", "....#", "....."]),
    ('Ч', ["#...#", "#...#", "#...#", ".####", "....#", "....#", "....#", ".....", "....."]),
    ('Ш', ["#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#####", ".....", "....."]),
    ('Щ', ["#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#####", "....#", "....."]),
    ('Ъ', ["##...", ".#...", ".#...", ".###.", ".#..#", ".#..#", ".###.", ".....", "....."]),
    ('Ы', ["#...#", "#...#", "#...#", "##..#", "#.#.#", "#.#.#", "##..#", ".....", "....."]),
    ('Ь', ["#....", "#....", "#....", "####.", "#...#", "#...#", "####.", ".....", "....."]),
    ('Э', [".###.", "#...#", "....#", "..###", "....#", "#...#", ".###.", ".....", "....."]),
    ('Ю', ["#..#.", "#.#.#", "#.#.#", "###.#", "#.#.#", "#.#.#", "#..#.", ".....", "....."]),
    ('Я', [".####", "#...#", "#...#", ".####", "..#.#", ".#..#", "#...#", ".....", "....."]),
    ('а', [".....", ".....", ".###.", "....#", ".####", "#...#", ".####", ".....", "....."]),
    ('б', ["...##", ".##..", "#....", "####.", "#...#", "#...#", ".###.", ".....", "....."]),
    ('в', [".....", ".....", "####.", "#...#", "####.", "#...#", "####.", ".....", "....."]),
    ('г', [".....", ".....", "#####", "#....", "#....", "#....", "#....", ".....", "....."]),
    // Descender feet, so it never reads as an "a".
    ('д', [".....", ".....", ".###.", ".#.#.", ".#.#.", ".#.#.", "#####", "#...#", "....."]),
    ('е', [".....", ".....", ".###.", "#...#", "#####", "#....", ".###.", ".....", "....."]),
    ('ж', [".....", ".....", "#.#.#", ".###.", "..#..", ".###.", "#.#.#", ".....", "....."]),
    ('з', [".....", ".....", ".###.", "#...#", "..##.", "#...#", ".###.", ".....", "....."]),
    ('и', [".....", ".....", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".....", "....."]),
    ('к', [".....", ".....", "#..#.", "#.#..", "##...", "#.#..", "#..#.", ".....", "....."]),
    ('л', [".....", ".....", "..###", ".#..#", ".#..#", ".#..#", "#...#", ".....", "....."]),
    ('м', [".....", ".....", "#...#", "##.##", "#.#.#", "#...#", "#...#", ".....", "....."]),
    ('н', [".....", ".....", "#...#", "#...#", "#####", "#...#", "#...#", ".....", "....."]),
    ('о', [".....", ".....", ".###.", "#...#", "#...#", "#...#", ".###.", ".....", "....."]),
    ('п', [".....", ".....", "#####", "#...#", "#...#", "#...#", "#...#", ".....", "....."]),
    ('р', [".....", ".....", "####.", "#...#", "#...#", "#...#", "####.", "#....", "#...."]),
    ('с', [".....", ".....", ".###.", "#....", "#....", "#....", ".###.", ".....", "....."]),
    ('т', [".....", ".....", "#####", "..#..", "..#..", "..#..", "..#..", ".....", "....."]),
    ('у', [".....", ".....", "#...#", "#...#", "#...#", "#...#", ".####", "....#", ".###."]),
    ('ф', [".....", "..#..", ".###.", "#.#.#", "#.#.#", "#.#.#", ".###.", "..#..", "....."]),
    ('х', [".....", ".....", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", ".....", "....."]),
    ('ц', [".....", ".....", "#..#.", "#..#.", "#..#.", "#..#.", "#####", "....#", "....."]),
    ('ч', [".....", ".....", "#...#", "#...#", ".####", "....#", "....#", ".....", "....."]),
    ('ш', [".....", ".....", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#####", ".....", "....."]),
    ('щ', [".....", ".....", "#.#.#", "#.#.#", "#.#.#", "#.#.#", "#####", "....#", "....."]),
    ('ъ', [".....", ".....", "##...", ".#...", ".###.", ".#..#", ".###.", ".....", "....."]),
    ('ы', [".....", ".....", "#...#", "#...#", "##..#", "#.#.#", "##..#", ".....", "....."]),
    ('ь', [".....", ".....", "#....", "#....", "####.", "#...#", "####.", ".....", "....."]),
    ('э', [".....", ".....", ".###.", "#...#", "..###", "#...#", ".###.", ".....", "....."]),
    ('ю', [".....", ".....", "#..#.", "#.#.#", "###.#", "#.#.#", "#..#.", ".....", "....."]),
    ('я', [".....", ".....", ".####", "#...#", ".####", ".#..#", "#...#", ".....", "....."]),
];

/// Cyrillic letters with a mark: (letter, base, mark). The base is a Latin or Cyrillic glyph.
const CYR_MARKED: [(char, char, Mark); 4] = [('Ё', 'E', Mark::Diaeresis), ('ё', 'e', Mark::Diaeresis), ('Й', 'И', Mark::Breve), ('й', 'и', Mark::Breve)];

#[derive(Clone, Copy)]
enum Mark {
    Acute,
    Grave,
    Circumflex,
    Diaeresis,
    Tilde,
    Cedilla,
    Breve,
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
            Mark::Breve => &["#.#", ".#."],
        }
    }
}

#[cfg(test)]
const GLYPH_COUNT: usize = 95 + ACCENTED.len() + EXTRA.len() + CYRILLIC.len() + CYR_MARKED.len();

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
        let g = add_mark(ascii(&GLYPHS[glyph_index(base)]), base, mark);
        out.push(g);
    }
    for (_, g) in EXTRA.iter() {
        out.push(ascii(g));
    }
    for (_, g) in CYRILLIC.iter() {
        out.push(ascii(g));
    }
    for (_, base, mark) in CYR_MARKED {
        let g = add_mark(out[glyph_index(base)].clone(), base, mark);
        out.push(g);
    }
    out
}

/// Puts `mark` on a copy of the base letter's glyph.
fn add_mark(mut g: Vec<Vec<bool>>, base: char, mark: Mark) -> Vec<Vec<bool>> {
    {
        let w = g[PAD].len();
        let lower = base.is_lowercase();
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
    }
    g
}

struct Atlas {
    tex: Texture2D,
    widths: Vec<u8>,
}

thread_local! {
    static ATLAS: RefCell<Option<Atlas>> = const { RefCell::new(None) };
}

fn glyph_index(c: char) -> usize {
    own_glyph(c).unwrap_or(('?' as u32 - 32) as usize)
}

/// The game's own glyph for `c`, if it has one.
fn own_glyph(c: char) -> Option<usize> {
    let code = c as u32;
    if (32..127).contains(&code) {
        return Some((code - 32) as usize);
    }
    if let Some(i) = ACCENTED.iter().position(|a| a.0 == c) {
        return Some(95 + i);
    }
    if let Some(i) = EXTRA.iter().position(|e| e.0 == c) {
        return Some(95 + ACCENTED.len() + i);
    }
    if let Some(i) = CYRILLIC.iter().position(|e| e.0 == c) {
        return Some(95 + ACCENTED.len() + EXTRA.len() + i);
    }
    if let Some(i) = CYR_MARKED.iter().position(|e| e.0 == c) {
        return Some(95 + ACCENTED.len() + EXTRA.len() + CYRILLIC.len() + i);
    }
    None
}

/// Big (12x12) glyph sets for Japanese and Chinese: (atlas image, cell list).
const BIG_SETS: [(&[u8], &str); 2] = [
    (include_bytes!("../../assets/fonts/cjk_ja.png"), include_str!("../../assets/fonts/cjk_ja.txt")),
    (include_bytes!("../../assets/fonts/cjk_zh.png"), include_str!("../../assets/fonts/cjk_zh.txt")),
];
const BIG_CELL: usize = 12;

/// Japanese/Chinese glyphs are 12 px tall against the Latin font's 7 px capitals, so they
/// are drawn at three quarters of the text scale to sit with Latin text. (Not rounded:
/// the camera often draws text at scale 1 on a high-density screen.)
fn big_scale(k: f32) -> f32 {
    k * 0.75
}
const BIG_COLS: usize = 64;

/// Where a big glyph lives: (set, cell, advance width in font pixels).
type BigGlyph = (usize, usize, u8);

thread_local! {
    static BIG_MAPS: Vec<HashMap<char, (usize, u8)>> = BIG_SETS
        .iter()
        .map(|(_, list)| {
            list.lines()
                .enumerate()
                .filter_map(|(i, l)| {
                    let mut it = l.chars();
                    let c = it.next()?;
                    let adv = it.as_str().trim().parse().ok()?;
                    Some((c, (i, adv)))
                })
                .collect()
        })
        .collect();
    static BIG_TEX: RefCell<Vec<Option<Texture2D>>> = const { RefCell::new(Vec::new()) };
}

/// A Japanese or Chinese glyph for `c`. The player's language decides which set's
/// shapes win (the same character is drawn a little differently in each).
fn big_glyph(c: char) -> Option<BigGlyph> {
    let order = if super::i18n::current() == super::i18n::Lang::Japanese { [0, 1] } else { [1, 0] };
    BIG_MAPS.with(|maps| order.into_iter().find_map(|set| maps[set].get(&c).map(|&(i, adv)| (set, i, adv))))
}

fn big_texture(set: usize) -> Texture2D {
    BIG_TEX.with(|t| {
        let mut t = t.borrow_mut();
        if t.is_empty() {
            t.resize(BIG_SETS.len(), None);
        }
        t[set]
            .get_or_insert_with(|| {
                let tex = Texture2D::from_file_with_format(BIG_SETS[set].0, Some(ImageFormat::Png));
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    })
}

/// True when the font can draw `c` (anything else shows as '?'). Checked by the
/// language-file test.
#[cfg(test)]
pub fn has_glyph(c: char) -> bool {
    own_glyph(c).is_some() || big_glyph(c).is_some()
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
            w += match (own_glyph(c), big_glyph(c)) {
                (None, Some((_, _, adv))) => adv as f32 * big_scale(k),
                (i, _) => (ws[i.unwrap_or_else(|| glyph_index('?'))] as f32 + 1.0) * k,
            };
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
            if own_glyph(ch).is_none() {
                if let Some((set, cell, adv)) = big_glyph(ch) {
                    // 12x12 cell, its baseline 10 rows down: the same as the atlas cell
                    // (accent headroom + 7 rows above the baseline).
                    let (sx, sy) = (((cell % BIG_COLS) * BIG_CELL) as f32, ((cell / BIG_COLS) * BIG_CELL) as f32);
                    let bw = (adv as f32).min(BIG_CELL as f32);
                    let bk = big_scale(k);
                    let btop = (top + 10.0 * (k - bk)).round();
                    draw_texture_ex(
                        &big_texture(set),
                        cx,
                        btop,
                        c,
                        DrawTextureParams { dest_size: Some(vec2(bw * bk, BIG_CELL as f32 * bk)), source: Some(Rect::new(sx, sy, bw, BIG_CELL as f32)), ..Default::default() },
                    );
                    cx += adv as f32 * bk;
                    continue;
                }
            }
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
