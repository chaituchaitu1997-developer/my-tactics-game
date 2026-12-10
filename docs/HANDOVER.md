# Handover: Emberfall Tactics

Written 1 Dec 2026, for an agent or developer taking over this project. Read this first, then `docs/GAME_GUIDE.md`.

## 1. What it is

**Emberfall Tactics** is an original 2D pixel-art tactics RPG: grid battles, turn-based, with a close-up fight scene.
- **Content:** a 24-chapter story campaign, plus Skirmish, a Daily Challenge, an Arena, supports, a shop, forge and hiring.
- **Platforms:** **Android first** (phones), plus a web (WebAssembly) build for quick testing and a desktop build for development.
- **Stack:** Rust with macroquad 0.4 (miniquad is vendored in `vendor/`), serde for saves. No game engine, and everything is drawn by code except the image assets in `assets/`.

## 2. Working rules (from the owner, must follow)

| Rule | Detail |
|---|---|
| **No builds until asked** | Never start a web or APK build until the owner says "build web", "build apk" or similar. Code changes, `cargo test`, clippy, desktop debug runs and balance simulations are fine. |
| **The owner commits** | Never `git commit` or push. The owner commits by hand. |
| **Keep both guides in sync** | Every gameplay or UI change updates **both** `docs/GAME_GUIDE.md` and the online Claude Doc "Emberfall Tactics: Game Guide" (https://claude.ai/artifact/2Q1soouTNmid6RiBnr4kxR). Also update `ROADMAP.md` and `docs/ART_TRACKER.md` when relevant. |
| **Plan first for big changes** | For redesigns or balance changes, show the plan or table first and implement after the owner approves. |
| **Never reveal the chapter total** | The UI must not show how many chapters there are (e.g. "Ch 5", never "5/24"). |
| **Mobile first** | Check layouts at phone sizes (see section 5); text must not overlap or be cut off. |
| **Original content only** | Original names, art and story; no copying of existing games. |

## 3. Code map

| Path | What |
|---|---|
| `src/main.rs` | Window setup (`EMBERFALL_WINDOW=WxH` overrides the size for testing), main loop |
| `src/logic/` | **Game rules, all unit-tested, no drawing** |
| `logic/campaign.rs` | Chapters, setup, rewards, shop unlocks, arena, daily, skirmish, enemy loot (`give_loot`), scout report, saves upgrade (`upgrade`), balance simulation test |
| `logic/battle.rs` | Battle state: move, attack, heal, steal, visit, chests, phases, item use |
| `logic/combat.rs` | Damage, hit, crit, forecast, slayer effectiveness (`effectiveness`) |
| `logic/unit.rs` | Classes, stats, growth, level up, promotion, records, stat boosters (`boost`) |
| `logic/items.rs` | Item catalogue (uses, price, stats), shop stock by chapter (`shop_for`), ranks |
| `logic/ai.rs` | Enemy AI (attack, move, drink a potion when hurt) |
| `logic/mapgen.rs`, `map.rs`, `terrain.rs`, `pathfinding.rs` | Maps and movement |
| `logic/stories.rs`, `supports.rs`, `skills.rs` | Dialogue, support bonds, personal skills |
| `src/ui/` | **Screens and drawing** |
| `ui/mod.rs` | App and screen switching (title, camp, battle), save and exit handling |
| `ui/battle_screen.rs` | Battle UI: HUD, menus, effects queue (`Fx`), fight scene, victory screen |
| `ui/prep.rs` | Camp: briefing, shop, army and items, convoy, forge, hire, arena, deploy |
| `ui/profile.rs` | Unit Status screen |
| `ui/gfx.rs` | All code-drawn art: tiles, units, icons, map layers |
| `ui/sprites.rs` | Hand-made unit sprite sheets and map tiles (`assets/units`, `assets/tiles`) |
| `ui/portraits.rs` | Portrait and background images (`assets/portraits`, `assets/backgrounds`) |
| `ui/saves.rs`, `ui/storage.rs` | Save / Load screens and files |
| `src/debug_script.rs` | Desktop automation and image exports (section 5) |
| `web/` | Web build output (`emberfall.wasm` + html), served locally |
| `scripts/` | APK build, web server, portrait and sprite clean-up helpers |

**Saves:**
- Desktop: `~/.emberfall/` (`save.json` autosave, `save.bak1-3`, `slot1-3.json`, `profile.json`).
- Android: `/data/data/com.tactics.emberfall/files`.
- Old saves are brought up to date in `Campaign::upgrade()`.

## 4. Commands

```sh
cargo test                      # 144 tests, must pass
cargo clippy                    # must be clean (ignore the vendored miniquad warning)
cargo run                       # desktop build

# Balance simulation (prints CSV lines: chapter, wins, losses, unfinished, lost units, turns)
EMBERFALL_SIM_RUNS=20 EMBERFALL_SIM_DIFF=normal EMBERFALL_SIM=1,2,3 \
  cargo test --release auto_battle_every_chapter -- --ignored --nocapture

# Web (ONLY when the owner asks)
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/emberfall.wasm web/
python3 -m http.server 8080 --bind 127.0.0.1    # run inside web/, open http://127.0.0.1:8080

# Android APK (ONLY when the owner asks): Docker via colima
export DOCKER_HOST=unix://$HOME/.colima/default/docker.sock
./scripts/build-apk.sh          # writes dist/emberfall.apk; bump version_code in Cargo.toml first
# If a build is interrupted: stop the containers and make sure Cargo.lock still says "version = 4".
# Test on the Android emulator AVD "EmberTest" (start it with -gpu host).
```

## 5. Testing the UI without touching the screen

The desktop build can be scripted:

| Variable | Use |
|---|---|
| `EMBERFALL_SCRIPT="60 tap 0.5 0.355; 160 shot camp; 165 quit"` | Frame-numbered taps (screen fractions), screenshots and quit |
| `EMBERFALL_SHOT_DIR=<dir>` | Where screenshots go |
| `HOME=<scratch dir>` | Use a throwaway save folder (put a test `save.json` in `<dir>/.emberfall/`) |
| `EMBERFALL_WINDOW=1600x720` | Phone shapes: 1600x720 is a wide 20:9 phone, 960x540 a small screen |
| `EMBERFALL_MAPS=<dir>` (+ `EMBERFALL_MAP_UNITS=0`) | Export every chapter map as an image |
| `EMBERFALL_EXTRA_MAPS=<dir>` | Export the Arena, Skirmish and Daily maps |
| `EMBERFALL_SPRITE_DIR=<dir>` | Export unit sprites (then `scripts/key-sprites.py`) |

Useful tap points: title **Continue** (0.5, 0.355); camp **Shop** (0.579, 0.362), **Arena** (0.579, 0.553), **Profiles** (0.855, 0.935).

## 6. Current state (1 Dec 2026)

**Builds:**
- Web: up to date (built 29 Nov 21:14).
- **APK: out of date.** The last APK is version code 10 (29 Nov 16:02); everything after that is only in the web build.

**Recently added, all in the web build:**
- Battle: Menu → Back to Title (saves the battle so Continue resumes it); the chapter total is hidden; level and HP now update only when the level-up popup shows.
- Shop: only the price button buys. 7 slayer weapons (×3 Might against armour, cavalry, fliers or dark magic) and 7 stat boosters. A scout report in the camp briefing.
- Steal: chance-based, can take the weapon in hand at half the chance, and the thief waits afterwards. 1–2 random enemies per battle carry loot, and hurt enemies drink potions.
- Weapon uses lowered: iron 25, steel 20, silver 15, top tomes 12, other tomes and staves 15, Oathblade 30.
- Status screen: two-tab right panel (Items / Skills & Class), stats grid without bars.
- Victory screen names the side-quest reward. The village message says whose bag the item went into.
- Art: Kael's hand-made sprites (idle, walk, attack, hit) and Meadow grass and forest tiles.

**Open items (7 Dec 2026):** the full checklist is at the end of `ROADMAP.md` ("Current open tasks"). In short:

| Item | Notes |
|---|---|
| Art done | Maps (6 regions, castles, roads, arena), all 46 item icons, battle effects (14), interface (windows, buttons, tabs, HP bars), Kael + Highlord, Lancer, Halberdier, Fighter, Warrior, Archer. Status per asset: `docs/ART_TRACKER.md` |
| Sheet I icons | Cut in `assets/ui/icons/` (stats, weapon types, rank badges, medals, cursor, star, warning, crown, flag, arrow); not yet placed in the game |
| Class sprites | All base classes done (9 Dec); 10 still to make (8 promoted + Warlord, Sorcerer), prompts in `docs/PROMPTS_CLASS_SPRITES.md`. **Build a new sheet with `python3 scripts/class-sprite.py <sheet.png> class_<name> [--mounted --height 126]`**, then add it to `SETS` and `for_class` in `ui/sprites.rs`. Classes with several weapons get extra attack sheets per weapon (`--weapon`, `WEAPON_SETS`); the fight shows the one for the equipped weapon. If a generated sheet has a drawn checkerboard instead of transparency, clean it first with `python3 scripts/remove-checker.py <in.png> <out.png>`. A flat magenta background: `python3 scripts/remove-magenta.py <in.png> <out.png>`. Walk cycles are steadied automatically (or run `python3 scripts/steady-walk.py [set]` on an existing set). Team tinting: class sets have **blue** cloth, recoloured red (enemy) or green (ally) by `retint` in `ui/sprites.rs`. Add a class: sheets in `assets/units/class_<name>/`, add to `SETS`, map it in `for_class`. **Size rule:** head-top to feet about 107 px in the 128-px battle frame (scales used: Kael 0.39, Lancer 0.44, Fighter 0.38, Halberdier 0.46, Warrior 0.375, Highlord 0.378, Archer 0.398) |
| Generic faces | Common portrait per class for non-named units (`portraits::class_face`, team-recoloured like the sprites); files go in `assets/portraits/class/<class>.png` and into `CLASS_ART` in `ui/portraits.rs`. All 24 faces done (9 Dec); Highlord and Lord use Kael's own portrait |
| App icon | Hand-made (10 Dec): `assets/icon-1024.png` is the source; `res/mipmap-*/ic_launcher.png` (48-192 px) and `assets/icon-512.png` (Play Store) are resized from it. Do not run `scripts/make-icon.py` (old placeholder). |
| Fight backgrounds | Still code-drawn; biggest remaining visual gap. One image per region plus a castle hall |
| Not yet seen on screen | Map effects (heal, level-up, defeat, arrival); lance/axe/arrow hits and thunder/wind/light/dark spells; visited villages; icy and oasis water; critical strikes; steal UI; slayer preview; boosters in battle |
| Sound | Music and sound effects are synthesised in code (`ui/audio.rs`); real audio recommended for release |
| APK | Out of date (29 Nov, version code 10). Rebuild (bump to 11) and test on a phone only when the owner asks |
| Licence | Confirm the image tool allows commercial use; keep a note of the source tool per image |
| Late-game weapon wear | Chapter 24 runs longer with the lower weapon uses; options: silver back to 20, or more repair villages. Not decided |

## 7. Docs

| File | What |
|---|---|
| `docs/GAME_GUIDE.md` | Full player-facing guide: rules, classes, items, shop, modes, controls |
| `docs/ART_SPEC.md` | All images still needed, sizes, file names, status |
| `docs/PROMPTS_CLASS_SPRITES.md` | Ready prompts for the 17 class sprite sheets still to make |
| `docs/PROMPTS_ICONS_FX_UI.md` | Ready prompts for item icons (48), battle effects (14 strips) and interface pieces |
| `docs/SPRITE_BRIEF.md` | Brief for whoever writes or runs the unit sprite prompts |
| `docs/ART_TRACKER.md` | Portraits, backgrounds and exported map images |
| `docs/BALANCE_REPORT.md` | Difficulty simulation results |
| `ROADMAP.md` | Done and planned work by date |
| `docs/maps`, `docs/maps_extra`, `docs/maps_terrain`, `docs/sprites` | Exported images for reference |
