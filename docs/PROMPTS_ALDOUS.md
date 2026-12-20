# Prompt: Aldous's own sprite sheet (NOT USED)

**18 Dec: the owner rejected the old-man sheet and chose one generic Bishop class sprite instead (see ART_TRACKER, Bishop row). Aldous keeps his own portrait and uses the class sprites. This file is kept for reference only.**

Written 18 Dec 2026. Today Aldous (Bishop, joins Chapter 8) uses the shared Bishop class sprites
(`assets/units/class_bishop/`), which show a young woman with long brown hair. His portrait
(`assets/portraits/aldous.png`) is an old man with a white beard and a golden crozier, so map and
battle look like a different person. This sheet gives him his own sprites, the way Kael has
`assets/units/kael/`.

## What to make

| # | Image | Chat | Attach | Save as (Downloads) |
|---|---|---|---|---|
| 1 | Main sheet, 13 poses | New chat | Kael's sheet (`~/Downloads/Red-Scarf Swordsman Animation Sheet-1.png`) first, then `assets/portraits/aldous.png` | "Aldous main sheet (final).png" |

One chat for the whole sheet (same person in every pose). Never ask the tool to edit an image;
for a broken pose, ask for just that pose and it gets spliced in.

## Check before sending

| Good | Ask again |
|---|---|
| Same face as the portrait: old, white swept-back hair, full white beard | A young or bald man, no beard |
| Chibi proportions and big eyes, like Kael | A realistic, small-headed look |
| The stole and mitre are solid blue; nothing else is blue | Blue skin, eyes, glow or metal |
| Every pose has empty space on all 4 sides, including the crozier's top | The crozier or light touching an edge |
| Transparent background (or flat magenta) | A drawn checkerboard |

## Prompt (paste as one message)

```
ART STYLE REFERENCE: The FIRST attached image (the red-scarf swordsman) is ONLY the art
style reference. Copy exactly its art style: chibi anime proportions (big head about one
third of the body height, short body and legs), big expressive anime eyes, clean 1-pixel
dark outline, cel shading with light from the top-left, the same bright and saturated
colour level, the same pixel size and level of detail, and the same overall character
size. Do NOT copy that character: not his hair, scarf, cape, sword or poses.
The SECOND attached image (the portrait) is the character to draw: same face, hair,
beard, outfit and colours, as a chibi sprite.

Pixel art sprite sheet for a tactics RPG, ONE character shown in 13 poses arranged in
3 rows on a transparent background, all poses the same size and scale, facing right,
side-on 3/4 view, feet on a shared ground line in each row. Leave clear empty space
between the rows. Row 1: 2 idle frames + 4-frame walk to the right. Row 2: 3-frame attack
+ 1 hit frame. Row 3: 3-frame critical attack.

Colours: the cloth named "blue" is SOLID royal blue (#2F5FD0) with lighter and darker
shades of that same blue. NOTHING else may be blue: no blue eyes, glow, gems, fire or
streaks. Skin, hair, wood, leather and metal in natural colours. No emblems.

FIT RULE - very important: every pose must fit COMPLETELY inside its own space, with
clear empty space on all four sides of it. Keep each pose COMPACT. Nothing (crozier top,
sleeve, robe hem, light or spark) may touch or cross the edge of its space or reach a
neighbouring pose. Leave empty space below the feet and the shadow.

Style: detailed 32-bit era pixel art matching the reference, crisp 1-pixel dark outline,
about 48 colours, no anti-aliasing, no blur. Small shadow ellipse under the feet in every
pose. Same character, same gear, same size in all 13 poses. No text, no labels, no grid
lines, no borders, no background scene. Real transparency, NOT a drawn checkerboard (if
transparency is impossible, plain flat magenta #FF00FF).

Character: ALDOUS, an elderly kind BISHOP (old priest) from the portrait: white swept-back
hair, a full neat white beard, bushy white eyebrows, gentle tired eyes, slightly stooped
but steady. Long WHITE robes with GOLD trim down the front and at the hem, a black high
collar, a BLUE stole (long scarf-like band) hanging from both shoulders, and a short
BLUE bishop's mitre with a gold edge on his head. Brown shoes peeking under the robe.
In his right hand a tall GOLDEN crozier (a shepherd's staff with a curled top), a little
taller than he is. A small brown leather book (his spell tome) hangs at his belt.
He never holds a sword, axe, spear, bow or shield.

Row 1: 2 idle (standing calmly, both hands on the crozier planted beside him; frame 2
chest slightly raised as he breathes) + 4-frame slow, dignified walk, robe hem and
stole swaying, crozier moving with each step.
Row 2: 3-frame attack (draws the crozier back with the book open in his left hand; thrusts
the crozier forward with a small warm ORANGE-GOLD flame glow at its curled top; settles
back) + 1 hit (flinching back, eyes shut, one arm raised, crozier held close).
Row 3: 3-frame critical (raises the crozier high overhead with both hands, a bright warm
GOLDEN light gathering at its top; brings it down and forward with a golden burst at the
top; settles back, glow fading).

Keep every pose COMPACT: the crozier never reaches further than half his height in front
of him, and its top stays well inside the space when raised. No flying spell blasts (the
game draws the spell). Glow is gold or orange, never blue.
```

## After it is made (Claude)

Cut it into `assets/units/aldous/` with the usual sheet script (like `hero_ren`, default
`--height 108`), map Aldous to it in `src/ui/sprites.rs` (as Kael is), check the cut and
sizes, then add a row to docs/ART_TRACKER.md.
