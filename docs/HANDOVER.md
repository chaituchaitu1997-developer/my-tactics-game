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

## 6. Current state (19 Dec 2026, 00:30 - START HERE)

**Start here tomorrow (summary of 18-19 Dec; details in the paragraphs further down):**
- **Builds now:** web Real + Test built **19 Dec 00:22** (ports 8080 / 8081, servers already running) contain everything below. **APK 18** (18 Dec 22:26, Real + Test) does NOT have the 19 Dec work. Next APK = `version_code = 19` (bump in Cargo.toml first; build only when asked).
- **Tests:** 173 pass, 1 ignored (`cargo test`). Clippy: no warnings in new code.
- **Uncommitted** (the owner commits): all work since the last commit `c9a57a9`, including difficulty tuning, deploy counts, enemy kits, boss heal drops, and everything from 19 Dec.
- **Done 18 Dec:** careful-player sim + auto-tuning (Easy 9.9 / Normal 8.0 / Hard 6.7 clean wins, NG+ similar; legends not counted), owner deploy counts per chapter, enemy kits (bosses 2-3 weapons + heal item that drops to the convoy), new generic Bishop class sprites.
- **Done 19 Dec:**
  1. Falcon/Pegasus Knight generic units showed the placeholder face (class key `falconknight` vs file `falcon_knight`) - fixed with `portraits::class_key`.
  2. Whole-game art test `every_unit_in_the_game_has_a_face_and_sprites` (6,256 units + every story speaker). It caught Ch 21 speaker "Hrolf" -> now "Captain Hrolf".
  3. Dragon breath: flame stream from Korrath's mouth (`battle_screen::draw_breath`, `breath_mouth`) instead of the magic-ball projectile. Desktop preview: `EMBERFALL_BREATH=<png>`.
  4. New portraits: Sable (Ch 3) and Ruk (Ch 12) lieutenants; Aldous redrawn as the young Bishop to match his sprite (final source "Pixel-Art Bishop with Golden Staff.png"), and 3 lines no longer call him old.
  5. Enemy "bag without items" report closed (owner could not reproduce).
- **Done 20 Dec (not in any build yet):** enemy-phase **Pause** (Resume / Settings) and 'Back to Title' renamed **Save & Quit**; Range On/Off remembered (`Profile.enemy_range`, `settings.enemy_range`); final battle chest gold -> Power Ring, final side quest -> Seraph Robe kept for New Game+ (`side_reward_note`); arrow + spell bolts redrawn in code (`battle_screen::draw_arrow`, `draw_spell_bolt`; preview `EMBERFALL_PROJECTILES=<png>`). Guide + online guide rev 142 updated. 174 tests pass. Checked on screen: Pause freezes the enemy phase and Resume continues; Save & Quit label; Range saved to profile.json. NOT yet checked on screen: steal UI, 'Effective x3!' preview, booster use, level-up timing (ROADMAP 'Check on screen').
- **Done 20 Dec:** battle menu tidied (option A): right side is End Turn / Next Unit / Range (green light) + Menu; Menu is a centred panel (`battle_screen::menu_panel`); zoom -/+ under the minimap. Full on-screen pass done: title, Chapter Select, Sable / Aldous / Captain Hrolf portraits in story, final-battle camp + objectives text, every Menu panel button, Save & Quit No.
- **Open next (owner to choose):**
  1. **Female class sprite variants** - full list in `ROADMAP.md` ("Open task: female versions of class sprites"): Lancer, Halberdier, Archer, Sniper, Mage, Sage, Bishop, Hero (optional Mercenary, Paladin). Owner picks which; then Claude writes prompts (Bishop-sheet format) and adds a per-character female flag + `class_<x>_f` sheets.
  2. Phone test of the new work once APK 19 is built.
  3. Optional: on-screen check of the boss heal-drop notice.
  4. Online Game Guide: no gameplay change on 19 Dec, so nothing to sync (last rev 138).

## 6a. Earlier state (16 Dec 2026, end of day)

**Builds:**
- **APK 15 (15/16 Dec night), two apps:** Real `dist/emberfall.apk` ("Emberfall Tactics", `com.tactics.emberfall`, 62 MB) and Test `dist/emberfall-test.apk` ("Emberfall Test", `com.tactics.test.emberfall`, installs beside it, own saves). Build with `./scripts/build-apk.sh` / `./scripts/build-apk.sh --test`. Next APK: bump `version_code` to 16.
- **Web (16 Dec 21:16, both):** Real in `web/` (port 8080), Test in `web-test/` (port 8081); include arena permadeath and the legendary heroes (Test build has all 3). Both checked loading to the title in Chrome. "wb" = build BOTH (commands in section 4). Note: the Rust update on 16 Dec (rustc 1.100) stopped allowing the browser's JS imports when linking; `.cargo/config.toml` now passes `--allow-undefined` for the wasm target only (same 110 imports as before).
- **Test APK 16 (16 Dec evening):** `dist/emberfall-test.apk`, `version_code = 16` in Cargo.toml. Has the shop tidy-up and the arena permadeath rule. **The Real APK 16 and both web builds do not have them yet** (Real APK = `./scripts/build-apk.sh`, keeps version 16 unless one was already shipped).
- **Arena permadeath (16 Dec):** with permadeath on, a fighter who falls in an arena bout is removed (`Campaign::finish_arena` -> `ArenaPayout { fallen, game_over }`); Kael's fall = Game Over (`Battle::arena_leader`; `ui/mod.rs` deletes the autosave, sends to Title with `title_notice`). Give Up keeps fighters still standing; a 2 vs 2 partner who already fell stays lost. Tested 16 Dec: unit tests (160, both modes), full chapter sim, desktop runs of Kael Game Over (1600x720 + 960x540), Sera lost in 1 vs 1, permadeath-off loss unchanged, New Game -> Ch 1 battle, Test Chapter Select -> Ch 5 full shop + 5 Master Seals.
- **Uncommitted** (the owner commits): all work since 12 Dec (art, arena 1v1/2v2, Skirmish/Daily removal, camp redesign, steal bonuses, Test build, shop tidy-up, scripts, docs). `web-test/emberfall.wasm` is git-ignored.

**Done 15-16 Dec (details in ROADMAP):** Arena 1 vs 1 (after Ch 1) and 2 vs 2 (Ch 3, healer partners allowed, win = double bet + random village reward, both fighters rank up); Skirmish and Daily Challenge removed (save fields kept); Hire and Forge both at Ch 5; camp redesign (Begin Battle opens "Choose your units", chapter card without units/map size/enemy count, locked facilities hidden, Bonds menu, Save/Settings icons); steal bonuses (+half % HP lost, +3 per level above, max +30); Test build (`--features test-build`: everything open from the first camp, Chapter Select with levelled army + gold + 5 Master Seals, full shop from Ch 5); shop tidy-up; Thief/Rogue regenerated, Soldier/Lancer resized. Tests: 165 (5 new legendary-hero tests), pass in both modes.

**Open questions for the owner:** none. Decided 16 Dec: Soldier size stays (108 px vs Lancer 104), the scout hint keeps its enemy count.

**Gradle Android build (16 Dec):** works. Test-built Real APK at `dist/gradle/emberfall.apk` (60.7 MB, version 15, same app id + signing key as APK 15; v1+v2 signed, 16 KB aligned), installed over APK 15 on the EmberTest emulator (`-gpu host`): title screen and a saved battle run. Not yet tried: `--test` and `--aab`. Docker `build-apk.sh` still works and stays until the owner switches. Known (also in APK 15, miniquad): if Android restarts the activity during launch (seen once right after emulator boot), the game aborts; relaunching works.

**Ads and in-app purchases plan** (16 Dec, planning only, no code): Claude Doc https://claude.ai/artifact/3ztHrC4uHb66vj99WixEuH. Rewarded ads + Remove Ads + 3-5 paid heroes via Google Play Billing and AdMob; needs a Play Console account ($25), a Gradle/.aab build and a JNI bridge; no server. Open decisions are listed at the end of that doc. Its "Google Play steps" section (16 Dec) lists the Play Console setup in order: account, payments, create app, upload key (owner runs keytool), first .aab (version_code 16), listing, content forms, internal -> closed test (12 testers x 14 days) -> production. On hold until the owner resumes.

**Legendary (paid) heroes (16 Dec, coded, NOT in any build yet):** Ren Ashpalm (Monk -> Grandmaster, Gauntlets, Flowing Strikes: no triangle, doubles at +2 Spd), Korrath Emberscale (Shapeshifter -> Dragonlord, Dragon Heart, Dragonblood: **Transform** battle command once per battle, 3 turns of +5 Str +6 Def +3 Res and breath Mt 9 range 1-2, sprite switches to `hero_korrath_dragon`), Hilde Gearwright (Siege Engineer -> Siege Master, Ballista Mt 9 range 3-6, x2 vs Knight/General, move OR fire via `Unit::phase_start`, never doubles). Owner-approved stats (Lv1 Ren 22/7/8/10/6/5/5, Korrath 25/8/6/6/5/7/4, Hilde 22/8/9/4/6/6/3; growths in `legend_unit`) = a little stronger than story units. Code: `Campaign.legends` (separate from `army`), `legend_pick`, `legend_trial` (hero, chapter), `sync_legends(owned)` (join/catch up at army level - 1 with average growths), extra start tile via `extra_start`, `merge_units` keeps them (never lost, free promotion at Lv 10), retreat last words; `Profile.legends_owned` + `owned_legends()` (Test build = all 3; Real build = none until Google Play Billing, so the feature is invisible there). UI: "Legendary hero (extra slot)" chip row on Choose your units, Transform in the action menu, weapons can't be traded, unbreakable uses shown as "-", punch/claw/blast hit effects, ballista bolt / breath projectiles. Not done yet: purchase screen + Play Billing, rewarded-ad trial, the transform animation strip (in Downloads), close-up fights with the heroes not checked on screen (map, picker and Transform were, at 1600x720 in the Test build). Sim (Normal, 10 runs/chapter): no hero 236 wins / 4.43 lost / 9.1 turns; +Ren 236/4.27/8.6; +Korrath 232/4.20/8.7; +Hilde 236/4.27/8.7. Next planned: Normal a little tougher (3-5 extra lower-level enemies per chapter, table to agree with the owner first). The ads/IAP plan doc still lists 5 heroes. Art prompts: `docs/PROMPTS_LEGENDARY_HEROES.md`.

**Legendary Heroes shop (16 Dec, done, in web + APK 17 of 16 Dec 23:30):** title button "Legendary Heroes" (Test: half-width beside Chapter Select; Real: full-width row; fits 960x540 with Continue) opens `TitleView::Legends` (`App::legends_shop` in `src/ui/mod.rs`): 3 cards with portrait, name, class + promotion, weapon, skill, Lv 1 stats. Test build: "Buy (test, free)" adds to `Profile.legends_owned` and saves; "Reset purchases". Real build: "Coming with Google Play" (disabled) until Play Billing. `Profile::owned_legends()` no longer gives the Test build all 3: only bought heroes appear (from Ch 1 on). Checked on screen: shop at 960x540 + 1600x720 (Test and Real), buying Ren -> Owned, profile saved, Choose units offered only Ren. Web builds rebuilt 16 Dec 21:55 (Real + Test, both served 200): they have the shop, camp heroes, trial, no promotion/cap 30, weapon growth. No APK.

**Legendary heroes at camp + no promotion (16 Dec, done, not in any build yet):** owner decisions: heroes never promote (promoted hero classes stay in code but unreachable: base classes' `promotes_to` = None; free-promote code removed); level cap 30 for heroes (`Unit::max_level()`, `LEGEND_MAX_LEVEL`; used by gain_xp, award_xp, catch_up). Camp: `PrepScreen::frame` appends `c.legends` to `c.army` only for the Army/Shop/Convoy/Trade/Profiles tabs and partitions them back (by `is_legend()`) every frame, so deploy/hire/arena/forge/saves never see them in the army. Hero buttons read "Name LvN Legend", never dimmed as benched; no Move Up, no Discard/To Convoy for the personal weapon (note shown instead), Master Seal refused. `Campaign::store`/`give` refuse unbreakable items. `Item::label()` shows "(never breaks)" for unbreakable weapons; the Status screen draws an infinity sign; shop sell list shows "-". Test `a_legends_own_weapon_cannot_be_stored_or_given_away`; promotion test now `..._never_promote`. Stat check vs the real army (test_start, avg growths): heroes ahead to ~Ch 9, about average from Ch 13 (cap 20 left them 15% behind from Ch 16; cap 30 fixes that). Late game their fixed weapon Mt (4/6/9 + rank) is far below Silver (13-15): proposed to owner: personal weapons +1 Mt every 4 levels (awaiting answer). Online guide rev 131. Choose units: None chip removed; tapping the picked hero again un-picks (owner request). Sims with no promotion (cap 20 and cap 30 alike): Ren 234/240 wins, 4.30 lost, 8.4 turns; Korrath 233, 4.24, 8.7; Hilde 235, 4.29, 8.8 (no hero: 236, 4.43, 9.1). Owner approved (16 Dec): (1) personal weapons +1 Mt every 4 levels (`Unit::attack_weapons`, Fist/Dragon/Siege incl. Dragon Breath; item description says so); (2) free trial: `LEGEND_TRIAL_CHAPTERS = 3`, `sync_legends` offers all three in chapters 1-3, chips read "Name (Trial)" for unbought heroes (`PrepScreen.legends_owned`); from Ch 4 a one-time camp tip (profile tip id `legend_trial_end`) says the trial ended; camp lists only available heroes (others kept aside in `c.legends`). The ad trial (`legend_trial`, one hero one chapter) stays for later. Tests 168 pass both modes (`every_legend_is_free_to_try_for_three_chapters`, `a_legends_weapon_grows_with_them`). Checked on screen: Ch 2 with no purchases shows Ren/Korrath/Hilde (Trial), fits 960x540.

**Difficulty tuning (owner targets 16 Dec: wins Easy 9.5/10, Normal 7-8/10, Hard 5-6/10, plus NG+; first pass DONE and in web + APK 17 builds of 16 Dec 23:30; final pass to hit the targets is NEXT, see end of this paragraph):** new in `campaign.rs`: `Tuning` (difficulty, one step up in NG+), `extra_foe_count` table per chapter, `extra_foe_level_drop` (Normal -2, Hard 0), `enemy_level_bonus` (from Ch 6: Normal +1, Hard +2, Hard NG+ +3), `add_levels`, `Campaign::extra_foes` (copies of the chapter's regular troops near enemy groups, >= map/3 from starts, Guard/Aggressive alternating, same every attempt), `story_harden` (used for story enemies + reinforcements). Hard stat bonus softened for Ch 1-6. Sim: `EMBERFALL_SIM_NG=1` (end-game army). FINDING: the auto-player wins ~95-100% of Ch 6+ battles on every difficulty but loses 4-10 units doing it; counting clean wins (<=3 lost) the late game already looks very hard even on Easy (44%). So the sim can't measure the late game for a human; only Ch 1-5 is reliable. Ch 1-5 now (20 runs): Normal 17/12/20/16/17 of 20, Hard 17/12/19/17/16; Ch 2 (Ember Woods) is a spike on both (60%). UPDATE: owner chose option 1: the sim now plays like a careful human (`careful()` in the sim module: only safe attacks, retreats / Vulnerary under 50% HP, healers heal, advance only onto safe tiles, Kael kept out of danger; `EMBERFALL_SIM_PLAYER=rush` = old player) and starts from `Campaign::test_start(n)` (the intended army curve, as Test: Chapter Select). Per-chapter foe tables are now `foe_adjust(Tuning, chapter) -> i32` (positive = extra copies, negative = last-listed regular foes removed), auto-tuned with scratch `autotune.py` (20 runs per chapter per difficulty, target clean wins <=3 lost). `enemy_level_bonus` from Ch 11: Normal +5, Hard +7, Hard NG+ +8 (Ch 6-10: 1/2/3). Easy Ch 11+ stats: 70% HP, -3 str. Normal Ch 11+: +10% HP, +1 str/skl. FINAL sim (clean wins of 20): Easy 18-20 everywhere; Normal Ch1-5 ~19, Ch6-10 ~16, Ch11+ ~18; Hard Ch1-5 ~16, Ch6-10 ~11, Ch11+ ~14, final chapter 1/20 clean (16/20 raw wins, 6.4 lost; the table is at its -10 floor, needs a boss/level look). **BUILT 16 Dec 23:24-23:30:** web Real (8080) + Test (8081), and APK 17 (`version_code = 17`): Real `dist/emberfall.apk` (65.8 MB) and Test `dist/emberfall-test.apk` (65.8 MB, signed v1-v3). All have the tuning above, the legend shop/trial/no-promotion, Hilde range fix and Army Fund move. Next APK = version_code 18. Online guide now rev 135 (difficulty paragraph updated). NEXT (owner: "make some more changes to achieve our target", paused 16 Dec, not applied): most late Normal/Hard table entries are at the +10 cap, so raise strength instead: `enemy_level_bonus` Ch 11+ Normal 5->6, Hard 7->8, HardPlus 8->9; Normal Ch 11+ stats +15% HP, +2 str, +1 skl, +1 spd; final chapter gets a smaller level bonus (Normal 3, Hard 3, HardPlus 4) and reset HARD[23] to 0 (it hit the -10 floor), NORMAL[23] to 3; then re-run scratch `autotune.py 6` (about 45 s per round; scratch files may be gone after a reboot: autotune.py reads clean wins (<=3 lost, 20 runs) per chapter from `EMBERFALL_SIM_DIFF=easy|normal|hard EMBERFALL_SIM_RUNS=20 cargo test --release auto_battle_every_chapter -- --ignored --nocapture` and nudges the NORMAL/HARD/EASY arrays in `foe_adjust`; targets of 20: Easy 18-20; Normal Ch1-5 18-20, Ch6+ 14-16; Hard Ch1-5 15-17, Ch6+ 10-12). Enemy 'bag without items' report still waiting for the owner's screenshot. **18 Dec, tuning continued:** the 'paused' 16 Dec edit HAD been written (so web + APK 17 of 16 Dec 23:30 already contain it, untested then): `enemy_level_bonus` Ch 11+ Normal 6 (now 7), Hard 8, HardPlus 9, final chapter Normal/Hard 3, HardPlus 4; Normal Ch 11+ stats +15% HP, +2 str, +1 skl, +1 spd. Re-auto-tuned (6 rounds). New `Campaign::foe_adjust_now()` (NG+: +4 foes before Ch 11, -3 in the final battle) and NG+ catch-up levels in `story_harden` (+20-2*chapter before Ch 10; final battle 0). Clean wins per 10 (20 runs/chapter): Easy 10.0; Normal 8.4 (Ch1-5 9.6, Ch6-10 8.5, Ch11+ 8.0, final 7.0); Hard 6.3 (8.1 / 6.3 / 5.6 / final 5.5). NG+: Easy 10, Normal 8.9, Hard 7.3, but Ch 1-14 are ~10/10 on all three (finished army) and Hard NG+ Ch 19, 20, 23 are walls (1.0, 0.0, 0.0). Not built yet; tests 168 pass. **18 Dec later (owner: "yes, do it and fix the walls") DONE:** NG+ before Ch 15 (`NG_PROMOTED_UNTIL = 14`): regular foes promoted (`promote()`), +[6,4,4,3,0,3,2] stats, bosses get the catch-up levels too (`story_harden`). `foe_adjust_now()` in NG+ = base + per-difficulty `NG_EASY/NG_NORMAL/NG_HARD` tables (auto-tuned with scratch `autotune_ng.py` + `ngrun.sh`). HardPlus late level bonus 9 -> 8. Sim debug: `EMBERFALL_SIM_DUMP=1` prints every unit of seed 0. FINAL clean wins per 10 (20 runs): main Easy 10.0 / Normal 8.4 / Hard 6.3; NG+ Easy 9.9 / Normal 8.1 / Hard 6.3. Then fixed the last spots: `enemy_level_bonus` is 2 lower on Hard/HardPlus in Chapters 13 and 23 (largest maps), HARD[17] (Ch 18) 6 -> 5. Now clean wins per 10: main Easy 10.0 / Normal 8.4 / Hard 6.8 (Ch 13 6, Ch 18 8, Ch 23 7); NG+ Easy 9.9 / Normal 8.4 (Ch 23 7) / Hard 6.5 (Ch 23 6). Lowest left: Hard Ch 15 4.0, Hard NG+ Ch 21 4.5. **Deploy counts (owner, 18 Dec):** `deploy_target(chapter, difficulty)`: Ch 8 11, Ch 9 12 (Normal/Hard), Ch 17 12, Ch 19 15 (Normal/Hard), Ch 20 12, Ch 21 16, Ch 22 12, Ch 23 13, Ch 24 16; `Campaign::deploy_slots()` (prep screen uses it) and `setup_now()` adds the extra start tiles nearest the map's own (Mounted-passable, never on a foe/ally/village/start); the legend's extra slot is placed after them. Test `bigger_chapters_deploy_more_units_and_nobody_overlaps` (169 tests pass, both builds). After this, sim clean wins per 10: main Easy 9.9 / Normal 8.6 / Hard 7.2; NG+ 9.9 / 8.7 / 7.1; with a legend Normal Ren 9.1, Korrath 9.1, Hilde 8.5; Hard Ren 8.4, Korrath 8.2, Hilde 7.3. Hard is now above its 5-6 target (more units): re-tune Hard if the owner wants. Not built yet. **Re-tuned (owner yes):** autotune.py 6 + autotune_ng.py 6 with the new deploy counts. Fresh 20-run check, clean wins per 10: main Easy 9.9 / Normal 8.7 / Hard 6.9; NG+ 9.9 / 8.2 / 6.5. LIMIT HIT: many Normal tables are at the +10 extra-foe cap and still 10/10 clean (Normal Ch 14, 17, 19, 20, 22; Hard Ch 14, 22 at 9) - adding foes no longer works there; next lever = a per-chapter enemy level boost for those chapters (owner to approve). **DONE (owner yes):** `chapter_level_boost(Tuning, chapter)` with `LV_NORMAL` / `LV_HARD` tables (added in `enemy_level_bonus`), tuned by scratch `autotune_lv.py` (adds foes up to +10 first, then levels up to +6; too hard = levels down first). FINAL fresh check (20 runs, clean wins per 10): Easy 9.9; Normal 8.2 (Ch1-5 9.6, Ch6-10 8.1, Ch11+ 7.8); Hard 6.3 (8.0 / 5.5 / 5.9); NG+ Easy 9.9, Normal 8.2 (9.8 / 7.7 / 7.9), Hard 6.2 (7.9 / 5.8 / 5.8). On target from Ch 6. Then fixed: HARD[17] (Ch 18) 6 -> 5 (3/10 -> 8/10; 4 gave 9/10, one foe is a big step on that map), NG_HARD[13] (Ch 14) -4 -> -7 (2/10 -> 5/10). Hard now 6.5 (Ch6-10 5.5, Ch11+ 6.3), Hard NG+ 6.3. No chapter below 4.5. **Enemy kits (owner approved 18 Dec, "go ahead + simulations; if required a little easy"):** `Campaign::equip_enemies` (called before `give_loot` in `battle()`) + `add_spare_weapon` (tier iron <=Ch 8, steel Ch 9-16, silver Ch 17+; prefers a new weapon kind, else Hand Axe / Javelin / another tome; always `can_use`). Bosses: up to 2 extra weapons + Vulnerary (<=Ch 10) / Elixir. Regulars (Normal/Hard, from Ch 4, not talk/Stationary): second weapon 20/25/33% (Ch 4-9 / 10-16 / 17+), Vulnerary 12/16/20%, Hard +5 each, veterans (both) 1 in 10 from Ch 10; Easy: bosses only. Measured: Normal 29% second weapon / 20% Vulnerary, Hard 35% / 26%. Battle: `boss_drops` (serde default) + `kill()` moves a fallen boss's healing item to `overflow` (convoy) with a notice in `push_combat`. Tests: `enemies_carry_fuller_kits_like_a_real_army`, `a_fallen_boss_leaves_its_healing_item_for_the_convoy`; `some_enemies_carry_loot` now ignores bosses. Re-check after: HARD[18] (Ch 19) 10 -> 9, LV_HARD[13] (Ch 14) 2 -> 1. FINAL clean wins per 10: Easy 9.9, Normal 8.0 (Ch6-10 7.7, Ch11+ 7.5), Hard 6.7 (5.9 / 6.6); NG+ 9.9 / 8.3 (6.9 / 8.3) / 6.7 (6.2 / 6.5). Lowest chapter 4.0 (Hard Ch 7). 171 tests pass both builds. Desktop check: Ch 2 boss Grell shows Steel Axe, Hand Axe, Iron Axe, Vulnerary on his status screen. **BUILT 18 Dec 22:20-22:26:** web Real (8080) + Test (8081) and APK 18 (`version_code = 18`): Real `dist/emberfall.apk`, Test `dist/emberfall-test.apk` (65.8 MB each); all of the 18 Dec tuning, deploy counts and enemy kits. Next APK = 19. **Art next:** owner rejected an old-man Aldous sheet; wants ONE generic Bishop class sheet (young adult man from `assets/portraits/class/bishop.png`, blue mitre + stole, small glows) to replace `assets/units/class_bishop/` for Aldous, enemies and promoted Liese/Wren; prompt given in chat 18 Dec. **DONE 18 Dec:** owner made "Pixel-Art Bishop Sprite Sheet.png"; glow haze removed and installed as `assets/units/class_bishop/` (`--feet 0.03 --height 118`, no cut frames, red recolour checked). Old set backed up only in scratch; its source sheet "Bishop Mage Pixel Sprite Sheet.png" is still in Downloads. NOT in the 22:26 builds. Enemy 'bag without items' closed (owner can't reproduce). **19 Dec:** fixed generic Pegasus/Falcon Knights (e.g. Ch 19 "Pale Wing") showing the placeholder code-drawn face: `portraits::class_face` built the key `falconknight` but the file is `falcon_knight`; new `class_key()` snake-cases it, plus test `two_word_classes_find_their_common_face`. Also added test `every_unit_in_the_game_has_a_face_and_sprites` (all units in all modes/NG+, promotions, legends, and every story speaker must get a real face + sprites); it caught Ch 21 dialogue speaker "Hrolf" (unit and portrait are "Captain Hrolf", so no face showed) - renamed the speaker. Sable (Mercenary) and Ruk (Warrior) speak with class faces - fine, own portraits optional. 173 tests pass. **Dragon breath:** `battle_screen::draw_breath` + `breath_mouth` (mouth points measured on the dragon battle sheets: attack +82/81 px, crit +112/130 px from feet) replace the magic orb for Dragon-kind ranged strikes; timed from the open-mouth frame to just after impact; `EMBERFALL_BREATH=<png>` writes 5 preview frames. **Sable + Ruk portraits installed** (`assets/portraits/sable.png`, `ruk.png`, listed in `portraits.rs` ART). **New young Aldous portrait installed** (final: "Pixel-Art Bishop with Golden Staff.png", redrawn for a face matching the other heroes; first try "Pixel Art Cleric with Golden Staff.png" had a flat face; old one backed up in scratch only, its source is in ART_TRACKER) and 3 lines changed: Ch 8 narration "an old monk" -> "a young monk", support "keeps a monk awake", bio "Young abbot of the Frozen Vigil". **Open task (in ROADMAP with the full list):** female class sprite variants - Lancer, Halberdier, Archer, Sniper, Mage, Sage, Bishop, Hero (optional Mercenary, Paladin); needs a per-character female flag and `sprites::for_class` choosing `class_<x>_f`; owner to decide which, then prompts. **Web builds 19 Dec 00:22** (Real 8080 + Test 8081) include all of the above (Falcon/Pegasus faces, Captain Hrolf, new Bishop sprite, dragon breath, Sable/Ruk/Aldous portraits, Aldous text). APK NOT rebuilt (owner asked web only): APK 18 lacks them; next APK = version_code 19. 169 tests pass both builds. Not built yet (web + APK 17 are 16 Dec 23:30); tests 168 pass both builds. Also fixed: Hilde's red attack range now only from her start tile (`threat_tiles` uses `fires_from`); Shop Army Fund back at the bottom of the right column (owner request). Sim waiting tip: never `pgrep -f auto_battle...` inside a loop whose own command contains that text (it matches itself).

**Online Game Guide** (Claude Doc) synced with `docs/GAME_GUIDE.md` on 16 Dec (arena permadeath rev 114; legendary heroes section + 32 classes rev 116; hero shop rev 121) (all sections replaced from the file except Story, which was unchanged, and the doc-only balance results section). Keep syncing after each gameplay/UI change.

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
