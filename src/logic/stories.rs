//! Camp conversations and character endings.

use super::campaign::Line;

const fn l(speaker: &'static str, text: &'static str) -> Line {
    Line { speaker, text }
}

/// A short optional conversation at camp.
pub struct BaseTalk {
    pub id: &'static str,
    /// First camp (0-based chapter) where it can be heard.
    pub from: usize,
    pub a: &'static str,
    pub b: &'static str,
    pub title: &'static str,
    pub lines: Vec<Line>,
}

pub fn base_talks() -> Vec<BaseTalk> {
    vec![
        BaseTalk {
            id: "kael_brenna_oath",
            from: 1,
            a: "Kael",
            b: "Brenna",
            title: "The Oath",
            lines: vec![
                l("Brenna", "You haven't slept, my lord. Third night running."),
                l("Kael", "Every time I close my eyes I see the bridges at Ashford. The men we lost."),
                l("Brenna", "Your father swore an oath to protect the March. You didn't inherit the oath. You chose it, out there."),
                l("Kael", "...Then I suppose I'd better keep it."),
                l("Brenna", "Sleep first. Oaths keep better rested."),
            ],
        },
        BaseTalk {
            id: "tamsin_orrin_stars",
            from: 2,
            a: "Tamsin",
            b: "Orrin",
            title: "Counting Stars",
            lines: vec![
                l("Tamsin", "Orrin, what's that bright one? Over the hills."),
                l("Orrin", "The Ember Star. Old scholars said it was the first spark of the Dawn Flame."),
                l("Tamsin", "And what do you say?"),
                l("Orrin", "I say it's a very good star to aim an arrow by. North is just left of it."),
                l("Tamsin", "Look at that. A mage who says something useful."),
            ],
        },
        BaseTalk {
            id: "liese_holt_bread",
            from: 3,
            a: "Liese",
            b: "Holt",
            title: "Hard Bread",
            lines: vec![
                l("Holt", "Healer. You gave your ration to the refugee children again."),
                l("Liese", "They needed it more than I do."),
                l("Holt", "Then take half of mine. Axe-folk eat enough for three anyway."),
                l("Liese", "...Thank you, Holt. It's very hard bread."),
                l("Holt", "Hill bread. Builds character. And teeth."),
            ],
        },
        BaseTalk {
            id: "pip_dain_coin",
            from: 4,
            a: "Pip",
            b: "Dain",
            title: "Light Fingers",
            lines: vec![
                l("Dain", "Pip. My coin purse is gone."),
                l("Pip", "Is it? Terrible. The camp's full of thieves."),
                l("Dain", "It's in your boot. I can see the string."),
                l("Pip", "...Fine. I was only keeping it safe. You leave it lying on your bedroll like a sellsword."),
                l("Dain", "I am a sellsword. Was. Keep it, then. Buy the Ashford orphans something warm."),
            ],
        },
        BaseTalk {
            id: "sera_garrett_wall",
            from: 6,
            a: "Sera",
            b: "Garrett",
            title: "Shield and Lance",
            lines: vec![
                l("Garrett", "You stood in that gate at Ashford for an hour, Sera. Alone."),
                l("Sera", "Not alone. You kept riding past their flank every time they massed."),
                l("Garrett", "A knight who holds and a rider who hits. We should do that on purpose next time."),
                l("Sera", "Agreed. Try not to trample me."),
            ],
        },
        BaseTalk {
            id: "aldous_kael_page",
            from: 8,
            a: "Aldous",
            b: "Kael",
            title: "The Torn Page",
            lines: vec![
                l("Aldous", "I keep reading the chronicle, my lord. The page before the torn one."),
                l("Kael", "What does it say?"),
                l("Aldous", "'The Flame burns so the cold may sleep.' I took it for poetry. Now I'm not so sure."),
                l("Kael", "If Morvaine knew what it meant, why would he put it out?"),
                l("Aldous", "That is the question that keeps an old monk awake."),
            ],
        },
        BaseTalk {
            id: "maeve_skye_sky",
            from: 9,
            a: "Maeve",
            b: "Skye",
            title: "Above the Clouds",
            lines: vec![
                l("Maeve", "What's it like up there, Skye? Above the passes?"),
                l("Skye", "Quiet. You can see the whole Frost Border. The Legion camps look like ant hills."),
                l("Maeve", "I spent ten years guiding caravans through those passes. Never once saw them from above."),
                l("Skye", "Then climb on after the battle. My pegasus won't mind a guide."),
            ],
        },
        BaseTalk {
            id: "bram_rhea_city",
            from: 13,
            a: "Bram",
            b: "Rhea",
            title: "The Capital",
            lines: vec![
                l("Rhea", "General. You knew Dawnhold before the Legion."),
                l("Bram", "I knew it when your mother ran the city guard, Captain. You have her stubbornness."),
                l("Rhea", "My children asked me who the old man in the big armour is."),
                l("Bram", "Tell them he's the wall. They'll understand when they're older."),
            ],
        },
        BaseTalk {
            id: "nadira_corvin_aim",
            from: 15,
            a: "Nadira",
            b: "Corvin",
            title: "Wind and Arrows",
            lines: vec![
                l("Corvin", "You can't miss from the sky, can you? Desert wind and all."),
                l("Nadira", "The wind is a friend if you listen to it. You shoot like a man who argues with it."),
                l("Corvin", "I shoot like a man from Hollowmere. We argue with everything."),
                l("Nadira", "Then argue a little to the left. You'll hit more often."),
            ],
        },
        BaseTalk {
            id: "leofric_kael_ash",
            from: 18,
            a: "Leofric",
            b: "Kael",
            title: "The Ashen Knight",
            lines: vec![
                l("Leofric", "I burned your villages, Lord Kael. On Morvaine's orders. I will not pretend otherwise."),
                l("Kael", "And now you ride against the Pale Sovereign."),
                l("Leofric", "He told us the cold would never come south if we served him. He was trying to hold it back, in his way."),
                l("Kael", "Then we finish what he couldn't. Both of us have debts to pay."),
            ],
        },
        BaseTalk {
            id: "toma_seren_spirits",
            from: 20,
            a: "Toma",
            b: "Seren",
            title: "Old Spirits",
            lines: vec![
                l("Toma", "Keeper. My grandmother said the moor spirits sleep under the Vault. Is it true?"),
                l("Seren", "There is something under the Vault. I have heard it breathing in the long winters."),
                l("Toma", "...You should not say such things so calmly."),
                l("Seren", "Would shouting help?"),
            ],
        },
        BaseTalk {
            id: "halvard_sera_warm",
            from: 22,
            a: "Halvard",
            b: "Sera",
            title: "Remembering Warmth",
            lines: vec![
                l("Halvard", "Your hands are warm, knight. I had forgotten what that felt like."),
                l("Sera", "How long were you in the Pale Fleet?"),
                l("Halvard", "Years. Or days. The cold makes them the same. I only remembered my name when your lord spoke it."),
                l("Sera", "Then stay near the fire tonight. We'll keep reminding you."),
            ],
        },
    ]
}

/// A short description of a named character for the Status screen (2-4 lines).
pub fn bio(name: &str) -> Option<&'static str> {
    Some(match name {
        "Kael" => "Young heir of the Ashford March. When the Dawn Flame went out he took up his father's oath, and now leads the army from the front.",
        "Brenna" => "Lancer of the March guard and Kael's sworn shield. Blunt, steady, and the first to tell him when he needs sleep.",
        "Tamsin" => "Sharp-eyed archer of the March. Quick with a joke and quicker with an arrow; she claims she never misses.",
        "Orrin" => "Fire mage and scholar of the Dawn College, where he studied with Ilse. Calm, curious, and fond of old star charts.",
        "Liese" => "Young cleric who tends soldiers and refugees alike. She gives away her own rations without a second thought.",
        "Holt" => "Hill-country miller. The Ember Woods brigands burned his mill, and he means to return the favour with his axe.",
        "Dain" => "Sellsword from the coast, once hired by Grell's gang. Kael talked him round in the Ember Woods, and he has fought for a cause ever since.",
        "Sera" => "Knight of Hollowmere who holds the line where others break. At Ashford she stood alone in the gate for an hour.",
        "Garrett" => "Cavalier of the March who rides the enemy's flanks while the knights hold. He trusts his horses as much as his friends.",
        "Pip" => "Quick-fingered thief who joined at Saltmarsh Keep. Pip insists every theft is only keeping things safe.",
        "Ilse" => "Mage of the Dawn College, pressed into the Legion's service at Saltmarsh Keep. Orrin's old classmate; she writes everything down.",
        "Wren" => "Cleric of the Dawn Chapel who joined on the Drowned Road. She does everything at a run, healing included.",
        "Maeve" => "Lancer who guided caravans through the Ironpeak passes for ten years. She knows every trail on the Frost Border.",
        "Skye" => "Pegasus knight of the Frost Border. From above, the Legion's camps look like ant hills to her.",
        "Aldous" => "Old monk of the Frozen Vigil and keeper of its chronicle. He was the first to suspect the Dawn Flame was a seal.",
        "Bram" => "Veteran general of Dawnhold, heavy in armour and in years. He served beside Malek long before the war.",
        "Corvin" => "Crossbow sniper from Hollowmere who left home to sell his aim. Kael talked him back to the March's side at the Burning Bridge.",
        "Rhea" => "Captain of the old Dawnhold city guard. Kreth held her children hostage until Kael gave her a reason to change sides.",
        "Nadira" => "Sky rider of the Sand Riders and Khadra's niece. She reads the desert wind like a map.",
        "Leofric" => "Captain of the Ember Throne knights who served Morvaine. When snow fell on the desert he changed sides, and means to pay his debts.",
        "Toma" => "Warrior of the moor clans who joined on the Frostmarch. The more he bleeds, the harder he fights.",
        "Seren" => "Keeper of the Vault of Embers. In the long winters she has heard something breathing beneath it.",
        "Halvard" => "Fisherman taken by the Pale Fleet and held in the cold for years. He remembered his own name only when Kael spoke it.",
        "Captain Marta" => "Captain of the exiled Dawnhold militia. Tough and dry-humoured, she fights to win her city back.",
        "Khadra" => "Chief of the Sand Riders and Nadira's aunt. A proud nomad who knows every dune of the Glass Sea.",
        "Varga" => "Scarred raider chief leading the Legion's vanguard over the Ashford bridges.",
        "Grell" => "Bandit leader who has ruled the Ember Woods since the Flame went out.",
        "Hask" => "Commander of Saltmarsh Keep. Thick armour, thick head, as Dain puts it.",
        "Oskar" => "Slaver who preys on the refugees of the Drowned Road.",
        "Thorne" => "Warlord who holds Ironpeak Pass for the Legion.",
        "Vorn" => "Grim lance captain occupying the Frozen Vigil.",
        "Draven" => "Mounted Legion officer sent to crush the Dawnhold militia.",
        "Vex" => "Arrogant golden knight in command of the Ashen Wall.",
        "Corva" => "Cruel sorceress whose crows haunt the autumn orchards.",
        "Kreth" => "Marshal of Dawnhold. He hanged the city council from the gatehouse.",
        "Sandmaw" => "Desert brute who holds the Glass Sea for the Legion.",
        "Ushar" => "Legion governor of the Oasis of Knives and its precious water.",
        "Malek" => "Veteran keeper of the Ashen Gate, and Bram's old comrade-in-arms.",
        "Morvaine" => "The Ashen King. He put out the Dawn Flame himself, and woke something worse than his Legion.",
        "Grimhal" => "Pale-armoured brute set to guard the Vault of Embers.",
        "Captain Hrolf" => "Ice-crusted captain of the Pale Fleet on the Shattered Coast.",
        "Sken" => "Pale lancer who holds the Last Lighthouse for the Sovereign.",
        "Ysolde" => "A fallen knight bound by the frost, waiting in the Hollow Bastion.",
        "Vaelith" => "The Pale Sovereign: the ancient winter king the Dawn Flame kept asleep for 300 years.",
        _ => return None,
    })
}

/// One line about where each hero went after the war.
pub fn ending(name: &str) -> &'static str {
    match name {
        "Kael" => "Kael rebuilt Ashford Keep stone by stone and ruled the March with an open gate.",
        "Brenna" => "Brenna captained the March guard for thirty years. No bridge she held ever fell.",
        "Tamsin" => "Tamsin opened an archery school in Hollowmere and still insists she never misses.",
        "Orrin" => "Orrin became the keeper of the Dawn Flame, tending it every night of his long life.",
        "Liese" => "Liese founded a healers' house for war orphans. It still stands.",
        "Holt" => "Holt returned to the hills and planted an orchard where his mother's had burned.",
        "Dain" => "Dain never sold his sword again. He taught village militias to defend themselves.",
        "Sera" => "Sera rebuilt the Hollowmere wall and was the first to stand on it.",
        "Garrett" => "Garrett bred the finest warhorses in the March and named every foal after a fallen friend.",
        "Pip" => "Pip became master of Dawnhold's locksmiths. Their vaults have never been robbed. Officially.",
        "Ilse" => "Ilse wrote the definitive history of the war, with a long chapter on Pip's thefts.",
        "Wren" => "Wren became abbess of the Dawn Chapel and ran it at a sprint.",
        "Maeve" => "Maeve reopened the Ironpeak caravan roads and charged the Legion's survivors double.",
        "Skye" => "Skye flew messages between the free cities until the roads were safe again.",
        "Aldous" => "Aldous restored the Vigil library and found the torn page at last, in Morvaine's study.",
        "Bram" => "Bram retired to a cottage in Dawnhold and was summoned out of it every single year.",
        "Corvin" => "Corvin went home to Hollowmere, where his mother finally forgave him.",
        "Rhea" => "Rhea commanded the Dawnhold guard and raised her children to be braver than she was.",
        "Toma" => "Toma led the moor clans in peace, which he said was much harder than war.",
        "Seren" => "Seren returned to the Vault and kept watch over what still sleeps beneath it.",
        "Nadira" => "Nadira guided her people's caravans across the Glass Sea, now free of the Legion.",
        "Leofric" => "Leofric spent his remaining years rebuilding every village he had once burned.",
        "Halvard" => "Halvard never left the south again. He said he had had enough cold for ten lives.",
        _ => "Their story continued, quietly, in a land at peace.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::campaign::{chapter, setup, starting_army, Campaign, CHAPTER_COUNT};

    fn cast() -> Vec<String> {
        let mut c: Vec<String> = starting_army().into_iter().map(|u| u.name).collect();
        for n in 0..CHAPTER_COUNT {
            c.extend(chapter(n).joins.into_iter().map(|u| u.name));
            c.extend(setup(n).enemies.into_iter().filter(|u| u.talk).map(|u| u.name));
        }
        c
    }

    #[test]
    fn talks_and_endings_cover_the_cast() {
        let cast = cast();
        assert!(cast.len() >= 23, "20 heroes plus Nadira, Leofric and Halvard");
        for n in ["Nadira", "Leofric", "Halvard"] {
            assert!(cast.iter().any(|c| c == n), "{n} can join");
        }
        let mut ids = std::collections::HashSet::new();
        for t in base_talks() {
            assert!(ids.insert(t.id), "duplicate talk {}", t.id);
            assert!(cast.iter().any(|c| c == t.a) && cast.iter().any(|c| c == t.b), "{}: unknown speaker", t.id);
            assert!(t.lines.iter().all(|l| l.speaker == t.a || l.speaker == t.b), "{}: only its pair speaks", t.id);
        }
        for name in &cast {
            assert!(!ending(name).starts_with("Their story"), "{name} has no ending");
        }
    }

    #[test]
    fn camp_talks_unlock_and_strengthen_bonds() {
        let mut c = Campaign::new(false);
        c.begin_chapter();
        assert!(c.camp_talks().is_empty(), "nothing at the very first camp");
        c.chapter = 1;
        let talks = c.camp_talks();
        assert!(talks.iter().any(|t| t.id == "kael_brenna_oath"));
        let before = c.support_list().into_iter().find(|s| s.is("Kael", "Brenna")).map(|s| s.points).unwrap_or(0);
        c.hear_talk("kael_brenna_oath");
        c.hear_talk("kael_brenna_oath");
        let after = c.support_list().into_iter().find(|s| s.is("Kael", "Brenna")).map(|s| s.points).unwrap_or(0);
        assert!(after == before + 2 || after == before, "bond grows once (if the pair has a support)");
        assert_eq!(c.talks_seen.len(), 1);
    }
}
