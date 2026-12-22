# Emberfall Tactics: visual overhaul and campaign expansion

All requests from the review (Nov 2026). [x] = done and tested, [~] = in progress, [ ] = to do.

## Look and feel
- [x] New window/button style (blue gradient, light and gold borders) on every screen
- [x] Battle map fills the whole screen; floating windows instead of the side panel
- [x] Map HUD: turn/objective chip, End Turn / Range / Zoom buttons, unit + terrain windows
- [x] Compact action menu beside the unit; forecast and stat windows on the far side
- [x] Clear blue/red range squares
- [x] Layered terrain: mountain ranges, thick forests, sandy shorelines, ground shading, no grid
- [x] Regions with their own look: Meadow, Autumn, Snow, Desert, Marsh, Ashland
- [x] Roads, houses, town squares, fences; nicer castle interiors (carpets, banners)
- [x] Map sprites redrawn: rounder heads, hair, capes, shading, detailed weapons; riders with shaped horses, tack and feathered wings
- [x] Dialogue: large portrait over the map, name tag, Skip button
- [x] Shop: shop backdrop, tabs (Weapons / Items / Staves), Buy + Sell + Back, "Army Fund", pages
- [x] Character profile screen: portrait, stat bars, items, weapons, bonds, < > paging (Status command / tap unit window)
- [x] List-style action menu with pointer (Attack first, Status / Wait / Cancel last)
- [x] Camp screens use the next chapter's map as a drifting backdrop

- [x] Own pixel font (95 glyphs, drawn in code) on every screen
- [x] Title screen: sunset sky, layered hills, castle with lit windows, embers, logo with ribbon
- [x] Richer tiles: grass tufts, flowers, pebbles; tall cottage sprites with chimney smoke
- [x] Screen fades, chapter title cards, slide-in battle menus
- [x] Icons for weapons, items and gold (shop, profile, items menu, army list)
- [x] Minimap on large maps (tap to jump, Map On/Off)
- [x] Gold bouncing cursor, movement path arrow, waving fort flags

## Gameplay
- [x] Arena redesigned as a tavern (pub): ring, torches, tables, Arena Master dialogue, fighters face off
- [x] Last words when a character falls (every hero; retreat line when permadeath is off; boss lines)
- [x] Green allied armies in 8 story battles (Hollowmere, Ashford, Dawnhold x2, nomads x2, Ashen Knights x2)
- [x] Personal skills: 9 heroes + 20% of hired mercenaries (Charisma, Steady Aim, Bulwark, Lucky, Swift, Berserk, Deadeye, Duelist, Mercy)
- [x] Battle animations: region skies and weather, slash arcs / lance thrusts, arcing arrows, magic trails, crit charge, screen shake, dust, hurt flash, HP drain, sinking defeat

- [x] Quick-save each player phase; Continue resumes a battle in progress
- [x] Settings: Game Speed, Enemy Fight Scenes, Large Text, Vibration (Android)
- [x] Weapon ranks E-S (grow with use, +hit/+might, silver tier needs C)
- [x] Rescue / Drop for mounted and flying units
- [x] Side quests per chapter with rewards; S-D battle ratings (best kept)
- [x] Camp Talks (12 conversations) and a Profiles viewer at camp
- [x] Character endings after the epilogue (with A-support partners)
- [x] New recruits: Nadira (Ch 15), Leofric (Ch 18), Halvard (Ch 22)
- [x] Region music: Sands, Frost, Cinders
- [x] Battle backgrounds: castle halls, pines, ruins, volcano, orchards, marsh mist
- [x] Chapter 1 tutorial hints (first playthrough)
- [x] New high-quality portraits for all 23 heroes (scripts/add-portrait.py)

## Story
- [x] 24-chapter outline approved
- [x] 24 chapters in four acts (8 new chapters + act dividers)

## Art from the owner
- [x] 20 story hero portraits (new set)
- [x] Nadira, Leofric, Halvard portraits
- [x] Villain portraits: 19 / 19 done
- [x] Ally leader portraits: Captain Marta, Khadra
- [x] Optional: shopkeeper, Arena Master, shop, tavern and camp backgrounds
- [x] Optional: title screen background
- Full list: docs/ART_TRACKER.md
- [x] All 24 chapter maps exported to docs/maps/

## Fixes from playtesting (28 Nov 2026)
- [x] Enemy reappeared after fading out in the battle scene
- [x] Thin dark lines on the title screen
- [x] Chapter 1 too hard on Normal (enemies level 1, Hexer removed, most enemies wait; auto-player now wins 10/10)
- [x] Achievements screen text overlapped; Back covered the window
- [x] Images compressed: assets 18.5 MB -> 3.4 MB, APK about 70 MB -> 18 MB
- [x] Deploy screen at camp: tap to select / deselect, "Selected X / N" counter, story-required units locked, Auto and Clear, choice saved
- [x] Army limit raised 20 -> 50; convoy 60 -> 100
- [x] Story-required units: newcomers and anyone who speaks in the chapter's opening or ending
- [x] Realism: heroes who have fallen or haven't joined no longer speak in story scenes
- [x] Long names (Garrett, Leofric) no longer shrink to tiny text

## Release
- [x] APK built (18 MB, Android 5.0+, targets Android 16, 4 ABIs) and play-tested on the Android 15 emulator
- [x] Rebuild the APK with the playtest fixes and the 28 Nov evening additions (version code 8, tested on the emulator)

---

# Open tasks (suggestions, not started)

Priority order. Nothing here is started yet; pick items and they move into the sections above.

## 1. Playtest and balance
- [ ] Owner plays Chapters 1-6 on a real phone and reports what feels wrong
- [x] Check Chapters 2 and 3 difficulty (the auto-player wins only 3-4 of 10)
- [x] Difficulty targets (16 Dec): careful-player sim + per-chapter foe tables for Easy / Normal / Hard (and NG+)
- [x] Hard final chapter and late Normal tuned (18 Dec); NG+ early chapters now promoted foes, NG+ walls fixed, per-difficulty NG+ tables
- [x] Last hard spots fixed (18 Dec): Hard Ch 13/18/23 now 6-8/10, NG+ Ch 23 Normal 7 / Hard 6
- [x] More units deploy in Ch 8, 9, 17, 19-24 (owner list, 18 Dec); legend slot never overlaps
- [x] Re-tuned for the bigger deployments (18 Dec): per-chapter enemy level boost; Normal 7.8-8.1 and Hard 5.5-5.9 from Ch 6 (main and NG+)
- [x] Small spots fixed: Hard NG+ Ch 14 (now 5/10), Hard Ch 18 (now 8/10)
- [x] Enemy kits (18 Dec): bosses 2-3 weapons + a healing item (left for the convoy when they fall); some regular troops carry a second weapon / Vulnerary from Ch 4 (Normal/Hard), rising with the story; re-simulated, still on target
- [x] Builds 16 Dec 23:30: web Real + Test and APK 17 (Real + Test) with the tuning, legend shop, Hilde fix and Army Fund move
- [ ] Owner phone test of APK 18
- [x] Enemy 'bag without items' report: closed 18 Dec (owner could not reproduce it)
- [x] New generic Bishop class sprites (18 Dec, all teams); in web builds 19 Dec 00:22 (not APK)
- [x] Fix: Pegasus Knight / Falcon Knight generic units showed the code-drawn face instead of their class portrait (class name -> file name mismatch, `falconknight` vs `falcon_knight`). 19 Dec; in web builds 19 Dec 00:22 (not APK)
- [x] Whole-game art check (19 Dec): test `every_unit_in_the_game_has_a_face_and_sprites` covers 6,256 units (every chapter x 3 modes x NG+, reinforcements, allies, joiners, legends, promoted forms) plus every story speaker. Found and fixed: Ch 21 boss spoke as "Hrolf" (no portrait shown); now "Captain Hrolf". Named lieutenants Sable and Ruk use their class faces (optional: own portraits)
- [x] Korrath's dragon breath redrawn (19 Dec): a flame stream from the mouth that widens toward the target (bigger on a critical, embers, trails off after the hit) instead of the round magic-ball projectile from mid-body. Preview: `EMBERFALL_BREATH=<png>` (desktop). In web builds 19 Dec 00:22 (not APK)
- [x] Sable + Ruk portraits installed (19 Dec), in web builds 19 Dec 00:22 (not APK)
- [x] New young Aldous portrait to match the generic Bishop sprite (19 Dec, "Pixel Art Cleric with Golden Staff.png"); 3 story lines no longer call him old (Ch 8 narration, support talk, bio). In web builds 19 Dec 00:22 (not APK)
- [x] 19 Dec wrap-up: web builds 00:22 have all 19 Dec work; APK 18 does not (next APK 19). Handover section 6 updated (start-here summary)
- [x] **Female versions of class sprites** (listed 19 Dec; CLOSED 22 Dec: 10 female sets incl. Paladin + Bishop, all in APK 20; owner: Knight/General skipped, closed helmets). 22 Dec after APK 21: Rhea's (female Hero) axe stance and axe attack stood ~20-30 px right of her sword poses - shifted to line up like the male Hero (in web + APK 22, 22 Dec 23:05). Only Cleric, Pegasus Knight and Falcon Knight sprites are female today; female characters in other classes show a male sprite. One female sheet per class, team-recoloured like the others; each female character uses her class's female version automatically (also after promotion). Code DONE 20 Dec: `sprites::FEMALE` name list + `sprites::for_unit` picks `class_<x>_f` when it exists (else the common sheet); a new female sheet only needs its folder + one `sprite_set!` line. Prompts: `docs/PROMPTS_FEMALE_CLASSES.md` (female twin of the male sheet, reference `docs/refs/male_<class>_ref.png`). Status 20 Dec end of day: 8 female sets in (Lancer, Halberdier, Archer, Sniper, Mage, Sage, Mercenary, Hero); left: Knight/General/Paladin undecided (22 Dec: Paladin done, Knight/General skipped). In the web builds of 20 Dec 14:51 and APK 19. 21 Dec: the whole female Hero set replaced by the owner's new sheets, incl. her own axe stance (web 21 Dec 21:51, not APK). 21 Dec night: Hero axe stance re-cut in wider 176-px frames (the axe head was cut off); Female Bishop added (`class_bishop_f`, the owner's old 10 Dec sheet) for promoted Liese / Wren. Not in any build yet.
  - Noticeable (heroes, face visible):
    - [x] Lancer: Brenna, Maeve (20 Dec, `class_lancer_f`)
    - [x] Halberdier (20 Dec, full set: main + sword attacks + sword stance): Brenna, Maeve (promoted)
    - [x] Archer: Tamsin (20 Dec, `class_archer_f`)
    - [x] Sniper: Tamsin (promoted) (20 Dec, `class_sniper_f`)
    - [x] Mage: Ilse (20 Dec, `class_mage_f`; also Seren, Corva)
    - [x] Sage: Ilse (promoted), Seren, Corva (enemy boss, Ch 11) (20 Dec, `class_sage_f`)
    - [x] Bishop: Liese, Wren (promoted) - 21 Dec, `class_bishop_f`
    - [x] Hero: Rhea (20 Dec; whole set replaced 21 Dec: main sheet, axe attacks and her own axe stance)
  - Optional:
    - [x] Mercenary: Sable (enemy, Ch 3 only) (20 Dec, `class_mercenary_f`)
    - [x] Paladin: Khadra (ally, Ch 14-15) - 22 Dec, `class_paladin_f` (lance set only; Khadra uses lances)
  - No change needed: Sera, Captain Marta, Ysolde (Knight/General: closed helmets); Liese, Wren (Cleric), Skye, Nadira (Pegasus/Falcon) already female
  - [x] Generic soldiers (owner 22 Dec: "yes" to random male/female): about 1 in 3 generic units of a class with a female sheet is drawn female. New `Unit.look` (hash of name + start tile + level, saved, `#[serde(default)]`; old saves = 0 = male); `UnitLook::of` uses `sprites::female_for_class` when the name is not a named character. Female class faces installed 22 Dec (`assets/portraits/class/<class>_f.png`, 10 classes), shown for women drawn with a female class sprite
- [ ] Play the Seize chapters (4, 8, 15, 20) to the end by hand; the auto-player can't finish them
- [ ] Casual mode: fallen units return after the battle (beside Easy / Normal / Hard)

## 2. Phone polish
- [x] Loading screen (22 Dec): title painting + logo, gold progress bar and "Loading..." (all 8 languages) while music and sounds load; replaces the plain "composing music" text (`ui/loading.rs`; desktop check `EMBERFALL_LOADING_SHOT=<png>`). Not in any build yet
- [x] Battery saving (22 Dec): after 2 s with no touch while nothing animates (no combat, moves, enemy phase, effects; not the ending), frames are stretched to 30 fps; any touch or animation restores 60 at once (`clock::pace`, `App::calm`, `BattleScreen::calm`). Android + desktop; not web. Not in any build yet
- [x] Pause menu in battle (20 Dec): the player-phase Menu already had Range / Objectives / Save / Load / Settings; 'Back to Title' renamed **Save & Quit**; new enemy-phase **Pause** (Resume / Settings; no quitting mid enemy phase, so its turn can't be replayed)
- [x] Bigger touch targets in the action menu; optional "confirm move" step (22 Dec: action-menu rows 2.4 units tall, shrink only if the list would not fit; Settings > Confirm Move, Off by default: first tap marks the tile and shows the path, second tap moves)
- [x] Limited undo (22 Dec, owner asked): "Undo (N left)" under Range / Menu after a unit acts; 3 per battle (`Battle.undos_used`, `UNDOS_PER_BATTLE`), last action only, own phase only, dice restored (no re-rolls), not in the arena

## 3. Art and feel
- [x] App icon (10 Dec): Kael with sword and flames ("Pixel Hero with Flaming Sword.png") - res/mipmap-*/ic_launcher.png, assets/icon-512.png (Play Store), assets/icon-1024.png (source)
- [x] Map sprites for every class (done 9-10 Dec)
- [ ] Optional promoted portraits (owner), e.g. kael_promoted
- [x] Walking animation for units on the map (sheets made; the owner chose the idle pose while moving, 10 Dec)
- [x] Better sound effects (10 Dec: all 12 produced)

## 4. More content
- [ ] 4-6 side chapters (paralogues) unlocked by supports or recruits, with rare rewards
- [ ] Branching promotions (two class choices per class)
- [ ] More weapon types: Brave weapons, horse- and armor-slayers, regeneration
- [x] ~~Daily skirmish challenge~~ (built, then retired 15 Dec in favour of Arena 2 vs 2)

## 5. Google Play release
- [ ] App Bundle (.aab) build: Play doesn't accept APKs; needs a conversion step
- [ ] Release signing key (keep it safe forever; the debug key can't publish)
- [ ] Play Console account ($25 once), store listing
  - [x] 21 Dec: screenshots (8, clean + captioned), feature graphic 1024x500, website banner, 55 s trailer (Act I only) in `~/Downloads/Emberfall marketing/`. Trailer needs a YouTube upload for the Play listing
- [ ] Privacy policy (the game collects no data)
- [ ] Optional: crash reports and analytics (opt-in)

## 6. Reach
- [ ] Translations
  - [x] Step 1 (20 Dec): Language setting (top of Settings), font with accented letters (á é í ó ú ñ ü ç, capitals, ¡ ¿), Spanish for menus, camp, battle, arena, saves, ads and achievements (`assets/lang/es.txt`). In web + APK 19 (21 Dec)
  - [x] Step 2 (20 Dec): Spanish for story, camp talks, supports, bios, endings, last words, chapter titles and goals, class / item / skill names and descriptions (test `the_whole_story_is_in_spanish` checks every line). In web + APK 19 (21 Dec)
  - [x] Step 3 (20-21 Dec): Portuguese (Brazil), French, German, Italian, the whole game each (`assets/lang/pt|fr|de|it.txt`). Font gained ß, œ, Œ. Test `the_whole_story_is_in_every_language` checks every story line in every language. In web + APK 19 (21 Dec)
  - [x] 21 Dec: Language row opens a list of all languages (own names, current one framed in gold) instead of cycling on each tap (owner: cycling was hard to understand). In web 21 Dec 21:51, not APK
  - [-] Native-speaker check of all eight translations before release (machine-quality drafts by Claude) - owner 22 Dec: not required
  - [x] Long-text check (desktop, 22 Dec; a phone look is still welcome): German and French run longest. Battle part done too: unit-pick hint (shrinks to fit), Status tab "Skills & Class" (shrink fix: new `widgets::shrink_to` measures again, the pixel font steps), bio clear of the frame, battle forecast + heal preview pieces now shrink to their columns (forecast checked in code only: script taps in battle were unreliable). 22 Dec desktop check of camp, Shop, Army, Forge, Arena, Recruit in de/fr/ru: fixed the half-English scout report (translator now prefers a pattern whose gaps all translate), untranslated Permadeath line, shop Atk/Hit/Crit comparison, equipped item names ("* Oathblade"), arena text overflow (dialogue text now shrinks to fit), Russian gold sign (З looked like 3; now G), Russian HP (ОЗ read as 03; now HP), Russian д glyph (read as a). Battle forecast + status in battle not yet checked
  - [x] 21-22 Dec: Russian, Japanese, Chinese (Simplified), the whole game each (`assets/lang/ru|ja|zh.txt`, names in their own script). Cyrillic hand-drawn in the pixel font (+ « »); Japanese/Chinese from baked Fusion Pixel Font atlases (`assets/fonts/`, OFL), drawn at 3/4 size; CJK line breaks between characters; language list in two columns. Native-speaker check still wanted. Not in any build yet. Owner said NO Hindi (21 Dec)
- [x] Accessibility (22 Dec): Settings > Team Shapes (circle ours / diamond enemy / square ally: badge, feet marker, minimap) and Settings > Text Speed (Slow / Normal / Fast / Instant); Settings panel in two columns

## Added 28 Nov 2026 (evening)
- [x] Village visits heal 10 HP; village smiths (Ch 8+, four chapters) restore all weapons
- [x] Career record on the Status screen: kills, battles, MVP
- [x] Hold a unit for half a second to open its Status screen
- [x] Auto End Turn setting (On by default; Off waits for End Turn)
- [x] Save backups: the last 3 chapters are kept; a damaged save loads the newest backup
- [x] Status screen: character description, skill and class info, weapon rank on items
- [x] Fire and Thunder tome schools; hire skill chance 20%; phone volume buttons work

## 7. More ideas (not started)
- [x] Battle menu tidied (20 Dec, owner chose option A): only End Turn, Next Unit, Range (green light when on) and Menu on the right; Menu opens a centred 2-column panel (Objectives, Save / Load, Settings, Map, Save & Quit, Close; Range only on its own button, owner asked to drop the duplicate); zoom -/+ moved under the minimap. Checked on screen in the final battle
- [x] Danger zone toggle (existed as Menu > Range); 20 Dec: the choice is remembered between battles (`Profile.enemy_range`)
- [ ] Enemy intent markers (will attack / guarding)
- [ ] Weather: snow (Act IV) and sandstorms (Glass Sea)
- [ ] New goals: Escape to the map edge, Defend an NPC
- [ ] Deaths change later story scenes
- [ ] Recruit conversations between heroes, not only Kael
- [ ] Small random camp events
- [ ] Iron Man mode (one save, no restarts)
- [ ] Replay any chapter after finishing the game
- [ ] Haptic tick when dragging over tiles
- [ ] 3D version (owner 22 Dec: later, several months after release; 2D for now). Discussed path: keep the Rust rules (WASM if Three.js), first a one-chapter test of 2D sprites on a 3D map (tilted camera, lighting), full Blender models only if that convinces; art is the big cost

## Added 28 Nov 2026 (night)
- [x] Save / Load: 3 manual slots from camp, battle (Menu) and the title screen (Load Game)
- [x] Battle corner: End Turn + Menu (Range, Save / Load, zoom, minimap); drag a few tiles past any map edge; blurred map shown beyond the edge
- [x] Tips fade out on any touch (battle and camp)
- [x] Balance: Chapters 2-5 eased; Easy clearly easier; Hard builds up in three steps; full Easy/Normal/Hard report in docs/BALANCE_REPORT.md
- [x] Gold: early chapter rewards up (Ch 1-4), late ones down (Ch 13-23)
- [x] Exports: docs/maps_terrain (maps without units), docs/sprites (78 class sprites)

## Still open from today
- [x] Build the web version and APK with the night changes (done in later builds)
- [ ] Test Save / Load on the phone: loading a slot, Load Game on the title screen, a mid-battle save
- [x] Save times show local time (UTC on the web)
- [x] Final battle rewards (20 Dec): the 7,250 G chest is a Power Ring (usable in that battle); the side quest gives a Seraph Robe 'kept for New Game+' (shown in camp, objectives and the result screen). Test `the_final_battle_pays_in_things_you_can_use`
- [x] Title screen: the army only shows on the main menu (10 Dec)
- [x] Battle start: camera may run past the edge so corner units clear the info panels
- [ ] Watch for a crash on the very first launch after install (seen once on the emulator)
- [x] Next Unit button; Battle stats (Atk / Hit / Avo / Crit) on the Status screen
- [x] Shop weapon comparison, who-can-use, Usable only filter; convoy filter and Sort
- [x] Daily Challenge at camp (from Ch 3)
- [x] Greyed-out buttons no longer pass taps to the map; full zoom-out map can slide clear of the corner buttons

## Added 29 Nov 2026
- [x] Fallen units stay hidden after loading a mid-battle save
- [x] Shop tabs: Weapons, Items, Magic (tomes + staves)
- [x] Chapter 2 reinforcements: 2 / 3 / 3 level-1 brigands (Easy / Normal / Hard); Chapter 3 slightly harder
- [x] Village message says when a full bag sends the item to the convoy
- [x] Daily Challenge map depends on day, chapter and difficulty
- [x] Camera shows reinforcements, then returns
- [x] Arena from Chapter 3; confirm screen (fighters, stats, bet, Yes / No) and a hand-played bout on a sand arena
- [x] Objectives: side quest progress in the top-left box and a Menu > Objectives panel
- [x] Arena: three gladiators to choose from (Easy / Even / Hard), arena ranks (Bronze / Silver / Gold) with rank on the Status screen, flowers and winnings after a win; oval wooden arena with crowd
- [x] Skirmish / Daily rewards drawn from fixed percentage tables (docs/GAME_GUIDE.md)
- [x] Item stats shown when a village or chest gives an item
- [x] Daily Challenge streak (Elixir on day 3, Master Seal on day 7)
- [x] Side quest reminders; reinforcement warning with spawn markers
- [x] Load Game lists the autosave; Delete for save slots
- [x] Shop: gold star on upgrades for the selected unit
- [x] Healer record line: Heals, Kills, Battles, MVP; Status screen stats grid (no bars or growth) and two-tab right panel (Items / Skills & Class)
- [x] Hire opens at Chapter 5 (camp buttons in unlock order)
- [x] Battle Menu > Back to Title (battle saved, Continue resumes it); saves no longer show the chapter total
- [x] Level and max HP update only when the level-up popup shows
- [x] Shop buys only from the price button
- [x] Steal by chance (weapon in hand at half the chance); 1-2 enemies per battle carry loot; hurt enemies drink potions
- [x] Weapon uses lowered (iron 25, steel 20, silver 15, top tomes 12, other tomes and staves 15, Oathblade 30); old saves capped
- [x] Victory screen names the side-quest reward; village message says whose bag the item went into
- [x] 7 slayer weapons, 7 stat boosters, camp scout report
- [x] Art: Kael's hand-made sprites; Meadow grass and forest tiles

## Added 1 Dec 2026
- [x] docs/SPRITE_BRIEF.md (prompt brief for class sprites) and docs/HANDOVER.md (project handover)
- [x] Team tinting (blue cloth recoloured to red / green) and class sprite sets: Lancer, Halberdier, Fighter, Warrior, Archer; Kael (Lord) and Highlord; battle close-up uses detailed 128-px frames with a critical strike
- [x] Meadow tiles: mountain, village (2 designs + visited), fort, bridge, drifting water
- [x] Castle tiles (floor, wall + battlements, carpet, pillar, throne, gate, door, chest + opened)
- [x] Snow tiles
- [x] Autumn tiles
- [x] Marsh tiles
- [x] Ash tiles
- [x] Desert tiles: every region now has hand-made map tiles
- [x] Optional tiles: roads, village paving, fences, calmer snow, arena (floor, posts, stands, torches, crowd)
- [x] Map review (3 Dec): roads now join villages and forts with one path each (no more ladder-like parallel roads); Skirmish and Daily battles use the current chapter's region (they were always Meadow); docs map images re-exported with and without units
- [x] Roads rebuilt (3 Dec): routed around walls, water and mountains, crossing bridges and leading to castle gates; all road shapes made from the one straight piece, so they join without seams; dead-end piece added
- [x] Arena redesigned (3 Dec): larger oval floor, a stone barrier wall with a rail, torches and an entrance gate on each side, crowd only in the stands behind the wall with empty seats
- [x] Item icons: every item in the game (46) plus the gold coin, from sheets A-D
- [x] Battle effects (7 Dec): weapon hits, critical flash and five magic elements in the fight close-up; heal, level-up, defeat and arrival on the map
- [x] Interface art (7 Dec): gold-cornered windows, thin-rim buttons, tabs, list highlight, price tags, framed HP bars

## Current open tasks (as of 7 Dec 2026)

Art and assets:
- [x] Sheet I small UI icons placed (10 Dec): stat and weapon icons, rank badges, crown / "!" markers (arena medals, map cursor and dialogue arrow still optional)
- [x] Base class sprites (9 Dec): Mage, Cleric, Mercenary, Knight, Cavalier, Pegasus Knight, Thief; every base class now has hand-made sprites
- [x] Sniper sprites (9 Dec)
- [x] Playtest fixes (10 Dec): Knight and General were too small (their upright lance counted as height) and the Thief too big (crouched pose) - rescaled; generic speakers in conversations and hired units' info sheets now show their class face instead of the old drawn face; title buttons share one text size ("Normal Mode", "Permadeath ON/OFF"); shop tabs tucked behind the list window (folder style) with centred text; the title description box keeps one size for every difficulty and permadeath setting; the title army (led by Kael's own sprite) marches slowly left to right in the idle pose, then the road stays empty for 4 s before the next pass; map units keep the idle pose while moving (walk sheets kept, unused); smoother animation: walk frames steadied so the body no longer slides sideways between steps (scripts/steady-walk.py, also built into class-sprite.py), and standing units breathe smoothly (frames blend instead of snapping) with their own timing
- [x] Arena results (10 Dec): fights in an arena-hall backdrop (not the region's), the loser yields instead of dying ("I yield! The crowd is yours."), ARENA VICTORY / ARENA DEFEAT panels show the gold won or lost and an Arena Master line, "Knocked out - recovers at camp"
- [x] Map readability (10 Dec): dark outline around every unit on the map, team ring at the feet (blue ours, red enemy, green ally), terrain toned down slightly; markers are icons (crown = lord, red "!" = boss, speech bubble = can talk) instead of coloured dots; Status screen weapon ranks use the weapon icons and rank badges (Sheet I icons now in the game: sprites::ui_icon)
- [x] Stat icons on the Status screen and the level-up window (10 Dec)
- [x] Layout test pass (10 Dec; 20:9 phone, 16:9, 4:3 tablet): Army/Hire sheets no longer show growth rates (stat icons instead); Deployment cards use one text size; the title army only stands on the main menu (Settings' Back button overlapped it); the unit action menu stays above the bottom unit/terrain windows; camp info lines wrap inside their panel on 4:3 screens
- [x] Full test pass (10 Dec): all 24 chapters auto-played 5x each (118/120 won; chapters 4 and 24 each had one run reach the 40-turn limit - the AI, not a hang); one chapter played through level-up, chapter clear (S rank), story scene and the next chapter's opening; Items, Trade, Wait, enemy phase, buy/sell/hire/save/camp talk; Large Text and 16:9 / 20:9 / 4:3. Fixed: camp roster cut off with Large Text, "1 turns" / "1 wins" / "1 foes", "Bought a Iron Lance" (a/an), camp messages covering buttons and prices
- [x] One Settings panel (11 Dec): the same panel opens from the title screen, the camp ("Settings" replaces the old "Scenes" button) and the battle Menu; Music, Sound Effects, Game Speed, Fight Scenes, Enemy Fight Scenes, Large Text, Vibration, Auto End Turn; changes apply at once and are saved; the screen underneath ignores taps while it is open, and the tap that opens it is not read again (that closed it at once: a flicker); Fight Scenes is now a saved setting like the others
- [x] Disarmed enemies (11 Dec): an enemy or ally whose weapon was stolen or broke flees from the player's army (bosses hold their ground; staff-only healers unchanged); stealing the last weapon shows "<name> is unarmed!". Tests: stealing_the_only_weapon_leaves_the_enemy_unarmed, a_disarmed_enemy_runs_away
- [x] Weapon break (11 Dec): a weapon strikes no more than its uses left (a 1-use weapon never doubles; the forecast shows it); when it breaks a notice says what is equipped next ("Now using Iron Sword." / "has no weapon left and can't attack."), the next usable weapon is equipped automatically; the fight close-up keeps showing the weapon it started with
- [x] Weapon wear check (11 Dec): every strike (hit or miss) and every heal costs a use; kept after chapters, the arena and won skirmishes, and now also after a lost Skirmish / Daily (it was reset); a lost chapter retried starts fresh by design. Test: weapon_wear_is_kept_after_chapters_skirmishes_and_the_arena
- [x] Stance sheets (2 poses: idle + hit) for every extra weapon: all 10 done (10 Dec). Every class now has every weapon animated.
- [x] Extra weapon sheets for multi-weapon classes (10 of 10 done: Hero + Axe, Highlord + Lance, Cavalier + Sword, Halberdier + Sword, Warrior + Bow, General + Axe, Paladin + Sword, Paladin + Axe, Falcon Knight + Sword, Warlord + Sword: all done): see docs/PROMPTS_CLASS_SPRITES.md "Extra weapon sheets"
- [x] Hero sprites (9 Dec)
- [x] General sprites (9 Dec; drawn checkerboard removed by script)
- [x] Paladin sprites (9 Dec; drawn checkerboard removed by script)
- [x] Falcon Knight sprites (10 Dec)
- [x] Sage sprites (10 Dec)
- [x] Bishop sprites (10 Dec)
- [x] Rogue sprites (10 Dec; height 97 like the Thief: crouched idle)
- [x] Sorcerer sprites (10 Dec; sheet had one idle pose: built with --one-idle)
- [x] Warlord sprites (10 Dec; height 116, a little taller as a boss) - every class now has hand-made sprites
- [x] Fight close-up backgrounds: all 7 done (10 Dec; Meadow, Autumn, Snow, Marsh, Ash, Desert, Castle hall - the hall is used indoors and for arena bouts; saved with a 256-colour palette, 4.9 MB total). Game support ready: add `assets/backgrounds/fight_<region>.png` and its line in ui/portraits.rs BACKGROUNDS; the horizon must sit at 60% of the image height. Prompts in docs/PROMPTS_BACKGROUNDS.md
- [x] Common class faces, Sheet 1 (8 Dec): Lancer, Soldier, Fighter, Brigand, Mercenary, Archer, Thief, Knight
- [x] Common class faces, Sheet 3 (9 Dec): General, Sage, Bishop, Paladin, Falcon Knight, Rogue, Warlord, Sorcerer
- [x] Common class faces, Sheet 2 (9 Dec): Mage, Cleric, Cavalier, Pegasus Knight, Hero, Halberdier, Warrior, Sniper; all 24 classes now have a face
- [x] Arena rework (12 Dec): no boss EXP bonus in arena bouts (a win now gives about 30 EXP for the kill, like a story enemy, not 70); gladiator weapons follow the story (iron to Ch 8, steel Ch 9-16, silver from Ch 17; Inferno for mages; late archers a Longbow or a Steel Bow, half and half; promoted gladiators and New Game+ at least steel); from Ch 11 the Hard offer of an unpromoted fighter of level 12+ may be a promoted class 10 levels lower (half the time to Ch 16, always from Ch 17); offer cards show the gladiator's weapon. Easy offer gives half EXP (shown on its card); first time reaching Silver / Gold rank gives an Elixir / a Power Ring (items, else convoy, else gold), with a camp message. **Rules** button top right of the arena screen opens a rules panel (text shrinks to fit small phones). 5 new tests. Arena screen button is now just "Fight" (bets on the offer cards). In web build and APK 14 (12 Dec). docs/GAME_GUIDE.md updated; **online Game Guide not yet synced** (the Claude Docs connector was unavailable) - copy the Arena row over
- [x] Arena tidy-up (14 Dec, in web build 14 Dec 23:32, not yet in an APK): offer cards show only portrait (bigger), level, class and bet - no weapon, stats or "Half EXP" (still in the Rules); in a bout, Next Unit is replaced by **Give Up** (asks Yes / No; counts as a loss: bet lost, EXP kept, back to camp) and Save / Load is hidden; new Rules line for Give Up. docs/GAME_GUIDE.md updated; online Game Guide still to sync
- [x] Arena 1 vs 1 and 2 vs 2; Skirmish and Daily Challenge retired (15 Dec, in web build 15 Dec 23:12, not yet in an APK): 1 vs 1 opens in the camp after Ch 1, 2 vs 2 in the camp before Ch 3 (pick fighter + partner, healers allowed; you control both; lost only when both fall). 2 vs 2 bet = 3/4 of both 1 vs 1 bets (Easy 60%, Hard 160%, x rank); a win pays double plus one random village-table reward (incl. Master Seal from Ch 8) and counts toward both fighters' ranks. Skirmish/Daily buttons removed (save fields kept; a suspended old skirmish still finishes). Achievement 'Seasoned Veterans' now = 5 team-bout wins. Tests: team_bouts_open_before_chapter_3_and_take_a_healer, team_bout_is_lost_only_when_both_fall, team_win_pays_double_plus_a_bonus_and_ranks_both. GAME_GUIDE updated; online guide still to sync
- [x] Camp redesign (15 Dec, in web build 15 Dec 23:27, not yet in an APK): Begin Battle opens 'Choose your units' (Back / Auto / Clear / Start Battle), Deploy button gone; no unit figures, map size or enemy count on the chapter card, which now fits its content (gold rules under title and quest); locked facilities hidden until they open; Talks + Supports + Profiles under one Bonds menu; Save / Load and Settings as corner icons (floppy, gear). Camp tip for deploy reworded. GAME_GUIDE updated
- [x] Steal bonuses (15 Dec, in web build 15 Dec 23:38, not yet in an APK): + half the % of HP the target has lost, +3 per effective level the thief is above it (max +30, no penalty below); boss halving and caps unchanged; steal preview shows the bonuses. Test: stealing_is_easier_from_wounded_and_weaker_foes. GAME_GUIDE updated
- [x] Separate Test and Real builds (15 Dec): Cargo feature `test-build` = Test build (all facilities from the first camp, full shop stock incl. Master Seals from the Ch 5 camp, title-screen Chapter Select with a levelled army, gold and 5 Master Seals, TEST BUILD tag, own app id `com.tactics.test.emberfall` and saves). `./scripts/build-apk.sh --test` -> dist/emberfall-test.apk; web Test build in web-test/ (port 8081). Real build unchanged (Arena 1 vs 1 after Ch 1, 2 vs 2 Ch 3, Hire and Forge Ch 5). Tests pass in both modes (158). Web builds of both: 15 Dec 23:55; APK 15 Real + Test
- [x] Shop tidy-up (16 Dec, not in a build yet): Army Fund moved to the top of the right column; the Buy / Sell pair there became one 'Sell items' / 'Buy items' switch, so the only Buy (or Sell) button is the one under the list; prices shown as plain gold text with a coin (no red button look), tapping a row only selects it
- [x] Gradle Android build (16 Dec): `scripts/build-gradle.sh` builds the APK (and `--aab` for Google Play) on the Mac without Docker, via `android/` (Gradle 9.3.1, AGP 9.1.0) and `android/native` (game as libemberfall.so); Real APK test-built and run on the emulator. First step toward ads / in-app purchases (plan: Claude Doc 'Ads and in-app purchases plan')
- [x] Arena permadeath (16 Dec, in Test APK 16): with permadeath on, a fighter who falls in an arena bout is gone for good (farewell line, 'Fallen - lost forever', camp message), also a fallen 2 vs 2 partner after a win or Give Up; Kael falling there is a real Game Over (GAME OVER result, autosave deleted, Title note, manual saves kept). Face-off warns in red, Arena Master greeting and Rules updated. Permadeath off: unchanged. 160 tests
- [x] Legendary heroes Ren, Korrath, Hilde: art + stats + code done 16 Dec (extra slot, Transform, ballista, never lost; in both web builds 16 Dec, no APK yet)
- [x] Legendary heroes follow-up 16 Dec (code only, not in any build yet): title-screen shop (Test: free Buy + Reset; Real: "Coming with Google Play"), only bought heroes appear, free trial Ch 1-3, at camp (Army/Shop/Convoy/Trade/Profiles), no promotion + level cap 30, weapon +1 Mt per 4 levels, "(never breaks)" / infinity sign, tap-again to un-pick (no None)
- [x] Mock ads + purchases (20 Dec, Test builds; in web builds 20 Dec 13:41): one switch point `src/ui/ads.rs` (`request_ad` / `take_reward`, `buy` / `take_purchases`; backend Mock in every build since 20 Dec (owner: demo ads in Real too until the Play Console account; then swap to `Backend::Play`)). Rewarded spots: chapter clear (gold again), camp gift (500 + 50 x army level), arena defeat (bet back), shop (20% off next buy), legend trial (Chapters 4 to 6 only, owner's choice 20 Dec; `LEGEND_AD_CHAPTERS`). Limits kept in the save (`Campaign.ads_used`, `shop_discount`); Remove Ads (`Profile.remove_ads`) pays without the ad; store sheet for heroes + Remove Ads. Checked on screen in Test and Real builds; 180 tests
- [ ] Real ads + Billing: add `Backend::Play` in `ads.rs` (JNI to Java in `android/`: AdMob rewarded per placement, Play Billing `launchBillingFlow`, restore owned products at start-up), UMP consent, Play Console products `legend_ren`, `legend_korrath`, `legend_hilde`, `remove_ads`; needs the Play Console account
- [x] Legendary heroes: transform animation (22 Dec: code-drawn `Fx::Transform` on the map: embers gather, flash + light pillar, dragon form appears, fire shockwave; preview `EMBERFALL_TRANSFORM=<png>`)
- [x] Normal a little tougher: covered by the 18 Dec difficulty tuning (per-chapter foe tables)
- [x] Sprite cut-off fixes (review 11 Dec), done 14 Dec: whole sets regenerated in ChatGPT and installed for General, Warrior, Halberdier, Cavalier, Paladin, Pegasus Knight, Falcon Knight, Thief, Rogue, Lancer, Soldier, Knight, Mercenary and Hero (plus Archer/Sniper refresh); Brigand has its own set (src/ui/sprites.rs); Warlord, Highlord and Fighter cut fixes; weapon-swap size jumps fixed for Cavalier, Paladin, Falcon Knight, General and Hero. All without cut frames, each matching its class portrait, promoted classes drawn as the same person. Details in docs/ART_TRACKER.md. The 14 Dec art is in the web build (14 Dec 23:32), not yet in an APK
- [x] Projectile look improved in code (20 Dec; no art needed): outlined arrow with steel head, fletching and arc tilt; fire comet, crackling thunder orb, spinning wind blades, radiant light star, swirling dark orb. Preview `EMBERFALL_PROJECTILES=<png>`. Earlier note (11 Dec): the arrow and the spell bolts flying across the fight close-up are still drawn in code (a line + triangle; stacked circles) and look out of place; the impacts (assets/fx) are fine. Needed: 1 arrow image + a 3-4 frame bolt loop each for fire, thunder, wind, light and dark; prompts to add to docs/PROMPTS_ICONS_FX_UI.md
- [ ] Optional: promoted hero portraits (heroes keep their base portrait after promotion)
- [x] Final app icon (10 Dec)
- [x] Title logo (10 Dec): assets/backgrounds/logo.png on the title screen (code-drawn title kept as fallback)
- [x] Google Play feature graphic (10 Dec): store/feature_graphic_1024x500_logo.png (with logo) and store/feature_graphic_1024x500.png (without)
- [x] Google Play store screenshots (21 Dec): 8 clean + 8 captioned, plus trailer and banner, in `~/Downloads/Emberfall marketing/`
- [x] Music and sound effects (10 Dec): all 9 tracks and all 12 sound effects are produced audio; budget 5 MB for all audio): prompts in docs/PROMPTS_AUDIO.md, prepare with scripts/prepare-music.py (9 tracks + 12 sounds the game plays today, plus optional extras)

Check on screen (built, not yet seen working):
- [ ] Map effects: heal, level-up, defeat, arrival (in the game since Dec; only the phone check is left)
- [ ] Fight effects: lance, axe and arrow hits; thunder, wind, light and dark spells
- [ ] Visited villages; icy (Snow) and oasis (Desert) water (all tiles in the game; only the phone check is left)
- [x] Critical-strike animations (Kael, Highlord and each class sheet): all 40 sets have a crit sheet, used in battle (checked 22 Dec)
- [ ] Steal UI, slayer "Effective x3!" preview, booster use in battle, level-up timing

Release:
- [x] Music and sound effects: replaced with produced audio (10 Dec), 3.4 MB in total
- [x] APK rebuild (11 Dec): version code 13, 64 MB (was 129 MB): the release APK now holds only the two ARM phone builds; every build carries a full copy of the art, so the x86 emulator builds are added only by `scripts/build-apk.sh --emulator` (x86_64)
- [ ] Phone test of APK 13: none of the new art has run on a phone yet (performance, memory, load time)
- [x] Smaller APK (owner yes 22 Dec): every image now 256 colours with pngquant (`scripts/shrink-images.sh`; 696 images 22.7 -> 7.9 MB, assets/ 39 -> 23 MB; side-by-side and in-battle checks look identical). APK 21 is 45.1 MB instead of 76.7 (each of the two phone types carries its own copy of the art). Originals backed up in `~/Downloads/Emberfall assets original (before 256-colour, 22 Dec)/`. Run the script after installing new art. In web + APK 21 (22 Dec 22:22)
- [x] Confirm the image tool's licence allows commercial use; keep a note of which tool made each image (owner confirmed 22 Dec)
- [ ] Decide late-game weapon wear (Chapter 24 runs longer with the new uses: silver back to 20, or more repair villages)

