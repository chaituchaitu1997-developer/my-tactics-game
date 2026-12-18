# Prompts: the 3 legendary (paid) heroes

Written 16 Dec 2026. Chosen by the owner: **Ren Ashpalm** (Monk), **Korrath Emberscale** (Shapeshifter), **Hilde Gearwright** (Siege Engineer). Plan and rules: Claude Doc "Emberfall Tactics: Ads and in-app purchases plan". Stats are drafts, to be balanced with the owner before any code.

## What to make (in this order)

| # | Image | Hero | Chat | Attach | Save as (Downloads) |
|---|---|---|---|---|---|
| 1 | Portrait | Ren | New chat A | `assets/portraits/brenna.png` | "Ren portrait (final).png" |
| 2 | Portrait | Korrath (human) | Chat A | same | "Korrath portrait (final).png" |
| 3 | Portrait | Hilde | Chat A | same | "Hilde portrait (final).png" |
| 4 | Main sheet, 13 poses | Ren | New chat B | Kael's sheet + Ren's portrait | "Ren main sheet (final).png" |
| 5 | Main sheet, 13 poses | Korrath human | New chat C | Kael's sheet + Korrath's portrait | "Korrath human sheet (final).png" |
| 6 | Dragon sheet, 13 poses | Korrath dragon | Chat C | (sheet 5 is in the chat) | "Korrath dragon sheet (final).png" |
| 7 | Transform strip, 3 poses | Korrath | Chat C | | "Korrath transform (final).png" |
| 8 | Main sheet, 13 poses | Hilde | New chat D | Kael's sheet + Hilde's portrait | "Hilde main sheet (final).png" |

- Kael's sheet = `~/Downloads/Red-Scarf Swordsman Animation Sheet-1.png`.
- One chat per hero for the sprites, so every pose is the same person (the 12 Dec rule). Never ask the tool to edit an image; for a broken pose, ask for just that pose and it gets spliced in.
- Optional later: portrait 4 = Korrath's dragon face (for the dragon's combat screen).

## Check before sending

| Good | Ask again |
|---|---|
| Same face, hair and outfit as the portrait | A different-looking person |
| Chibi proportions and big eyes, like Kael | A realistic, small-headed look |
| Cloth named "blue" is solid blue; nothing else is blue | Blue skin, eyes, glow, metal or fire |
| Every pose has empty space on all 4 sides | A fist, tail, wing, flame or ballista touching an edge |
| Transparent background (or flat magenta) | A drawn checkerboard |

---

## Portraits (chat A, attach `brenna.png`)

**Portrait header (paste first, every time):**
```
STYLE REFERENCE: Match the attached portrait exactly: same pixel-art painting style,
same bust framing (head and shoulders, facing slightly right), same lighting, outline,
colour brightness, level of detail and canvas size. Do NOT copy that person; draw the
character described below.

One portrait: a bust (head and shoulders) on a plain transparent background, about
256x256, centred, no frame, no border, no text, no name. A unique, memorable HERO face
(this is a rare legendary character), clearly different from a generic soldier.

Colours: the cloth named "blue" is SOLID royal blue (#2F5FD0) with lighter and darker
shades of that blue. NOTHING else may be blue: eyes, gems, glow and metal are never blue.
```

### 1. Ren Ashpalm (Monk)
```
[portrait header]

REN ASHPALM, a martial-arts MONK in his late twenties. Calm, focused face with a small
confident half-smile; warm brown skin; dark brown eyes; short black hair tied in a small
topknot; a thin scar through his left eyebrow. He wears a blue sleeveless wrap-top
crossed over the chest, a wide ORANGE sash, and a string of wooden prayer beads round
his neck. Forearms wrapped in pale cloth bandages. Lean and muscular, not bulky.
```

### 2. Korrath Emberscale (Shapeshifter, human form)
```
[portrait header]

KORRATH EMBERSCALE, a tall proud man of about thirty-five, last of an old dragon
bloodline. Sharp jaw, short dark-red swept-back hair with two short black horns
growing back from his temples, glowing EMBER-ORANGE eyes with slit pupils, a few small
dark-red scales on his cheekbone and neck. He wears a long blue high-collared coat with
black leather trim and a bronze clasp. Stern, blunt expression. His right hand, raised
near his chin, is scaled and clawed in dark red.
```

### 3. Hilde Gearwright (Siege Engineer)
```
[portrait header]

HILDE GEARWRIGHT, a sturdy woman engineer of about thirty. Freckled face, ash-blonde hair
in a thick braid over one shoulder, a smudge of soot on one cheek, grey-green eyes, a
gruff confident grin. Brass-rimmed GOGGLES pushed up on her forehead. She wears a blue
work shirt with rolled sleeves under a brown leather apron full of small tools (a
wrench, a pencil), and a leather shoulder strap. Strong arms.
```

---

## Sprite sheets

**Style header (paste first in chats B, C and D, with Kael's sheet + the hero's portrait attached):**
```
ART STYLE REFERENCE: The FIRST attached image (the red-scarf swordsman) is ONLY the art
style reference. Copy exactly its art style: chibi anime proportions (big head about one
third of the body height, short body and legs), big expressive anime eyes, clean 1-pixel
dark outline, cel shading with light from the top-left, the same bright and saturated
colour level, the same pixel size and level of detail, and the same overall character
size. Do NOT copy that character: not his hair, scarf, cape, sword or poses.
The SECOND attached image (the portrait) is the character to draw: same face, hair,
outfit and colours, as a chibi sprite.

Pixel art sprite sheet for a tactics RPG, ONE character shown in 13 poses arranged in
3 rows on a transparent background, all poses the same size and scale, facing right,
side-on 3/4 view, feet on a shared ground line in each row. Leave clear empty space
between the rows. Row 1: 2 idle frames + 4-frame walk to the right. Row 2: 3-frame attack
+ 1 hit frame. Row 3: 3-frame critical attack.

Colours: the cloth named "blue" is SOLID royal blue (#2F5FD0) with lighter and darker
shades of that same blue. NOTHING else may be blue: no blue eyes, glow, gems, fire or
streaks. Skin, hair, wood, leather and metal in natural colours. No emblems.

FIT RULE - very important: every pose must fit COMPLETELY inside its own space, with
clear empty space on all four sides of it. Keep each pose COMPACT. Nothing (fist, foot,
claw, tail, wing, flame, wheel, spark or streak) may touch or cross the edge of its space
or reach a neighbouring pose. Leave empty space below the feet and the shadow.

Style: detailed 32-bit era pixel art matching the reference, crisp 1-pixel dark outline,
about 48 colours, no anti-aliasing, no blur. Small shadow ellipse under the feet in every
pose. Same character, same gear, same size in all 13 poses. No text, no labels, no grid
lines, no borders, no background scene. Real transparency, NOT a drawn checkerboard (if
transparency is impossible, plain flat magenta #FF00FF).
```

### 4. Ren Ashpalm, main sheet (chat B)
```
[style header]

MONK ONLY: he fights with his BARE FISTS (bandaged hands) in every pose. No sword,
staff, spear, bow, book or shield.

Character: REN ASHPALM from the portrait: black topknot, blue sleeveless wrap-top, wide
ORANGE sash with its ends hanging short, loose dark-brown trousers tied at the shins,
bare feet with cloth ankle wraps, wooden prayer beads, bandaged forearms.

Row 1: 2 idle (relaxed fighting stance, fists loosely raised, weight on the back foot;
frame 2 chest slightly raised) + 4-frame light, springy walk, sash ends swaying.
Row 2: 3-frame attack (fist pulled back to the hip; straight punch forward with a small
white impact flash at the knuckles; recover to stance) + 1 hit (flinching back, eyes
shut, arms raised to guard).
Row 3: 3-frame critical (deep stance, both palms drawn back with a warm GOLDEN glow
gathering in his hands; double palm strike forward with a bright golden burst at the
palms; settle back, glow fading).

Keep every strike COMPACT: the punching arm reaches no further than half his height
in front of him. No flying energy blasts (the game draws the hit). Glow is gold, never
blue.
```

### 5. Korrath Emberscale, human sheet (chat C)
```
[style header]

SHAPESHIFTER, HUMAN FORM: he fights with the CLAWS of his scaled right hand in every pose.
No sword, spear, bow, staff, book or shield.

Character: KORRATH EMBERSCALE from the portrait: dark-red swept-back hair, two short
black horns, ember-orange eyes, long blue high-collared coat to the knees with black
trim, black trousers, dark boots, right forearm and hand covered in dark-red scales
with black claws.

Row 1: 2 idle (standing tall and proud, clawed hand flexed at his side; frame 2 chest
slightly raised) + 4-frame steady walk, coat tails swaying.
Row 2: 3-frame attack (clawed hand drawn back; short claw swipe forward with three small
ORANGE claw streaks at the hand; recover) + 1 hit (flinching back, eyes shut, scaled arm
raised to block).
Row 3: 3-frame critical (crouch, eyes and scales glowing ember-orange, small sparks at
his hand; lunging double claw slash with orange-red streaks close to the hand; land,
glow fading).

Coat tails and streaks stay close to the body. Glow and fire are ORANGE-RED, never blue.
```

### 6. Korrath Emberscale, dragon sheet (same chat C)
```
Same character, same style, same chat. Now his DRAGON FORM, a new sheet with the same
13-pose layout (row 1: 2 idle + 4 walk; row 2: 3 attack + 1 hit; row 3: 3 critical),
facing right, transparent background, same FIT RULE and colour rules as before.

Character: a compact, chibi-proportioned DRAGON (big head, short body, sturdy legs),
standing on all four legs, about 1.3 times the HEIGHT of his human sprite - NOT wider
than it is tall. Dark-red scales with black plates along the back, glowing ember-orange
cracks between the scales, ember-orange eyes, two black horns like his human form, a
torn scrap of his blue coat tied round the neck like a scarf (the only blue).
Wings FOLDED tight against the back in every pose (never spread). Tail curled close
round the feet, never stretched out.

Row 1: 2 idle (breathing, wisps of smoke at the nostrils) + 4-frame heavy walk.
Row 2: 3-frame attack (rears the head back with an orange glow in the throat; opens the
jaws with a SHORT burst of flame at the mouth only; closes the mouth, smoke) + 1 hit
(flinching, eyes shut, head pulled in).
Row 3: 3-frame critical (rears up on the hind legs with the glow cracks blazing; a big
flame burst AT the open jaws, still inside the pose's space; lands back on four legs).

IMPORTANT: no fire stream flying away from him (the game draws the breath); flames stay
at the mouth. Fire is orange-red, never blue.
```

### 7. Korrath Emberscale, transform strip (same chat C)
```
Same character, same style. ONE row of 3 poses on a transparent background, same FIT
RULE, showing the TRANSFORMATION, all at the same scale as the two sheets:
1: the human Korrath crouching, glowing ember cracks spreading over his body, eyes blazing.
2: halfway: a swirl of orange fire and scales round a dark silhouette that is half man,
   half dragon (compact, inside its space).
3: the dragon from the dragon sheet, landing on four legs with a small burst of embers.
```

### 8. Hilde Gearwright, main sheet (chat D)
```
[style header]

SIEGE ENGINEER ONLY: her weapon is a small WHEELED BALLISTA (a crossbow-like siege
engine on a two-wheeled wooden cart) in every pose. No sword, spear, bow, staff or shield.

Character: HILDE GEARWRIGHT from the portrait: ash-blonde braid, brass goggles (pushed up
in idle and walk, pulled down over her eyes when firing), blue work shirt with rolled
sleeves, brown leather apron with small tools, dark trousers, heavy work boots.

The ballista: dark wood frame on two small iron-rimmed wheels, a short steel bow arm,
loaded with one thick bolt. Keep it COMPACT: about as tall as Hilde's waist and no longer
than her own height; it stands right IN FRONT of her (on the right), never behind.

Row 1: 2 idle (standing behind the ballista, one hand on it; frame 2 she pats it) +
4-frame walk pushing the ballista forward by its handles, wheels turning.
Row 2: 3-frame attack (goggles down, cranking the winch; she pulls the lever and the bolt
leaves with a small white puff at the front of the ballista; the ballista jolts back,
smoke) + 1 hit (flinching back behind the ballista, eyes shut, hands up).
Row 3: 3-frame critical (she kicks a brace into the ground and aims, a red glow on the
bolt tip; firing with a big white-and-orange blast at the front of the ballista; the
ballista rocks back on its wheels, she grins, smoke).

IMPORTANT: no bolt flying away from the ballista (the game draws the shot); only the
puff and blast at the ballista's front. Everything, including the ballista and smoke,
stays inside each pose's space.
```

---

## Effects and icons (added 16 Dec)

Same setup as `docs/PROMPTS_ICONS_FX_UI.md`: new chat, attach "Pixel Art RPG Landmark Sprite Sheet.png", paste the style line, then the prompt.

Not needed as art (the game draws them in code or reuses what exists): the ballista bolt in flight (code, like the arrow), the dragon's fire breath in flight (code, like the fire spell) and its hit (`fx/fire.png`), critical flashes (`fx/crit.png`), sounds (existing hit/crit sounds), the transform (the strip from the sprite chat).

**Style line (paste first):**
```
STYLE REFERENCE: Match the attached sheet's pixel art style exactly: same outline
thickness, shading with light from the top-left, colour brightness and level of detail.
Do NOT copy its objects; draw the new items below.
```

### 9. Hit effects (3 strips) -> `fx/punch.png`, `fx/claw.png`, `fx/blast.png`
```
[style line]

Pixel art battle effect sheet for a tactics RPG, 3 strips, each on its own row:
1. PUNCH IMPACT, 4 frames: a round white shockwave ring bursts out from the centre with
   short speed lines and a small golden spark star, then the ring widens and fades.
2. CLAW RAKE, 4 frames: three parallel curved ORANGE-RED claw slashes rake diagonally
   from top-left to bottom-right, glowing ember edges, then break into small embers.
3. BALLISTA BLAST, 4 frames: a heavy bolt impact: a sharp white-and-orange explosion
   star, flying wood splinters and grey smoke puffs, then the smoke drifts and fades.

Each effect is an animation strip: its frames side by side in ONE horizontal row, every
frame the same size (about 128x128), the effect centred and fully inside each frame,
growing then fading over the frames. Bright, glowing, high contrast. Detailed 32-bit era
pixel art, no anti-aliasing, no blur, no characters, no weapons, no text, no grid lines,
transparent background. Put each strip on its own row with clear space between strips.
```

### 10. Icons (6) -> `items/gauntlets.png`, `items/dragon_heart.png`, `items/ballista.png`, `ui/icons/w_fist.png`, `ui/icons/w_dragon.png`, `ui/icons/w_siege.png`
```
[style line]

Pixel art item icon sheet for a tactics RPG, 6 icons in 2 rows of 3:
Row 1 (weapons): 1. GAUNTLETS, a pair of leather-and-brass fist wraps with cloth
bandages, shown as one clenched fist. 2. DRAGON HEART, a glowing dark-red gemstone shaped
like a heart with ember-orange cracks and a small black horn on each side. 3. BALLISTA,
a small wooden siege crossbow on two iron-rimmed wheels, loaded with a thick bolt,
drawn from the side.
Row 2 (small weapon-type symbols, simple and bold, readable at 16x16): 4. FIST, a single
clenched fist. 5. DRAGON, a dragon head in profile with a horn, red. 6. SIEGE, a heavy
bolt with a broad steel head, pointing diagonally up-right.

Each icon is a single object on a transparent background, drawn diagonally from
bottom-left to top-right where it is a weapon, centred, about 128x128 pixels, bold simple
shapes that still read when shrunk to 32x32. Detailed 32-bit era pixel art, crisp 1-pixel
dark outline, limited palette, no anti-aliasing, no blur. Clear empty space between
icons. No text, no labels, no grid lines, no background.
```
