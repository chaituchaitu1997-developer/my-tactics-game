#!/usr/bin/env python3
"""Remove a drawn transparency checkerboard (light grey and white squares) from a
generated sprite sheet and save it with a real transparent background.

Usage:
    python3 scripts/remove-checker.py <in.png> <out.png>

1. Flood-fills the light neutral grey/white checker from the image edges; the sprites'
   dark outline stops it.
2. Removes enclosed checker patches (inside glows, between a weapon and the body) that
   mix both checker tones; single-tone areas such as armour highlights are kept.
"""
import sys
from collections import deque

import numpy as np
from PIL import Image


def main():
    src, dst = sys.argv[1], sys.argv[2]
    a = np.asarray(Image.open(src).convert("RGBA")).copy()
    rgb = a[..., :3].astype(int)
    h, w = rgb.shape[:2]
    mx, mn = rgb.max(-1), rgb.min(-1)
    bg = (mn >= 185) & (mx - mn <= 14)

    seen = np.zeros((h, w), bool)
    q = deque()
    for x in range(w):
        for y in (0, h - 1):
            if bg[y, x] and not seen[y, x]:
                seen[y, x] = True
                q.append((y, x))
    for y in range(h):
        for x in (0, w - 1):
            if bg[y, x] and not seen[y, x]:
                seen[y, x] = True
                q.append((y, x))
    while q:
        y, x = q.popleft()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and bg[ny, nx] and not seen[ny, nx]:
                seen[ny, nx] = True
                q.append((ny, nx))
    a[seen, 3] = 0

    inner = bg & ~seen
    dark = inner & (mx < 230)
    lab = np.zeros((h, w), bool)
    patches = 0
    for y in range(h):
        for x in range(w):
            if inner[y, x] and not lab[y, x]:
                q = deque([(y, x)])
                lab[y, x] = True
                pts = []
                while q:
                    yy, xx = q.popleft()
                    pts.append((yy, xx))
                    for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        ny, nx = yy + dy, xx + dx
                        if 0 <= ny < h and 0 <= nx < w and inner[ny, nx] and not lab[ny, nx]:
                            lab[ny, nx] = True
                            q.append((ny, nx))
                if len(pts) >= 60:
                    ys, xs = (np.array(v) for v in zip(*pts))
                    if 0.25 <= dark[ys, xs].mean() <= 0.75:
                        a[ys, xs, 3] = 0
                        patches += 1
    Image.fromarray(a).save(dst)
    print(f"background {seen.mean():.0%} removed, {patches} enclosed patches")


if __name__ == "__main__":
    main()
