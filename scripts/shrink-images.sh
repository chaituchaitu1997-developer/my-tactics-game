#!/bin/bash
# Shrinks game images to 256 colours (pngquant), as all of assets/ was on 22 Dec.
# Run it after installing new art:  ./scripts/shrink-images.sh [files or folders...]
# (default: all of assets/). Images already in 256 colours are skipped, as are the
# CJK font atlases and the app icons. Pixel-art folders (units, tiles, fx, ui, items)
# get no dithering; portraits and backgrounds are dithered. A file is only replaced if
# the result is smaller and good enough (--quality 70-100).
# Needs pngquant (brew install pngquant) and Python 3 with Pillow.
set -e
cd "$(dirname "$0")/.."
[ $# -eq 0 ] && set -- assets
python3 - "$@" <<'EOF'
import os, subprocess, sys
from PIL import Image
files = []
for a in sys.argv[1:]:
    if os.path.isdir(a):
        for root, _, names in os.walk(a):
            files += [os.path.join(root, n) for n in names if n.endswith('.png')]
    elif a.endswith('.png'):
        files.append(a)
before = after = 0
for f in sorted(files):
    rel = os.path.relpath(f, 'assets')
    if rel.startswith('fonts' + os.sep) or os.path.basename(f).startswith('icon-'):
        continue
    if Image.open(f).mode == 'P':
        continue
    s = os.path.getsize(f)
    nofs = rel.split(os.sep)[0] in ('units', 'tiles', 'fx', 'ui', 'items')
    subprocess.run(['pngquant', '--quality=70-100', '--speed', '1', '--skip-if-larger', '--strip',
                    '--force', '--ext', '.png'] + (['--nofs'] if nofs else []) + [f])
    before += s
    after += os.path.getsize(f)
print(f"{before / 1e6:.1f} MB -> {after / 1e6:.1f} MB")
EOF
