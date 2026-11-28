#!/usr/bin/env python3
"""Makes the magenta key colour of exported sprites transparent.

    python3 scripts/key-sprites.py docs/sprites

Pure magenta becomes transparent; magenta darkened by the unit's soft shadow
becomes a semi-transparent black shadow.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

for f in sorted(Path(sys.argv[1]).glob("*.png")):
    a = np.asarray(Image.open(f).convert("RGBA")).astype(np.int32)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    keyed = (g < 40) & (np.abs(r - b) < 40) & (r > 40)
    out = a.copy()
    alpha = np.clip(255 - r, 0, 255)  # shadow strength: how much darker than magenta
    out[keyed, 0:3] = 0
    out[keyed, 3] = np.where(r[keyed] > 235, 0, alpha[keyed])
    Image.fromarray(out.astype(np.uint8)).save(f, optimize=True)
    print(f.name)
