//! Personal skills. Only some heroes have one; hired mercenaries sometimes do.

use serde::{Deserialize, Serialize};

use super::combat::Bonus;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Skill {
    /// Allies within 2 tiles: +10 Hit, +5 Avoid.
    Charisma,
    /// +15 Hit.
    SteadyAim,
    /// Takes 3 less damage.
    Bulwark,
    /// +10 Avoid, foes get -10 Crit.
    Lucky,
    /// +15 Avoid.
    Swift,
    /// +4 Might while below half HP.
    Berserk,
    /// +15 Crit.
    Deadeye,
    /// +10 Hit, +2 Might.
    Duelist,
    /// Staves heal 5 more HP.
    Mercy,
    /// Ren: no weapon triangle; strikes twice when 2+ Spd faster.
    FlowingStrikes,
    /// Korrath: can Transform into a dragon once per battle.
    Dragonblood,
    /// Hilde: double damage to armoured units.
    Bombard,
}

/// Charisma reaches this far.
pub const AURA_RANGE: i32 = 2;

impl Skill {
    pub fn name(self) -> &'static str {
        match self {
            Skill::Charisma => "Charisma",
            Skill::SteadyAim => "Steady Aim",
            Skill::Bulwark => "Bulwark",
            Skill::Lucky => "Lucky",
            Skill::Swift => "Swift",
            Skill::Berserk => "Berserk",
            Skill::Deadeye => "Deadeye",
            Skill::Duelist => "Duelist",
            Skill::Mercy => "Mercy",
            Skill::FlowingStrikes => "Flowing Strikes",
            Skill::Dragonblood => "Dragonblood",
            Skill::Bombard => "Bombard",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Skill::Charisma => "Allies within 2 tiles gain +10 Hit and +5 Avoid.",
            Skill::SteadyAim => "+15 Hit.",
            Skill::Bulwark => "Takes 3 less damage from every attack.",
            Skill::Lucky => "+10 Avoid. Enemies have -10 Crit against this unit.",
            Skill::Swift => "+15 Avoid.",
            Skill::Berserk => "+4 Might while below half HP.",
            Skill::Deadeye => "+15 Crit.",
            Skill::Duelist => "+10 Hit and +2 Might.",
            Skill::Mercy => "Staves heal 5 more HP.",
            Skill::FlowingStrikes => "No weapon triangle. Strikes twice when 2 or more Spd faster.",
            Skill::Dragonblood => "Transform once per battle: 3 turns of +5 Str, +6 Def, +3 Res and fire breath (range 1-2).",
            Skill::Bombard => "Double damage to armoured units. Moves or fires each turn, not both.",
        }
    }

    /// The unit's own combat bonus from this skill.
    pub fn bonus(self, hp: i32, max_hp: i32) -> Bonus {
        let mut b = Bonus::default();
        match self {
            Skill::SteadyAim => b.hit = 15,
            Skill::Bulwark => b.guard = 3,
            Skill::Lucky => {
                b.avoid = 10;
                b.dodge = 10;
            }
            Skill::Swift => b.avoid = 15,
            Skill::Berserk if hp * 2 < max_hp => b.might = 4,
            Skill::Deadeye => b.crit = 15,
            Skill::Duelist => {
                b.hit = 10;
                b.might = 2;
            }
            _ => {}
        }
        b
    }
}

/// Story heroes with a personal skill (most have none).
pub fn hero_skill(name: &str) -> Option<Skill> {
    Some(match name {
        "Kael" => Skill::Charisma,
        "Tamsin" => Skill::SteadyAim,
        "Liese" => Skill::Mercy,
        "Sera" => Skill::Bulwark,
        "Pip" => Skill::Lucky,
        "Skye" => Skill::Swift,
        "Corvin" => Skill::Deadeye,
        "Rhea" => Skill::Duelist,
        "Toma" => Skill::Berserk,
        "Ren" => Skill::FlowingStrikes,
        "Korrath" => Skill::Dragonblood,
        "Hilde" => Skill::Bombard,
        _ => return None,
    })
}

/// Skills a mercenary for hire may come with.
pub const MERC_SKILLS: [Skill; 6] = [Skill::SteadyAim, Skill::Bulwark, Skill::Lucky, Skill::Swift, Skill::Berserk, Skill::Deadeye];

/// Chance (percent) that a mercenary has a skill, and what it adds to the price.
pub const MERC_SKILL_CHANCE: u64 = 20;
pub const MERC_SKILL_PRICE: i32 = 600;
