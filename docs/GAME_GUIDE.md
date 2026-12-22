# Emberfall Tactics: Game Guide

Last updated: 16 Dec 2026

## Overview

Emberfall Tactics is a retro, turn-based tactical RPG with 24 story chapters, built in Rust for Android phones and also playable in a web browser and on desktop.

| | |
| --- | --- |
| Genre | Turn-based tactics RPG, grid battles, original story |
| Platforms | Android 5.0+ (APK, 18 MB), web browser, Mac / Windows / Linux |
| Length | 24 chapters in 4 acts, plus optional arena bouts (1 vs 1 and 2 vs 2) |
| Characters | 23 heroes, 2 allied leaders, 19 bosses, hireable mercenaries |
| Art | Hand-made pixel art: hero and villain portraits, a common face per class for generic units, sprites for every base class and most promoted ones (Kael, Highlord, Hero, Halberdier, Warrior, Sniper, General, Paladin), with separate animations for each weapon a class can use, in team colours (blue, red, green), women of the story drawn with female versions of their class (Lancer, Halberdier, Archer, Sniper, Mage, Sage, Bishop, Hero, Mercenary, Paladin; Clerics and fliers are female already), and about one generic soldier in three of those classes drawn as a woman with her own class face (each soldier keeps the same look all battle and after loading), map tiles for all six regions and castles, item icons, battle effects and the interface; still drawn in code: the other promoted classes, the fight backgrounds and the music |

Every chapter follows the same loop: a **story scene**, then **camp** (prepare the army), then the **battle**, then a short ending scene. Progress saves automatically before each battle and at the start of every turn.

## Story

For 300 years the **Dawn Flame** kept the kingdom of Emberfall safe. When it goes out, the young heir **Kael** leads a small army from his border march against two enemies: King Morvaine's Ashen Legion, and the ancient winter king Vaelith that the Flame was holding back.

- **Act I, The Burning March (Ch 1-6).** The Ashen Legion invades. Kael defends villages, frees prisoners and gathers allies, but his home, Ashford Keep, burns.
- **Act II, The Frost Border (Ch 7-12).** In the mountains, the monk Aldous learns the Flame was a seal, not a symbol. The exiled Dawnhold militia joins; the army breaks the Ashen Wall and holds the Burning Bridge.
- **Act III, The Ashen Throne (Ch 13-18).** Kael retakes the capital, crosses the Glass Sea desert with the nomad Sand Riders and defeats Morvaine. Twist: Morvaine put out the Flame himself, and unsealed something worse. Snow falls on the desert; Morvaine's knight Leofric changes sides.
- **Act IV, The Pale Sovereign (Ch 19-24).** Vaelith wakes. Kael recovers the Ember Heart from a frozen vault, crosses the sea, frees the fallen knight Ysolde, defeats Vaelith and relights the Dawn Flame.

The ending gives every survivor an epilogue line; who lives, who falls and which bonds form depend on how you play. Fallen heroes (permadeath) no longer speak in later scenes.

| Ch | Title | Map | Goal | Joins / notes |
| --- | --- | --- | --- | --- |
| 1 | The Ashford Crossing | Small | Defeat Varga | Hand-made map |
| 2 | Ember Woods | Small | Rout | Holt joins; talk to Dain |
| 3 | Hollowmere Must Stand | Small | Survive 6 turns | Sera, Garrett join; green militia |
| 4 | Saltmarsh Keep | Small | Seize | Pip joins; talk to Ilse |
| 5 | The Drowned Road | Medium | Defeat Oskar | Fog; Wren joins |
| 6 | Ashford Burns | Medium | Survive 6 turns | Green Ashford Guard; end of Act I |
| 7 | Ironpeak Pass | Small | Defeat Thorne | Maeve, Skye join |
| 8 | The Frozen Vigil | Medium | Seize | Aldous joins |
| 9 | Dawnhold's Banner | Medium | Defeat Draven | Captain Marta and militia (green) |
| 10 | The Ashen Wall | Large | Rout | Bram joins |
| 11 | Harvest of Crows | Medium | Rout | Autumn orchards |
| 12 | The Burning Bridge | Large | Survive 7 turns | Talk to Corvin; end of Act II |
| 13 | Siege of Dawnhold | Extra Large | Defeat Kreth | Talk to Rhea |
| 14 | The Glass Sea | Large | Defeat Sandmaw | Khadra and Sand Riders (green) |
| 15 | Oasis of Knives | Medium | Seize | Talk to Nadira |
| 16 | The Ashen Gate | Large | Defeat Malek | |
| 17 | Throne of Ash | Medium | Defeat Morvaine | The twist |
| 18 | Cinder Exodus | Large | Survive 7 turns | Leofric joins; end of Act III |
| 19 | The Frostmarch | Large | Survive 8 turns | Fog; Toma joins |
| 20 | Vault of Embers | Medium | Seize | Talk to Seren |
| 21 | The Shattered Coast | Extra Large | Rout | Fog |
| 22 | The Last Lighthouse | Medium | Defeat Sken | Talk to Halvard; Ashen Knights (green) |
| 23 | The Hollow Bastion | Large | Defeat Ysolde | |
| 24 | Heart of Winter | Extra Large | Defeat Vaelith | Final battle |

Map sizes: Small 16x12, Medium 22x15, Large 28x18, Extra Large 34x22 tiles. Each chapter also has a side quest (visit every village, win within N turns, or lose no one) with a reward.

## Characters

23 heroes can join Kael: 5 start with him, 11 join during the story and 7 are recruited by having Kael **Talk** to them while they fight on the enemy side. 9 of them have a personal skill.

**Spotting a Talk recruit:** the enemy unit has a small **green square** on its corner, and its info panel shows "(Talk?)" after the class. Each of these chapters also opens with a hint ("Kael can talk to ..."). Move Kael next to it and pick **Talk**; it joins on the spot. Don't defeat it first, or it is lost for that playthrough.

| Name | Class | Joins | How | Skill |
| --- | --- | --- | --- | --- |
| Kael | Lord (leader) | 1 | Start | Charisma: allies within 2 tiles +10 Hit, +5 Avoid |
| Brenna | Lancer | 1 | Start | |
| Tamsin | Archer | 1 | Start | Steady Aim: +15 Hit |
| Orrin | Mage | 1 | Start | |
| Liese | Cleric | 1 | Start | Mercy: staves heal +5 HP |
| Holt | Fighter (axe) | 2 | Joins | |
| Dain | Mercenary (sword) | 2 | Talk | |
| Sera | Knight | 3 | Joins | Bulwark: takes 3 less damage |
| Garrett | Cavalier (horse) | 3 | Joins | |
| Pip | Thief | 4 | Joins | Lucky: +10 Avoid, foes -10 Crit |
| Ilse | Mage | 4 | Talk | |
| Wren | Cleric | 5 | Joins | |
| Maeve | Lancer | 7 | Joins | |
| Skye | Pegasus Knight (flies) | 7 | Joins | Swift: +15 Avoid |
| Aldous | Bishop | 8 | Joins | |
| Bram | General | 10 | Joins | |
| Corvin | Sniper | 12 | Talk | Deadeye: +15 Crit |
| Rhea | Hero | 13 | Talk | Duelist: +10 Hit, +2 Might |
| Nadira | Falcon Knight (flies) | 15 | Talk | |
| Leofric | Paladin (horse) | 18 | Joins | |
| Toma | Warrior (axe) | 19 | Joins | Berserk: +4 Might below half HP |
| Seren | Sage | 20 | Talk | |
| Halvard | Warrior (axe) | 22 | Talk | |

**Allied leaders** (green, computer-controlled, never join the army): Captain Marta of the Dawnhold militia (Ch 9, 12) and Khadra, chief of the Sand Riders (Ch 14, 15). Allied troops also fight in Ch 3, 6, 18 and 22.

**Villains:** one boss per chapter except the survive chapters: Varga, Grell, Hask, Oskar, Thorne, Vorn, Draven, Vex, Corva, Kreth, Sandmaw, Ushar, Malek, **Morvaine** (the Ashen King), Grimhal, Captain Hrolf, Sken, Ysolde and **Vaelith** (the Pale Sovereign, final boss).

**Mercenaries:** from Chapter 5 the Hire tab offers 3 per camp, scaled to the army's level, for 1,750 gold and up. About 1 in 5 (20%) have a skill (Steady Aim, Bulwark, Lucky, Swift, Berserk or Deadeye) and cost 600 more.

### Skills

A skill is a permanent passive bonus that always works; nobody can learn a second one. There are 9 skills of 3 types.

| Skill | Type | Effect | Who has it |
| --- | --- | --- | --- |
| Charisma | Support | Allies within 2 tiles get +10 Hit and +5 Avoid | Kael |
| Mercy | Support | Staves heal 5 more HP | Liese |
| Steady Aim | Attack | +15 Hit | Tamsin; mercenaries |
| Deadeye | Attack | +15 Crit | Corvin; mercenaries |
| Duelist | Attack | +10 Hit and +2 Might | Rhea |
| Berserk | Attack | +4 Might while below half HP | Toma; mercenaries |
| Bulwark | Defence | Takes 3 less damage from every attack | Sera; mercenaries |
| Lucky | Defence | +10 Avoid; enemies get -10 Crit against this unit | Pip; mercenaries |
| Swift | Defence | +15 Avoid | Skye; mercenaries |

The other 14 heroes have no skill. A hired mercenary has a 20% chance of rolling one of the six mercenary skills (+600 gold). Skills show in the unit's Status and Profile screens.

### Legendary heroes (paid)

Three optional heroes who are not part of the story, sold on the title screen's **Legendary Heroes** screen (one card per hero: portrait, class, weapon, skill, Lv 1 stats, Buy). A bought hero can join any chapter from Chapter 1 on in an **extra deploy slot**: pick one of the heroes you own on the **Legendary hero (extra slot)** row of Choose your units (tap a hero to bring them, tap again to leave them out). **Chapters 1-3 are a free trial:** all three heroes appear on that row marked **(Trial)**. From Chapter 4 only bought heroes appear, and the camp shows a one-time note saying the trial has ended. In **Chapters 4 to 6**, where ads are available, each hero not owned also appears as **Name (Watch ad)**: watching one ad brings that hero for this chapter only (one per chapter). From Chapter 7 on, only bought heroes show. Until Google Play purchases are connected, both builds use a demo store: **Buy** (and **Remove Ads**) opens a **Demo purchase** sheet and nothing is charged; the Test build also has **Reset purchases**.

### Rewarded ads (optional)

Ads are never forced and never play during a battle. Where they are offered, the player chooses to watch one for a reward:

| Where | Reward | Limit |
| --- | --- | --- |
| Chapter clear | The chapter's gold again (battle gold + chapter reward; not the side quest) | Once per chapter |
| Camp (under the chapter card) | 500 G + 50 per army level | Once per camp |
| Arena defeat | The bet back | Once per camp |
| Shop | 20% off the next purchase | Once per camp |
| Choose your units (Chapters 4 to 6 only) | A legendary hero not owned, for this chapter | Once per chapter |

Closing an ad early gives nothing. **Remove Ads** (a purchase) gives these rewards at once without an ad. Until Google Play ads are connected, both builds play a stand-in **ADVERT (DEMO)** screen for 5 seconds.

| Hero | Class | Weapon | Skill |
| --- | --- | --- | --- |
| Ren Ashpalm | Monk | Gauntlets: Mt 4, Hit 90, Crt 10, Rng 1 | Flowing Strikes: no weapon triangle; strikes twice when 2+ Spd faster (others need 4) |
| Korrath Emberscale | Shapeshifter | Dragon Heart: claws Mt 6, Hit 85, Rng 1 | Dragonblood: **Transform** command, once per battle, uses his action (an effect plays on his tile: embers gather, a flash and pillar of light, he becomes the dragon, a fire shockwave). For 3 turns: +5 Str, +6 Def, +3 Res and fire breath (Mt 9, Hit 80, Rng 1-2) |
| Hilde Gearwright | Siege Engineer | Ballista: Mt 9, Hit 75, Rng 3-6 | Bombard: double damage to Knights and Generals. Moves OR fires each turn; never shoots twice; can't counter at range 1-2 |

Rules: they are a little stronger than story units (Lv 1 stats Ren 22/7/8/10/6/5/5, Korrath 25/8/6/6/5/7/4, Hilde 22/8/9/4/6/6/3; HP/Str/Skl/Spd/Lck/Def/Res). They join at one level below the army's average and catch up the same way if they fall behind. They **never promote**; instead they level up to **30** (everyone else stops at 20 per class). At camp they appear after the army, tagged **Legend**, in Army & Items, Shop, Convoy, Trade and Profiles: buy them Vulneraries, Elixirs and stat boosters, give or store items. Their own weapon **grows with them: +1 Mt every 4 levels** (Lv 28: +7, e.g. Gauntlets Mt 11 before rank bonus) and shows **(never breaks)** (an infinity sign on the Status screen) and can't be discarded, stored, sold or traded; they can't use other weapons. They are **never lost**: with permadeath on they retreat and return. They have no story lines.

**Classes:** 13 base classes (Lord, Mercenary, Lancer, Soldier, Fighter, Brigand, Knight, Archer, Mage, Cleric, Cavalier, Pegasus Knight, Thief) and 11 promoted ones. At level 10 a Master Seal promotes a unit, e.g. Lord to Highlord, Archer to Sniper, Cleric to Bishop.

### Status screen

Tap any unit (yours, green or enemy), then tap its info panel, or hold the unit for half a second, to open its Status screen. At camp, **Bonds > Profiles** opens the same screen.

| Panel | Shows |
| --- | --- |
| Left | Portrait, name, class, level, EXP, HP and Move; for your units, a career record: kills, battles and MVP (healers: heals, kills, battles and MVP); arena medal |
| Middle | Six stats in two columns (Str/Mag, Skl, Spd and Lck, Def, Res; capped stats in gold); battle numbers with the equipped weapon (Atk, Hit, Avo, Crit; healers show Heal and Avo); a 2-4 line description of the character |
| Right | Two tabs. **Items**: five fixed slots (empty ones say so; equipped marked *, each weapon's required rank, uses left) and Weapon Ranks. **Skills & Class**: Skill (if any), Class abilities, Bonds. The tab is remembered while paging units |

Class lines by class:

| Class | Special lines |
| --- | --- |
| Lord (Kael) | Leader: Talks and Seizes. If Kael falls, the battle is lost. |
| Fighter, Brigand, Warrior, Warlord | Climbs mountains easily. |
| Knight, General | High Defence, weak to magic. |
| Archer | Can't counter adjacent foes. |
| Cleric, Bishop, Sage | Heals allies with staves. |
| Cavalier, Paladin | Mounted: can Rescue. Slow in forests, no mountains. |
| Pegasus Knight, Falcon Knight | Flies over water and mountains. Can Rescue. Weak to bows. |
| Thief, Rogue | Steals items (chance shown first; even the weapon in hand, at half the chance). Opens doors and chests. |

**MVP of the battle** (shown on the chapter-clear screen and counted in the record) goes to the unit with the most points: 3 per enemy defeated, 5 more for the boss, 1 per 10 HP healed, 2 more per save (healing an ally below a third of their HP), 2 per Rescue. Item descriptions in the shop and menus include the rank too, e.g. "Lance (Rank E) Mt 6 Hit 65".

## Limits

The army holds up to 50 characters and 100 items in the convoy; 8 to 14 of them fight in each battle.

| Limit | Value | Notes |
| --- | --- | --- |
| Characters in the army | 50 | 23 heroes + hired mercenaries |
| Characters per battle | 8 / 10 / 12 / 14 | Small / Medium / Large / Extra Large map |
| Items per character | 5 | Weapons, staves, potions, keys and seals all count |
| Convoy (shared storage) | 100 | Full bags send purchases and rewards here |
| Total item storage | up to 350 | 50 x 5 in bags + 100 in the convoy |
| Level cap | 20 | Per class; promotion resets to level 1 |
| Promotion | Level 10+ | Needs a Master Seal |
| Stat caps | HP 60, others 30 | |
| Weapon ranks | E, D, C, B, A, S | Silver weapons need rank C |
| Forge | +5 per weapon | Each level +1 Might, +5 Hit, +3 Crit |
| Support bonds | C, B, A | 3, 8 and 14 points; bonus within 3 tiles |
| Weapon uses | Per weapon (e.g. Iron Sword 25) | A weapon breaks at 0 |

### Who fights (Deploy)

At camp, **Begin Battle** first opens **Choose your units**, a card grid: tap a character to add or remove them, up to the chapter's limit. **Auto** picks the strongest; **Clear** keeps only required units. **Back** returns to camp; **Start Battle** begins the chapter. The choice is saved for the next chapter.

Required units (gold frame, can't be removed):

- **Kael** in every chapter: if he falls, the battle is lost.
- Anyone who **joins** in that chapter.
- Anyone who **speaks** in that chapter's opening or ending scene, so the story makes sense.

No chapter requires more than 5, so there is always room to choose.

A legendary hero (see Characters) takes an **extra** slot on a free tile next to the start tiles, on top of the chapter's limit.

### When space runs out

1. A full bag sends a purchase or battle reward to the convoy.
2. If the convoy is full too, the reward is sold for half its price.
3. Items can be moved at camp with **Convoy** (store / take) and **Trade** (character to character); in battle, Trade with an adjacent ally doesn't use up the turn.

## Items and weapons

The game has 32 items: 27 weapons and staves (4 of them enemy or story only) and 5 tools. Better tiers reach the shop as the story goes on.

**Weapon triangle:** Sword beats Axe, Axe beats Lance, Lance beats Sword. The winner gets +1 damage and +15 Hit; the loser the opposite. Bows do triple might against fliers.

### Weapon types

| Type | What it is | Used by |
| --- | --- | --- |
| Sword | Accurate and light, with modest might. Beats axes, loses to lances. | Lord, Mercenary, Thief, Cavalier; Highlord, Hero, Halberdier, Paladin, Falcon Knight, Rogue |
| Lance | Balanced reach and power; Javelin throws 1-2 tiles. Beats swords, loses to axes. | Lancer, Soldier, Knight, Cavalier, Pegasus Knight; Highlord, Halberdier, General, Paladin, Falcon Knight |
| Axe | Heaviest hits but the least accurate; Hand Axe throws 1-2 tiles. Beats lances, loses to swords. | Fighter, Brigand; Hero, Warrior, General, Paladin |
| Bow | Attacks only from 2 tiles away (Longbow 2-3), so it can't counter up close. Triple might against fliers. | Archer; Sniper, Warrior |
| Tome (magic) | Spells hit 1-2 tiles and target Resistance instead of Defence; outside the triangle. Two schools: Fire and Thunder (see Tome schools). | Mage; Sage, Bishop |
| Staff | Heals an adjacent ally instead of attacking; healing grows with Magic. | Cleric; Bishop, Sage |

### Classes and their weapons

There are 26 classes: 13 base classes, 11 promoted classes and 2 boss-only classes. Promotion at level 10 (Master Seal) adds a weapon type and more movement.

**Base classes (13)**

| # | Class | Weapons | Move | Type | Promotes to |
| --- | --- | --- | --- | --- | --- |
| 1 | Lord | Sword | 5 | Foot (leader) | Highlord |
| 2 | Mercenary | Sword | 5 | Foot | Hero |
| 3 | Lancer | Lance | 5 | Foot | Halberdier |
| 4 | Soldier | Lance | 5 | Foot | Halberdier |
| 5 | Fighter | Axe | 5 | Foot, climbs mountains | Warrior |
| 6 | Brigand | Axe | 5 | Foot, climbs mountains | Warrior |
| 7 | Knight | Lance | 4 | Heavy armour | General |
| 8 | Archer | Bow | 5 | Foot | Sniper |
| 9 | Mage | Tome (fire, thunder) | 5 | Foot | Sage |
| 10 | Cleric | Staff (heals) | 5 | Foot | Bishop |
| 11 | Cavalier | Sword, Lance | 7 | Horse | Paladin |
| 12 | Pegasus Knight | Lance | 7 | Flying horse | Falcon Knight |
| 13 | Thief | Sword | 6 | Foot (steals, opens locks) | Rogue |

**Promoted classes (11)**

| # | Class | Weapons | Move | Type | From |
| --- | --- | --- | --- | --- | --- |
| 14 | Highlord | Sword, Lance | 6 | Foot (leader) | Lord |
| 15 | Hero | Sword, Axe | 6 | Foot | Mercenary |
| 16 | Halberdier | Lance, Sword | 6 | Foot | Lancer, Soldier |
| 17 | Warrior | Axe, Bow | 6 | Foot, climbs mountains | Fighter, Brigand |
| 18 | General | Lance, Axe | 5 | Heavy armour | Knight |
| 19 | Sniper | Bow | 6 | Foot | Archer |
| 20 | Sage | Tome, Staff | 6 | Foot | Mage |
| 21 | Bishop | Staff, Tome | 6 | Foot | Cleric |
| 22 | Paladin | Sword, Lance, Axe | 8 | Horse | Cavalier |
| 23 | Falcon Knight | Lance, Sword | 8 | Flying horse | Pegasus Knight |
| 24 | Rogue | Sword | 7 | Foot (steals, opens locks) | Thief |

**Boss-only classes (2)**

| # | Class | Weapons | Move | Used by |
| --- | --- | --- | --- | --- |
| 25 | Warlord | Axe, Sword | 6 | Boss chiefs (e.g. Varga, Thorne) |
| 26 | Sorcerer | Dark tome | 5 | Morvaine, Vaelith |

### Tome schools

All tomes use the same Tome rank and range 1-2; each school plays differently.

| School | Style | Tomes (Might / Hit / Crit) | In shop from |
| --- | --- | --- | --- |
| Fire | Balanced all-rounder | Ember 5/90/0, Blaze 8/80/5, Inferno 13/70/10 | Ch 1 / 3 / 14 |
| Thunder | Lower hit, frequent critical hits | Spark 4/80/15, Thunderbolt 7/70/25, Stormcall 11/65/35 | Ch 3 / 8 / 14 |

Inferno and Stormcall need Tome rank C. Ilse starts with Spark; desert sages and Corva also cast thunder. Enemy-only Dark tomes: Gloom and Umbra.

### Item list


| Item | Type | Might | Hit | Crit | Range | Uses | Price (G) | In shop from |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Iron Sword | Sword | 5 | 90 | 0 | 1 | 25 | 460 | Ch 1 |
| Steel Sword | Sword | 8 | 75 | 0 | 1 | 20 | 600 | Ch 3 |
| Silver Sword | Sword (rank C) | 13 | 80 | 0 | 1 | 15 | 1,500 | Ch 8 |
| Keen Sword | Sword (rank C) | 4 | 80 | 25 | 1 | 15 | 1,300 | Ch 14 |
| Oathblade | Sword, Kael only | 6 | 95 | 10 | 1 | 30 | not sold | Story |
| Iron Lance | Lance | 7 | 80 | 0 | 1 | 25 | 360 | Ch 1 |
| Javelin | Lance | 6 | 65 | 0 | 1-2 | 15 | 400 | Ch 1 |
| Steel Lance | Lance | 10 | 70 | 0 | 1 | 20 | 480 | Ch 3 |
| Silver Lance | Lance (rank C) | 14 | 75 | 0 | 1 | 15 | 1,200 | Ch 8 |
| Iron Axe | Axe | 8 | 75 | 0 | 1 | 25 | 270 | Ch 1 |
| Hand Axe | Axe | 7 | 60 | 0 | 1-2 | 15 | 300 | Ch 1 |
| Steel Axe | Axe | 11 | 65 | 0 | 1 | 20 | 360 | Ch 3 |
| Silver Axe | Axe (rank C) | 15 | 70 | 0 | 1 | 15 | 1,000 | Ch 8 |
| Short Bow | Bow | 6 | 85 | 0 | 2 | 25 | 400 | Ch 1 |
| Steel Bow | Bow | 9 | 75 | 0 | 2 | 20 | 560 | Ch 3 |
| Longbow | Bow (rank C) | 7 | 65 | 0 | 2-3 | 15 | 900 | Ch 8 |
| Ember | Tome | 5 | 90 | 0 | 1-2 | 15 | 500 | Ch 1 |
| Blaze | Tome | 8 | 80 | 5 | 1-2 | 15 | 800 | Ch 3 |
| Inferno | Tome (rank C) | 13 | 70 | 10 | 1-2 | 12 | 1,800 | Ch 14 |
| Spark | Thunder tome | 4 | 80 | 15 | 1-2 | 15 | 500 | Ch 3 |
| Thunderbolt | Thunder tome | 7 | 70 | 25 | 1-2 | 15 | 850 | Ch 8 |
| Stormcall | Thunder tome (rank C) | 11 | 65 | 35 | 1-2 | 12 | 1,800 | Ch 14 |
| Mend Staff | Staff | heals 10 + Mag | | | 1 | 15 | 600 | Ch 1 |
| Renew Staff | Staff (rank C) | heals 20 + Mag | | | 1 | 15 | 1,200 | Ch 8 |
| Vulnerary | Potion | heals 10 HP | | | | 3 | 300 | Ch 1 |
| Elixir | Potion | full heal | | | | 1 | 900 | Ch 3 |
| Door Key | Key | opens a door | | | | 1 | 300 | Ch 3 |
| Chest Key | Key | opens a chest | | | | 1 | 400 | Ch 3 |
| Master Seal | Promotion | level 10+ | | | | 1 | 10,000 | Ch 16 (after clearing Ch 15) |

**Slayer weapons** deal triple Might against one kind of foe (the battle preview shows "Effective x3!"). Carry one as a second weapon for the chapters that need it. From Chapter 9, a few enemies carry one too.

| Weapon | Type | Might | Hit | Crit | Range | Uses | Rank | Price (G) | x3 Might against | In shop from |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Armorslayer | Sword | 8 | 80 | 0 | 1 | 18 | D | 1,200 | Knight, General | Ch 4 |
| Hammer | Axe | 10 | 55 | 0 | 1 | 18 | D | 1,000 | Knight, General | Ch 4 |
| Horseslayer | Lance | 7 | 70 | 0 | 1 | 16 | D | 1,300 | Cavalier, Paladin | Ch 8 |
| Gale | Wind tome | 6 | 85 | 10 | 1-2 | 15 | D | 1,200 | Fliers | Ch 10 |
| Wing Spear | Lance | 9 | 75 | 0 | 1 | 15 | C | 1,800 | Cavalry and fliers | Ch 12 |
| Wyvern Bow | Bow | 8 | 70 | 0 | 2 | 15 | C | 1,600 | Fliers (x4) | Ch 12 |
| Lumen | Light tome | 6 | 85 | 5 | 1-2 | 15 | C | 1,400 | Sorcerers and dark magic | Ch 16 |

**Stat boosters** (one use, permanent, up to the stat's cap; use from Items in battle, which ends the unit's turn, or from Army & Items at camp):

| Item | Effect | Price (G) | In shop from |
| --- | --- | --- | --- |
| Seraph Robe | +5 max HP | 2,500 | Ch 6 |
| Goddess Icon | +2 Luck | 2,500 | Ch 6 |
| Power Ring | +2 Str / Mag | 3,500 | Ch 9 |
| Secret Book | +2 Skill | 3,000 | Ch 9 |
| Speedwing | +2 Speed | 3,500 | Ch 9 |
| Dragonshield | +2 Defence | 3,000 | Ch 9 |
| Talisman | +2 Resistance | 3,000 | Ch 9 |

**Scout report:** the camp briefing names what the next battle is heavy in (3+ armoured knights, cavalry, fliers or dark mages, or a boss of that kind) and which shop weapon answers it, e.g. "Scouts report the enemy commander is an armoured knight. The shop's Armorslayer or Hammer would help."

Enemy-only weapons: Cleaver (axe), Gloom and Umbra (dark tomes).

### Random rewards (2 vs 2 arena wins)

A 2 vs 2 arena win gives one random reward from the village table below (story villages and chests stay fixed). An item with no room goes to gold. The chest table was used by the old Skirmish and Daily Challenge, retired on 15 Dec.

| Village reward | Ch 1-7 | Ch 8-13 | Ch 14-24 |
| --- | --- | --- | --- |
| Gold (300 + 50 x army level, plus 0-250) | 40% | 35% | 30% |
| Vulnerary | 25% | 15% | 10% |
| Elixir | 5% | 10% | 10% |
| Door Key or Chest Key | 5% | 5% | 5% |
| Village smith (repairs weapons) | 5% | 5% | 5% |
| A weapon (list below) | 20% | 25% | 30% |
| Master Seal | 0% | 5% | 10% |

| Chest reward | Ch 1-7 | Ch 8-13 | Ch 14-24 |
| --- | --- | --- | --- |
| Gold | 20% | 15% | 10% |
| Vulnerary | 10% | 5% | 5% |
| Elixir | 10% | 10% | 10% |
| Door Key or Chest Key | 5% | 5% | 5% |
| A weapon (list below) | 55% | 55% | 55% |
| Master Seal | 0% | 10% | 15% |

| Chapters | Weapons (equal chance each) |
| --- | --- |
| 1-7 | Steel Sword, Steel Lance, Steel Axe, Steel Bow, Blaze, Javelin, Hand Axe (about 14% each) |
| 8-13 | Silver Sword, Silver Lance, Silver Axe, Longbow, Blaze, Thunderbolt, Renew Staff (about 14% each) |
| 14-24 | Silver Sword, Silver Lance, Silver Axe, Keen Sword, Longbow, Inferno, Stormcall, Renew Staff (12.5% each) |

### Where to find Master Seals

The shop sells Master Seals for 10,000 G once Chapter 15 is cleared (they sell back for 5,000 G). The main story also holds 16. Side-quest seals go to the convoy.

| Chapter | Where |
| --- | --- |
| 4 Saltmarsh Keep | Village; side quest (win within 7 turns) |
| 8 The Frozen Vigil | Village |
| 9 Dawnhold's Banner | Village; side quest (visit every village) |
| 11 Harvest of Crows | Village |
| 12 The Burning Bridge | Side quest (visit every village) |
| 13 Siege of Dawnhold | Village |
| 14 The Glass Sea | Side quest (win within 11 turns) |
| 15 Oasis of Knives | Chest |
| 16 The Ashen Gate | Village |
| 19 The Frostmarch | Village; side quest (visit every village) |
| 20 Vault of Embers | Chest |
| 21 The Shattered Coast | Village |

Each village gives its reward once, to the first of your units to visit it. A Thief opens chests without a key.

**Selling:** half the shop price, scaled by uses left (e.g. a new Iron Sword sells for 230 G, a Master Seal for 5,000 G). Rewards that don't fit anywhere are sold the same way. Story weapons can't be sold. **Forge** (from Ch 5): up to +5, cost = half the price (at least 300) + 250 per level.

**Gold** comes from clearing chapters (1,800 G for Chapter 1 up to 5,000 G late in the game), villages, chests, side quests and arena bets.

## Battle rules

Battles are turn-based on a square grid: you move every unit, then green allies act, then the enemy.

**Turn order:** Player Phase, Ally Phase (when green allies are present), Enemy Phase. Each unit moves once and takes one action: Attack, Heal, Talk, Steal, Rescue / Drop, Seize, Unlock, Open, Visit, Items, Trade, Status or Wait.

**Winning and losing:** each chapter's goal is Defeat the boss, Rout (defeat every enemy), Seize the throne, or Survive N turns. If Kael falls, the battle is lost.

### Combat

- **Damage** = Strength (or Magic) + weapon Might + triangle bonus - foe's Defence (or Resistance) - terrain defence.
- **Hit chance** = weapon Hit + 2 x Skill + Luck / 2 + triangle + 2 per weapon rank, minus foe's Avoid (2 x Speed + Luck + terrain).
- **Double attack** when 4 or more Speed faster than the foe.
- **Critical hit** = 3x damage. Crit chance = weapon Crit + Skill / 2 - foe's Luck.
- The foe counter-attacks if its weapon reaches. The **forecast** shows HP after, damage, hit and crit before you commit.
- Weapon ranks A and S add +1 and +2 Might.

### Terrain

| Terrain | Defence | Avoid | Heals / turn | Move cost (foot / horse) |
| --- | --- | --- | --- | --- |
| Plains, Bridge, Floor | 0 | 0 | | 1 / 1 |
| Village | 0 | +10 | | 1 / 1 (visit: a reward and 10 HP) |
| Forest | +1 | +20 | | 2 / 3 |
| Mountain | +2 | +30 | | 3 / impassable (axe users 2) |
| Fort | +2 | +20 | 20% | 2 / 2 |
| Throne | +3 | +30 | 20% | 1 / 1 |
| Gate | +3 | +20 | 10% | 1 / 1 |
| Water, Wall, Door | | | | impassable (fliers cross water) |

Fliers move 1 per tile anywhere except walls and doors, ignore terrain bonuses, and take triple damage from bows.

### Special rules

- **Green allies:** computer-controlled, fight the enemy, never join the army; your units can walk through them.
- **Fog of war** (Ch 5, 19, 21): you see only near your units; thieves and fliers see further.
- **Thieves** open doors and chests without keys, and can **Steal** from an adjacent enemy who carries something. Pick the item (spare items first, or the weapon in hand) and see the chance before confirming. Chance = 40 + Skill + 4 per point of Speed over the target (minus when slower), **+ half the % of HP the target has lost** (half HP +25, 20% HP +40), **+3 per effective level the thief is above the target** (up to +30; no penalty when lower), then halved against bosses, 10-95%; the weapon in hand is half that (5-60%). The steal preview lists the bonuses (for example "+25 wounded, +9 level"). Wound a foe first, then steal. Success or failure, the thief waits. A full bag sends the loot to the convoy.
- **Enemy kits:** every boss carries 2-3 weapons (its main weapon, a throwing weapon or second weapon type) and a healing item (a Vulnerary up to Chapter 10, then an Elixir), and switches to whichever weapon suits each fight. When a boss falls, its unused healing item is left behind and goes to the convoy (a message says so). On Normal and Hard, from Chapter 4 some ordinary troops carry a second weapon (their class's other weapon type, a Hand Axe or Javelin, or another tome) and some a Vulnerary: about 1 in 5 and 1 in 8 in Chapters 4-9, 1 in 4 and 1 in 6 in Chapters 10-16, 1 in 3 and 1 in 5 from Chapter 17 (a little more on Hard), and from Chapter 10 about 1 in 10 are veterans with both. Weapons follow the story: iron, then steel from Chapter 9, silver from Chapter 17. On Easy only bosses carry the fuller kit. These extra items are not loot: only a thief can take them.
- **Enemy loot:** 1-2 random ordinary enemies per battle carry an item (most often a Vulnerary; also Door / Chest Keys, and from later chapters Elixirs and the odd Master Seal). An enemy below 40% HP drinks its Vulnerary or Elixir instead of attacking, unless it can finish someone off.
- **Rescue:** a mounted or flying unit carries an adjacent foot ally (-15 Hit and Avoid while carrying) and Drops them on a free tile.
- **Supports:** pairs that fight side by side build C, B and A bonds: bonus Hit, Avoid and Crit within 3 tiles.
- **Villages:** visiting heals 10 HP and gives a reward; a village smith (four chapters) restores the visitor's weapons to full uses.
- **Side quests:** each chapter has one, with a reward. The final battle's reward (a Seraph Robe) arrives after the war is won, so it waits in the convoy for New Game+; that battle's chests hold items, not gold, since gold could no longer be spent. The top-left box shows its progress, and **Menu > Objectives** lists the main goal, side quest and S-rank pace with progress.
- **Reinforcements:** at the start of your turn, "Reinforcements arrive this enemy phase!" and red markers show where they will appear; when they come, the camera shows them, then returns.
- **Side quest reminders:** a notice two turns and one turn before a turn-limit quest runs out, and when enemies get close to a village you still need to visit.
- **Village and chest finds** show the item's stats in the message.
- **Ranks:** each win is rated S, A, B, C or D on turns and losses; your best rank per chapter is kept.
- **Last words:** a hero who falls says a farewell (permadeath) or a retreat line (no permadeath).

## Camp and progression

Between chapters the army rests at camp: units heal fully, and new facilities open as the story goes on.

**Camp screen:** on the left, a chapter card that fits its content: chapter and title, goal, side quest, the scouting hint, best rank, how many units deploy, gold, permadeath and difficulty (no map size or enemy count, and no unit figures). On the right, **Begin Battle** (full width), then the facilities two per row: Shop, Army & Items, Convoy, **Bonds**, and Arena, Hire and Forge once they open (a facility stays hidden until then and first shows as "New!"; an odd button out takes a full-width row). **Bonds** opens a small menu with Talks, Supports and Profiles (it reads "Bonds (N new)" when talks or support conversations are waiting). **Save / Load** (floppy disk) and **Settings** (gear) are the two small icons in the top-right corner.

| Facility | Opens at | What it does |
| --- | --- | --- |
| Choose your units | Ch 1 | Opens from Begin Battle: pick who fights (see Limits), then Start Battle |
| Army & Items | Ch 1 | Equip, trade, use Master Seals, reorder |
| Shop | Ch 1 | Army Fund (gold) at the top right, then one **Sell items / Buy items** switch; prices are plain gold text (grey when you can't afford them); tap a row to choose it, then the **Buy** (or **Sell**) button under the list. Tabs for Weapons, Items and Magic (tomes and staves); shows how a weapon changes Atk, Hit and Crit for the chosen unit, marks upgrades with a gold star, shows who can use it, and has a Usable only filter |
| Convoy | Ch 1 | Shared storage, 100 items; Usable only filter and Sort by type |
| Supports | Ch 1 | Read bond conversations as they unlock (under Bonds) |
| Talks | Ch 2 | 12 short camp conversations; each strengthens that pair's bond (under Bonds) |
| Profiles | Ch 1 | Stats, growth rates, weapon ranks, skill and bonds of every unit (under Bonds) |
| Arena | After Ch 1 (2 vs 2 from Ch 3) | Two modes. **1 vs 1** opens in the camp after Chapter 1. **2 vs 2** opens in the camp before Chapter 3: pick a fighter (who needs a weapon), tap **2 vs 2**, then pick a partner (any unit, healers too); each offer card shows two gladiators, one matched to each of you. You control both; the bout is won when both gladiators yield and lost only when both of yours do (the first to fall just leaves the floor). 2 vs 2 bet: three quarters of the two fighters' 1 vs 1 bets added together (Easy 60%, Hard 160%, scaled by the fighter's rank). A 2 vs 2 win pays double the bet back plus one random reward (village table under Random rewards: gold, Vulnerary, Elixir, key, weapon repair for both, a weapon, or from Chapter 8 a Master Seal), and counts as a win toward both fighters' ranks and prizes. The face-off shows all four fighters. 1 vs 1: pick a fighter, then one of three gladiators: Easy (2 levels weaker, 60% bet), Even, or Hard (2 levels stronger, 160% bet). Each card shows only the gladiator's portrait, level, class and bet (weapon and stats are seen when the fighters face each other). Gladiators match the fighter: promoted fighters face promoted gladiators (Hero, Warrior, Halberdier, Sage, Sniper). From Chapter 11 the Hard gladiator of an unpromoted fighter (level 12+) may be promoted too: half the time up to Chapter 16, always from Chapter 17; he is 10 levels lower, so just as strong. Gladiator weapons get better with the story: iron up to Chapter 8, steel in Chapters 9-16, silver from Chapter 17 (Inferno for mages; archers a Longbow or a Steel Bow); promoted gladiators and New Game+ start at steel. EXP as in battle (about 10 per round with a hit, about 30 for the win); the gladiator gives no boss bonus. The Easy offer gives half EXP (listed in the Rules). Arena ranks: Bronze (0-2 wins), Silver (3-5: +2 levels, 1.5x bets), Gold (6+: +4 levels, 2x bets), shown on the Status screen. Reaching a rank gives a one-time prize: an Elixir at Silver, a Power Ring at Gold (into the fighter's items, else the convoy; if both are full, its price in gold); a message in camp says what was won. A **Rules** button (top right of the arena screen) lists all of this. The arena screen's **1 vs 1** and **2 vs 2** buttons show no amount; the bets appear on the three offer cards. See the fighters face each other and choose Yes or No; then play the 1-on-1 bout yourself (no Next Unit or Save / Load during a bout; **Give Up** in their place asks Yes / No, then counts as a loss: the bet is lost, the fighter keeps any EXP earned and you return to camp; fighters still standing are safe, but with permadeath on a partner who already fell stays lost) on an oval wooden arena floor with posts for cover, ringed by tiered stands, torches and a cheering crowd. Win: double the bet back. Lose: the bet is lost. **Permadeath off:** a fighter is never killed; the loser yields and comes back at full HP. **Permadeath on:** a fighter of yours who falls in the arena is gone for good, exactly as in battle (a farewell line, "Fallen - lost forever" on the result, then a camp message); in 2 vs 2 this holds even when the partner wins the bout. If **Kael** falls in the arena with permadeath on, it is a real **Game Over**: the result reads GAME OVER, the button goes to the Title, the autosave is deleted (no Continue) and the Title shows a red note; manual Save / Load slots can still be loaded. The face-off warns in red who is at stake, the Arena Master's greeting changes, and the Rules list this. Gladiators always yield, never die. After a win the crowd throws flowers |
| Forge | Ch 5 | Upgrade a weapon up to +5 |
| Hire | Ch 5 | 3 mercenaries per camp |

**Units deployed per chapter:** the map's own start tiles, raised on the biggest battles: Chapter 8 deploys 11, Chapter 9 12 (Normal and Hard), Chapter 17 12, Chapter 19 15 (Normal and Hard), Chapter 20 12, Chapter 21 16, Chapter 22 12, Chapter 23 13 and the final battle 16. A legendary hero always joins in their own extra slot on top of these.

### Difficulty and permadeath

- **Easy:** clearly weaker enemies (75% HP, weaker hits; from Chapter 11 70% HP and weaker still), and a few chapters field fewer foes. **Normal:** the intended challenge; from Chapter 6 extra troops join the enemy (copies of that chapter's regular soldiers, 2 levels lower, guarding or charging), enemies gain levels as the story goes on, and from Chapter 11 they are a little tougher. **Hard:** tougher, deadlier enemies building up in three steps (Chapters 1-3, 4-6, then 7 on), with more extra troops at full level and higher enemy levels. Some chapters bring more or fewer foes than others, so every chapter feels about as hard as its difficulty promises. Aim: a careful player wins about 9-10 of 10 battles on Easy, 7-8 on Normal and 5-6 on Hard without losing more than three units. **New Game+** plays one step harder (Hard New Game+ has the highest enemy levels). Full numbers: docs/BALANCE_REPORT.md.
- **Permadeath on:** a fallen hero is gone for good, and their later story lines are skipped. This includes the **arena**: a fighter who falls in a bout is lost, and Kael falling there ends the campaign (Game Over). **Off:** they retreat and return next chapter.

### New Game+

After the final chapter, New Game+ unlocks on the title screen.

- **Carries over:** the whole army (levels, classes, ranks, skills), gold, items, convoy, bonds and hired mercenaries.
- **Harder:** every enemy is 3 levels higher with extra stats; it stacks each cycle (NG+2 = +6). The campaign also plays one difficulty step up (more extra troops, higher enemy levels).
- **Early chapters rise to meet you:** up to Chapter 14 the regular enemies return promoted (a Soldier becomes a Halberdier, a Brigand a Warrior), many levels higher and drilled with extra stats, and the boss gains levels too, so even Chapter 1 is a real fight for a finished army. The final battle gets a smaller boost.
- **Balanced per chapter:** each difficulty has its own New Game+ table of foes added or left out, aiming at the same win rates as a first playthrough.
- **Open from Chapter 1:** Arena (both modes), Forge and Hire.

### Endings and achievements

The ending shows an epilogue line for every surviving hero, mentioning their A-rank bond partner. There are 16 achievements, viewable from the title screen.

## Settings, saving and platforms

The game saves on its own, and on Android it resumes a battle exactly where you left it. The Settings panel shows its options in two columns with Close at the bottom.

| Setting | Options |
| --- | --- |
| Language | Tap it to open a list: English, Español, Português (Brazil), Français, Deutsch, Italiano, Русский (Russian), 日本語 (Japanese), 简体中文 (Simplified Chinese), each in its own language, in two columns, the current one framed in gold. Picking one switches at once and is remembered. The whole game is translated: menus, battle, story, camp talks, supports, endings and class / item / skill names (in the Latin-alphabet languages character and place names stay as they are; Russian, Japanese and Chinese write them in their own script) |
| Music / Sound Effects | On, Off |
| Game Speed | Normal, Fast (about 1.8x) |
| Text Speed | Slow, Normal, Fast, Instant (how fast story and battle text types out; a tap still shows the whole line at once) |
| Enemy Fight Scenes | On, Off (skip close-ups on the enemy's turn) |
| Large Text | On, Off (about 18% bigger) |
| Vibration | On, Off (Android: buzzes on hits, crits, level-ups) |
| Auto End Turn | On (the turn ends once every unit has acted), Off (wait for End Turn) |
| Confirm Move | Off (default: a tap on a blue tile moves the unit), On (the first tap marks the tile, shows the path in gold dots and "Tap the marked tile again to move."; a second tap on it moves) |
| Team Shapes | Off (default), On (colour-blind help: each team also gets a shape, a circle for your army, a diamond for enemies, a square for allies, as a small badge beside each unit, at its feet and on the minimap) |
| Battle Scenes | On, Off (at camp) |

- **Save / Load:** three manual save slots, from the **Save / Load** icon (floppy disk, top right) at camp (which also has Quit to Title), from **Menu > Save / Load** in battle, and **Load Game** on the title screen. A mid-battle save keeps the exact turn. Each slot shows the chapter number and name (never how many chapters there are), camp or battle turn, and when it was saved (local time); tap a used slot twice to overwrite it or load it. Load also lists the automatic save (**Auto**, read-only), and each used slot has a **Delete** button (tap twice).
- **Undo:** after one of your units finishes acting, an **Undo (N left)** button appears under Range / Menu. It puts the battle back to just before that unit's action (where it stood, HP, items, enemies hit). Up to **3 undos per battle**, only for the last action and only during your own turn (it is gone once the enemy phase starts, so with Auto End Turn on the last unit's action can't be undone). The dice are put back too: the same attack after an undo gives the same result, so it fixes mis-taps but can't re-roll a miss. Not in Arena bouts.
- **Action menu:** the command list beside a unit (Attack, Items, Wait...) has taller rows for easier tapping; a very long list shrinks to fit the screen.
- **Battle buttons:** End Turn, **Next Unit** (jumps to the next unit still to act; **Give Up** in an Arena bout), **Range** and **Menu** sit top right. Range shades every tile an enemy can reach (a green light on the button while it is on; your choice is remembered for later battles). Menu opens a panel in the middle of the screen with Objectives, Save / Load (not in Arena bouts), Settings, Map On/Off and **Save & Quit** (asks Yes / No; the battle is saved so Continue resumes that turn; not in Arena bouts); Close or a tap outside shuts it. Zoom **- / +** sits under the minimap (top left). During the enemy phase a **Pause** button sits top right: it freezes the enemy's turn and offers Resume or Settings (to save and quit, wait for your own turn); tapping the map instead fast-forwards the enemy phase. Drag the map a few tiles past any edge to uncover tiles under the buttons (a dimmed, blurred map shows beyond the edge).
- **Autosave:** before every battle and at the start of every player turn. The last 3 chapters are kept as backups; a damaged save loads the newest one. If the phone closes the app, **Continue (in battle)** on the title screen resumes that turn.
- **Tips:** the Chapter 1 tutorial and camp tips each show once, ever.
- **Start-up:** a loading screen (the title painting and logo, a gold progress bar and "Loading..." in the chosen language) shows while the music and sounds load.
- **Battery:** on the phone and desktop, after 2 seconds without a touch while nothing moves on screen, the game draws 30 frames a second instead of 60; a touch or any movement brings 60 back at once.
- **Android:** 18 MB APK, Android 5.0 or newer, installed by sideloading (not on Google Play yet). The phone's volume buttons set the game's music and sound volume.
- **Web:** runs in a browser; saves don't persist there.
- **Desktop:** Mac, Windows and Linux builds from the same code.
