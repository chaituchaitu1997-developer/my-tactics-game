# Female class sprite prompts

Written 20 Dec 2026 for the ROADMAP open task "female versions of class sprites". Same sheet
format as the Bishop sheet that cut cleanly on 18 Dec. Attach the character's portrait
(`assets/portraits/<name>.png`) as the reference image with each prompt.

Batch 1 (owner, 20 Dec): Lancer (Brenna, Maeve) and Archer (Tamsin).

## 1. Female Lancer (used by Brenna and Maeve; later Halberdier gets its own sheet)

Reference image: `assets/portraits/brenna.png`.

```
Use the attached portrait as the reference for the character's face, hair, armour and
colours, as a chibi sprite.

Pixel art sprite sheet for a tactics RPG, ONE character shown in 13 poses arranged in
3 rows on a transparent background, all poses the same size and scale, facing right,
side-on 3/4 view, feet on a shared ground line in each row. Leave clear empty space
between the rows. Row 1: 2 idle frames + 4-frame walk to the right. Row 2: 3-frame attack
+ 1 hit frame. Row 3: 3-frame critical attack.

Colours: the cloth named "blue" is SOLID royal blue (#2F5FD0) with lighter and darker
shades of that same blue. NOTHING else may be blue: no blue eyes, glow, gems or streaks.
Skin, hair, wood, leather and metal in natural colours. No emblems.

FIT RULE - very important: every pose must fit COMPLETELY inside its own space, with
clear empty space on all four sides of it. Keep each pose COMPACT. Nothing (spear tip,
hair, cape or spark) may touch or cross the edge of its space or reach a neighbouring
pose. Leave empty space below the feet and the shadow.

Style: detailed 32-bit era pixel art matching the reference, crisp 1-pixel dark outline,
about 48 colours, no anti-aliasing, no blur. Small shadow ellipse under the feet in every
pose. Same character, same gear, same size in all 13 poses. No text, no labels, no grid
lines, no borders, no background scene. Real transparency, NOT a drawn checkerboard (if
transparency is impossible, plain flat magenta #FF00FF).

Character: a young woman LANCER (foot soldier with a spear), from the portrait: shoulder-
length wavy RED-ORANGE hair, determined eyes, light skin. Silver CHAINMAIL shirt with
brown leather straps and shoulder guards, a BLUE tabard over the chainmail down to the
knees, brown leather gloves, brown belt, grey trousers, brown boots. No helmet. In both
hands a long wooden SPEAR with a steel leaf-shaped tip, a little taller than she is.
She never holds a sword, axe, bow, staff or shield.

Row 1: 2 idle (ready stance, spear held upright beside her, tip up; frame 2 chest slightly
raised as she breathes) + 4-frame brisk walk, tabard and hair swaying, spear upright.
Row 2: 3-frame attack (draws the spear back at hip height; lunges forward with a straight
thrust, front knee bent; pulls back) + 1 hit (flinching back, eyes shut, spear held across
her body).
Row 3: 3-frame critical (crouches low with the spear pulled far back, a small white-gold
glint on the tip; leaps into a powerful forward thrust with a short white speed streak
behind the tip; lands and recovers).

Keep every pose COMPACT: the spear never reaches further than half her height in front of
her, and stays well inside the space when pulled back.
```

## 2. Female Archer (used by Tamsin; Sniper gets its own sheet later)

Reference image: `assets/portraits/tamsin.png`.

```
Use the attached portrait as the reference for the character's face, hair, outfit and
colours, as a chibi sprite.

Pixel art sprite sheet for a tactics RPG, ONE character shown in 13 poses arranged in
3 rows on a transparent background, all poses the same size and scale, facing right,
side-on 3/4 view, feet on a shared ground line in each row. Leave clear empty space
between the rows. Row 1: 2 idle frames + 4-frame walk to the right. Row 2: 3-frame attack
+ 1 hit frame. Row 3: 3-frame critical attack.

Colours: the cloth named "blue" is SOLID royal blue (#2F5FD0) with lighter and darker
shades of that same blue. NOTHING else may be blue: no blue eyes, glow, gems or streaks.
Skin, hair, wood, leather and metal in natural colours. No emblems.

FIT RULE - very important: every pose must fit COMPLETELY inside its own space, with
clear empty space on all four sides of it. Keep each pose COMPACT. Nothing (bow tips,
ponytail, arrow or spark) may touch or cross the edge of its space or reach a neighbouring
pose. Leave empty space below the feet and the shadow.

Style: detailed 32-bit era pixel art matching the reference, crisp 1-pixel dark outline,
about 48 colours, no anti-aliasing, no blur. Small shadow ellipse under the feet in every
pose. Same character, same gear, same size in all 13 poses. No text, no labels, no grid
lines, no borders, no background scene. Real transparency, NOT a drawn checkerboard (if
transparency is impossible, plain flat magenta #FF00FF).

Character: a young woman ARCHER (light ranger), from the portrait: long BLONDE hair in a
high ponytail, green eyes, light skin, confident smile. A BLUE high-collared tunic with
short sleeves (the portrait's green tunic becomes blue), brown leather shoulder guard on
one shoulder, brown leather chest strap and belt with a silver buckle, brown leather
bracers, brown trousers and boots. A brown leather QUIVER of grey-feathered arrows on her
back. In her left hand a curved wooden SHORTBOW about as tall as her body.
She never holds a sword, spear, axe, staff or shield.

Row 1: 2 idle (relaxed stance, bow held low in the left hand; frame 2 chest slightly raised
as she breathes) + 4-frame light walk, ponytail bouncing, bow held low.
Row 2: 3-frame attack (raises the bow and nocks an arrow; draws the string back to her
cheek; releases, string hand flung back, the arrow already gone) + 1 hit (flinching back,
eyes shut, bow held close to her chest).
Row 3: 3-frame critical (drops to one knee and draws fully, a small white-gold glint on the
arrowhead; releases with a short white streak just in front of the bow; rises, string hand
back).

Keep every pose COMPACT: the bow stays within her own height, and no arrow is drawn in
flight (the game draws the arrow).
```

## After they are made (Claude)

Cut each into `assets/units/class_lancer_f/` and `assets/units/class_archer_f/` with the
usual sheet script (battle sheets: idle 2, walk 4, attack 3, hit 1, crit 3), check the cut
and sizes and the red team recolour. Then add the female flag per character (Brenna,
Maeve, Tamsin) and make `sprites::for_class` pick `class_<x>_f`, add rows to
docs/ART_TRACKER.md and tick them in ROADMAP.
