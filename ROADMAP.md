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
- [x] Personal skills: 9 heroes + 35% of hired mercenaries (Charisma, Steady Aim, Bulwark, Lucky, Swift, Berserk, Deadeye, Duelist, Mercy)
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

## Release
- [ ] Rebuild APK and play-test on the Android emulator (waiting on the Android toolchain download)
