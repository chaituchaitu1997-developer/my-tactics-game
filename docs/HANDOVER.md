# Handover: Emberfall Tactics

Written 1 Dec 2026, for an agent or developer taking over this project. Read this first, then `docs/GAME_GUIDE.md`.

## 1. What it is

**Emberfall Tactics** is an original 2D pixel-art tactics RPG: grid battles, turn-based, with a close-up fight scene.
- **Content:** a 24-chapter story campaign, plus an Arena (1 vs 1 and 2 vs 2), supports, a shop, forge and hiring. (Skirmish and Daily Challenge were retired 15 Dec; their code stays for old saves and map export.)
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
cargo test                      # 158 tests, must pass
cargo test --features test-build --target-dir target/test-build   # same tests for the Test build
cargo clippy                    # must be clean (ignore the vendored miniquad warning)
cargo run                       # desktop build

# Balance simulation (prints CSV lines: chapter, wins, losses, unfinished, lost units, turns)
EMBERFALL_SIM_RUNS=20 EMBERFALL_SIM_DIFF=normal EMBERFALL_SIM=1,2,3 \
  cargo test --release auto_battle_every_chapter -- --ignored --nocapture

# Web (ONLY when the owner asks; "wb" = build BOTH): Real in web/ (port 8080), Test in web-test/ (port 8081)
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/emberfall.wasm web/
cargo build --release --target wasm32-unknown-unknown --features test-build --target-dir target/test-build
cp target/test-build/wasm32-unknown-unknown/release/emberfall.wasm web-test/
python3 -m http.server 8080 --bind 127.0.0.1    # run inside web/, open http://127.0.0.1:8080
python3 -m http.server 8081 --bind 127.0.0.1    # run inside web-test/, open http://127.0.0.1:8081

# Android APK (ONLY when the owner asks): Docker via colima
export DOCKER_HOST=unix://$HOME/.colima/default/docker.sock
./scripts/build-apk.sh          # Real APK -> dist/emberfall.apk; bump version_code in Cargo.toml first
./scripts/build-apk.sh --test   # Test APK -> dist/emberfall-test.apk ("Emberfall Test", app id
                                # com.tactics.test.emberfall: installs beside the Real one, own saves)
# If a build is interrupted: stop the containers and make sure Cargo.lock still says "version = 4".
# Test on the Android emulator AVD "EmberTest" (start it with -gpu host).

# Android via Gradle (16 Dec, no Docker; ONLY when the owner asks). Runs on this Mac with the
# local SDK/NDK (~/Library/Android/sdk, NDK 28) and JDK 17 (brew openjdk@17); Gradle 9.3.1 + AGP 9.1.0.
./scripts/build-gradle.sh             # Real APK -> dist/gradle/emberfall.apk
./scripts/build-gradle.sh --test      # Test APK -> dist/gradle/emberfall-test.apk
./scripts/build-gradle.sh --aab       # + App Bundle for Google Play (.aab)
./scripts/build-gradle.sh --install   # + adb install;  --emulator adds x86_64
# How it works: android/native/Cargo.toml builds src/main.rs as libemberfall.so (feature
# android-lib exports quad_main, which cargo-quad-apk otherwise generates); scripts/build-rust-android.sh
# compiles it per ABI with the NDK; android/app/build.gradle.kts adds miniquad's Java activity
# (generated from vendor/miniquad/java), manifest, icons (res/), flavors real/playtest, signing.
# Version code/name are read from Cargo.toml. Signing: android/keystore.properties (Play upload key,
# never commit) else ~/.android/debug.keystore (same key as APK 1-15, so it updates in place).
# Keep android/native/Cargo.toml dependencies in step with the main Cargo.toml.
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

Useful tap points (test save at Ch 19, 16 Dec camp layout): title **Continue** (0.5, 0.355); camp **Shop** (0.578, 0.655), **Arena** (0.578, 0.841), arena **1 vs 1** (0.916, 0.776), middle offer (0.5, 0.5), face-off **Yes** (0.34, 0.88), battle **End Turn** (0.92, 0.05), result button (0.5, 0.69); fresh-profile title **New Game** (0.4, 0.353). Scripts don't exit by themselves: kill the process after the last shot, **Begin Battle** (0.716, 0.56 at 960x540); Test-build title **Chapter Select** (0.5, 0.765).

## 6. Current state (16 Dec 2026, end of day)

**Builds:**
- **APK 15 (15/16 Dec night), two apps:** Real `dist/emberfall.apk` ("Emberfall Tactics", `com.tactics.emberfall`, 62 MB) and Test `dist/emberfall-test.apk` ("Emberfall Test", `com.tactics.test.emberfall`, installs beside it, own saves). Build with `./scripts/build-apk.sh` / `./scripts/build-apk.sh --test`. Next APK: bump `version_code` to 16.
- **Web (15 Dec 23:55 / 23:58):** Real in `web/` (port 8080), Test in `web-test/` (port 8081). "wb" = build BOTH (commands in section 4).
- **Test APK 16 (16 Dec evening):** `dist/emberfall-test.apk`, `version_code = 16` in Cargo.toml. Has the shop tidy-up and the arena permadeath rule. **The Real APK 16 and both web builds do not have them yet** (Real APK = `./scripts/build-apk.sh`, keeps version 16 unless one was already shipped).
- **Arena permadeath (16 Dec):** with permadeath on, a fighter who falls in an arena bout is removed (`Campaign::finish_arena` -> `ArenaPayout { fallen, game_over }`); Kael's fall = Game Over (`Battle::arena_leader`; `ui/mod.rs` deletes the autosave, sends to Title with `title_notice`). Give Up keeps fighters still standing; a 2 vs 2 partner who already fell stays lost. Tested 16 Dec: unit tests (160, both modes), full chapter sim, desktop runs of Kael Game Over (1600x720 + 960x540), Sera lost in 1 vs 1, permadeath-off loss unchanged, New Game -> Ch 1 battle, Test Chapter Select -> Ch 5 full shop + 5 Master Seals.
- **Uncommitted** (the owner commits): all work since 12 Dec (art, arena 1v1/2v2, Skirmish/Daily removal, camp redesign, steal bonuses, Test build, shop tidy-up, scripts, docs). `web-test/emberfall.wasm` is git-ignored.

**Done 15-16 Dec (details in ROADMAP):** Arena 1 vs 1 (after Ch 1) and 2 vs 2 (Ch 3, healer partners allowed, win = double bet + random village reward, both fighters rank up); Skirmish and Daily Challenge removed (save fields kept); Hire and Forge both at Ch 5; camp redesign (Begin Battle opens "Choose your units", chapter card without units/map size/enemy count, locked facilities hidden, Bonds menu, Save/Settings icons); steal bonuses (+half % HP lost, +3 per level above, max +30); Test build (`--features test-build`: everything open from the first camp, Chapter Select with levelled army + gold + 5 Master Seals, full shop from Ch 5); shop tidy-up; Thief/Rogue regenerated, Soldier/Lancer resized. Tests: 160, pass in both modes.

**Open questions for the owner:** none. Decided 16 Dec: Soldier size stays (108 px vs Lancer 104), the scout hint keeps its enemy count.

**Gradle Android build (16 Dec):** works. Test-built Real APK at `dist/gradle/emberfall.apk` (60.7 MB, version 15, same app id + signing key as APK 15; v1+v2 signed, 16 KB aligned), installed over APK 15 on the EmberTest emulator (`-gpu host`): title screen and a saved battle run. Not yet tried: `--test` and `--aab`. Docker `build-apk.sh` still works and stays until the owner switches. Known (also in APK 15, miniquad): if Android restarts the activity during launch (seen once right after emulator boot), the game aborts; relaunching works.

**Ads and in-app purchases plan** (16 Dec, planning only, no code): Claude Doc https://claude.ai/artifact/3ztHrC4uHb66vj99WixEuH. Rewarded ads + Remove Ads + 3-5 paid heroes via Google Play Billing and AdMob; needs a Play Console account ($25), a Gradle/.aab build and a JNI bridge; no server. Open decisions are listed at the end of that doc. Its "Google Play steps" section (16 Dec) lists the Play Console setup in order: account, payments, create app, upload key (owner runs keytool), first .aab (version_code 16), listing, content forms, internal -> closed test (12 testers x 14 days) -> production. On hold until the owner resumes.

**Online Game Guide** (Claude Doc) synced with `docs/GAME_GUIDE.md` on 16 Dec (arena permadeath added, rev 114) (all sections replaced from the file except Story, which was unchanged, and the doc-only balance results section). Keep syncing after each gameplay/UI change.

**Done 11-12 Dec:**
- Zoom +/- on the map moved two steps per tap: `poll_any()` read the pointer twice a frame. Fixed with one cached reading per frame (`widgets::new_frame()` at the top of `App::frame()`).
- APK size 129 MB -> 64 MB by building only the two ARM targets (assets are embedded once per target).
- Class sprites regenerated in ChatGPT, each matching its class portrait, promoted classes drawn as the same person, no cut frames: General, Warrior, Halberdier, Cavalier, Paladin, Pegasus Knight, Falcon Knight, Thief, Rogue, Lancer, Soldier; Archer and Sniper refreshed to match each other. Soldiers now have their own sprite set (before they used the Lancer's). Sources, build options and fixes per class: `docs/ART_TRACKER.md` ("Sprite cut-off review").

**Arena rework (12 Dec, uncommitted):** no boss EXP in arena bouts (`Battle::arena` flag), weapon tiers by chapter (`Campaign::arena_tier`, `arena_weapon`), promoted Hard offers from Ch 11 (`arena_hard_promoted`), weapon shown on the offer cards (`ui/prep.rs`), Easy offer half EXP (`Battle::arena_easy`), rank prizes (`finish_arena` now returns `ArenaPayout`: Silver Elixir, Gold Power Ring), Rules button + panel (`arena_rules_panel` in `ui/prep.rs`; keep its text in sync with the arena rules), arena screen button now just "Fight" (bets shown on the offer cards; Arena Master line has no amount). 153 tests pass. **Pending: copy the new Arena row of `docs/GAME_GUIDE.md` into the online Game Guide** (Claude Docs connector was down).

**Next steps (in order):**
1. **Sprites done 14 Dec (in the web build of 14 Dec 23:32, not yet in an APK):** Brigand own set (`class_brigand`, mapped in `ui/sprites.rs`); Knight and General regenerated in one ChatGPT chat as the same soldier before/after promotion (General: blue plume as in his portrait; lance set, axe attacks, axe stance); Highlord (hit), Warlord (sword stance) and Fighter (crit) cut fixes via `--mounted`; weapon-swap size jumps fixed with `--stance ... --scale` for Cavalier sword (0.92), Paladin sword/axe (0.96/0.86), Falcon Knight sword (0.92), General axe (0.95). Thief/Rogue rebuilt smaller (`--height 102`), Lancer +3% (`--height 130`). Mercenary regenerated (upright stance, matches portrait) and Hero regenerated from it as the same man after promotion: sword set, axe stance, axe attacks. Tip for two-weapon classes: ask for sword idle/hit + axe idle/hit in ONE image, then size the axe pair from the sword pair (Hero axe stance came out 106 px vs 105). Size tweaks after an all-classes map review: Halberdier +9% (now `--mounted`), Soldier +10% (15 Dec: back to the Lancer's size), Knight +4%, General -4%, Thief -5% (see ART_TRACKER; view with `EMBERFALL_CLASS_MAP=<file.png>`). Arena tidy-up 14 Dec (web build only): offer cards without weapon/stats/Half EXP, Give Up button in bouts (replaces Next Unit), no Save / Load in bouts. **Thief and Rogue regenerated 15 Dec** as the same man before/after promotion (in the web build of 15 Dec 23:12; see ART_TRACKER). Soldier set to the Lancer's size on 15 Dec (`--height 125`); Lancer then -2% (`--height 127`). **Web build 15 Dec 23:12** has all of this plus Arena 1 vs 1 / 2 vs 2 and Skirmish/Daily removed (see ROADMAP). Next APK = version_code 15. Open: Soldier 108 px vs Lancer 104 (drop Soldier 2% too?); camp redesign done 15 Dec, in web build 15 Dec 23:27 (see ROADMAP; not yet in an APK). Steal bonuses (wounded / lower level) and the testing switch are in web build 15 Dec 23:38 (latest web). **Two builds (15 Dec):** the Cargo feature `test-build` (constant `TEST_BUILD`) makes the **Test** build: every camp facility open from the first camp, "Test: Chapter Select" on the title (new game at any chapter's camp: all heroes joined by then, levelled ~2 + 1.6 per chapter with promotions late, 20,000 + 3,000 G per chapter, 5 Master Seals in the convoy), the shop follows the story stock in Ch 1-4, then sells its full stock (every weapon, tome, staff, item and Master Seals) from the Ch 5 camp, "TEST BUILD" tag top-left, own Android app id/saves. The **Real** build (no feature) is unchanged: Arena 1 vs 1 after Ch 1, 2 vs 2 Ch 3, Hire and Forge Ch 5. Web builds 15 Dec: Real `web/` 23:55 (8080) and Test `web-test/` with the Ch 5 full shop (8081). APK 15 (Real `dist/emberfall.apk` + Test `dist/emberfall-test.apk`, Test has the Ch 5 full shop) built 15/16 Dec night; next APK = version_code 16. Shop tidy-up (16 Dec) is after these builds. Debug tap paths changed: with the test save (ch 19), Arena is at 0.578 0.649 on the camp; Begin Battle 0.716 0.56 at 960x540 / 0.7 0.745 at 1600x720 (ch 1). The cut audit is now clean for every class except the accepted edge touches (Lancer crit glow, Warlord sword tip).
2. **Next:** owner's phone test of APK 15 (Real + Test); answer the open questions above; then projectile art.
3. Projectile art: the flying arrow and spell bolts are still code-drawn (`battle_screen.rs`, ~line 2960).
4. Phone test of APK 15 (arena 1v1/2v2, camp redesign, steal, Test build).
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
