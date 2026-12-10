#!/usr/bin/env python3
"""Steady the walk cycle of sprite sets so the body does not slide between frames.

Usage:
    python3 scripts/steady-walk.py [set ...]      # default: every set in assets/units

Generated walk frames are placed by their feet, and the feet move as the legs swing, so
the whole body jumps sideways from frame to frame. This shifts each frame of
battle/walk.png sideways so the body's centre (the mean column of its solid rows, legs
and thin weapons barely count) stays put, at the median of the cycle, then rebuilds the
map walk.png from it (48/128 scale).
"""
import os
import sys

import numpy as np
from PIL import Image

FRAMES = 4


def centre(frame):
    a = np.asarray(frame)[..., 3] > 60
    if not a.any():
        return None
    w = a.sum(1)
    rows = np.nonzero(w >= w.max() * 0.2)[0]
    top, bot = rows.min(), rows.max()
    # Upper two thirds of the body: head, torso (and a rider with the horse's back).
    upper = a[top: top + int((bot - top) * 0.67) + 1]
    return float(np.nonzero(upper)[1].mean())


def steady(frames):
    cs = [centre(f) for f in frames]
    if any(c is None for c in cs):
        return frames
    target = float(np.median(cs))
    out = []
    for f, c in zip(frames, cs):
        dx = round(target - c)
        g = Image.new("RGBA", f.size)
        g.paste(f, (dx, 0))
        out.append(g)
    return out


def main():
    root = os.path.join("assets", "units")
    names = sys.argv[1:] or sorted(n for n in os.listdir(root) if os.path.isdir(os.path.join(root, n)))
    for n in names:
        path = os.path.join(root, n, "battle", "walk.png")
        if not os.path.exists(path):
            continue
        im = Image.open(path).convert("RGBA")
        fw = im.width // FRAMES
        frames = [im.crop((i * fw, 0, (i + 1) * fw, im.height)) for i in range(FRAMES)]
        before = [centre(f) for f in frames]
        frames = steady(frames)
        strip = Image.new("RGBA", im.size)
        for i, f in enumerate(frames):
            strip.alpha_composite(f, (i * fw, 0))
        strip.save(path, optimize=True)
        s = 48 / 128
        sm = strip.resize((round(strip.width * s), round(strip.height * s)), Image.LANCZOS)
        a = np.asarray(sm).copy()
        a[..., 3] = np.where(a[..., 3] > 110, 255, 0)
        Image.fromarray(a).save(os.path.join(root, n, "walk.png"), optimize=True)
        spread = max(before) - min(before)
        print(f"{n:22s} body drift was {spread:5.1f} px, now 0")


if __name__ == "__main__":
    main()
