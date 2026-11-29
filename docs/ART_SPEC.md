# Art spec: images needed to replace code-drawn graphics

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

The game has **14 terrain types** and **6 regions** (biomes) that recolour the map: Meadow, Autumn, Snow, Desert, Marsh, Ash.

### 1a. Base ground, per region (6 regions x 3 variants = 18 tiles)

| File | Size | What |
|---|---|---|
| `tiles/<region>_ground_1.png` ... `_3.png` | 48x48 | Plain ground (grass, autumn grass, snow, sand, marsh mud, ashen dirt), 3 small variations so large areas don't look repeated |

Regions: `meadow`, `autumn`, `snow`, `desert`, `marsh`, `ash`.

### 1b. Terrain on top of the ground (per region where it changes)

| Terrain | Files | Size | Notes |
|---|---|---|---|
| Forest | `tiles/<region>_forest_1..3.png` | 48x48 | Tree clusters, transparent around them; 3 variants. Autumn = orange trees, Snow = snowy pines, Desert = palms/cacti, Marsh = reeds/willows, Ash = burnt trees |
| Mountain | `tiles/<region>_mountain_1..2.png` | 48x48 (may be 48x64, drawn upward) | Rocky peaks, snow-capped in Snow region |
| Water | `tiles/water_1..4.png` | 48x48 | 4 animation frames (gentle ripple) |
| Water edges | `tiles/water_edge_*.png` | 48x48 | Shoreline pieces: 4 straight edges + 4 outer corners + 4 inner corners = **12 tiles** |
| Bridge | `tiles/bridge_h.png`, `bridge_v.png` | 48x48 | Wooden bridge, horizontal and vertical |
| Village | `tiles/village.png`, `village_visited.png` | 48x48 | Small house; visited version with closed door / no smoke |
| Fort | `tiles/fort.png` | 48x48 | Small stone fort (heals units) |
| Road | `tiles/road_*.png` | 48x48 | Dirt path pieces (straight, corner, T, cross) = **6 tiles** (optional, nice for realism) |

### 1c. Castle and indoor tiles

| Terrain | Files | Size | Notes |
|---|---|---|---|
| Wall | `tiles/wall_*.png` | 48x48 | Stone castle wall pieces: straight, corner, end, with battlements = **8 tiles** |
| Floor | `tiles/floor_1..3.png` | 48x48 | Stone floor, 3 variants |
| Pillar | `tiles/pillar.png` | 48x48 | Marble pillar on floor |
| Gate | `tiles/gate.png` | 48x48 | Castle gate (open) |
| Door | `tiles/door.png`, `door_open.png` | 48x48 | Locked door, and opened |
| Throne | `tiles/throne.png` | 48x48 | Throne with red carpet (Seize target) |
| Chest | `tiles/chest.png`, `chest_open.png` | 48x48 | Treasure chest, closed and opened |
| Carpet / banners (decoration) | `tiles/carpet_*.png`, `banner_red.png`, `banner_blue.png` | 48x48 | Optional decoration |

### 1d. Arena (priority 2)

| File | Size | What |
|---|---|---|
| `tiles/arena_floor_1..3.png` | 48x48 | Wooden planks, 3 variants |
| `tiles/arena_post.png` | 48x48 | Wooden post with iron bands |
| `tiles/arena_rail_*.png` | 48x48 | Rail where floor meets stands: 4 sides + 4 corners = **8 tiles** |
| `tiles/arena_stand_1..3.png` | 48x48 | Empty bench rows (darker for back rows) |
| `units/crowd_1..8.png` | 24x32 each, 2 frames | 8 spectator types (different clothes/hair), idle 2-frame bob; plus `crowd_cheer_1..8.png` with arms up |
| `tiles/arena_torch_1..4.png` | 48x48 | Torch, 4 flicker frames |

**Tile count, section 1:** about **110 tiles** (most are small variations).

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
| 19 | Sniper | Bow, Sword | 6 | Foot | Archer | class_sniper |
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

### Status

| Sprite set | Status |
|---|---|
| Kael (hero, 48x48 frames) | Done: idle, walk, attack, hit |
| Meadow ground + forest tiles (`assets/tiles/meadow_*.png`) | Done (29 Nov) |
| 13 base classes | Missing |
| 11 promoted classes | Missing |
| Warlord, Sorcerer | Missing |

**Order:** 13 base classes, then 11 promoted, then the 2 boss classes. Until a class has a sprite, the game keeps the current code-drawn one.

## 3. Battle effects (priority 2)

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

## 4. Item icons (priority 2)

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

## 5. Interface (priority 2)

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
