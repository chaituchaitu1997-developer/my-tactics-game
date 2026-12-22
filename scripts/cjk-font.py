#!/usr/bin/env python3
"""Bakes the Japanese / Chinese characters the game uses into small pixel atlases.

The game's own font (src/ui/font.rs) is hand-made and covers Latin and Cyrillic. Japanese
and Chinese need thousands of characters, so they come from Fusion Pixel Font 12px
(SIL Open Font License 1.1, github.com/TakWolf/fusion-pixel-font): only the characters
that appear in the language files are copied, one 12x12 cell each.

Re-run after changing assets/lang/ja.txt or zh.txt (a test fails if a character is missing):

    python3 scripts/cjk-font.py <folder with fusion-pixel-12px-proportional-ja.ttf and -zh_hans.ttf>

Writes assets/fonts/cjk_<ja|zh>.png (white glyphs on transparent, 64 per row) and
assets/fonts/cjk_<ja|zh>.txt (one line per cell: the character and its advance width).
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CELL, COLS, BASELINE = 12, 64, 10
FILES = {"ja": "fusion-pixel-12px-proportional-ja.ttf", "zh": "fusion-pixel-12px-proportional-zh_hans.ttf"}
# Shown in the language list whatever language is active.
ALWAYS = "日本語简体中文"


def needed(code):
    chars = set(ALWAYS)
    path = os.path.join(ROOT, "assets", "lang", code + ".txt")
    if os.path.exists(path):
        for line in open(path, encoding="utf-8"):
            if "=>" in line and not line.startswith("#"):
                chars.update(line.split("=>", 1)[1])
    # Latin, Cyrillic and the accented letters are drawn by the game's own font.
    return sorted(c for c in chars if (ord(c) > 0x2FF or c == "·") and not (0x400 <= ord(c) <= 0x4FF))


def bake(code, ttf):
    font = ImageFont.truetype(ttf, CELL)
    chars = needed(code)
    rows = (len(chars) + COLS - 1) // COLS
    atlas = Image.new("LA", (COLS * CELL, rows * CELL), (255, 0))
    lines = []
    for i, c in enumerate(chars):
        cell = Image.new("L", (CELL, CELL), 0)
        d = ImageDraw.Draw(cell)
        d.fontmode = "1"
        d.text((0, BASELINE), c, font=font, fill=255, anchor="ls")
        x, y = (i % COLS) * CELL, (i // COLS) * CELL
        atlas.paste(Image.merge("LA", (Image.new("L", (CELL, CELL), 255), cell)), (x, y))
        adv = max(1, min(CELL, round(font.getlength(c))))
        if cell.getbbox() is None and not c.isspace():
            print(f"  {code}: no glyph for {c!r} (U+{ord(c):04X})")
        lines.append(f"{c} {adv}")
    out = os.path.join(ROOT, "assets", "fonts", f"cjk_{code}")
    atlas.save(out + ".png", optimize=True)
    with open(out + ".txt", "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{code}: {len(chars)} characters -> {out}.png ({os.path.getsize(out + '.png') // 1024} KB)")


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else "."
    for code, name in FILES.items():
        bake(code, os.path.join(folder, name))
