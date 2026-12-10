# Prompts: music and sound effects

Written 10 Dec 2026. Today every sound in the game is a simple chiptune synthesised in
code (`src/ui/audio.rs`). This document lists every track and sound the game plays, with
a ready-to-paste prompt for each, so they can be replaced with produced audio.

## How to make them

| What | Suggested tool | Notes |
|---|---|---|
| Music | An AI music generator (e.g. Suno, Udio) | Use **instrumental** mode. Check the plan allows **commercial use** before releasing (see Licence below). |
| Sound effects | An AI sound-effect generator (e.g. ElevenLabs Sound Effects) or **jsfxr / sfxr** (free, retro bleeps you own outright) | Short, dry (no long echo), start instantly. |

**Style for the whole game:** 16-bit era fantasy RPG, like a SNES tactics game. Warm
orchestral sounds played by a retro sound chip: strings, brass, flute, harp, timpani,
light chiptune lead. Heroic, hopeful, a little melancholy.

**Start every music prompt with this line:**
```
Instrumental only, no vocals. 16-bit SNES-era fantasy tactics RPG soundtrack: retro
sound-chip orchestra (strings, brass, flute, harp, timpani, soft chiptune lead), warm
and clear, seamless loop with no fade-in or fade-out.
```

## File format (for adding to the game)

- **Music:** send WAV or MP3 (the game can't play MP3; it is converted). Ask for about
  **60 seconds** that **loop seamlessly**. Prepare with
  `python3 scripts/prepare-music.py <file> <track>`: trims silence, smooths the loop,
  evens the volume and writes `assets/music/<track>.ogg` (mono, 32 kHz, about 48 kbps),
  then add it to `MUSIC_FILES` in `ui/audio.rs`.
- **Jingles** (victory, defeat, level up): OGG or WAV, 3-8 seconds, **do not loop**.
- **Sound effects:** WAV (16-bit, 44.1 kHz, mono), 0.1-1.5 seconds, no silence at the
  start. Name: `assets/sfx/<name>.wav`.
- **Size budget: 5 MB for all audio.** At about 48 kbps a minute of music is about
  0.36 MB, so 9 one-minute tracks are about 3.3 MB, plus about 0.2 MB of effects.

Tell Claude when files are ready: `audio.rs` will load the files and keep the
synthesised sound for anything still missing.

---

## Part 1: Music (9 tracks the game already plays)

| # | Track (file name) | When it plays |
|---|---|---|
| 1 | `title` | Title screen and the ending |
| 2 | `story` | Story scenes, the camp between chapters, and after a defeat |
| 3 | `player` | Your turn on the map (Meadow, Autumn, Marsh regions) |
| 4 | `enemy` | The enemy's turn |
| 5 | `boss` | Fighting a boss |
| 6 | `victory` | Chapter clear (jingle, then short loop) |
| 7 | `sands` | Your turn in the Desert |
| 8 | `frost` | Your turn in the Snow |
| 9 | `cinders` | Your turn in the Ash region |

**1. Title theme** (`title`)
```
[start line]
Title theme: a noble, sweeping main theme for a young hero who carries his fallen
father's oath. Slow build from a solo flute and harp to full brass and strings, then
back down. Hopeful but bittersweet, the feeling of a long journey ahead. Key of D major
with a touch of minor. About 80 BPM. Length 1:00.
```

**2. Story and camp** (`story`)
```
[start line]
Story and camp theme: calm and reflective, a campfire at night between battles. Soft
harp arpeggios, warm strings, a gentle woodwind melody; quiet enough to read dialogue
over. Gentle and a little sad. Key of A minor turning to C major. About 70 BPM.
Length 1:00.
```

**3. Player phase** (`player`)
```
[start line]
Player phase map theme: confident and adventurous, planning the next move. Marching
snare, bright strings and a heroic brass melody, steady and upbeat but not frantic;
it plays for long stretches, so it must not get tiring. Key of G major. About 110 BPM.
Length 1:00.
```

**4. Enemy phase** (`enemy`)
```
[start line]
Enemy phase theme: tense and threatening, the enemy army advancing. Low strings
ostinato, pounding timpani, stabbing brass, a dark minor melody. Same speed as a march.
Key of E minor. About 120 BPM. Length 1:00.
```

**5. Boss battle** (`boss`)
```
[start line]
Boss battle theme: intense and dramatic, facing a powerful enemy commander. Driving
strings, heavy timpani and brass, a fierce chiptune lead, a choir-like synth pad. Urgent
but heroic, the player can win. Key of C minor. About 140 BPM. Length 1:00.
```

**6. Victory fanfare** (`victory`)
```
[start line]
Victory fanfare: a short triumphant brass fanfare (about 6 seconds) when a chapter is
won, then a calm, proud loop under the results screen. Key of C major. About 100 BPM.
Length 0:45 including the loop.
```

**7. Desert region** (`sands`)
```
[start line]
Desert region map theme: sun-baked dunes and sandstone mesas. Exotic scale (Phrygian
dominant), hand drums, plucked oud-like strings, a reedy woodwind melody over
steady strings. Adventurous and hot. About 105 BPM. Length 1:00.
```

**8. Snow region** (`frost`)
```
[start line]
Snow region map theme: frozen mountains and pine forests. Glassy celesta and bells,
cold airy strings, a lonely flute melody, soft snare. Quiet determination in the cold.
Key of D minor. About 95 BPM. Length 1:00.
```

**9. Ash region** (`cinders`)
```
[start line]
Volcanic Ash region map theme: a burning wasteland near the final battles. Low brass,
distorted chiptune bass, war drums, a grim minor melody with rising tension. Dark and
heavy but still heroic underneath. Key of F minor. About 115 BPM. Length 1:00.
```

### Recommended extras (new tracks, small code change to use them)

| # | Track | When it would play |
|---|---|---|
| 10 | `defeat` | Battle lost (today the story theme plays) |
| 11 | `arena` | Arena bouts |
| 12 | `final_boss` | The last chapter's boss |
| 13 | `ending` | The ending and credits |

**10. Defeat** (`defeat`)
```
[start line]
Defeat jingle: a short, sorrowful phrase (about 8 seconds) when the hero falls: slow
strings and a falling solo horn, ending on an unresolved chord. Does not loop. Key of
A minor. About 60 BPM.
```

**11. Arena** (`arena`)
```
[start line]
Arena theme: a lively crowd-pleasing duel in a tavern arena. Bouncy rhythm, hand claps,
brass hits, a cheeky fiddle melody, energetic and fun rather than deadly. Key of F
major. About 130 BPM. Length 1:00.
```

**12. Final boss** (`final_boss`)
```
[start line]
Final boss theme: the last battle against the Pale Sovereign, an ancient icy tyrant.
Epic and desperate: pipe organ, full choir-like synth, thundering timpani, fast strings,
the hero's title-theme melody returning in brass at the climax. Key of B minor. About
150 BPM. Length 1:00.
```

**13. Ending** (`ending`)
```
[start line]
Ending and credits theme: peace restored, the flame relit. Begins softly with harp and
flute playing the title melody slowly, grows to a full, warm orchestral finale, then a
quiet last chord. Key of D major. About 75 BPM. Length 1:30, may end (no loop).
```

---

## Part 2: Sound effects (12 the game already plays)

Start every sound-effect prompt with: **"Retro 16-bit fantasy RPG sound effect, short,
clean, no reverb tail:"**

| # | Sound (file name) | When it plays | Prompt |
|---|---|---|---|
| 1 | `select` | Tapping a button or menu item | `a soft, bright UI click blip, pleasant, 0.1 seconds` |
| 2 | `back` | Cancel / back | `a lower, softer UI blip going down in pitch, 0.1 seconds` |
| 3 | `hit` | A normal hit in battle | `a solid sword impact on armour, punchy thud with a short metallic ring, 0.3 seconds` |
| 4 | `crit` | A critical hit | `a powerful heavy slash with a sharp crack and a bright shimmer, impactful, 0.6 seconds` |
| 5 | `miss` | An attack misses | `a quick whoosh of a blade cutting the air, 0.25 seconds` |
| 6 | `heal` | Healing with a staff or vulnerary | `a gentle rising sparkle chime, warm and magical, 0.8 seconds` |
| 7 | `level_up` | Level up and promotion | `a cheerful rising arpeggio fanfare with a sparkle at the end, 1.2 seconds` |
| 8 | `death` | A unit falls | `a low falling tone with a soft thud, sad but not gory, 0.8 seconds` |
| 9 | `chest` | Opening a chest, buying, getting gold | `a treasure chest creak followed by a bright coin-and-sparkle jingle, 0.9 seconds` |
| 10 | `door` | Unlocking a door | `a heavy wooden door unlocking with a metal clunk and creak, 0.7 seconds` |
| 11 | `steal` | A thief steals an item | `a quick sly swipe whoosh with a small coin jingle, 0.4 seconds` |
| 12 | `achievement` | An achievement unlocks | `a short bright victory chime, three rising notes with sparkle, 1 second` |

### Recommended extra sounds (small code change to use them)

| # | Sound | When | Prompt |
|---|---|---|---|
| 13 | `cursor` | Moving the map cursor / selecting a unit | `a tiny soft tick, very subtle, 0.05 seconds` |
| 14 | `step` | A unit moving on the map | `soft footsteps on grass, two quick steps, 0.3 seconds` |
| 15 | `hoof` | A mounted or flying unit moving | `two quick horse hoof clops, 0.3 seconds` |
| 16 | `magic_fire` | Fire tome | `a whooshing burst of fire, 0.5 seconds` |
| 17 | `magic_thunder` | Thunder tome | `a sharp electric crackle and zap, 0.5 seconds` |
| 18 | `magic_wind` | Wind tome | `a fast swirling gust of wind, 0.5 seconds` |
| 19 | `magic_light` | Light / holy magic | `a bright angelic shimmer with a soft bell, 0.6 seconds` |
| 20 | `magic_dark` | Dark magic | `a deep ominous rumble with a hollow whoosh, 0.6 seconds` |
| 21 | `arrow` | Bow attack | `a bowstring twang and an arrow whistle, 0.4 seconds` |
| 22 | `break` | A weapon breaks | `a metal blade snapping with a clatter, 0.5 seconds` |
| 23 | `phase` | "Player Phase" / "Enemy Phase" banner | `a short war-horn blast, 1 second` |
| 24 | `promote` | Promotion with a Master Seal | `a rising choir-like shimmer into a bright fanfare hit, 1.5 seconds` |
| 25 | `crowd` | Arena crowd cheering (win) | `a short crowd cheer and applause in a tavern, 1.5 seconds` |

---

## Licence

Before the game is sold, confirm each generated track and sound may be used
commercially: keep a copy of the tool's licence or plan terms, and the date each file
was made, in `docs/LICENCES.md`. jsfxr / sfxr sounds and audio you pay a composer for
with a written licence are the safest options.

## Status

| Part | Status |
|---|---|
| Music, 9 current tracks | All 9 done (10 Dec): title (91 s, 0.6 MB); player phase (loop 0:24.1-1:25.2 of "Player_Phase_Map_Theme_G_Major.wav", 61 s, 0.4 MB); enemy phase (loop 0:01.0-0:49.0 of "Enemy_Phase_Theme_E_Minor.wav", 48 s = 24 bars, 0.3 MB); boss (loop 0:08.5-0:56.5 of "Boss_Battle_Theme_C_Minor_140BPM.wav", 48 s = 28 bars, skips the quiet second half); story/camp (loop 0:00-0:54.85 of "Campfire_Between_Battles_A_Minor_C_Major_70BPM.wav", 16 bars); victory (fanfare 0:00-0:04.8 plays once from victory_intro.ogg, then loop 0:04.8-0:38.4 with a 0.5 s blend); desert (loop 0:00-0:40.2 of "Desert_Region_Map_Theme_Phrygian_Dominant_105BPM.wav", loudness evened: the source keeps getting louder for 3 minutes and clips at the end); ash (loop 0:03.7-0:53.8 of "Volcanic_Ash_Region_Map_Theme_F_Minor_115BPM.wav", 24 bars); snow (loop 0:39.9-1:20.4 of "Snow_Region_Map_Theme_D_Minor_95BPM.wav", 16 bars, loudness evened) |
| Music, 4 extras | Optional |
| Sound effects, 12 current | All 12 done (10 Dec; select and back set quieter, they play on every tap). Prepare with `python3 scripts/prepare-sfx.py <file> <name>`, then add to SFX_FILES in ui/audio.rs |
| Sound effects, 13 extras | Optional |
| Game support for audio files | To do when the first files arrive |
