# Art spec: images needed to replace code-drawn graphics

**Remaining art (9 Dec 2026):** 10 class sprite sets (8 promoted + Warlord, Sorcerer); fight close-up backgrounds (6 regions + castle hall); placing the Sheet I UI icons (already cut); optional promoted portraits; final app icon and store screenshots. Everything else in this spec is done.

**Ready-made prompts:** `docs/PROMPTS_CLASS_SPRITES.md` (the 17 class sprites still to make) and `docs/PROMPTS_ICONS_FX_UI.md` (item icons, battle effects, interface).

Last updated: 29 Nov 2026.

Portraits and the title/camp/shop/tavern backgrounds are already real art (see ART_TRACKER.md). This list covers everything still drawn by code: map tiles, units on the map, effects, item icons and UI.

## General rules

- **Style:** pixel art, matching the portraits (warm, detailed, clean outlines). Top-down 3/4 view, like most tactics games.
- **Tile size:** draw at **48 x 48 px** per map tile (scaled up in game without blurring). Characters stand on one tile.
- **Format:** PNG with transparent background (except full ground tiles), no anti-aliased soft edges.
- **Palette:** one shared palette across tiles and units so everything matches.
- **Files go in:** `assets/tiles/`, `assets/units/`, `assets/fx/`, `assets/items/`, `assets/ui/` (names below).
- **Priority:** 1 = biggest visual change, do first; 3 = polish.

## 1. Map tiles (priority 1)

Updated 1 Dec 2026. Tiles are drawn at about 96 x 96 px, cleaned up and scaled when added; objects (trees, mountains, houses) have a transparent background, while ground and water are seamless textures. Files go in `assets/tiles/<region>_<tile>.png`. A tile without art keeps the code-drawn one. Generating several tiles on one sheet works well; they are cut apart when added.

### 1a. Done (Meadow, in the game)

| Tile | File | Notes |
|---|---|---|
| Grass | `meadow_ground.png` | seamless |
| Forest | `meadow_forest.png` | mirrored on every other tile |
| Mountain | `meadow_mountain.png` | twin snowy peaks, mirrored for variety |
| Village, 2 designs | `meadow_village.png`, `meadow_village_b.png` | chosen by map position |
| Village visited, 2 designs | `meadow_village_visited.png`, `meadow_village_b_visited.png` | door closed, dark window, no smoke |
| Fort | `meadow_fort.png` | stone fort with banners and flag |
| Bridge | `meadow_bridge.png` | turned automatically for rivers running left-right |
| Water | `meadow_water_0..7.png` | 8 frames of one seamless texture, slowly drifting |

### 1b. Castle and indoor tiles: DONE (3 Dec, from "Retro Castle Sprite Sheet Icons.png"; walls darkened so the floor reads clearly)

Used in every castle and Seize chapter, in all regions.

| Tile | Files | Notes |
|---|---|---|
| Stone floor | `castle_floor.png` | seamless texture |
| Castle wall | `castle_wall.png`, `castle_wall_top.png` | plain wall, and wall with battlements |
| Pillar | `castle_pillar.png` | object standing on the floor |
| Gate (open) | `castle_gate.png` | object |
| Door | `castle_door.png`, `castle_door_open.png` | locked and opened |
| Throne | `castle_throne.png` | the Seize target |
| Treasure chest | `castle_chest.png`, `castle_chest_open.png` | closed and opened |
| Red carpet | `castle_carpet.png` | seamless strip |

### 1c. The other 5 regions: ALL DONE (3 Dec)

The fort and bridge are reused everywhere. Each region needs ground, forest and mountain, plus a village where it looks different. Order: Snow, Autumn, Marsh, Ash, Desert.

| Region | Chapters | Ground | Forest | Mountain | Village | Water |
|---|---|---|---|---|---|---|
| Snow (DONE 3 Dec, "Winter Pixel Art Tileset _.png") | 7, 8, 18-20 (5) | snow | snowy pines | snowier peaks | snow-roofed cottage (+ visited) | icy water |
| Autumn (DONE 3 Dec: ground, 3 tree clusters, cottage + visited) | 9-12 (4) | autumn grass | orange and red trees | reuse Meadow | reuse Meadow | reuse Meadow |
| Marsh (DONE 3 Dec: ground, willow, swamp trees, stilt hut + visited) | 4, 5, 21, 22 (4) | muddy grass | reeds and willows | reuse Meadow | stilt hut (+ visited) | reuse Meadow |
| Ash (DONE 3 Dec: ground, 3 burnt tree sets, volcano, burnt cottage + visited) | 13, 16, 17 (3) | ashen dirt | burnt trees | dark volcanic peak | burnt cottage (+ visited) | reuse Meadow |
| Desert (DONE 3 Dec: sand, palms, cacti, sandstone rock, adobe house + visited, oasis water) | 14, 15 (2) | sand | palms and cacti | sandstone rock | adobe house (+ visited) | oasis blue |

About 20 images in total. Until a region has its own art, the fort and bridge use the Meadow art everywhere, and Autumn and Marsh also borrow the Meadow mountain, village and water (`art_tile` in `ui/gfx.rs`). Files: `snow_ground.png`, `snow_forest.png`, `snow_mountain.png`, `snow_village.png`, `snow_village_visited.png`, `snow_water_0.png`, and the same for the other regions.

### 1d. Optional polish (3 Dec: roads, village paving, fence and a calmer snow ground are DONE; the sand shore pieces were tried and not used, because 1-tile rivers looked boxy, so shorelines stay code-drawn; arena DONE 3 Dec from "Retro Arena Sprite Sheet.png": plank floor, posts, stone stands, torches, two crowd groups that bob and cheer)

| Tile | Files | Notes |
|---|---|---|
| Dirt road | `road_straight.png`, `road_corner.png`, `road_t.png`, `road_cross.png`, `road_end.png` | tile edges must line up |
| Village yard paving | `village_paving.png` | the grey squares around villages |
| Fence | `fence.png` | the short fences beside villages |
| Shorelines | `shore_edge.png`, `shore_corner_out.png`, `shore_corner_in.png` | where water meets land; the game turns them for each side |
| Arena | `arena_floor.png`, `arena_post.png`, `arena_stand.png`, crowd figures | wooden arena (now code-drawn) |

## 2. Unit sprites (priority 1)

**Plan (agreed 29 Nov 2026):** one shared sprite set per **class**, drawn in **neutral colours** (white / light-grey cloth and armour, natural skin and hair). The game tints it **blue** (your army), **red** (enemy) or **green** (ally). Heroes are told apart by name, portrait and the info panel. Kael keeps his own sprite (`assets/units/kael/`) as the main hero.

### Frame sizes (larger, so the close-up battle scene stays sharp)

| Animation | Frames | Frame size | Sheet size | Notes |
|---|---|---|---|---|
| Idle | 2 | 96x96 | 192x96 | Gentle breathing, feet do not move |
| Walk | 4 | 96x96 | 384x96 | Facing right (the game mirrors for left) |
| Attack | 3 | 128x96 | 384x96 | Wind-up, strike, follow-through; extra width for the swing |
| Hit | 1 | 96x96 | 96x96 | Flinch |

All frames: transparent background, same ground line, character facing right in 3/4 top-down view, small shadow ellipse under the feet, no team colours.

**Files:** `assets/units/class_<class>/idle.png`, `walk.png`, `attack.png`, `hit.png`.

**Prompt brief for the image agent:** `docs/SPRITE_BRIEF.md` (rules, prompt templates, a description and attack motion for every class, hand-back checklist).

### All classes (26)

**Base classes (13)**

| # | Class | Weapons | Move | Type | Promotes to | Sprite folder |
|---|---|---|---|---|---|---|
| 1 | Lord | Sword | 5 | Foot (leader) | Highlord | class_lord |
| 2 | Mercenary | Sword | 5 | Foot | Hero | class_mercenary |
| 3 | Lancer | Lance | 5 | Foot | Halberdier | class_lancer |
| 4 | Soldier | Lance | 5 | Foot | Halberdier | class_soldier (may share Lancer) |
| 5 | Fighter | Axe | 5 | Foot, climbs mountains | Warrior | class_fighter |
| 6 | Brigand | Axe | 5 | Foot, climbs mountains | Warrior | class_brigand (may share Fighter) |
| 7 | Knight | Lance | 4 | Heavy armour | General | class_knight |
| 8 | Archer | Bow | 5 | Foot | Sniper | class_archer |
| 9 | Mage | Tome (fire, thunder) | 5 | Foot | Sage | class_mage |
| 10 | Cleric | Staff (heals) | 5 | Foot | Bishop | class_cleric |
| 11 | Cavalier | Sword, Lance | 7 | Horse | Paladin | class_cavalier |
| 12 | Pegasus Knight | Lance | 7 | Flying horse | Falcon Knight | class_pegasus_knight |
| 13 | Thief | Sword | 6 | Foot (steals, opens locks) | Rogue | class_thief |

**Promoted classes (11)**

| # | Class | Weapons | Move | Type | From | Sprite folder |
|---|---|---|---|---|---|---|
| 14 | Highlord | Sword, Lance | 6 | Foot (leader) | Lord | class_highlord |
| 15 | Hero | Sword, Axe | 6 | Foot | Mercenary | class_hero |
| 16 | Halberdier | Lance, Sword | 6 | Foot | Lancer, Soldier | class_halberdier |
| 17 | Warrior | Axe, Bow | 6 | Foot, climbs mountains | Fighter, Brigand | class_warrior |
| 18 | General | Lance, Axe | 5 | Heavy armour | Knight | class_general |
| 19 | Sniper | Bow | 6 | Foot | Archer | class_sniper |
| 20 | Sage | Tome, Staff | 6 | Foot | Mage | class_sage |
| 21 | Bishop | Staff, Tome | 6 | Foot | Cleric | class_bishop |
| 22 | Paladin | Sword, Lance, Axe | 8 | Horse | Cavalier | class_paladin |
| 23 | Falcon Knight | Lance, Sword | 8 | Flying horse | Pegasus Knight | class_falcon_knight |
| 24 | Rogue | Sword | 7 | Foot (steals, opens locks) | Thief | class_rogue |

**Boss-only classes (2)**

| # | Class | Weapons | Move | Used by | Sprite folder |
|---|---|---|---|---|---|
| 25 | Warlord | Axe, Sword | 6 | Boss chiefs (e.g. Varga, Thorne) | class_warlord |
| 26 | Sorcerer | Dark tome | 5 | Morvaine, Vaelith | class_sorcerer |

### Saving effort

- Lancer + Soldier and Fighter + Brigand can share one sprite each: **11 base sets** instead of 13.
- Promoted classes can reuse the base drawing with better armour or a cape.
- Bosses use their class sprite tinted red.

### Status (updated 1 Dec 2026)

Received and in the game. Every set has a map set (48-px frames) and a battle set (`battle/`, 128-px frames, with a critical strike). All are scaled to the same height as Kael.

| # | Sprite set | Covers | Source image | Folder | Received |
|---|---|---|---|---|---|
| 1 | Lord (Kael's own look) | Kael | Red-Scarf Swordsman Animation Sheet-1.png | `assets/units/kael/` | 1 Dec |
| 2 | Highlord (Kael promoted, own colours, not tinted) | Kael after promotion | Highlord Knight Pixel Sprite Sheet.png | `assets/units/class_highlord/` | 1 Dec |
| 3 | Lancer | Lancer, Soldier (all teams) | Chibi Lancer Action Sprite Sheet.png | `assets/units/class_lancer/` | 1 Dec |
| 4 | Halberdier | Promoted Lancer / Soldier | Chibi Halberdier Sprite Sheet.png | `assets/units/class_halberdier/` | 1 Dec |
| 5 | Fighter | Fighter, Brigand (all teams) | Chibi Axeman Warrior Sprite Sheet.png | `assets/units/class_fighter/` | 1 Dec |
| 6 | Warrior | Promoted Fighter / Brigand | Armoured Barbarian Warrior Sprite Sheet.png | `assets/units/class_warrior/` | 1 Dec |
| 7 | Archer | Archer (all teams) | Chibi Archer RPG Sprite Sheet.png + Golden Arrow_ Archer's Critical Sequence.png (critical row) | `assets/units/class_archer/` | 1 Dec |

Tried and not used: two early Lancer sheets (white cloth could not be team-coloured; sword in hit / critical poses) and a realistic-style Lancer (did not match Kael's chibi style). The first 48-px Kael test set was replaced.

**Still to make:**

| Group | Classes | Notes |
|---|---|---|
| Base | all done (9 Dec) | |
| Promoted (8) | Sniper, Hero, General, Sage, Bishop, Paladin, Falcon Knight, Rogue | Sniper prompt ready |
| Boss (2) | Warlord, Sorcerer | |

Until a class has a sprite, the game keeps the current code-drawn one.

## 3. Battle effects (DONE 7 Dec: 14 strips in `assets/fx/`)

| File | Frames | Size | What |
|---|---|---|---|
| `fx/slash_1..4.png` | 4 | 64x64 | Sword/axe hit |
| `fx/thrust_1..3.png` | 3 | 64x64 | Lance hit |
| `fx/arrow.png` | 1 | 32x8 | Flying arrow |
| `fx/fire_1..5.png` | 5 | 64x64 | Fire spell |
| `fx/thunder_1..5.png` | 5 | 64x96 | Lightning bolt |
| `fx/dark_1..5.png` | 5 | 64x64 | Dark magic (enemy) |
| `fx/heal_1..5.png` | 5 | 64x64 | Healing sparkles |
| `fx/crit_1..3.png` | 3 | 96x96 | Critical-hit flash |
| `fx/levelup_1..6.png` | 6 | 96x96 | Level-up burst |
| `fx/death_1..4.png` | 4 | 48x48 | Unit fading / falling |
| `fx/spawn_1..4.png` | 4 | 48x48 | Reinforcement arriving |
| `fx/petal_1..4.png` | 1 each | 12x12 | Arena flowers (4 colours) |

**Count:** about **50 frames**.

## 4. Item icons (DONE 7 Dec: all 46 items + gold, in `assets/items/`)

32 items, one icon each, **32 x 32 px**, file `items/<name>.png`:

| Group | Files |
|---|---|
| Swords | iron_sword, steel_sword, silver_sword, keen_sword, oathblade |
| Lances | iron_lance, steel_lance, silver_lance, javelin |
| Axes | iron_axe, steel_axe, silver_axe, hand_axe, cleaver |
| Bows | short_bow, steel_bow, longbow |
| Fire tomes | ember, blaze, inferno |
| Thunder tomes | spark, thunderbolt, stormcall |
| Dark tomes (enemy) | gloom, umbra |
| Staves | mend, renew |
| Items | vulnerary, elixir, master_seal, door_key, chest_key |

Plus: `items/gold.png` (coin), `items/repair.png` (smith's hammer, for village repairs).

**Count:** **34 icons**.

## 5. Interface (DONE 7 Dec: windows, buttons, tabs, bars in `assets/ui/`; small icons cut, to be placed)

| File | Size | What |
|---|---|---|
| `ui/panel.png` | 96x96, 9-slice (24 px borders) | Main window frame (blue with gold corners) |
| `ui/panel_dark.png` | 96x96, 9-slice | Darker inner boxes (stat rows, battle boxes) |
| `ui/button.png`, `button_pressed.png`, `button_disabled.png` | 96x48, 9-slice | Normal (blue) buttons |
| `ui/button_primary.png` (+ pressed) | 96x48, 9-slice | Red main-action buttons (Begin Battle, End Turn, Yes) |
| `ui/tab.png`, `tab_active.png` | 96x40, 9-slice | Tabs (shop, Status screen) |
| `ui/cursor.png` | 48x48, 2 frames | Map selection cursor |
| `ui/arrow_down.png` | 16x16 | "Tap to continue" arrow in dialogue |
| `ui/hp_bar.png`, `hp_fill.png` | 64x8 | Health bar frame and fill |
| `ui/icons_stats.png` | 16x16 each | Small icons: Str, Mag, Skl, Spd, Lck, Def, Res, Move, HP (9 icons) |
| `ui/icons_weapons.png` | 16x16 each | Weapon-type icons for ranks: sword, lance, axe, bow, tome, staff (6 icons) |
| `ui/rank_badges.png` | 32x32 each | Rating badges S, A, B, C, D (5) |
| `ui/medal_bronze.png`, `_silver.png`, `_gold.png` | 24x24 | Arena rank medals |
| `ui/star.png` | 16x16 | Shop "Upgrade" star |
| `ui/dialogue_box.png` | 9-slice | Story dialogue window with name plate |
| `ui/minimap_frame.png` | 9-slice | Minimap border |

**Count:** about **40 pieces**.

## 6. Optional extras (priority 3)

| What | Count | Notes |
|---|---|---|
| Battle-scene backgrounds per region | 6 (1280x720) | Behind the close-up fight scene: meadow, autumn, snow, desert, marsh, ash |
| Promoted hero portraits | up to 23 | e.g. `kael_promoted` (game switches automatically) |
| Chapter title-card art | 24 (wide) | Optional illustration per chapter |
| App icon (final) | 1 (512x512) | For the Play Store |

## Summary

| Section | Images | Priority |
|---|---|---|
| 1. Map tiles | ~110 | 1 |
| 2. Unit sprites | 26 class sets (tinted blue/red/green), 4 sheets each | 1 |
| 3. Battle effects | ~50 frames | 2 |
| 4. Item icons | 34 | 2 |
| 5. Interface | ~40 | 2 |
| 6. Optional extras | up to ~55 | 3 |

**Suggested order:** the 13 base class sprites and Meadow + castle tiles first (Chapters 1-4 use them), then then the remaining regions, promoted classes, effects, icons and UI. Send them in batches like the portraits; each batch can go into the game as it arrives, with the code-drawn version kept as a fallback for anything still missing.
