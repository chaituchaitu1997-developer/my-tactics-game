#!/usr/bin/env python3
"""Turns AI-generated "pixel art" portraits into clean, true pixel art for the game.

    python3 scripts/clean-portraits.py <source_dir> [grid]

For each <NN>_<Name>_<Class>.png in source_dir it writes assets/portraits/<name>.png:
  1. Hard alpha: soft, semi-transparent edges become fully opaque or fully transparent.
  2. White halo removal: the light fringe that background removal leaves around the figure.
  3. Re-gridding to `grid` x `grid` cells (default 96), each cell taking its dominant colour,
     so every "pixel" is a crisp single-colour square instead of a blurry blob.
  4. Palette reduction (48 colours) to remove JPEG-like colour noise.
  5. A 1-px dark outline around the silhouette.
The game draws these with nearest-neighbour filtering, so they stay sharp at any size.

File names: "NN_Name_Class.png" -> "name.png". "_2" variants are written as
"<name>_alt.png" so either version can be chosen later.
"""
import re
import sys
from pathlib import Path

import numpy as np
from PIL import Image

PALETTE = 48


def dominant(cell: np.ndarray) -> np.ndarray:
    """Most common colour of the opaque pixels in a cell (coarsely binned), else transparent."""
    a = cell[..., 3] > 127
    if a.mean() < 0.5:
        return np.array([0, 0, 0, 0], np.uint8)
    px = cell[a][:, :3].astype(int)
    keys = (px[:, 0] // 12) * 10000 + (px[:, 1] // 12) * 100 + (px[:, 2] // 12)
    vals, counts = np.unique(keys, return_counts=True)
    top = vals[np.argmax(counts)]
    sel = px[keys == top]
    return np.array([*np.median(sel, axis=0).astype(np.uint8), 255], np.uint8)


def clean(src: Path, grid: int) -> Image.Image:
    im = np.asarray(Image.open(src).convert("RGBA")).copy()
    h, w = im.shape[:2]
    # 1. hard alpha
    im[..., 3] = np.where(im[..., 3] > 127, 255, 0)
    # 2. halo: very light, low-saturation pixels touching transparency, peeled a few times
    for _ in range(6):
        op = im[..., 3] > 0
        near = np.zeros_like(op)
        near[1:, :] |= ~op[:-1, :]
        near[:-1, :] |= ~op[1:, :]
        near[:, 1:] |= ~op[:, :-1]
        near[:, :-1] |= ~op[:, 1:]
        rgb = im[..., :3].astype(int)
        light = (rgb.min(-1) > 200) & (rgb.max(-1) - rgb.min(-1) < 40)
        peel = op & near & light
        if not peel.any():
            break
        im[peel, 3] = 0
    # 3. regrid
    out = np.zeros((grid, grid, 4), np.uint8)
    ys = np.linspace(0, h, grid + 1).astype(int)
    xs = np.linspace(0, w, grid + 1).astype(int)
    for j in range(grid):
        for i in range(grid):
            out[j, i] = dominant(im[ys[j]:ys[j + 1], xs[i]:xs[i + 1]])
    # 3b. drop tiny loose islands (stray specks left by background removal)
    op = out[..., 3] > 0
    seen = np.zeros_like(op)
    for j in range(grid):
        for i in range(grid):
            if op[j, i] and not seen[j, i]:
                stack, comp = [(j, i)], []
                seen[j, i] = True
                while stack:
                    y, x = stack.pop()
                    comp.append((y, x))
                    for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        ny, nx = y + dy, x + dx
                        if 0 <= ny < grid and 0 <= nx < grid and op[ny, nx] and not seen[ny, nx]:
                            seen[ny, nx] = True
                            stack.append((ny, nx))
                if len(comp) < 6:
                    for y, x in comp:
                        out[y, x, 3] = 0
    # 3c. despeckle: a pixel unlike all 8 neighbours, which mostly agree, takes their colour
    src = out.copy()
    for j in range(1, grid - 1):
        for i in range(1, grid - 1):
            if src[j, i, 3] == 0:
                continue
            nb = src[j - 1:j + 2, i - 1:i + 2].reshape(-1, 4)
            nb = np.delete(nb, 4, axis=0)
            nb = nb[nb[:, 3] > 0][:, :3].astype(int)
            if len(nb) < 7:
                continue
            me = src[j, i, :3].astype(int)
            if np.abs(nb - me).sum(-1).min() > 90:
                out[j, i, :3] = np.median(nb, axis=0).astype(np.uint8)
    # 4. palette
    img = Image.fromarray(out, "RGBA")
    alpha = img.getchannel("A")
    q = img.convert("RGB").quantize(PALETTE, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGBA")
    q.putalpha(alpha)
    arr = np.asarray(q).copy()
    # 5. outline
    op = arr[..., 3] > 0
    ring = np.zeros_like(op)
    ring[1:, :] |= op[:-1, :]
    ring[:-1, :] |= op[1:, :]
    ring[:, 1:] |= op[:, :-1]
    ring[:, :-1] |= op[:, 1:]
    ring &= ~op
    arr[ring] = (34, 22, 34, 255)
    return Image.fromarray(arr, "RGBA")


def main() -> None:
    src_dir = Path(sys.argv[1])
    grid = int(sys.argv[2]) if len(sys.argv) > 2 else 96
    root = Path(__file__).resolve().parent.parent
    out_dir = root / "assets" / "portraits"
    out_dir.mkdir(parents=True, exist_ok=True)
    for f in sorted(src_dir.glob("*.png")):
        m = re.match(r"\d+_([A-Za-z]+)_.*?(_2)?\.png$", f.name)
        if not m:
            print("skip", f.name)
            continue
        name = m.group(1).lower() + ("_alt" if m.group(2) else "")
        clean(f, grid).save(out_dir / f"{name}.png", optimize=True)
        print(f"{f.name} -> assets/portraits/{name}.png")


if __name__ == "__main__":
    main()
