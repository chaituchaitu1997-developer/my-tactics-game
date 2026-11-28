# Emberfall Tactics

An original retro tactical RPG for Android (and desktop), written in Rust with [macroquad](https://macroquad.rs).
All art is pixel art drawn in code; no external assets.

A complete 24-chapter campaign in four acts, across six regions (meadow, marsh, snow, autumn, ash, desert).
Map size follows the story. **Green** units are computer-controlled allies who fight beside you.

| # | Chapter | Map | Goal | Notes |
|---|---|---|---|---|
| | **Act I: The Burning March** | | | |
| 1 | The Ashford Crossing | Small | Defeat Varga | Hand-made map |
| 2 | Ember Woods | Small | Rout | Holt joins; talk to **Dain** |
| 3 | Hollowmere Must Stand | Small | Survive 6 turns | Sera, Garrett join; green militia |
| 4 | Saltmarsh Keep | Small | Seize | Pip joins; talk to **Ilse** |
| 5 | The Drowned Road | Medium | Defeat Oskar | Fog; Wren joins |
| 6 | Ashford Burns | Medium | Survive 6 turns | Kael's home falls; green Ashford Guard |
| | **Act II: The Frost Border** | | | |
| 7 | Ironpeak Pass | Small | Defeat Thorne | Maeve, Skye join |
| 8 | The Frozen Vigil | Medium | Seize | Aldous joins |
| 9 | Dawnhold's Banner | Medium | Defeat Draven | Green Dawnhold militia |
| 10 | The Ashen Wall | Large | Rout | Bram joins |
| 11 | Harvest of Crows | Medium | Rout | Autumn orchards |
| 12 | The Burning Bridge | Large | Survive 7 turns | Talk to **Corvin**; green militia |
| | **Act III: The Ashen Throne** | | | |
| 13 | Siege of Dawnhold | Extra Large | Defeat Kreth | Talk to **Rhea** |
| 14 | The Glass Sea | Large | Defeat Sandmaw | Desert; green Sand Riders |
| 15 | Oasis of Knives | Medium | Seize | Green Sand Riders |
| 16 | The Ashen Gate | Large | Defeat Malek | |
| 17 | Throne of Ash | Medium | Defeat Morvaine | The twist |
| 18 | Cinder Exodus | Large | Survive 7 turns | Morvaine's knights join as green allies |
| | **Act IV: The Pale Sovereign** | | | |
| 19 | The Frostmarch | Large | Survive 8 turns | Fog; Toma joins |
| 20 | Vault of Embers | Medium | Seize | Talk to **Seren** |
| 21 | The Shattered Coast | Extra Large | Rout | Fog; the Pale Fleet |
| 22 | The Last Lighthouse | Medium | Defeat Sken | Green Ashen Knights |
| 23 | The Hollow Bastion | Large | Defeat Ysolde | |
| 24 | Heart of Winter | Extra Large | Defeat Vaelith | Final battle |

**Personal skills:** Kael (Charisma), Tamsin (Steady Aim), Liese (Mercy), Sera (Bulwark), Pip (Lucky),
Skye (Swift), Corvin (Deadeye), Rhea (Duelist) and Toma (Berserk). Other heroes have none. About 1 in 5 (20%) of
hired mercenaries come with a skill and cost more.

Map sizes: Small 16×12, Medium 22×15, Large 28×18, Extra Large 34×22. Enemy numbers scale with the map, from about 8 to about 30. Chapters 5–16 use a deterministic map generator (`logic/mapgen.rs`). Each chapter describes a theme and its features (river and bridges, castle with gates/rooms/throne, forests, mountains, marsh, ruins, villages, forts) and always produces the same map. Tests check that every map can be played through.

**Camera:** drag the map to pan. Use **-/+** to switch between the whole map, the normal view and a close-up. The camera follows moving enemies, and tapping during the enemy phase fast-forwards it.

**Battle scenes:** fights play as a close-up side view, with lunges, arrows, spells, hit sparks, crit flashes and screen shake, damage numbers, and stat panels. Tap to skip. Turn them off with **Battle Scenes** on the preparations screen.

**Supports:** 10 pairs of allies (Kael & Brenna, Orrin & Ilse, Tamsin & Corvin and others) build bonds when they end turns within 2 tiles of each other. Each new level (C, B, A) unlocks a conversation in **Supports** on the preparations screen. In battle, each level gives +5 Hit, +5 Avoid, +2 Crit and +2 crit-dodge while the partner is within 3 tiles. The bonus is already included in the forecast.

**More systems:**
- **Music and sound:** original chiptune tracks (title, story, player phase, enemy phase, boss, victory) and sound effects. Everything is synthesised in code at startup (`ui/audio.rs`), so there are no audio files. Toggle music and effects in **Settings** on the title screen.
- **Difficulty:** Easy, Normal or Hard, chosen at New Game. It scales enemy stats.
- **Mounted and flying units:**
  - Cavaliers and Paladins (Garrett joins in chapter 3) move 7–8 tiles, but forest costs them 3 and they can't climb mountains.
  - Pegasus and Falcon Knights (Skye joins in chapter 6) fly over water and mountains but get no terrain bonuses.
  - Bows deal triple might to fliers.
  - Enemy riders and fliers appear from chapter 5 on.
- **Thieves, chests and doors:**
  - Pip the Thief joins in chapter 4. Thieves can **Steal** an unequipped item from a slower enemy.
  - Castles have locked **doors** and treasure **chests**. Thieves open both for free; anyone else needs a Door Key or Chest Key (sold in the shop).
- **Fog of war:** in chapters 5, 12 and 14 you only see near your units. Thieves and fliers see farther.
- **Camp facilities open as the story goes on** (all open in New Game+):

  | Facility | Opens at | What it does |
  |---|---|---|
  | Skirmish | Chapter 3 | One optional generated battle per camp, for EXP and gold. Losing costs nothing. |
  | Arena | Chapter 5 | Bet gold on a one-on-one duel. A win doubles the bet and gives EXP. |
  | Forge | Chapter 7 | Pay gold to raise a weapon up to +5 (+1 Mt, +5 Hit, +3 Crit per level). |
  | Hire | Chapter 8 | Three mercenaries per camp, scaled to the army's level. The army holds up to 50. |

- **Armory tiers:** iron weapons and Vulneraries at first, then steel, Elixirs and keys from chapter 3,
  silver from chapter 6, Keen Sword and Inferno from chapter 10. Master Seals are never sold.
- **Items:** each unit carries 5. **Trade** with an adjacent ally in battle (it doesn't end the turn) or
  between any two units at camp. The **Convoy** stores up to 100 more; shop purchases and battle rewards
  go there when a bag is full.
- **Gold** comes from clearing chapters, villages, chests, skirmishes and the arena.
- **Achievements:** 16 to earn (viewable from the title screen), with pop-ups when unlocked.
- **New Game+:** after the ending, start again with your levelled army, gold and bonds against tougher enemies.

**Art:** map sprites, terrain, icons and the font are pixel art drawn in code. Hero portraits are hand-made images (`assets/portraits/`, 256×256); characters without one use a portrait drawn in code. See [`docs/ART_TRACKER.md`](docs/ART_TRACKER.md) for which portraits are done.

Between chapters you get a **story scene** and a **preparations screen**: army and inventories (equip, discard, trade, store in the convoy, use Master Seals), and a **Deploy** screen to pick who fights (the lord and story-required units are locked in) and an **armory** that sells weapons, staves and consumables. Progress **auto-saves** before each battle. Choose **Continue** on the title screen to resume.

## Rules at a glance

| | |
|---|---|
| Terrain | Plains, Forest (+1 Def, +20 Avo), Mountain (+2/+30), Fort (+2/+20, heals 20%), Village (visit for gifts), Castle floor, Pillar (+1/+20), Gate (+3/+20), Throne (+3/+30, heals), Water and Walls (impassable) |
| Weapon triangle | Sword > Axe > Lance > Sword (±1 damage, ±15 hit) |
| Damage | Str/Mag + weapon Mt − Def/Res − terrain Def |
| Hit | Wpn Hit + 2·Skl + Lck/2 − (2·Spd + Lck + terrain Avo) |
| Crit | Wpn Crit + Skl/2 − foe Lck, triple damage |
| Doubling | Spd ≥ foe Spd + 4 → strike twice |
| Counters | Only if the attacker is within the defender's weapon range (bows 2, javelins/hand axes/tomes 1–2, staves never) |
| Weapons | 27 items. Weapons have uses and break. Up to 5 items per unit. Tap **Weapon** in the forecast to switch |
| Classes | 10 base classes, plus 8 promoted ones at Lv 10+ with a Master Seal. Promoted classes gain stats, +1 Mov and a second weapon type |
| XP | Hit ≈ 10, kill ≈ 30 (scaled by level gap), boss +40, heal 12. 100 XP = level up, rolled against personal growth rates |
| AI | Aggressive units charge, guards wait for you to come into range, bosses hold their ground |
| Permadeath | Chosen at New Game. On: fallen allies are gone for good. Off: they return next chapter |

**Controls (touch or mouse):** tap a blue unit, then a blue tile to move. Then choose **Attack / Heal / Talk / Visit / Seize / Items / Wait / Cancel**.
Attack shows the combat forecast. Tap the target again (or **Attack!**) to fight. Tap an enemy to see its range. **Enemy Range** shows every tile under threat.

## Project layout

```
src/logic/        pure game rules, no rendering (unit-tested)
  terrain.rs      terrain bonuses and movement costs
  unit.rs         classes, weapons, stats, growth rates, level-ups
  combat.rs       forecast + resolution formulas, XP
  pathfinding.rs  Dijkstra movement range, paths, attack ranges
  items.rs        weapon/item catalogue and shop list
  ai.rs           enemy decision making
  battle.rs       battle state: phases, objectives, reinforcements, villages, talk, items
  campaign.rs     the 24 chapters (story, rosters, map recipes) and the saved campaign state
  mapgen.rs       deterministic map generator
src/ui/           macroquad rendering and input
  gfx.rs          code-drawn pixel art (terrain, units, portraits), cached as textures
  battle_screen.rs input state machine, animation queue, panel, forecast
  story.rs        dialogue scenes
  prep.rs         preparations: army, items, shop
  storage.rs      save file and profile
  audio.rs        synthesised music and sound effects
  widgets.rs      layout, buttons, tap input
```

## Desktop

```sh
cargo run --release   # play
cargo test            # 121 tests: combat, pathfinding, AI, items, maps, supports, campaign, camp, profile, audio
cargo test --release -- --ignored --nocapture   # auto-battle all 24 chapters
```

## Playing in a browser

```sh
./scripts/serve-web.sh      # builds the WebAssembly version, serves http://127.0.0.1:8080
```

Saves don't persist in the browser build. Use the desktop or Android build for a real campaign.

## Building the APK

Macroquad apps need **cargo-quad-apk**, the miniquad fork of cargo-apk. Plain `cargo apk` targets the
`android-activity` glue and does not work with macroquad. cargo-quad-apk needs an old toolchain
(JDK 8, build-tools with `dx`, an NDK that still ships `lib/gcc`), so the supported route is the
official Docker image `notfl3/cargo-apk`, which bundles all of it.

### Option A: locally with Docker

```sh
# one-time, if you don't have Docker Desktop (Apple Silicon):
brew install colima docker
colima start --vm-type vz --vz-rosetta --mount "$PWD:w" --mount "$HOME:w"

./scripts/build-apk.sh            # → dist/emberfall.apk
./scripts/build-apk.sh --install  # build and install over USB (adb)
```

The first build downloads the image (~2–3 GB). On Apple Silicon it runs emulated, so expect it to take a while.

### Option B: GitHub Actions

`.github/workflows/android.yml` runs the tests and then builds the APK on every push
(or manually from **Actions → Build APK → Run workflow**). Download `emberfall-apk` from the run's
**Artifacts** section. It is a zip that contains `emberfall.apk`.

## Installing on your phone

The APK supports Android 5.0 (API 21) and newer, targets Android 16 (API 36) so Play Protect accepts it,
ships native code for arm64, armv7, x86 and x86_64, and is signed with APK Signature Scheme v1+v2+v3.
It is signed with a debug key, so you install it by sideloading rather than through the Play Store.
Package name: `com.tactics.emberfall`.

**Without a cable**

1. Copy `emberfall.apk` to the phone: Google Drive, email to yourself, or a USB file transfer.
2. Open it from the Files app (or the Downloads notification).
3. Android asks you to allow installs from that app (*Settings → Apps → Special app access → Install unknown apps*). Allow it, go back, and tap **Install**.
4. If Play Protect warns about an unknown developer, tap **More details → Install anyway**.

**With a cable (adb)**

1. On the phone, open *Settings → About phone* and tap **Build number** 7 times to enable Developer options.
2. Go to *Settings → System → Developer options* and turn on **USB debugging**.
3. Connect the phone and accept the "Allow USB debugging?" prompt.
4. Run `~/Library/Android/sdk/platform-tools/adb install -r dist/emberfall.apk`.

The game runs fullscreen in landscape.

**Character portraits:** `assets/portraits/<name>.png` (e.g. `kael.png`), bundled into the app.
To add or replace one, run `python3 scripts/add-portrait.py <image.png> <name>`: it crops the head and
shoulders, cleans the edge and saves a compact 256×256 PNG.
A brand-new character also needs its name added to the list in `src/ui/portraits.rs`.
Progress is tracked in [`docs/ART_TRACKER.md`](docs/ART_TRACKER.md); chapter maps are in `docs/maps/`.

**App icon:** `res/mipmap-*/ic_launcher.png`. Replace those PNGs with your own art (keep the names), or
regenerate the placeholder with `python3 scripts/make-icon.py`.
