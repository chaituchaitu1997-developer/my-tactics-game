# Brief: unit sprite prompts for Emberfall Tactics

Written 1 Dec 2026. Give this whole file to the agent or person who writes or runs the image prompts.

## 1. The task

Emberfall Tactics is a 2D pixel-art tactics RPG for phones: grid maps, turn-based battles, with a close-up fight scene when two units attack each other.

We need **one common sprite set per class** (Lord, Mercenary, Archer and so on), **not** per character.

- **Colours:** the cloth is drawn in **one pure blue** (the player colour). The game keeps it blue for your army and swaps that blue for **red** (enemy) or **green** (ally), so a player swordsman and an enemy swordsman use the same images.
- **Not based on any portrait:** generic, simple faces, no unique features.
- **Reused everywhere:** named heroes (Kael, Brenna...) use their class sprite on the map. Their identity comes from their portrait, name and the info panel.

## 2. Hard rules (every image)

| Rule | Value |
|---|---|
| Style | Detailed 32-bit era pixel art, crisp 1-pixel dark outline, limited palette (about 32 colours), cel shading with light from the top-left, **no anti-aliasing, no blur, no gradients** |
| View | 3/4 top-down, character **facing right** (the game mirrors for left) |
| Background | **Transparent**. If the tool cannot do real transparency, use plain magenta `#FF00FF` (never a checkerboard pattern) |
| Colours | Cloth (tunic, cape, tabard, sash, robe, saddle cloth) in **one pure royal blue (#2F5FD0 with lighter and darker shades of the same blue)**. **Nothing else may be blue**: steel stays neutral grey, eyes brown or black, no blue gems, no blue sky reflections, no blue glow. Skin, hair, steel, wood, leather and horse in natural colours. No red or green on clothing, no emblems. (White or grey cloth does not work: the game cannot tell it from steel highlights.) |
| Shadow | Small dark shadow ellipse under the feet in every frame |
| Ground line | The feet sit on the **same pixel row in every frame** of a sheet |
| Size in frame | The character fills about **85% of the frame height** and stays fully inside (weapon tips too) |
| Extras | No text, no borders, no grid lines, no watermark, one character only |

## 3. The four sheets per class

| Sheet | File name | Frames | Frame size | Whole sheet |
|---|---|---|---|---|
| Idle (breathing) | `idle.png` | 2 | 96 x 96 | 192 x 96 |
| Walk | `walk.png` | 4 | 96 x 96 | 384 x 96 |
| Attack | `attack.png` | 3 | 128 x 96 | 384 x 96 |
| Hit (flinch) | `hit.png` | 1 | 96 x 96 | 96 x 96 |

All frames sit side by side in **one horizontal row**, evenly spaced. If a tool can't produce these exact pixel sizes, a larger version with the same proportions is fine (e.g. 1536 x 384 for a 4-frame sheet); it gets scaled down afterwards.

Mounted classes (Cavalier, Paladin, Pegasus and Falcon Knight) use the same frame sizes. The mount must fit inside the frame, so the rider is a little smaller.

## 4. Prompt templates

Paste the class's **common description** (section 5) where it says `[DESCRIPTION]`, and its **attack motion** where it says `[ATTACK]`.

**Idle**
```
[DESCRIPTION]

Pixel art sprite sheet, 2-frame idle breathing animation, frames side by side in ONE
horizontal row, same size, same ground line. 3/4 top-down view, facing right, weapon held
at rest. Frame 2: same pose, chest 2 pixels higher, cloth moved slightly. Feet do not move.

Style: detailed 32-bit era pixel art, crisp 1-pixel dark outline, limited palette,
cel shading from the top-left, no anti-aliasing, no blur, no gradients.
Small shadow ellipse under the feet.
Each frame 96x96 pixels, character about 85% of the frame height. Sheet 192x96.
Transparent background, no text, no borders, character only.
```

**Walk**
```
[DESCRIPTION]

Pixel art sprite sheet, 4-frame walking cycle to the right, frames side by side in ONE
horizontal row, same size, same ground line, 3/4 top-down view, weapon held at rest.
Frame 1: right foot forward. Frame 2: feet passing, body 2 px higher.
Frame 3: left foot forward. Frame 4: feet passing, body 2 px higher. Cloth sways.
(Mounted: the horse's legs walk in the same 4 steps.)

Style: same as above. Shadow ellipse under the feet.
Each frame 96x96 pixels. Sheet 384x96. Transparent background, no text, no grid lines.
```

**Attack**
```
[DESCRIPTION]

Pixel art sprite sheet, 3-frame attack, frames side by side in ONE horizontal row,
same size, same ground line, facing right, 3/4 top-down view.
[ATTACK]

Style: same as above. Shadow ellipse under the feet.
Each frame 128x96 pixels (extra width for the swing), character in the left two-thirds
of each frame. Sheet 384x96. Transparent background, no text, no borders.
```

**Hit**
```
[DESCRIPTION]

Single pixel art frame: taking a hit, flinching backwards (away from the right), eyes
shut, body leaning back, knees bent, weapon lowered. 3/4 top-down view, same ground line.

Style: same as above. Shadow ellipse under the feet.
96x96 pixels. Transparent background, no text, no borders, no blood.
```

Every description ends with this colour line (already included below):
> IMPORTANT colours: all cloth (tunic, tabard, cape, sash, robe) in one pure royal blue with lighter and darker shades of that same blue; the game swaps this blue for red or green team colours. NOTHING else may be blue: steel neutral grey, eyes brown or black, no blue gems or glow. Skin, hair, steel, wood and leather in natural colours. No emblems.

## 5. The classes

There are 26 classes. Fighter and Brigand can share one set, and so can Lancer and Soldier.

### Base classes (13)

| # | Class (folder) | Common description | Attack motion |
|---|---|---|---|
| 1 | Lord (`class_lord`) | Generic tactics-RPG unit: LORD, a young noble swordsman, short brown hair, simple face, light armour: steel shoulder guard and breastplate over a tunic and short cape, leather belt and boots, steel longsword. | F1 sword raised high behind the head; F2 big downward slash, cape flying, white slash trail; F3 follow-through, sword low and forward. |
| 2 | Mercenary (`class_mercenary`) | MERCENARY, a hardened sell-sword, short messy dark hair, light stubble, lean build, leather jerkin with one steel shoulder pad, cloth tunic and sash, wrapped forearms, belt pouch, boots, steel broadsword. | F1 sword drawn back at hip, body twisted; F2 fast horizontal slash, white trail; F3 sword extended forward. |
| 3 | Lancer (`class_lancer`) | LANCER, a disciplined foot spearman, open-faced steel helmet, steel breastplate and shoulder guards over a cloth tabard, chainmail sleeves, greaves, long steel-tipped lance held upright, small round shield. | F1 lance pulled back at shoulder height, shield forward; F2 straight thrust, arm fully extended, white streak along the shaft; F3 recovering, lance forward and slightly lowered. |
| 4 | Soldier (`class_soldier`) | SOLDIER, a common foot soldier, plain kettle helmet, padded cloth gambeson, leather belt, simple boots, plain wooden-shafted spear. (May reuse Lancer.) | Same as Lancer, a little stiffer. |
| 5 | Fighter (`class_fighter`) | FIGHTER, a broad-shouldered axeman, short wild hair, cloth headband, bare muscular arms, cloth vest and wide sash, fur-trimmed boots, heavy iron axe held two-handed. | F1 axe raised overhead; F2 heavy downward chop, white arc; F3 axe low after the impact, body bent forward. |
| 6 | Brigand (`class_brigand`) | BRIGAND, a rough mountain bandit, messy hair, bandana, scruffy beard, ragged cloth tunic, leather belts, bare arms, crude iron axe. (May reuse Fighter.) | Same as Fighter, wilder swing. |
| 7 | Knight (`class_knight`) | KNIGHT, a heavy armoured foot knight, full steel plate armour and closed helm, cloth tabard over the plate, large kite shield (plain light face), steel lance, slow and sturdy pose. | F1 shield up, lance drawn back; F2 short powerful thrust behind the shield; F3 lance forward, braced. |
| 8 | Archer (`class_archer`) | ARCHER, a lean bowman, short hair, hood down, light leather armour over a cloth tunic, quiver of arrows on the back, bracer on the bow arm, wooden short bow. | F1 nocking an arrow; F2 bow fully drawn, string at the cheek; F3 arrow released, string vibrating, arm extended. |
| 9 | Mage (`class_mage`) | MAGE, a young spellcaster, simple hair, long cloth robe and hood with a plain hem, rope belt, an open spellbook held in one hand. | F1 book open, free hand raised, small glow; F2 hand thrust forward, bright fireball of light; F3 recoil, glow fading. |
| 10 | Cleric (`class_cleric`) | CLERIC, a gentle healer, simple veil or short hair, long cloth robe and stole, small pendant, wooden staff with a round crystal top. | (Heals, not attacks.) F1 staff raised; F2 staff forward, soft white light; F3 lowering the staff. Name the file `attack.png` anyway. |
| 11 | Cavalier (`class_cavalier`) | CAVALIER, a mounted knight on a brown horse, steel breastplate over a cloth surcoat, open helmet, saddle cloth (plain light), lance and sword at the side. | F1 lance couched back; F2 charging thrust forward, horse leaning in; F3 lance forward, horse settling. |
| 12 | Pegasus Knight (`class_pegasus_knight`) | PEGASUS KNIGHT, a light rider on a white winged horse, wings spread, light breastplate over a cloth tunic, short hair or ponytail, slender lance. | F1 lance raised, wings up; F2 diving thrust, wings back; F3 lance forward, wings level. |
| 13 | Thief (`class_thief`) | THIEF, a nimble rogue, short hair, cloth hood and mask over the mouth, light leather vest over a cloth shirt, belt of pouches, soft boots, short dagger-like sword. | F1 crouched, blade low; F2 quick dash-stab forward; F3 back to crouch. |

### Promoted classes (11)

Same person as the base class, with better gear: stronger armour, a cape or plume, nicer weapon.

| # | Class (folder) | Description changes from the base class |
|---|---|---|
| 14 | Highlord (`class_highlord`) | Lord in polished silver plate with gold trim, longer cape, fine longsword; a lance on the back. |
| 15 | Hero (`class_hero`) | Mercenary in a steel cuirass and cape, broadsword, a hand axe on the belt. |
| 16 | Halberdier (`class_halberdier`) | Lancer in heavier plate with a plumed helmet, long halberd. |
| 17 | Warrior (`class_warrior`) | Fighter with steel bracers and a fur mantle, huge axe, a bow on the back. |
| 18 | General (`class_general`) | Knight in massive ornate plate, tower shield, heavy lance, an axe at the hip. |
| 19 | Sniper (`class_sniper`) | Archer with a long cape and a finer longbow, a short sword at the hip. |
| 20 | Sage (`class_sage`) | Mage in a long layered robe with a high collar, thicker tome, a staff on the back. |
| 21 | Bishop (`class_bishop`) | Cleric in an ornate robe and mitre-like hat, tall staff, a small tome at the belt. |
| 22 | Paladin (`class_paladin`) | Cavalier in full plate on an armoured horse, cape, lance; a sword and an axe on the saddle. |
| 23 | Falcon Knight (`class_falcon_knight`) | Pegasus Knight in light plate, larger wings, lance and a sword. |
| 24 | Rogue (`class_rogue`) | Thief in a longer cloak, dual belts, a finer blade. |

### Boss-only classes (2)

| # | Class (folder) | Common description | Attack motion |
|---|---|---|---|
| 25 | Warlord (`class_warlord`) | WARLORD, a towering battle chief, horned helmet, heavy fur mantle over plate, huge two-handed axe, a sword at the hip. | Same as Fighter, heavier. |
| 26 | Sorcerer (`class_sorcerer`) | SORCERER, a dark spellcaster, gaunt face, high-collared long robe, hood, a dark tome with a glowing rune. | F1 tome raised; F2 hand forward, swirling orb of magic; F3 recoil. |

**Order to make them:** 13 base classes first (every chapter uses them), then the 11 promoted, then the 2 boss classes.

## 6. What to hand back

- One folder per class with the four files: `class_<name>/idle.png`, `walk.png`, `attack.png`, `hit.png`.
- PNG with transparency (or the magenta background).
- **Before sending, check:**
  - [ ] frames in one row, correct count
  - [ ] feet on the same row in every frame
  - [ ] nothing cut off at the frame edge
  - [ ] cloth is one pure blue, and nothing else is blue (steel grey, eyes not blue)
  - [ ] the weapon is the class's weapon in every pose (e.g. a Lancer never holds a sword)
  - [ ] no checkerboard background, no watermark
  - [ ] the same character in all four sheets (same face, gear and size)

**Idle sheets are often redrawn per frame:** many tools draw frame 2 from scratch, so the face and armour change and the unit flickers in game. If that happens, send just frame 1; frame 2 is made from it by raising the upper body 1 pixel (this is how Kael's idle was fixed).

**Size:** sheets can come out at any size; they are rescaled when added so every class stands as tall as Kael. Just keep all 13 poses of one sheet at the same scale.

**Bows and tomes:** the game draws the flying arrow or spell itself, so their sheets must not show arrows or bolts flying away, and their critical poses must not use sword-style crescent arcs (a glow on the bow or book is fine).

**Tip for consistency:** generate the idle sheet first. Attach it as the reference image for the other three sheets of that class, starting the prompt with "Use the attached character exactly".

## 7. Reference

- `docs/ART_SPEC.md`, section 2: the sprite plan and the status of each class.
- `docs/sprites/`: the current code-drawn sprites, a guide to pose and size.
- `assets/units/kael/`: the first hand-made test set (an earlier 48 x 48 trial; the new standard is 96 x 96).
