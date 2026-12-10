#!/usr/bin/env python3
"""NOTE (10 Dec 2026): the real icon is now hand-made art (assets/icon-1024.png); running
this script would overwrite it with the old placeholder - don't, unless you want that.

Generates the placeholder launcher icon (pixel-art sword + ember on a shield).

    python3 scripts/make-icon.py

Writes res/mipmap-*/ic_launcher.png (Android) and assets/icon-512.png.
To use your own art instead, just replace those PNGs (keep the file names).
"""
from pathlib import Path
from PIL import Image, ImageDraw

N = 32  # logical pixel grid
img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# Rounded night-sky tile with a vertical gradient.
for y in range(N):
    t = y / (N - 1)
    c = (int(22 + 40 * t), int(18 + 14 * t), int(48 + 30 * t), 255)
    d.line([(0, y), (N - 1, y)], fill=c)
mask = Image.new("L", (N, N), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, N - 1, N - 1], radius=6, fill=255)
img.putalpha(mask)

GOLD, GOLD_D = (238, 194, 76, 255), (160, 112, 40, 255)
STEEL, STEEL_L, STEEL_D = (190, 200, 214, 255), (240, 244, 250, 255), (110, 120, 140, 255)
RED, ORANGE, YELLOW = (200, 50, 40, 255), (240, 120, 40, 255), (255, 214, 90, 255)
LEATHER = (110, 64, 36, 255)
INK = (14, 10, 24, 255)

# Gold frame.
d.rounded_rectangle([1, 1, N - 2, N - 2], radius=5, outline=GOLD_D)
d.rounded_rectangle([2, 2, N - 3, N - 3], radius=4, outline=GOLD)

# Shield.
shield = [(9, 9), (23, 9), (23, 17), (16, 26), (9, 17)]
d.polygon([(x, y + 1) for x, y in shield], fill=INK)
d.polygon(shield, fill=(50, 70, 150, 255), outline=GOLD)
d.line([(16, 10), (16, 24)], fill=(70, 96, 190, 255))

# Sword (vertical, point down over the shield).
d.rectangle([15, 6, 17, 22], fill=STEEL)
d.line([(15, 6), (15, 22)], fill=STEEL_L)
d.line([(17, 6), (17, 22)], fill=STEEL_D)
d.polygon([(15, 23), (17, 23), (16, 26)], fill=STEEL)
d.rectangle([11, 5, 21, 6], fill=GOLD)          # cross-guard
d.point([(11, 6), (21, 6)], fill=GOLD_D)
d.rectangle([15, 2, 17, 4], fill=LEATHER)       # grip
d.point((16, 1), fill=GOLD)                     # pommel

# Ember flame at the guard.
for (x, y, c) in [(16, 8, YELLOW), (15, 9, ORANGE), (17, 9, ORANGE), (16, 9, YELLOW),
                  (14, 10, RED), (18, 10, RED), (15, 10, ORANGE), (17, 10, ORANGE), (16, 10, YELLOW),
                  (16, 11, ORANGE)]:
    d.point((x, y), fill=c)
# Sparks.
for p in [(7, 6), (25, 7), (24, 23), (8, 24), (26, 14)]:
    d.point(p, fill=YELLOW)

root = Path(__file__).resolve().parent.parent
big = img.resize((N * 16, N * 16), Image.NEAREST)  # 512 px
(root / "assets").mkdir(exist_ok=True)
big.save(root / "assets" / "icon-512.png")
for name, px in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)]:
    out = root / "res" / f"mipmap-{name}"
    out.mkdir(parents=True, exist_ok=True)
    big.resize((px, px), Image.LANCZOS if px % N else Image.NEAREST).save(out / "ic_launcher.png")
print("icons written")
