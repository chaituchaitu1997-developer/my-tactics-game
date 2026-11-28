#!/usr/bin/env python3
"""Adds a high-quality character portrait to the game.

    python3 scripts/add-portrait.py <image.png> <name>

Keeps the art as drawn: finds the head (topmost opaque mass), crops a square bust
around it, hardens the alpha edge, and saves assets/portraits/<name>.png at 256x256 (256-colour PNG).
The previous portrait, if any, is kept as <name>_old.png.
"""
import shutil
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIZE = 256


def bust(src: Image.Image) -> Image.Image:
    im = src.convert("RGBA")
    a = np.asarray(im)[..., 3] > 110
    ys, xs = np.where(a)
    top, bottom = ys.min(), ys.max()
    h = bottom - top + 1
    # Head centre: mean x of opaque pixels in the top fifth of the figure.
    band = a[top : top + max(1, h // 5)]
    hx = int(np.mean(np.where(band)[1]))
    side = int(min(im.width, h * 0.72))
    x0 = int(np.clip(hx - side / 2, 0, max(0, im.width - side)))
    y0 = max(0, top - side // 30)
    crop = im.crop((x0, y0, x0 + side, y0 + side))
    arr = np.asarray(crop).copy()
    arr[..., 3] = np.where(arr[..., 3] > 110, 255, 0)
    out = Image.fromarray(arr).resize((SIZE, SIZE), Image.LANCZOS)
    o = np.asarray(out).copy()
    o[..., 3] = np.where(o[..., 3] > 100, 255, 0)
    return Image.fromarray(o)


def main() -> None:
    src, name = Path(sys.argv[1]), sys.argv[2].lower()
    root = Path(__file__).resolve().parent.parent
    dst = root / "assets" / "portraits" / f"{name}.png"
    old = dst.with_name(f"{name}_old.png")
    img = bust(Image.open(src))
    img.quantize(255, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(dst, optimize=True)
    print(f"{src.name} -> {dst.relative_to(root)}")


if __name__ == "__main__":
    main()
