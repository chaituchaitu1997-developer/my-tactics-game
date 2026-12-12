# Prompts: sprite cut-off fixes

Written 11 Dec 2026. These prompts redraw only the poses whose art comes out cut at the frame edge in the game (review: `docs/ART_TRACKER.md`, "Sprite cut-off review"). The fixes are listed in priority order.

## How to use

1. **Use the chat that made the class** if you still have it. Otherwise open a **new chat** and attach **only that class's original sheet** (the one in Downloads it was built from). Do not attach Kael's sheet, or the tool copies his face.
2. Paste the **fit rule** (below) first, then the item's prompt underneath it.
3. **Check before sending.** Every pose needs clear empty space on all four sides: nothing may touch the image edge or a neighbouring pose, including the weapon tip, the bow, the wings, the hooves, a streak or a flame.
4. Send the image with its item number (e.g. "Fix 1 General").

| ✅ Good | ❌ Ask again |
|---|---|
| Same face, hair, armour and colours as the original sheet | A different-looking character |
| Weapon held close, the whole pose compact | Weapon, bow or wings stretched far out |
| Empty space under the feet / hooves and the shadow | Feet or hooves at the very bottom of the pose |
| Transparent background (or flat magenta) | A checkerboard drawn into the picture |

## Fit rule (paste first, every time)

```
Same character as the attached sheet: same face, hair, armour, colours, size, pixel
art style, outline and shading. Redraw ONLY the poses listed below, facing right, in
ONE row on a transparent background, all at the same size and scale as the attached
sheet, feet on a shared ground line.

FIT RULE - very important: every pose must fit COMPLETELY inside its own space, with
clear empty space on all four sides of it. Keep each pose COMPACT: the weapon held
close to the body, the cape and hair close behind. Measured from the feet, nothing may
reach further left or right than about 3/4 of the character's height in standing and
hit poses. Nothing (weapon tip, axe head, bow, shield edge, cape, wing, hoof, streak,
flame or spark) may touch or cross the edge of its space or reach a neighbouring pose.
Leave empty space below the feet and the shadow.

BACKGROUND: real transparency (alpha), NOT a drawn checkerboard. If transparency is
not possible, use plain flat magenta (#FF00FF). No text, no labels, no grid lines, no
frame borders.
```

---

## Priority 1: standing pose cut (always on screen)

These are 2-pose stance sheets (standing + hit) for an extra weapon.

### Fix 1. General with the axe (`idle_axe`, `hit_axe`)
```
2 poses: the GENERAL holding his BATTLE AXE (the lance is stowed on his back).
1: standing idle - axe held UPRIGHT close in front of his chest, head up, tower shield
   held tight against his body on the far side. The whole pose no wider than it is tall.
2: hit - flinching back, eyes shut, axe and shield pulled in close to the body.
```

### Fix 2. Warrior with the bow (`idle_bow`, `hit_bow`)
```
2 poses: the WARRIOR holding his BOW (the axe is slung on his back).
1: standing idle - bow held VERTICALLY at his side, arm relaxed, the bow's tips no
   higher than his head and close to the body - NOT held out in front.
2: hit - flinching back, eyes shut, bow held close to his chest, hair and fur collar
   kept close to the head.
```

### Fix 3. Halberdier with the sword (`idle_sword`, `hit_sword`)
```
2 poses: the HALBERDIER holding a SWORD (the halberd is slung FLAT and SHORT across his
back, its blade not sticking out past his shoulders).
1: standing idle - sword held low in front, point down, close to the body.
2: hit - flinching back, eyes shut, sword pulled in close, point down.
```

### Fix 4. Warlord with the sword (`idle_sword`, `hit_sword`)
```
2 poses: the WARLORD holding a BROADSWORD (his great axe is on his back, its head
close to his shoulder, not sticking out to the side).
1: standing idle - broadsword point-down in front of him, both hands on the hilt, the
   point ending ABOVE the ground line (clear space under it).
2: hit - flinching back, eyes shut, sword held close and upright, axe still on his back.
```

## Priority 2: attack cut (seen in every fight)

These redraw part of the main sheet (or a weapon sheet). Paste the item under the fit rule.

### Fix 5. Cavalier lance attack (`attack`)
```
3 poses: the CAVALIER's lance attack on horseback.
1: lance drawn back. 2: charging thrust forward, horse leaning in, a SHORT white streak
behind the lance tip only. 3: lance forward, horse settling.
The streak never trails behind the horse. All four hooves and the shadow have clear
space below them.
```

### Fix 6. Paladin lance and sword attacks (`attack`, `attack_sword`)
Two requests in the same chat: first the lance, then the sword.
```
3 poses: the PALADIN's [LANCE / SWORD] attack on horseback.
1: wind-up. 2: the strike with a SHORT white streak or arc. 3: follow-through.
The horse's legs stay tucked under it; all four hooves and the shadow have clear space
below them.
```

### Fix 7. Pegasus Knight lance attack (`attack`)
```
3 poses: the PEGASUS KNIGHT's lance attack in flight.
1: lance drawn back. 2: diving thrust with a SHORT white streak at the lance tip only.
3: lance forward, recovering.
Wings FOLDED HIGH over the back (pointing up, not stretched out behind). No streak
behind the pegasus.
```

### Fix 8. Falcon Knight lance attack (`attack`) + hooves in every pose
```
3 poses: the FALCON KNIGHT's lance attack in flight.
1: lance drawn back. 2: diving thrust with a SHORT white streak at the lance tip only.
3: lance forward, recovering.
Wings FOLDED HIGH over the back (pointing up, not stretched out behind).
```
Then in the same chat, for the standing and walking poses:
```
Same character. Redraw the 2 idle and 4 walk poses in one row, unchanged, except: the
pegasus floats a little higher, with clear empty space between its hooves and the
bottom of each pose.
```

## Priority 3: hit pose cut

### Fix 9. Thief, Rogue and Highlord hit (`hit`)
A separate request for each class.
```
1 pose: hit - flinching back, eyes shut, still holding the [DAGGER / SWORD]. The cape
and hair fly only a little, staying close behind the body.
```

## Priority 4: critical hit cut (rare)

### Fix 10. Critical attacks (`crit`)
One request per class: General (lance), Cavalier (lance, then sword), Lancer (lance), Halberdier (halberd), Fighter (axe), Warrior (axe), Knight (lance), Paladin (lance), Rogue (sword), Thief (dagger).
```
3 poses: the [CLASS]'s critical attack with the [WEAPON].
1: wind-up, weapon glowing gold. 2: the big golden strike. 3: recovery, glow fading.
The golden streak, sparks and flames stay CLOSE to the weapon: they reach forward no
further than the length of the weapon, never behind the character, and never down to
the ground line. Cape and hair close to the body. [Mounted: the horse's legs stay
under it, with clear space below the hooves.]
```

---

## Building (for whoever adds the images)

- Stance sheets (Fixes 1–4): `python3 scripts/class-sprite.py <sheet.png> class_<name> --stance <weapon>` (same `--scale` / `--feet` as before: Warlord `--feet 0.25`).
- Weapon sheets (Paladin sword in Fix 6, Cavalier sword crit in Fix 10): `--weapon sword --mounted`.
- Main-sheet poses (Fixes 5–10): `class-sprite.py` only builds a full 13-pose sheet today. A small option to replace just the attack, hit or critical poses of an existing set must be added first.
- Clean a drawn checkerboard with `scripts/remove-checker.py`, or a magenta background with `scripts/remove-magenta.py`.
- Rerun the cut-off check afterwards, then update the "Status" columns in `docs/ART_TRACKER.md`.
