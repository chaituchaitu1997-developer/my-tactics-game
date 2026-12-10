# Prompts: class sprite sheets (17 to make)

Written 3 Dec 2026. Generate each sheet in your image tool, save it, and send it to be added to the game. Rules behind these prompts: `docs/SPRITE_BRIEF.md`.

## How to use

1. **Base classes and bosses:** open a **new chat**, attach **Kael's sheet** ("Red-Scarf Swordsman Animation Sheet-1.png") as the style reference, paste the **style header** (below), then paste the class's prompt underneath it.
2. **Promoted classes:** use the **same chat** where its base class came out right (e.g. the Mage chat for the Sage). The promoted prompts are written for that and need no header.
3. **If a few frames are wrong** (wrong weapon, missing pose), fix them in the same chat:
   ```
   Same character, same style, size and colours. Redraw ONLY these poses in one row on a
   transparent background: [describe the poses]. He holds the [WEAPON] in every pose.
   ```
4. **Check before sending:**

   | ✅ Good | ❌ Ask again |
   |---|---|
   | Chibi style with big eyes, like Kael | A realistic, small-headed look |
   | Cloth is solid blue; nothing else is blue | White cloth, or blue armour, eyes or glow |
   | The class's own weapon in all 13 poses | A different weapon in some poses |
   | Transparent background | A checkerboard drawn into the picture |

Sheets can come out at any size; they are rescaled to Kael's height when added.

## Style header (paste first, for base classes and bosses)

```
ART STYLE REFERENCE: Use the attached image ONLY as the art style reference. Copy exactly
its art style: chibi anime proportions (big head about one third of the body height,
short body and legs), big expressive anime eyes, clean 1-pixel dark outline, the same
outline thickness, cel shading with light from the top-left, the same bright and
saturated colour level, the same pixel size and level of detail, and the same overall
character size. Do NOT copy the character himself: not his spiky red-brown hair, not his
red scarf or cape, not his sword, not his poses. Draw a completely different character:
the one described below.

Pixel art sprite sheet for a tactics RPG, ONE character shown in 13 poses arranged in
3 rows on a transparent background, all poses the same size and scale, facing right,
side-on 3/4 view, feet on a shared ground line in each row. Leave clear empty space
between the rows. Row 1: 2 idle frames + 4-frame walk to the right. Row 2: 3-frame attack
+ 1 hit frame. Row 3: 3-frame critical attack.

Colours: the cloth named below is SOLID royal blue (#2F5FD0) with lighter and darker
shades of that same blue. NOTHING else may be blue: steel is neutral grey, eyes brown or
black, no blue glow, gems or streaks. Skin, hair, wood, leather and animals in natural
colours. No emblems.

Style: detailed 32-bit era pixel art matching the reference, crisp 1-pixel dark outline,
about 48 colours, no anti-aliasing, no blur. Small shadow ellipse under the feet in every
pose. Same character, same gear, same size in all 13 poses. Keep the whole weapon inside
each pose's space. No text, no labels, no grid lines, no borders, no background scene.
```

---

## Base classes (7)

### 1. Mage (Orrin; also enemy mages)
```
MAGE ONLY: he holds an open SPELLBOOK in his left hand in every pose. No sword, staff,
spear, bow or shield.

Character: generic MAGE, a young man with neat short dark hair, clever calm face, a long
hooded robe to his shins with the hood down, wide sleeves, rope belt with a pouch, brown
boots, a thick leather-bound spellbook. Blue cloth: the robe and hood.

Row 1: 2 idle (book open in his left hand, right hand relaxed; frame 2 chest slightly
raised) + 4-frame walk, robe swaying.
Row 2: 3-frame spell (right hand raised with a small orange glow; hand thrust forward with
a bright orange flash at the palm; recoil, glow fading) + 1 hit (flinching back, eyes
shut, BOOK still in hand).
Row 3: 3-frame critical (book raised high, pages glowing gold, a golden magic circle
under his feet; both hands forward with a big golden-orange flash at his hands; steady
stance, circle fading).

IMPORTANT: no fireball, beam or bolt flying away from him (the game draws the spell).
Only glows and flashes at his hands, book and feet. Magic glow is ORANGE-GOLD, never blue.
No crescent slash arcs.
```

### 2. Cleric (Liese, Wren; also enemy healers)
```
CLERIC ONLY: she holds a HEALING STAFF in every pose. No sword, book, bow or shield.

Character: generic CLERIC, a gentle young woman with long light-brown hair, kind face,
a long robe with a short shoulder cape and a simple white collar, a small pendant,
soft boots, a wooden staff with a round golden crystal on top. Blue cloth: the robe and
shoulder cape (the collar stays white).

Row 1: 2 idle (staff held upright beside her; frame 2 chest slightly raised) + 4-frame
walk, robe swaying.
Row 2: 3-frame heal (staff raised; staff held forward with a soft white-gold light at the
crystal; lowering the staff, light fading) + 1 hit (flinching back, eyes shut, STAFF
still in hand).
Row 3: 3-frame critical (staff raised high with both hands, crystal shining bright gold,
a ring of golden light under her feet; staff swept forward with a big golden sparkle
burst at the crystal; steady stance, glow fading).

IMPORTANT: no beams or orbs flying away (the game draws the healing effect). Only light
at the staff and her feet. Glow is GOLD and WHITE, never blue.
```

### 3. Mercenary (enemy sell-swords; hired units)
```
SWORDSMAN ONLY: he holds a BROADSWORD in every pose. No lance, axe, bow or shield.

Character: generic MERCENARY, a hardened young sell-sword, short messy dark hair, light
stubble, lean build, leather jerkin with one steel shoulder pad, a cloth tunic and sash,
wrapped forearms, belt pouch, boots, a steel broadsword. Blue cloth: the tunic and sash.

Row 1: 2 idle (sword held low at his side; frame 2 chest slightly raised) + 4-frame walk.
Row 2: 3-frame attack (sword drawn back at hip level, body twisted; fast horizontal slash
forward with a white trail; follow-through, sword extended) + 1 hit (flinching back, eyes
shut, SWORD still in hand).
Row 3: 3-frame critical (leaps forward with the sword drawn back, blade glowing gold;
spinning horizontal slash in mid-air with a big golden arc; lands in a low crouch, sword
extended, glow fading).
```

### 4. Knight (heavy armour; Sera; enemy knights)
```
ARMOURED KNIGHT ONLY: he holds a LANCE and a big KITE SHIELD in every pose. No sword or
axe.

Character: generic KNIGHT, a sturdy soldier in full heavy steel plate armour with a closed
helmet (face hidden behind a visor slit), large pauldrons, a cloth tabard over the plate,
a big kite shield on the left arm, a heavy steel lance. Slow, solid stance. Blue cloth:
the tabard and the shield's face (the shield rim is grey steel).

Row 1: 2 idle (lance upright, shield in front; frame 2 chest slightly raised) + 4-frame
heavy walk.
Row 2: 3-frame attack (shield up, lance drawn back; short powerful thrust behind the
shield with a white streak; lance forward, braced) + 1 hit (staggering back behind the
shield, LANCE still in hand).
Row 3: 3-frame critical (plants his feet, lance glowing gold; huge charging thrust with a
golden streak and sparks; braced stance with the lance forward, glow fading).
```

### 5. Cavalier (mounted; Garrett; enemy riders)
```
MOUNTED LANCER ONLY: a rider on a horse, holding a LANCE in every pose, a sword in a
scabbard on the saddle (never drawn). No axe or bow.

Character: generic CAVALIER, a young knight riding a brown horse: steel breastplate over a
cloth surcoat, open helmet, leather gloves, a steel lance; the horse has a saddle,
reins and a saddle cloth. The horse and rider fit inside each pose's space (rider a
little smaller so the whole horse fits). Blue cloth: the rider's surcoat and the saddle
cloth.

Row 1: 2 idle (horse standing, lance upright; frame 2 the horse lifts its head slightly)
+ 4-frame walk (the horse's legs step, the rider bobs).
Row 2: 3-frame attack (lance couched back; charging thrust forward, horse leaning in, a
white streak; lance forward, horse settling) + 1 hit (rider flinching, horse rearing
slightly, LANCE still in hand).
Row 3: 3-frame critical (horse rears up, lance raised and glowing gold; galloping charge
with a golden streak and sparks; horse lands, lance forward, glow fading).
```

### 6. Pegasus Knight (flying; Skye; enemy fliers)
```
FLYING LANCER ONLY: a rider on a white winged horse, holding a slender LANCE in every
pose. No sword, axe or bow.

Character: generic PEGASUS KNIGHT, a young woman with a short ponytail riding a white
winged horse with large white feathered wings: light steel breastplate over a cloth
tunic, light boots, a slender lance. The pegasus hovers just above the ground (shadow
below it). Wings and rider fit inside each pose's space. Blue cloth: the rider's tunic and
the saddle cloth. The wings stay WHITE.

Row 1: 2 idle (hovering, wings half open; frame 2 wings slightly raised) + 4-frame flight
(wings beating up and down).
Row 2: 3-frame attack (lance raised, wings up; diving thrust, wings back, a white streak;
lance forward, wings level) + 1 hit (rider flinching, pegasus jolting back, LANCE in
hand).
Row 3: 3-frame critical (climbs high, lance glowing gold; steep dive with a golden streak
and feathers flying; pulls up level, lance forward, glow fading).
```

### 7. Thief (Pip; enemy thieves)
```
THIEF ONLY: he holds a SHORT DAGGER-LIKE SWORD in every pose. No long sword, axe, bow or
shield.

Character: generic THIEF, a nimble young rogue, messy short hair, a cloth hood (down) and
a cloth mask pulled below the chin, light leather vest over a cloth shirt, a belt of
pouches, wrapped wrists, soft boots, a short sword. Quick, crouched stance. Blue cloth:
the hood and shirt.

Row 1: 2 idle (crouched, blade low; frame 2 chest slightly raised) + 4-frame sneaking walk.
Row 2: 3-frame attack (crouched, blade back; quick dash-stab forward with a short white
streak; back to crouch) + 1 hit (flinching back, eyes shut, BLADE still in hand).
Row 3: 3-frame critical (vanishes into a leap, blade glowing gold; two fast crossing
slashes with golden streaks; lands crouched behind, blade raised, glow fading).
```

---

## Promoted classes (8)

**In the base class's chat:** paste the prompt as written.

**In a new chat:** attach **only the base class sheet** (NOT Kael's sheet: with it attached, the tool copies Kael's hair and face, as happened with the first Sniper try). Start the prompt with the lines below, then the class prompt **without its first paragraph**, and end with the background line.

```
The attached image is a sprite sheet of a [CLASS]. Draw the PROMOTED version of THIS SAME
[CLASS]: same face, same hair, same build, same chibi art style, outline, shading,
colours, pixel size and character size as the attached sheet. Do NOT change the face or
hair. Only the gear is upgraded. Any extra weapon named below stays sheathed or on the
back in EVERY pose - it is NEVER held.
```
End every prompt with:
```
BACKGROUND: real transparency (alpha), NOT a drawn checkerboard pattern. If transparency
is not possible, use a plain flat magenta (#FF00FF) background.
```

(Older header kept below for reference.)

| Promoted class | Base sheet to attach |
|---|---|
| Sniper | Chibi Archer RPG Sprite Sheet.png |
| Hero | Chibi Swordsman Battle Sprite Sheet.png |
| General | Blue Knight Lance Sprite Sheet.png |
| Sage | Chibi Mage 13-Frame Sprite Sheet.png |
| Bishop | Chibi Cleric RPG Sprite Sheet.png |
| Paladin | Chibi Lancer Cavalry Sprite Sheet.png |
| Falcon Knight | Pegasus Knight Pixel-Art Sprite Sheet.png |
| Rogue | Rogue Assassin Pixel Art Sprite Sheet.png |

```
ATTACHED IMAGES: the FIRST image is the art style reference; the SECOND image is the
base character. Draw the PROMOTED version of the character in the SECOND image: the same
person (same face, hair and build) with upgraded gear as described below. Copy exactly
the art style of both images: chibi anime proportions (big head, short body), big
expressive eyes, clean 1-pixel dark outline, cel shading from the top-left, bright
colours, same pixel size, same overall character size.

Pixel art sprite sheet for a tactics RPG, ONE character shown in 13 poses arranged in
3 rows on a transparent background, all poses the same size and scale, facing right,
side-on 3/4 view, feet on a shared ground line in each row, clear empty space between
the rows. Detailed 32-bit era pixel art, crisp 1-pixel dark outline, no anti-aliasing,
no blur. Small shadow ellipse under the feet in every pose. Same character, same gear,
same size in all 13 poses. Keep the whole weapon inside each pose's space.
```

### Promoted prompts

### 8. Sniper (from Archer)
```
Now make the PROMOTED version of the archer above: the SNIPER. EXACTLY the same art style,
size, proportions, outline, shading and sheet layout (13 poses in 3 rows, transparent
background, facing right, clear space between rows).

Same young archer, now an elite marksman: a long hooded cloak with the hood down and a
tattered hem, a light steel shoulder guard on the bow-arm side, a leather chest guard,
steel bracers, a larger quiver, a short sword in a scabbard on his belt (never drawn), and
a bigger, finer LONGBOW with dark wood and metal tips. He holds the LONGBOW in EVERY pose.

Colours: cloak, hood and tunic SOLID royal blue (#2F5FD0) with shades of that blue.
Nothing else is blue. Glows are GOLD only.

Row 1: 2 idle (longbow low in his left hand) + 4-frame walk, cloak swaying.
Row 2: 3-frame attack (nocking an arrow; full draw to the cheek; just released, string
snapped forward) + 1 hit (flinching back, LONGBOW in hand).
Row 3: 3-frame critical (leaps back drawing in mid-air, bow and arrow tip glowing gold;
mid-air release with a small golden flash at the bow only; lands kneeling, bow aimed).

IMPORTANT: no arrows or streaks flying away from the bow. No crescent arcs.
No text, no labels, no grid, no background.
```

### 9. Hero (from Mercenary)
```
Now make the PROMOTED version of the mercenary above: the HERO. EXACTLY the same art style,
size, proportions, outline, shading and sheet layout.

Same sell-sword, now a famous champion: a steel cuirass over the tunic, both shoulders in
steel pauldrons, a short cape at the back, steel bracers, a finer broadsword, and a hand
axe hanging on his belt (never used). He holds the BROADSWORD in EVERY pose.

Colours: tunic, sash and cape SOLID royal blue (#2F5FD0). Nothing else is blue.

Row 1: 2 idle + 4-frame walk, cape swaying.
Row 2: 3-frame attack (sword back at the hip; fast wide slash with a white arc;
follow-through) + 1 hit (SWORD in hand).
Row 3: 3-frame critical (leaping spin, blade glowing gold; huge golden circular slash;
lands crouched, sword extended, glow fading).
No text, no labels, no grid, no background.
```

### 10. General (from Knight)
```
Now make the PROMOTED version of the knight above: the GENERAL. EXACTLY the same art style,
size, proportions, outline, shading and sheet layout.

Same knight, now a commander: massive ornate steel plate with gold trim, a horned or
crested closed helmet, a huge rectangular tower shield, a heavy lance, and a battle axe
on his back (never used). He holds the LANCE and the TOWER SHIELD in EVERY pose.

Colours: tabard and the tower shield's face SOLID royal blue (#2F5FD0). Nothing else is blue.

Row 1: 2 idle (shield planted, lance upright) + 4-frame heavy walk.
Row 2: 3-frame attack (lance drawn back behind the shield; crushing thrust with a white
streak; braced) + 1 hit (staggering behind the shield, LANCE in hand).
Row 3: 3-frame critical (slams the shield down, golden shockwave; lance thrust glowing gold
with sparks; braced, glow fading).
No text, no labels, no grid, no background.
```

### 11. Sage (from Mage)
```
Now make the PROMOTED version of the mage above: the SAGE. EXACTLY the same art style,
size, proportions, outline, shading and sheet layout.

Same young mage, now a master: a long layered robe with a high collar and gold trim, a
mantle over the shoulders, a thicker ornate spellbook, and a short staff on his back
(never used). He holds the SPELLBOOK in EVERY pose.

Colours: robe and mantle SOLID royal blue (#2F5FD0). Magic glow ORANGE-GOLD, never blue.

Row 1: 2 idle + 4-frame walk, robe swaying.
Row 2: 3-frame spell (hand raised with an orange glow; hand thrust forward with a bright
flash; recoil) + 1 hit (BOOK in hand).
Row 3: 3-frame critical (floats slightly, book glowing gold, two golden magic circles; big
golden flash at both hands; lands, circles fading).

IMPORTANT: no spells flying away from him; glows and flashes only. No crescent arcs.
No text, no labels, no grid, no background.
```

### 12. Bishop (from Cleric)
```
Now make the PROMOTED version of the cleric above: the BISHOP. EXACTLY the same art style,
size, proportions, outline, shading and sheet layout.

Same healer, now a high priestess: an ornate layered robe with gold trim, a tall pointed
hat, a long stole, a tall staff topped with a golden sun-shaped crystal, and a small tome
on her belt (never used). She holds the STAFF in EVERY pose.

Colours: robe and hat SOLID royal blue (#2F5FD0); collar and stole white and gold.
Glow GOLD and WHITE, never blue.

Row 1: 2 idle (staff upright) + 4-frame walk.
Row 2: 3-frame heal (staff raised; staff forward with white-gold light at the crystal;
lowering) + 1 hit (STAFF in hand).
Row 3: 3-frame critical (staff raised high, sun crystal blazing gold, ring of light under
her feet; big golden sparkle burst at the crystal; steady, glow fading).

IMPORTANT: no beams or orbs flying away; light only at the staff and her feet.
No text, no labels, no grid, no background.
```

### 13. Paladin (from Cavalier)
```
Now make the PROMOTED version of the cavalier above: the PALADIN. EXACTLY the same art
style, size, proportions, outline, shading and sheet layout.

Same rider, now a holy knight: full steel plate with gold trim, a plumed helmet, a cape,
riding a white or grey armoured warhorse (steel head plate and chest plate), a long lance;
a sword and an axe hang on the saddle (never drawn). He holds the LANCE in EVERY pose.
Horse and rider fit inside each pose.

Colours: surcoat, cape, plume and saddle cloth SOLID royal blue (#2F5FD0). Nothing else blue.

Row 1: 2 idle + 4-frame walk (horse stepping).
Row 2: 3-frame attack (lance couched; charging thrust with a white streak; settling) +
1 hit (rider flinching, LANCE in hand).
Row 3: 3-frame critical (horse rears, lance glowing gold; golden charge with sparks;
horse lands, glow fading).
No text, no labels, no grid, no background.
```

### 14. Falcon Knight (from Pegasus Knight)
```
Now make the PROMOTED version of the pegasus knight above: the FALCON KNIGHT. EXACTLY the
same art style, size, proportions, outline, shading and sheet layout.

Same rider, now an elite sky knight: light steel plate with silver trim, a winged helmet,
a short cape, riding a larger pegasus with bigger white wings and a steel head plate,
holding a finer lance; a sword at her hip (never drawn). She holds the LANCE in EVERY pose.

Colours: tunic, cape and saddle cloth SOLID royal blue (#2F5FD0). Wings stay WHITE.

Row 1: 2 idle (hovering) + 4-frame flight.
Row 2: 3-frame attack (lance raised; diving thrust with a white streak; level) + 1 hit
(LANCE in hand).
Row 3: 3-frame critical (climbs high, lance glowing gold; steep golden dive with
feathers; pulls up, glow fading).
No text, no labels, no grid, no background.
```

### 15. Rogue (from Thief)
```
Now make the PROMOTED version of the thief above: the ROGUE. EXACTLY the same art style,
size, proportions, outline, shading and sheet layout.

Same young thief, now a master infiltrator: a long hooded cloak (hood up, face visible),
a dark leather jacket with many buckles, crossed belts with pouches and lockpicks, a finer
curved short sword. He holds the SHORT SWORD in EVERY pose.

Colours: cloak and hood SOLID royal blue (#2F5FD0). Nothing else is blue.

Row 1: 2 idle (crouched, blade low) + 4-frame sneaking walk, cloak swaying.
Row 2: 3-frame attack (crouched; dash-stab with a white streak; back to crouch) + 1 hit
(BLADE in hand).
Row 3: 3-frame critical (leaps out of a swirl of cloak, blade glowing gold; three fast
golden slashes; lands crouched behind, glow fading).
No text, no labels, no grid, no background.
```

---

## Boss classes (2): new chat with the style header

### 16. Warlord (boss chiefs: Varga, Thorne, Grimhal...)
```
AXE WARLORD ONLY: he holds a HUGE TWO-HANDED AXE in every pose; a sword at his hip (never
drawn). No spear, bow or shield.

Character: generic WARLORD, a towering battle chief (taller and broader than a normal
soldier, still chibi), wild hair and beard, a horned steel helmet, heavy fur mantle over
dark steel plate, spiked pauldrons, a huge double-bladed axe. Menacing stance. Blue cloth:
the waist sash and the cloth under the armour.

Row 1: 2 idle (axe on his shoulder) + 4-frame heavy walk.
Row 2: 3-frame attack (axe raised overhead; massive chop with a white arc; follow-through)
+ 1 hit (staggering, AXE in hand).
Row 3: 3-frame critical (roars and leaps, axe glowing gold; earth-shaking chop with a
golden arc; lands with a golden shockwave and cracks, glow fading).
```

### 17. Sorcerer (Morvaine, Vaelith)
```
DARK SORCERER ONLY: he holds a DARK TOME in his left hand in every pose. No sword, staff,
spear, bow or shield.

Character: generic SORCERER, a gaunt pale spellcaster with long dark hair, sharp cold eyes,
a tall high-collared long robe with a hood (down), bony fingers, a black leather tome with
a glowing rune on the cover. Sinister, upright stance. Blue cloth: the robe and hood.

Row 1: 2 idle (tome open in his left hand) + 4-frame walk, robe swaying.
Row 2: 3-frame spell (hand raised with a small VIOLET-PURPLE glow; hand thrust forward with
a violet flash; recoil) + 1 hit (TOME in hand).
Row 3: 3-frame critical (floats, tome glowing violet, a dark magic circle under him; big
violet-purple burst at both hands; lands, circle fading).

IMPORTANT: magic glow is VIOLET-PURPLE or MAGENTA, never blue. No spells flying away; only
glows at his hands, tome and feet. No crescent arcs.
```

---

## Order

Mage → Cleric (both used in Chapter 1) → Mercenary → Knight → Cavalier → Pegasus Knight → Thief, then each promoted class in its base class's chat, then Warlord and Sorcerer.

## Extra weapon sheets (classes with more than one weapon)

Added 9 Dec 2026. Each class sprite shows its main weapon. A class that can use another
weapon type gets a small extra sheet with only the attack and critical poses for it; the
game shows it whenever that weapon is equipped (idle, walk and hit stay the same).

| Class | Main weapon (in its sheet) | Extra sheets needed | Status (attack sheet; stance sheet) |
|---|---|---|---|
| Cavalier | Lance | Sword | Done (9 Dec); stance done 10 Dec (scale 0.95) |
| Highlord (Kael) | Sword | Lance | Done (9 Dec); stance done |
| Halberdier | Lance | Sword | Done (9 Dec); stance done 10 Dec (scale 0.88) |
| Warrior | Axe | Bow | Done (9 Dec); stance done 10 Dec (replaced with a cleaner version) |
| Hero | Sword | Axe | Done (9 Dec); stance done (scale 0.92) |
| General | Lance | Axe | Done (9 Dec); stance done |
| Paladin | Lance | Sword, Axe | Done (9 Dec): Sword and Axe, attacks and stances |
| Falcon Knight | Lance | Sword | Done (10 Dec): attack and stance (stance scale 0.92) |
| Warlord | Axe | Sword | Done (10 Dec): attack and stance (stance built with --feet 0.25: sword point-down) |

Not needed: Sage and Bishop (the casting pose fits both magic and staff), Sniper (bows only).

**How:** in the chat that made the class (or a new chat with that class's sheet attached):
```
Same [CLASS] as the sheet [above / attached]: same face, hair, armour, colours, size and
style. Now a SECOND small sheet where [he/she] fights with a [WEAPON] instead of the
[MAIN WEAPON]. The [MAIN WEAPON] is [slung on the back / hung on the saddle] in every
pose (never held). [He/She] holds the [WEAPON] in every pose.

2 rows, all poses the same size and scale as before, facing right, feet on a shared
ground line in each row, clear empty space between rows.
Row 1: 3-frame [WEAPON] attack (1: wind-up; 2: the strike with a short white streak or
arc; 3: follow-through).
Row 2: 3-frame [WEAPON] critical (1: wind-up, weapon glowing gold; 2: the big golden
strike; 3: recovery, glow fading).

Colours: the same blue cloth as before; nothing else blue.
BACKGROUND: real transparency (alpha), NOT a drawn checkerboard. If transparency is not
possible, use plain flat magenta (#FF00FF).
No text, no labels, no grid, no frame borders.
```
Build: `python3 scripts/class-sprite.py <sheet.png> class_<name> --weapon <sword|lance|axe|bow> [--mounted]`,
then add `weapon_set!("class_<name>", Sword, "sword")` to `WEAPON_SETS` in `ui/sprites.rs`.
**Stance sheet (2 poses) for every extra weapon:** without it the unit stands and flinches
holding its main weapon. In the same chat, after the weapon sheet:
```
Same character, same weapon, same style and size as the sheet above. One more small
sheet: 2 poses in ONE row on a transparent background, facing right, same ground line,
clear space between them.
1: standing idle, relaxed, holding the [WEAPON] ready (the [MAIN WEAPON] still stowed).
2: hit (flinching back, eyes shut, still holding the [WEAPON]).
BACKGROUND: real transparency (alpha), NOT a drawn checkerboard. If not possible, plain
flat magenta (#FF00FF). No text, no grid, no frame borders.
```
Build: `python3 scripts/class-sprite.py <sheet.png> class_<name> --stance <weapon> [--mounted]`,
then add `weapon_stance!("class_<name>", Sword, "sword")` to `WEAPON_STANCES`.

Compare the result with the main attack frames; if the size is off, add `--scale` (used so far: Hero axe 0.92, Highlord lance 0.9, Cavalier sword 1.14, Halberdier sword 0.95, Warrior bow 1.12, Hero axe stance 0.92).
Main-sheet heights used (the --height value): most 108; mounted 126 (Cavalier 141 and Paladin 145: their upright lance counts toward the height); Knight 134 and General 139 (their idle holds an upright lance); Thief and Rogue 97 (crouched idle); Warlord 116 (boss). Check new sets in a line-up next to Kael.
The tool also: ignores golden glow and stray bits when finding the feet (median of the lowest body rows), keeps every pose inside its frame, removes glow from neighbouring poses, and has a checkerboard remover (`scripts/remove-checker.py`).
