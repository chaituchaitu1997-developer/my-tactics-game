# Prompts: item icons, battle effects and interface

Written 3 Dec 2026. These replace the small pictures still drawn by code. Generate each sheet, save it, and send it to be added to the game. Unit sprite prompts are in `docs/PROMPTS_CLASS_SPRITES.md`.

## How to use

- **Setup for every prompt:** open a **new chat** and attach **"Pixel Art RPG Landmark Sprite Sheet.png"** as the style reference, so icons, effects and UI match the map art. Paste the style line, then the prompt.
- **Sheet layout:** each prompt makes **one sheet** with several items in rows and clear space between them. They are cut apart and resized when added, so exact pixel sizes don't matter.
- **If something is missing or wrong:** redraw just those items in the same chat ("Same style and size. Redraw only: ...").
- **Check before sending:** transparent background (no checkerboard), every item separate, no text or labels (except where a prompt asks for letters).

**Style line (paste first):**
```
STYLE REFERENCE: Match the attached sheet's pixel art style exactly: same outline
thickness, shading with light from the top-left, colour brightness and level of detail.
Do NOT copy its objects; draw the new items below.
```

---

# Part 2: Item icons (48)

Every item in the game, plus gold and repair. Icons are small (32 x 32 in the game), so each must read clearly as a simple, bold silhouette.

**Common ending for every icon sheet:**
```
Each icon is a single object on a transparent background, drawn diagonally from bottom-left
to top-right where it is a weapon, centred, about 128x128 pixels, bold simple shapes that
still read when shrunk to 32x32. Detailed 32-bit era pixel art, crisp 1-pixel dark
outline, limited palette, no anti-aliasing, no blur. Clear empty space between icons.
No text, no labels, no grid lines, no background.
```

### Sheet A: Swords and lances (12)
```
[style line]

Pixel art item icon sheet for a tactics RPG, 12 icons in 2 rows of 6:
Row 1 (swords): 1. IRON SWORD, plain dull grey blade, simple brown grip. 2. STEEL SWORD,
brighter steel, wider blade, black grip. 3. SILVER SWORD, gleaming silver-white blade, blue-
grey grip, small gold guard. 4. KEEN SWORD, thin sharp rapier-like blade with a glint at
the tip, red grip. 5. OATHBLADE, a noble longsword with an ornate gold cross-guard and a
red gem in the pommel (the hero's heirloom). 6. ARMORSLAYER, a heavy thick-backed sword
with a jagged, saw-like edge for piercing armour.
Row 2 (lances): 7. IRON LANCE, plain grey spearhead on a wooden shaft. 8. STEEL LANCE,
broader polished spearhead. 9. SILVER LANCE, gleaming silver spearhead with a small gold
collar. 10. JAVELIN, a short throwing spear with feather fletching at the back.
11. HORSESLAYER, a lance with a long hooked blade on one side (for pulling riders down).
12. WING SPEAR, a lance with a winged crossbar and a long elegant spearhead.

[common ending]
```

### Sheet B: Axes and bows (10)
```
[style line]

Pixel art item icon sheet for a tactics RPG, 10 icons in 2 rows (6 + 4):
Row 1 (axes): 1. IRON AXE, plain single-bladed grey axe, wooden handle. 2. STEEL AXE,
larger polished blade. 3. SILVER AXE, gleaming silver double-edged head. 4. HAND AXE,
small throwing axe with a short handle and a cloth wrap. 5. CLEAVER, a huge brutal
butcher-style blade (boss weapon). 6. HAMMER, a heavy war hammer with a square steel head.
Row 2 (bows): 7. SHORT BOW, simple small wooden bow with string. 8. STEEL BOW, bow with
steel-reinforced limbs. 9. LONGBOW, tall elegant dark-wood bow. 10. WYVERN BOW, a curved
bow with dragon-wing shaped limbs.

[common ending]
```

### Sheet C: Tomes and staves (12)
```
[style line]

Pixel art item icon sheet for a tactics RPG, 12 icons in 2 rows of 6. Each tome is a
closed book seen at a slight angle, with a coloured cover and a symbol:
Row 1: 1. EMBER, red cover with a small flame symbol. 2. BLAZE, deeper red cover with a
larger flame. 3. INFERNO, dark crimson cover with a big blazing flame and gold corners.
4. SPARK, yellow cover with a small lightning bolt. 5. THUNDERBOLT, golden cover with a
bigger bolt. 6. STORMCALL, dark purple-grey cover with a storm cloud and bolt, gold corners.
Row 2: 7. GALE, green cover with a swirl of wind. 8. LUMEN, white-and-gold cover with a
radiant sun. 9. GLOOM, black cover with a small purple eye (enemy dark magic).
10. UMBRA, black cover with a glowing violet rune and spikes (enemy). 11. MEND STAFF,
a wooden staff with a round green-white crystal. 12. RENEW STAFF, a white staff with a
golden winged crystal.

[common ending]
```

### Sheet D: Consumables, keys, boosters and money (14)
```
[style line]

Pixel art item icon sheet for a tactics RPG, 14 icons in 2 rows of 7:
Row 1: 1. VULNERARY, small round glass bottle of green healing liquid with a cork.
2. ELIXIR, ornate crystal flask of glowing pink-gold liquid. 3. MASTER SEAL, a gold medal
with a crest and a red ribbon. 4. DOOR KEY, large iron key. 5. CHEST KEY, small golden
key with a round bow. 6. GOLD COINS, a small stack of gold coins. 7. SMITH'S HAMMER, a
blacksmith hammer crossed with a whetstone (weapon repair).
Row 2 (stat boosters, each with its own colour): 8. SERAPH ROBE, a folded white robe with
golden wings embroidered. 9. POWER RING, a gold ring with a red gem. 10. SECRET BOOK,
a small brown book with a glowing yellow eye. 11. SPEEDWING, a single silver-white feather
with a sparkle. 12. GODDESS ICON, a small golden statuette of a praying figure.
13. DRAGONSHIELD, a small round shield with a green dragon scale pattern. 14. TALISMAN,
a purple charm on a cord with a silver star.

[common ending]
```

---

# Part 3: Battle effects (14 strips)

Effects play over the fight close-up and the map. Each is a **short animation strip**: frames side by side in ONE row, same size, the effect centred in each frame. They must be on a **transparent** background and contain **no characters**.

**Common ending for every effect sheet:**
```
Each effect is an animation strip: its frames side by side in ONE horizontal row, every
frame the same size (about 128x128), the effect centred and fully inside each frame,
growing then fading over the frames. Bright, glowing, high contrast. Detailed 32-bit era
pixel art, no anti-aliasing, no blur, no characters, no weapons, no text, no grid lines,
transparent background. Put each strip on its own row with clear space between strips.
```

### Sheet E: Weapon hits (5 strips)
```
[style line]

Pixel art battle effect sheet for a tactics RPG, 5 strips, each on its own row:
1. SWORD SLASH, 4 frames: a bright white curved slash arc appears, sweeps diagonally,
   then breaks into small sparkles.
2. LANCE THRUST, 4 frames: a sharp straight white streak shoots to the right, a small
   impact star at the tip, then fades.
3. AXE CHOP, 4 frames: a heavy downward white arc, a burst of grey debris and small rocks
   at the bottom, then dust.
4. ARROW HIT, 3 frames: a small white impact star with flying splinters, then fading.
5. CRITICAL HIT FLASH, 4 frames: a large golden starburst with radiating rays and sparks,
   expanding then fading.

[common ending]
```

### Sheet F: Magic (5 strips)
```
[style line]

Pixel art battle effect sheet for a tactics RPG, 5 strips, each on its own row:
1. FIRE, 5 frames: a fireball forms, bursts into a big orange-red explosion with flames,
   then smoke.
2. THUNDER, 5 frames: a jagged yellow-white lightning bolt strikes down from the top of
   the frame, a bright flash at the bottom, crackling sparks, fade.
3. WIND, 5 frames: green-white swirling wind blades spiral inward and slice, then
   dissipate.
4. LIGHT, 5 frames: white-gold rays and a radiant cross of light expand, then sparkle away.
5. DARK, 5 frames: a violet-black swirling orb with purple sparks pulses, then implodes
   into black smoke.

[common ending]
```

### Sheet G: Healing and status (4 strips)
```
[style line]

Pixel art battle effect sheet for a tactics RPG, 4 strips, each on its own row:
1. HEAL, 5 frames: soft green and white sparkles rise upward with small plus signs,
   glowing, then fading.
2. LEVEL UP, 6 frames: a golden pillar of light bursts upward with stars and sparkles,
   then fades.
3. DEFEAT, 4 frames: a grey puff of smoke and fading dust (for a unit leaving the field).
4. ARRIVAL, 4 frames: a swirl of white light on the ground that expands into a short
   column of light (reinforcements appearing).

[common ending]
```

---

# Part 4: Interface (UI)

UI frames are drawn so they can stretch to any size ("9-slice"): corners stay fixed, edges and middle repeat. So the frames must have **plain, evenly repeating edges** and **decorative corners only**.

**Common ending for UI sheets:**
```
Every piece is separate, on a transparent background, with clear empty space between
pieces. Frames and buttons have decorated CORNERS but PLAIN, evenly repeating straight
edges and a flat or very subtle middle, so they can be stretched to any size. Detailed
32-bit era pixel art, crisp outlines, no anti-aliasing, no blur. No text, no letters,
no grid lines, no background scene.
```

### Sheet H: Windows and buttons (10 pieces)
```
[style line]

Pixel art user-interface sheet for a fantasy tactics RPG, royal blue and gold theme,
10 pieces:
Row 1: 1. MAIN WINDOW FRAME, about 192x192: deep royal blue panel with a thin gold border
and small ornate gold corner pieces. 2. INNER BOX, about 128x128: darker navy panel with a
thin light-blue border (for stats and lists). 3. DIALOGUE BOX, about 384x128: blue panel
with a gold border and a small separate name plate tab on the top-left.
4. NAME PLATE, about 192x48: a small gold-edged blue banner plate.
Row 2: 5. BUTTON NORMAL, about 192x64: blue with a light top edge and gold border.
6. BUTTON PRESSED: the same button darker and shifted down. 7. BUTTON PRIMARY: the same
shape in red with a gold border (main actions). 8. BUTTON DISABLED: the same shape in dull
grey. 9. TAB ACTIVE, about 160x56: bright blue tab with a gold top border. 10. TAB
INACTIVE: the same tab in dark muted blue.

[common ending]
```

### Sheet I: Small icons and markers (about 30 pieces)
```
[style line]

Pixel art user-interface icon sheet for a fantasy tactics RPG, small icons, each about
64x64, bold and readable when shrunk to 16x16, in rows:
Row 1 (stat icons): HP red heart, STRENGTH red fist, MAGIC purple sparkle star, SKILL green
target, SPEED blue-white winged boot, LUCK gold four-leaf clover, DEFENCE grey shield,
RESISTANCE purple shield with a rune, MOVE brown boot print.
Row 2 (weapon type icons): sword, lance, axe, bow, tome (book), staff - simple bold shapes.
Row 3 (badges): five round rank badges in different colours - gold, silver-blue, green,
bronze, grey - plain discs with a raised rim and an empty centre (the letter is added by
the game); three arena medals - bronze, silver, gold - on a ribbon.
Row 4 (markers): a gold star (upgrade marker); a map selection CURSOR as 4 golden corner
brackets; a small white downward "continue" arrow; a red exclamation mark warning icon;
a gold crown (boss marker); a small blue flag (leader marker).

[common ending]
```

### Sheet J: Bars (4 pieces)
```
[style line]

Pixel art user-interface sheet for a fantasy tactics RPG, 4 horizontal bars, each about
256x24, plain repeating middle so they can be stretched:
1. HP BAR FRAME: a dark empty bar with a thin gold border and rounded ends.
2. HP BAR FILL: a bright green gradient fill with a light top highlight.
3. EXP BAR FILL: a bright gold-yellow fill with a light top highlight.
4. DAMAGE FLASH: a red fill with a light top highlight.

[common ending]
```

---

## Order and priority

| Priority | Sheets | Why |
|---|---|---|
| 2 | A, B, C, D: item icons | Seen constantly in the shop, inventory and battle menus |
| 3 | E, F, G: battle effects | Makes every fight look more impressive |
| 4 | H, I, J: interface | Polish; the current UI works |

## Note for a commercial release

Check that the image tool's plan allows **commercial use** of generated images, and keep a note of which tool made which sheet.
