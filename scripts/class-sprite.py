#!/usr/bin/env python3
"""Turn a generated 13-pose class sprite sheet into the game's sprite sets.

Usage:
    python3 scripts/class-sprite.py <sheet.png> <name> [--height 108] [--mounted] [--preview out.png]
    python3 scripts/class-sprite.py <sheet.png> <name> --weapon sword [--mounted]
    python3 scripts/class-sprite.py <sheet.png> <name> --stance sword [--mounted]

--stance: 2 poses in one row (standing idle, hit) holding an extra weapon. Writes
idle_<weapon>.png and hit_<weapon>.png; then add weapon_stance!(...) to WEAPON_STANCES.

--weapon: an extra weapon sheet for a class that already has its set - 6 poses in 2 rows
(3 attack, 3 critical). Writes attack_<weapon>.png (map + battle) and battle/crit_<weapon>.png,
scaled so the character matches the main set's size. Then add
weapon_set!("<name>", <Weapon>, "<weapon>") to WEAPON_SETS in ui/sprites.rs.

The sheet: one character in 3 rows on a transparent background -
row 1: 2 idle + 4 walk, row 2: 3 attack + 1 hit, row 3: 3 critical.

Writes assets/units/<name>/ (map set, 48-px tiles) and assets/units/<name>/battle/
(battle set, 128-px tiles):
    idle.png (2 frames, frame 2 is frame 1 "breathing in"), walk.png (4), attack.png (3),
    hit.png (1), battle/crit.png (3)
Every pose is scaled the same so the body (head top to feet) is --height px tall in the
battle frame (107-110 matches Kael; mounted units use about 125), and placed by its feet:
feet centred at 50% of the frame width (attack / crit: 36%), 4 px above the bottom.
The game reads frame sizes from the files (see ui/sprites.rs: FRAMES, FEET_X).
"""
import argparse
import os
import sys
from collections import deque

import numpy as np
from PIL import Image

ROWS = [6, 4, 3]
# Share of the widest row a row must reach to count as the body when finding the feet.
# Raise it (--feet 0.2) when a weapon reaches below the boots (a sword point-down).
FEET_SHARE = 0.1


def runs(v, thr, gap_min, min_len):
    out, start, gap = [], None, 0
    for i, c in enumerate(v):
        if c > thr:
            if start is None:
                start = i
            gap = 0
        elif start is not None:
            gap += 1
            if gap >= gap_min:
                out.append((start, i - gap + 1))
                start = None
    if start is not None:
        out.append((start, len(v)))
    return [r for r in out if r[1] - r[0] > min_len]


def components(mask):
    h, w = mask.shape
    lab = np.zeros((h, w), np.int32)
    sizes = {}
    n = 0
    for y in range(h):
        for x in range(w):
            if mask[y, x] and not lab[y, x]:
                n += 1
                q = deque([(y, x)])
                lab[y, x] = n
                c = 0
                while q:
                    yy, xx = q.popleft()
                    c += 1
                    for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        ny, nx = yy + dy, xx + dx
                        if 0 <= ny < h and 0 <= nx < w and mask[ny, nx] and not lab[ny, nx]:
                            lab[ny, nx] = n
                            q.append((ny, nx))
                sizes[n] = c
    return lab, sizes


def find_poses(img, rows=None):
    """Crops of the 13 poses, row by row."""
    rows = rows or ROWS
    a = np.asarray(img)
    solid = a[..., 3] > 200
    bands = runs(solid.sum(1), 2, 12, 60)
    need = len(rows)
    # Rows that touch (glow between them): split at the emptiest line near the middle.
    while len(bands) < need:
        tall = max(range(len(bands)), key=lambda i: bands[i][1] - bands[i][0])
        y0, y1 = bands[tall]
        c = solid[y0:y1].sum(1)
        m = (y1 - y0) // 2
        y = int(np.argmin(c[m - (y1 - y0) // 4: m + (y1 - y0) // 4])) + m - (y1 - y0) // 4 + y0
        bands[tall:tall + 1] = [(y0, y), (y, y1)]
    if len(bands) > need:
        bands = sorted(bands, key=lambda b: b[1] - b[0], reverse=True)[:need]
        bands.sort()
    poses = []
    for bi, ((y0, y1), count) in enumerate(zip(bands, rows)):
        # Vertical extent: from halfway to the row above to a little below this row's
        # solid pixels, never into the next row (its glow would shift the feet).
        top_lim = (bands[bi - 1][1] + y0) // 2 if bi > 0 else 0
        bot_lim = min(img.height, y1 + 3)
        segs = runs(solid[y0:y1].sum(0), 1, 10, 30)
        # Merge slivers into their neighbour; split wide pieces until the count is right.
        while len(segs) > count:
            i = min(range(len(segs)), key=lambda k: segs[k][1] - segs[k][0])
            j = i - 1 if i > 0 and (i == len(segs) - 1 or segs[i][0] - segs[i - 1][1] < segs[i + 1][0] - segs[i][1]) else i + 1
            a0, b0 = min(segs[i][0], segs[j][0]), max(segs[i][1], segs[j][1])
            for k in sorted((i, j), reverse=True):
                segs.pop(k)
            segs.append((a0, b0))
            segs.sort()
        while len(segs) < count:
            i = max(range(len(segs)), key=lambda k: segs[k][1] - segs[k][0])
            x0, x1 = segs[i]
            c = solid[y0:y1, x0:x1].sum(0)
            m = (x1 - x0) // 2
            q = (x1 - x0) // 4
            x = int(np.argmin(c[m - q: m + q])) + m - q + x0
            segs[i:i + 1] = [(x0, x), (x, x1)]
        for i, (x0, x1) in enumerate(segs):
            # Crop to this pose's column only, then keep its main body plus nearby glow.
            lo = (segs[i - 1][1] + x0) // 2 if i > 0 else 0
            hi = (x1 + segs[i + 1][0]) // 2 if i + 1 < len(segs) else img.width
            crop = a[top_lim:bot_lim, lo:hi].copy()
            lab, sizes = components(crop[..., 3] > 60)
            if sizes:
                big = max(sizes.values())
                keep = [k for k, v in sizes.items() if v >= big * 0.03]
                if bi == 1 and len(rows) == 3:
                    # The normal attack row never has golden glow: such pieces belong to
                    # the critical row below.
                    main = max(sizes, key=sizes.get)
                    def golden(k):
                        px = crop[lab == k][:, :3].astype(int)
                        r, g, b_ = px[:, 0].mean(), px[:, 1].mean(), px[:, 2].mean()
                        # Gold or pale-gold glow (soft glows fade towards white-yellow).
                        return r > 170 and g > 120 and r - b_ > 45
                    keep = [k for k in keep if k == main or not golden(k)]
                    # Glow reaching up from the critical row enters at the bottom edge.
                    bottom = lab.shape[0] - 1
                    keep = [k for k in keep if k == main or not ((lab[bottom] == k).any() and sizes[k] < sizes[main] * 0.2)]
                elif bi == len(rows) - 1:
                    # Critical row: small glow pieces cut off at the crop's side edge belong
                    # to the neighbouring pose.
                    main = max(sizes, key=sizes.get)
                    def stray(k):
                        cols = np.nonzero((lab == k).any(0))[0]
                        return sizes[k] < sizes[main] * 0.15 and (cols.min() == 0 or cols.max() == lab.shape[1] - 1)
                    keep = [k for k in keep if not stray(k)]
                crop[..., 3] = np.where(np.isin(lab, keep), crop[..., 3], 0)
            if bi == 1 and len(rows) == 3:
                # Bright glow from the critical row can touch this row's poses at the
                # bottom; the normal attack has no gold glow, so drop bright-gold pixels
                # in the lowest quarter (gold armour trim is darker and stays).
                px = crop[..., :3].astype(int)
                bright = (px[..., 0] > 200) & (px[..., 1] > 130) & (px[..., 0] - px[..., 2] > 45)
                low = np.zeros(bright.shape, bool)
                low[int(crop.shape[0] * 0.75):] = True
                crop[bright & low, 3] = 0
                # Whatever is left of it is now loose: keep only the big pieces.
                lab, sizes = components(crop[..., 3] > 60)
                if sizes:
                    big = max(sizes.values())
                    crop[..., 3] = np.where(np.isin(lab, [k for k, v in sizes.items() if v >= big * 0.03]), crop[..., 3], 0)
            crop[..., 3] = np.where(crop[..., 3] > 110, 255, 0)
            poses.append(Image.fromarray(crop))
    return poses


def steady_walk():
    """scripts/steady-walk.py as a module (its file name has a dash)."""
    import importlib.util
    spec = importlib.util.spec_from_file_location("steady_walk", os.path.join(os.path.dirname(__file__), "steady-walk.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def body_box(p):
    a = np.asarray(p)[..., 3] > 60
    ys = np.nonzero(a.any(1))[0]
    xs = np.nonzero(a.any(0))[0]
    return ys.min(), ys.max(), xs


def solid_body(p):
    """Opaque pixels that are not golden glow (critical flames reach below the feet)."""
    px = np.asarray(p).astype(int)
    r, g, b = px[..., 0], px[..., 1], px[..., 2]
    glow = (r > 190) & (g > 140) & (b < 140) & (r - b > 80)
    return (px[..., 3] > 60) & ~glow


def feet_x(p):
    a = solid_body(p)
    if not a.any():
        a = np.asarray(p)[..., 3] > 60
    # The feet are the lowest rows that are part of the body: skip thin stray bits
    # (flame tips, specks) by only counting rows a tenth as wide as the widest.
    w = a.sum(1)
    ys = np.nonzero(w >= max(3, w.max() * FEET_SHARE))[0]
    bot = ys.max()
    band = a[max(bot - 10, 0): bot + 1]
    # Median, not mean: a weapon resting on the ground beside the boots must not pull it.
    return float(np.median(np.nonzero(band)[1])), bot


def place(p, k, fw, fh, fx_frac):
    fx, bot = feet_x(p)
    g = p.resize((max(1, round(p.width * k)), max(1, round(p.height * k))), Image.LANCZOS)
    ga = np.asarray(g).copy()
    ga[..., 3] = np.where(ga[..., 3] > 110, 255, 0)
    g = Image.fromarray(ga)
    canvas = Image.new("RGBA", (fw, fh))
    x = round(fw * fx_frac - fx * k)
    # Never cut the body off at the frame's side: nudge the pose inward instead (a lunge
    # standing a little further forward looks fine; a missing cape does not).
    if g.width <= fw - 4:
        x = min(max(x, 2), fw - 2 - g.width)
    y = round(fh - 4 - bot * k)
    # Same for the bottom: a blade or glow hanging below the feet (leaps, crits) lifts
    # the pose just enough to stay inside the frame.
    rows = np.nonzero((ga[..., 3] > 0).any(1))[0]
    if len(rows):
        y = min(y, fh - 2 - int(rows.max()))
    canvas.paste(g, (x, y), g)
    return canvas


def breathe(frame, px):
    a = np.asarray(frame).copy()
    out = np.zeros_like(a)
    ys = np.nonzero((a[..., 3] > 0).any(1))[0]
    if not len(ys):
        return frame
    top, bot = ys.min(), ys.max()
    waist = top + int((bot - top) * 0.55)
    out[waist:] = a[waist:]
    out[0:waist - px] = a[px:waist]
    for r in range(waist - px, waist):
        out[r] = np.where(a[r][..., 3:4] > 0, a[r], a[waist])
    return Image.fromarray(out)


def strip(frames):
    w, h = frames[0].size
    s = Image.new("RGBA", (w * len(frames), h))
    for i, f in enumerate(frames):
        s.alpha_composite(f, (i * w, 0))
    return s


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sheet")
    ap.add_argument("name")
    ap.add_argument("--height", type=float, default=108.0)
    ap.add_argument("--mounted", action="store_true", help="wider frames for horses and wings")
    ap.add_argument("--preview")
    ap.add_argument("--feet", type=float, help="body share for finding the feet (default 0.1)")
    ap.add_argument("--one-idle", action="store_true", help="row 1 has 5 poses (1 idle + 4 walk)")
    ap.add_argument("--stance", help="stance sheet for an extra weapon (2 poses: idle, hit), e.g. lance")
    ap.add_argument("--scale", type=float, help="extra size factor for --weapon sheets")
    ap.add_argument("--weapon", help="extra weapon sheet (6 poses: 3 attack, 3 crit), e.g. sword")
    args = ap.parse_args()
    img = Image.open(args.sheet).convert("RGBA")
    if args.feet:
        global FEET_SHARE
        FEET_SHARE = args.feet
    if args.weapon:
        return weapon_sheet(img, args)
    if args.stance:
        return stance_sheet(img, args)
    if args.one_idle:
        # Only one idle pose drawn: the second idle frame is made from it anyway.
        poses = find_poses(img, [5, 4, 3])
        assert len(poses) == 12, f"found {len(poses)} poses, expected 12"
        poses = poses[:1] + poses[:1] + poses[1:]
    else:
        poses = find_poses(img)
    assert len(poses) == 13, f"found {len(poses)} poses, expected 13"
    idle, walk, attack, hit, crit = poses[0:1], poses[2:6], poses[6:9], poses[9:10], poses[10:13]
    t, b, _ = body_box(idle[0])
    k = args.height / (b - t + 1)
    wide = 176 if args.mounted else 128
    atk_w = 288 if args.mounted else 224
    crit_w = 352 if args.mounted else 320
    H0 = 160
    H2 = 184
    f1 = place(idle[0], k, wide, H0, 0.5)
    big = {
        "idle": strip([f1, breathe(f1, 2)]),
        # Walk frames steadied so the body does not slide sideways between steps.
        "walk": strip(steady_walk().steady([place(p, k, wide, H0, 0.5) for p in walk])),
        "attack": strip([place(p, k, atk_w, H0, 80 / 224) for p in attack]),
        "hit": strip([place(p, k, wide, H0, 0.5) for p in hit]),
        # Critical strikes carry big glows and long streaks: a wider frame (same feet share).
        "crit": strip([place(p, k, crit_w, H2, 80 / 224) for p in crit]),
    }
    out = os.path.join("assets", "units", args.name)
    os.makedirs(os.path.join(out, "battle"), exist_ok=True)
    for n, im in big.items():
        im.save(os.path.join(out, "battle", n + ".png"), optimize=True)
    s = 48 / 128
    for n in ["idle", "walk", "attack", "hit"]:
        im = big[n]
        sm = im.resize((round(im.width * s), round(im.height * s)), Image.LANCZOS)
        a = np.asarray(sm).copy()
        a[..., 3] = np.where(a[..., 3] > 110, 255, 0)
        Image.fromarray(a).save(os.path.join(out, n + ".png"), optimize=True)
    print(f"{args.name}: scale {k:.3f}, body {b - t + 1}px -> {args.height:.0f}px")
    if args.preview:
        pv = Image.new("RGBA", (big["attack"].width, H0 * 2 + H2 + 20), (60, 110, 60, 255))
        pv.alpha_composite(big["walk"], (0, 0))
        pv.alpha_composite(big["attack"], (0, H0 + 10))
        pv.alpha_composite(big["crit"], (0, 2 * H0 + 20))
        pv.convert("RGB").save(args.preview)


def body_height(p):
    """Height of the solid body, ignoring thin parts (raised weapons, shafts on the back):
    only rows at least a fifth as wide as the widest row count."""
    a = np.asarray(p)[..., 3] > 60
    w = a.sum(1)
    rows = np.nonzero(w >= w.max() * 0.2)[0]
    return rows.max() - rows.min() + 1


def weapon_sheet(img, args):
    out = os.path.join("assets", "units", args.name)
    poses = find_poses(img, [3, 3])
    assert len(poses) == 6, f"found {len(poses)} poses, expected 6"
    attack, crit = poses[0:3], poses[3:6]
    # Match the main set's size. A raised weapon makes a pose look taller, so compare the
    # shortest of the three attack poses on each side (usually the lunge, weapon forward).
    main = Image.open(os.path.join(out, "battle", "attack.png")).convert("RGBA")
    mw = main.width // 3
    target = min(body_height(main.crop((i * mw, 0, (i + 1) * mw, main.height))) for i in range(3))
    k = target / min(body_height(p) for p in attack)
    if args.scale:
        k *= args.scale
    atk_w = 288 if args.mounted else 224
    big_a = strip([place(p, k, atk_w, 160, 80 / 224) for p in attack])
    big_c = strip([place(p, k, 352 if args.mounted else 320, 184, 80 / 224) for p in crit])
    w = args.weapon.lower()
    big_a.save(os.path.join(out, "battle", f"attack_{w}.png"), optimize=True)
    big_c.save(os.path.join(out, "battle", f"crit_{w}.png"), optimize=True)
    s = 48 / 128
    sm = big_a.resize((round(big_a.width * s), round(big_a.height * s)), Image.LANCZOS)
    a = np.asarray(sm).copy()
    a[..., 3] = np.where(a[..., 3] > 110, 255, 0)
    Image.fromarray(a).save(os.path.join(out, f"attack_{w}.png"), optimize=True)
    print(f"{args.name} + {w}: scale {k:.3f}")
    if args.preview:
        pv = Image.new("RGBA", (big_a.width, 160 + 184 + 10), (60, 110, 60, 255))
        pv.alpha_composite(big_a, (0, 0))
        pv.alpha_composite(big_c, (0, 170))
        pv.convert("RGB").save(args.preview)


def stance_sheet(img, args):
    """2 poses in one row (standing idle, hit) holding an extra weapon: writes
    idle_<w>.png (2 frames, the second breathing in) and hit_<w>.png, map and battle,
    sized like the main set's idle."""
    out = os.path.join("assets", "units", args.name)
    poses = find_poses(img, [2])
    assert len(poses) == 2, f"found {len(poses)} poses, expected 2"
    main = Image.open(os.path.join(out, "battle", "idle.png")).convert("RGBA")
    target = body_height(main.crop((0, 0, main.width // 2, main.height)))
    k = target / body_height(poses[0])
    if args.scale:
        k *= args.scale
    wide = 176 if args.mounted else 128
    f1 = place(poses[0], k, wide, 160, 0.5)
    big = {"idle": strip([f1, breathe(f1, 2)]), "hit": place(poses[1], k, wide, 160, 0.5)}
    w = args.stance.lower()
    s = 48 / 128
    for n, im in big.items():
        im.save(os.path.join(out, "battle", f"{n}_{w}.png"), optimize=True)
        sm = im.resize((round(im.width * s), round(im.height * s)), Image.LANCZOS)
        a = np.asarray(sm).copy()
        a[..., 3] = np.where(a[..., 3] > 110, 255, 0)
        Image.fromarray(a).save(os.path.join(out, f"{n}_{w}.png"), optimize=True)
    print(f"{args.name} + {w} stance: scale {k:.3f}")
    if args.preview:
        pv = Image.new("RGBA", (wide * 4, 160), (60, 110, 60, 255))
        pv.alpha_composite(main.crop((0, 0, main.width // 2, main.height)), (0, 0))
        pv.alpha_composite(f1, (wide, 0))
        pv.alpha_composite(Image.open(os.path.join(out, "battle", "hit.png")).convert("RGBA"), (wide * 2, 0))
        pv.alpha_composite(big["hit"], (wide * 3, 0))
        pv.convert("RGB").save(args.preview)


if __name__ == "__main__":
    sys.exit(main())
