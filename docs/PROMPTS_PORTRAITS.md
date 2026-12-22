# Prompts: common faces for generic units

Written 7 Dec 2026. Heroes, villains and bosses keep their own portraits. Every other unit (Brigand, Soldier, enemy Archer...) shows the common face of its class.

## How it works in the game

- **One face per class.** Every generic unit of that class uses it.
- **Blue clothes.** The face is drawn with blue clothing, and the game recolours it **red** for enemies and **green** for allies, the same as the class sprites.
- **Fallback.** A class without a face yet keeps the old drawn face.
- **Shared faces.** Soldiers use the Lancer's face and Brigands the Fighter's, unless their own is made.
- **Files.** `assets/portraits/class/<class>.png`, 256 x 256 (cut from the sheets below when added).

## Setup for every sheet

Open a **new chat** and attach **two images**:
1. **`assets/portraits/brenna.png`** (a hero portrait): the style reference for the face, painting and framing.
2. **The class sprite sheets** you made for those classes, where they exist (e.g. the Lancer sheet), so the face wears the same gear.

Then paste the sheet's prompt.

**Style header (start of every sheet):**
```
STYLE REFERENCE: Match the attached portrait exactly: same pixel-art painting style,
same bust framing (head and shoulders, facing slightly right), same lighting, outline,
colour brightness, level of detail and canvas size. Do NOT copy that person; draw the
generic soldiers described below. If a sprite sheet is attached, the soldier wears the
same outfit and gear as that sprite.

Each portrait: a bust (head and shoulders) on a plain transparent background, about
256x256, centred, no frame, no border, no text, no name. Faces are generic, anonymous
rank-and-file soldiers (not heroes): plain, varied, believable.

Colours: all cloth (tunic, tabard, hood, robe, scarf, cape) is SOLID royal blue (#2F5FD0)
with lighter and darker shades of that same blue - the game recolours it into team
colours. NOTHING else may be blue: steel neutral grey, eyes brown or black, no blue
gems, no blue glow, no blue background. Skin, hair, leather and metal in natural colours.

Sheet layout: the portraits in 2 rows of 4, clear empty space between them, all the same
size and scale.
```

---

## Sheet 1: base foot soldiers (8)
```
[style header]

1. LANCER: young soldier in an open-faced round steel helmet, steel shoulder guards,
   blue tabard, a lance shaft over the shoulder.
2. SOLDIER: plain conscript, simple kettle helmet, padded blue gambeson, tired face.
3. FIGHTER: broad-shouldered axeman, messy hair, blue cloth headband, bare muscular
   shoulders with a blue sleeveless vest.
4. BRIGAND: rough bandit, scruffy beard, blue bandana, scar on the cheek, ragged collar.
5. MERCENARY: hardened sell-sword, light stubble, leather jerkin over a blue tunic,
   one steel shoulder pad.
6. ARCHER: lean bowman, blue hood down on the shoulders, quiver strap across the chest.
7. THIEF: young rogue, blue hood up, cloth mask pulled down below the chin, sly grin.
8. KNIGHT: full steel closed helmet with a visor slit (face hidden), blue tabard over
   heavy plate.
```

## Sheet 2: casters, riders and promoted foot (8)
```
[style header]

1. MAGE: young spellcaster, neat dark hair, blue hooded robe with the hood down.
2. CLERIC: gentle healer, blue veil or hood, white collar, small pendant.
3. CAVALIER: mounted knight, open steel helmet, steel breastplate over a blue surcoat.
4. PEGASUS KNIGHT: young woman, short ponytail, light steel breastplate over a blue
   tunic, a white wing feather tucked in the hair.
5. HERO: veteran swordsman, scarred jaw, steel cuirass, blue short cape on the shoulders.
6. HALBERDIER: elite soldier, steel helmet with a blue plume, heavy layered pauldrons.
7. WARRIOR: big axe champion, wild hair, blue headband, fur mantle over the shoulders.
8. SNIPER: sharp-eyed marksman, long blue hooded cloak with the hood down, steel shoulder
   guard on one side.
```

## Sheet 3: promoted and boss classes (8)
```
[style header]

1. GENERAL: massive ornate closed helmet with a crest (face hidden), heavy plate,
   blue tabard.
2. SAGE: older scholar-mage, trimmed beard, high-collared blue robe with gold trim.
3. BISHOP: high priest, tall blue pointed hat, white and gold stole.
4. PALADIN: holy knight, plumed steel helmet with an open face, gold-trimmed plate,
   blue cape.
5. FALCON KNIGHT: elite sky knight, winged steel helmet, silver-trimmed light plate,
   blue cape.
6. ROGUE: master thief, blue hood up, dark leather jacket with buckles, confident smirk.
7. WARLORD: towering battle chief, horned steel helmet, wild beard, fur mantle over dark
   plate, blue sash visible.
8. SORCERER: gaunt pale dark mage, long dark hair, cold eyes, high-collared blue robe,
   a faint VIOLET glow (never blue) around one hand.
```

## Sheet 4: female faces for generic soldiers (10) - added 22 Dec 2026

About one generic soldier in three of these classes is drawn with the female class sprite, and shows this face instead of the male one. The game picks it up as `assets/portraits/class/<class>_f.png` (e.g. `lancer_f.png`); until a face exists the male one is shown.

**Attach (new chat):**
1. `assets/portraits/brenna.png` - style reference (painting, framing).
2. `docs/refs/class_faces_male_ref.png` - the 10 male faces, numbered in the same order as below: same gear, but women.

```
[style header]

Draw the female counterparts of the 10 numbered male faces in the second attached image,
in the SAME ORDER and the SAME layout (2 rows of 5). Each woman wears the SAME helmet,
armour, cloth and gear as the man with her number - only the person changes. Women
soldiers: adult, plain and capable, not glamorous; varied ages, face shapes and hair
colours (brown, black, auburn, blonde, grey). Hair tied back or short so it fits under
helmets. They must NOT look like the hero in the first image or like each other.

1. LANCER: open-faced round steel helmet, a braid showing at the neck, steel shoulder
   guards, blue tabard, lance shaft over the shoulder.
2. HALBERDIER: steel helmet with the visor raised and a blue plume, face visible,
   heavy layered pauldrons.
3. ARCHER: short dark hair, blue hood down on the shoulders, quiver of arrows over
   the shoulder, strap across the chest.
4. SNIPER: blue hood UP, a few strands of hair showing, steel shoulder guard on one side,
   sharp focused eyes.
5. MAGE: young spellcaster, hair in a low bun, blue hooded robe with the hood down,
   round gold clasp.
6. SAGE: older scholar, grey hair pinned up, a few wrinkles, high-collared blue robe
   with gold trim and gold clasp.
7. BISHOP: tall blue mitre with a gold cross, white and gold stole, calm face, hair
   hidden or short.
8. HERO: veteran swordswoman, small scar on the cheek, short messy hair, steel cuirass,
   blue cape with a round silver clasp.
9. MERCENARY: hardened sell-sword, auburn hair tied back, leather jerkin over a blue
   tunic, one steel shoulder pad.
10. PALADIN: plumed steel helmet with an open face and gold trim, white plume, gold-
   trimmed plate, blue cape.
```

**Check:** same order as the reference (1-5 top row, 6-10 bottom row); clothes solid blue; gear matches the male face with the same number; no one looks like Brenna, Tamsin, Ilse, Rhea, Liese, Sable or Khadra.

---

## Check before sending

| ✅ Good | ❌ Ask again |
|---|---|
| Same painted style and framing as the hero portraits | A different art style (flat, chibi, photo-like) |
| Clothes solid blue; steel grey, eyes brown/black | White or grey clothes, or blue armour or eyes |
| Plain, anonymous faces | Faces that look like our named heroes |
| Transparent background, 8 separate busts | A coloured background or frames |

## Order

Sheet 4 (female faces) is the only one still open (22 Dec). For the first three: Sheet 1 first: Brigands, Soldiers, Fighters and Archers are the most common enemies.
