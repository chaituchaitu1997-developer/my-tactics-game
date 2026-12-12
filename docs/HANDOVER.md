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
| **Update this handover before stopping** | When the session wraps up or the usage limit is near, update section 6 (current state, builds, open work, next steps) and `ROADMAP.md`, so the next session can continue without the chat history. |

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

## 6. Current state (12 Dec 2026)

**Builds:**
- **APK: current.** Version code 14 (12 Dec 19:25, 63 MB, ARM only, `dist/emberfall.apk`): all 12 Dec art + the arena rework. Next APK: bump `version_code` to 15. `scripts/build-apk.sh --emulator` adds the x86_64 build for the emulator.
- **Web: current** (12 Dec 19:22, all new class art, zoom fix and the arena rework). Served by `python3 -m http.server 8080` in `web/`.
- **Uncommitted** (the owner commits): new art for 13 classes under `assets/units/`, including the new folder `assets/units/class_soldier/`; `src/ui/sprites.rs` (Soldier set); `src/ui/widgets.rs` + `src/ui/mod.rs` (zoom fix); `Cargo.toml` (version code 14, ARM-only targets); arena rework in `src/logic/battle.rs`, `src/logic/campaign.rs`, `src/ui/prep.rs`, `src/ui/mod.rs`; `scripts/build-apk.sh`, `scripts/apk-in-container.sh`; docs.

**Done 11-12 Dec:**
- Zoom +/- on the map moved two steps per tap: `poll_any()` read the pointer twice a frame. Fixed with one cached reading per frame (`widgets::new_frame()` at the top of `App::frame()`).
- APK size 129 MB -> 64 MB by building only the two ARM targets (assets are embedded once per target).
- Class sprites regenerated in ChatGPT, each matching its class portrait, promoted classes drawn as the same person, no cut frames: General, Warrior, Halberdier, Cavalier, Paladin, Pegasus Knight, Falcon Knight, Thief, Rogue, Lancer, Soldier; Archer and Sniper refreshed to match each other. Soldiers now have their own sprite set (before they used the Lancer's). Sources, build options and fixes per class: `docs/ART_TRACKER.md` ("Sprite cut-off review").

**Arena rework (12 Dec, uncommitted):** no boss EXP in arena bouts (`Battle::arena` flag), weapon tiers by chapter (`Campaign::arena_tier`, `arena_weapon`), promoted Hard offers from Ch 11 (`arena_hard_promoted`), weapon shown on the offer cards (`ui/prep.rs`), Easy offer half EXP (`Battle::arena_easy`), rank prizes (`finish_arena` now returns `ArenaPayout`: Silver Elixir, Gold Power Ring), Rules button + panel (`arena_rules_panel` in `ui/prep.rs`; keep its text in sync with the arena rules), arena screen button now just "Fight" (bets shown on the offer cards; Arena Master line has no amount). 153 tests pass. **Pending: copy the new Arena row of `docs/GAME_GUIDE.md` into the online Game Guide** (Claude Docs connector was down).

**Next steps (in order):**
1. **Brigand:** own sprite set (Brigands still use the Fighter's sprites, but their portrait is a bearded bandit). A first sheet exists ("Bandit Axe Warrior Sprite Sheet.png" in the owner's Downloads) but its head is too small and the axe changes shape; the owner will regenerate it with three reference images (Warrior main sheet, `assets/portraits/class/brigand.png`, the first sheet). Then build it (`--feet 0.03`, likely `--mounted` for the hit pose), add `sprite_set!("class_brigand", true)` and map `Brigand => "class_brigand"` in `ui/sprites.rs`.
2. **Warlord** (sword stance cut), then **Highlord** (hit), **Fighter** (crit) and **Knight** (crit): try a rebuild with `--feet 0.03` / `--mounted` first; regenerate only if that fails.
3. Projectile art: the flying arrow and spell bolts are still code-drawn (`battle_screen.rs`, ~line 2960).
4. Phone test of APK 14 (arena rework, new class art).
5. Online Game Guide: sync the Arena row from `docs/GAME_GUIDE.md` (connector was down on 12 Dec).
6. Open question to the owner: the arena Fight button greys out below the Even bet; maybe check the Easy bet instead (not decided).
7. Declined by the owner (12 Dec): one-bout-per-camp limit and weapon-triangle arrows on arena cards.

**How the sprite work is done (keep doing it this way):**
- The owner generates images in ChatGPT; Claude writes the prompts. Whole sets per class in one style: a 13-pose main sheet (6 / 4 / 3 rows: idle x2, walk x4, attack x3, hit, crit x3), plus per extra weapon a 6-pose attack sheet and a 2-pose stance sheet (idle + hit). Reference images: a finished sheet for quality and size, the class portrait for the look; promoted classes use the base class's sheet.
- Prompt rules that work: describe each pose positively and hand by hand; "only one weapon in the picture"; size rule (crouched poses never bigger); "solid shapes, no soft haze, no shadow"; keep capes, wings and tails close. For a broken pose, ask for only that pose and splice it in. Never ask ChatGPT to edit an image (it cuts holes in the art).
- Check every sheet before installing: trial build in a scratch folder (`class-sprite.py` writes `assets/units/...` relative to the current folder), cut audit, line-up against neighbouring classes, and head-to-feet size (about 101-105 px in the battle idle frame for foot units).
- Clean-up: soft glow haze turns into solid blobs (alpha threshold 110) - remove pixels with alpha < 240 and brightness > 150 that are not next to the body. Flags: `--feet 0.03` (galloping hooves or lunges otherwise count as below the ground), `--mounted` (wider frames when a cape or hood touches the left edge), and a bigger `--height` (121-126) for classes that stand holding an upright spear or halberd, otherwise the weapon tip counts as the head and the unit comes out ~15% small.
- Saved final sources go to the owner's Downloads as "<Class> ... (final).png"; `docs/ART_TRACKER.md` names every source file and option.

**Other open items:**

| Item | Notes |
|---|---|
| Sheet I icons | Cut in `assets/ui/icons/`; not yet placed in the game |
| Fight backgrounds | Still code-drawn; biggest remaining visual gap |
| Sound | Synthesised in code (`ui/audio.rs`); real audio recommended for release |
| Smaller APK | Optional, owner to decide: 256-colour images (26 -> 13 MB tested) or shared asset folder |
| Licence | Confirm the image tool allows commercial use; keep a note of the source tool per image |
| Late-game weapon wear | Chapter 24 runs longer with the lower weapon uses; not decided |

The full checklist is at the end of `ROADMAP.md` ("Current open tasks").

## 7. Docs

| File | What |
|---|---|
| `docs/GAME_GUIDE.md` | Full player-facing guide: rules, classes, items, shop, modes, controls |
| `docs/ART_SPEC.md` | All images still needed, sizes, file names, status |
| `docs/PROMPTS_CLASS_SPRITES.md` | Ready prompts for the 17 class sprite sheets still to make |
| `docs/PROMPTS_ICONS_FX_UI.md` | Ready prompts for item icons (48), battle effects (14 strips) and interface pieces |
| `docs/SPRITE_BRIEF.md` | Brief for whoever writes or runs the unit sprite prompts |
| `docs/ART_TRACKER.md` | Portraits, backgrounds, class sprite sources and the sprite cut-off review |
| `docs/PROMPTS_SPRITE_FIXES.md` | Fit rule and prompts for the sprite cut-off fixes |
| `docs/BALANCE_REPORT.md` | Difficulty simulation results |
| `ROADMAP.md` | Done and planned work by date |
| `docs/maps`, `docs/maps_extra`, `docs/maps_terrain`, `docs/sprites` | Exported images for reference |
