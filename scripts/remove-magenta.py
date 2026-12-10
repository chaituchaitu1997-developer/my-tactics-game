#!/usr/bin/env python3
"""Remove a flat magenta (#FF00FF) background from a generated sprite sheet.

Usage:
    python3 scripts/remove-magenta.py <in.png> <out.png>

Pixels that are clearly magenta (red and blue well above green) become transparent.
Edge pixels blended with the magenta (pink fringes) are removed too, unless they are
part of the art's own violet/purple colours (green not far below the others).
"""
import sys

import numpy as np
from PIL import Image


def main():
    src, dst = sys.argv[1], sys.argv[2]
    a = np.asarray(Image.open(src).convert("RGBA")).copy()
    r, g, b = (a[..., i].astype(int) for i in range(3))
    # Magenta and its blends: red and blue both well above green, and close to each other.
    magenta = (r - g > 70) & (b - g > 70) & (abs(r - b) < 90)
    # Soft glows blended with the magenta turn pink: red and blue both above green, red
    # not far below blue (blue cloth has blue well above red, gold glow has blue below green).
    pink = (r - g > 40) & (b - g > 30) & (r >= b - 20)
    magenta |= pink
    a[magenta, 3] = 0
    Image.fromarray(a).save(dst)
    print(f"removed {magenta.mean():.0%} of the image")


if __name__ == "__main__":
    main()
