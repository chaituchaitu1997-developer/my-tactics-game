use serde::{Deserialize, Serialize};

use super::items::{Item, ItemId, ItemKind, MAX_ITEMS};
use super::rng::Rng;
use super::terrain::MoveType;
use super::Pos;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    Player,
    Enemy,
    /// Computer-controlled friends (green). They fight the enemy alongside the player.
    Ally,
}

impl Team {
    /// Player and Ally are on the same side; Enemy is against both.
    pub fn is_foe(self, other: Team) -> bool {
        (self == Team::Enemy) != (other == Team::Enemy)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponKind {
    Sword,
    Lance,
    Axe,
    Bow,
    Magic,
    Staff,
    /// Legendary heroes' own weapons (never part of the weapon triangle).
    Fist,
    Dragon,
    Siege,
}

/// Weapon kinds with their own weapon experience (the legendary kinds rank up with level only).
pub const WEXP_KINDS: usize = 6;

impl WeaponKind {
    /// Weapon triangle: Sword > Axe > Lance > Sword.
    /// Returns +1 for advantage, -1 for disadvantage, 0 otherwise.
    pub fn triangle(self, other: WeaponKind) -> i32 {
        use WeaponKind::*;
        match (self, other) {
            (Sword, Axe) | (Axe, Lance) | (Lance, Sword) => 1,
            (Axe, Sword) | (Lance, Axe) | (Sword, Lance) => -1,
            _ => 0,
        }
    }

    pub fn is_magic(self) -> bool {
        matches!(self, WeaponKind::Magic | WeaponKind::Staff)
    }

    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::Sword => "Sword",
            WeaponKind::Lance => "Lance",
            WeaponKind::Axe => "Axe",
            WeaponKind::Bow => "Bow",
            WeaponKind::Magic => "Tome",
            WeaponKind::Staff => "Staff",
            WeaponKind::Fist => "Fist",
            WeaponKind::Dragon => "Dragon",
            WeaponKind::Siege => "Siege",
        }
    }
}

/// Element of a tome (other weapons are `None`): fire is balanced, thunder
/// trades accuracy for frequent critical hits; dark tomes are enemy-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    None,
    Fire,
    Thunder,
    Dark,
    /// Wind tomes (Gale): strong against fliers.
    Wind,
    /// Light tomes (Lumen): strong against dark magic.
    Light,
}

impl Element {
    pub fn name(self) -> &'static str {
        match self {
            Element::None => "",
            Element::Fire => "Fire",
            Element::Thunder => "Thunder",
            Element::Dark => "Dark",
            Element::Wind => "Wind",
            Element::Light => "Light",
        }
    }
}

/// What a slayer weapon is deadly against (triple might).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slay {
    None,
    /// Knights and Generals.
    Armour,
    /// Mounted units (Cavaliers, Paladins).
    Horse,
    /// Mounted and flying units.
    HorseWing,
    /// Flying units.
    Wing,
    /// Sorcerers and anyone wielding dark magic.
    Dark,
}

impl Slay {
    /// Short tag for shop and item lists ("x3 vs armour").
    pub fn label(self) -> &'static str {
        match self {
            Slay::None => "",
            Slay::Armour => "armour",
            Slay::Horse => "cavalry",
            Slay::HorseWing => "cavalry and fliers",
            Slay::Wing => "fliers",
            Slay::Dark => "dark magic",
        }
    }
}

/// Static weapon stats (built from the item catalogue).
#[derive(Clone, Debug, PartialEq)]
pub struct Weapon {
    pub name: &'static str,
    pub kind: WeaponKind,
    pub element: Element,
    pub might: i32,
    pub hit: i32,
    pub crit: i32,
    pub min_range: i32,
    pub max_range: i32,
    /// Slayer weapons deal triple might against this kind of foe.
    pub slay: Slay,
}

impl Weapon {
    pub fn in_range(&self, dist: i32) -> bool {
        dist >= self.min_range && dist <= self.max_range
    }

    pub fn can_attack(&self) -> bool {
        self.kind != WeaponKind::Staff
    }

    pub fn range_label(&self) -> String {
        if self.min_range == self.max_range {
            format!("{}", self.min_range)
        } else {
            format!("{}-{}", self.min_range, self.max_range)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Class {
    // Base classes
    Lord,
    Mercenary,
    Lancer,
    Soldier,
    Fighter,
    Brigand,
    Knight,
    Archer,
    Mage,
    Cleric,
    Cavalier,
    PegasusKnight,
    Thief,
    // Promoted classes
    Highlord,
    Hero,
    Halberdier,
    Warrior,
    General,
    Sniper,
    Sage,
    Bishop,
    Paladin,
    FalconKnight,
    Rogue,
    // Enemy-only bosses
    Warlord,
    Sorcerer,
    // Legendary heroes (bought or trialled; one may join each chapter in an extra slot)
    Monk,
    Shapeshifter,
    SiegeEngineer,
    Grandmaster,
    Dragonlord,
    SiegeMaster,
}

pub struct ClassInfo {
    pub name: &'static str,
    pub kinds: &'static [WeaponKind],
    pub mov: i32,
    pub move_type: MoveType,
    pub base: Stats,
    pub growth: Stats,
    pub promotes_to: Option<Class>,
    pub promoted: bool,
}

impl Class {
    /// Every class, in declaration order.
    pub fn all() -> [Class; 32] {
        use Class::*;
        [
            Lord, Mercenary, Lancer, Soldier, Fighter, Brigand, Knight, Archer, Mage, Cleric, Cavalier, PegasusKnight, Thief, Highlord, Hero, Halberdier,
            Warrior, General, Sniper, Sage, Bishop, Paladin, FalconKnight, Rogue, Warlord, Sorcerer, Monk, Shapeshifter, SiegeEngineer, Grandmaster, Dragonlord,
            SiegeMaster,
        ]
    }

    /// The legendary heroes' classes (base and promoted).
    pub fn is_legend(self) -> bool {
        matches!(self, Class::Monk | Class::Shapeshifter | Class::SiegeEngineer | Class::Grandmaster | Class::Dragonlord | Class::SiegeMaster)
    }

    pub fn info(self) -> ClassInfo {
        use Class::*;
        use MoveType::*;
        use WeaponKind::*;
        let s = Stats::new;
        let (name, kinds, mov, mt, base, growth, promotes_to, promoted): (_, &'static [WeaponKind], _, _, _, _, _, _) = match self {
            Lord => ("Lord", &[Sword], 5, Infantry, s(18, 5, 6, 7, 5, 5, 2), s(80, 45, 50, 55, 45, 30, 25), Some(Highlord), false),
            Mercenary => ("Mercenary", &[Sword], 5, Infantry, s(20, 5, 8, 7, 2, 4, 1), s(80, 40, 45, 45, 25, 25, 15), Some(Hero), false),
            Lancer => ("Lancer", &[Lance], 5, Infantry, s(20, 6, 4, 5, 2, 6, 1), s(85, 45, 35, 35, 25, 35, 10), Some(Halberdier), false),
            Soldier => ("Soldier", &[Lance], 5, Infantry, s(20, 5, 3, 3, 0, 5, 0), s(80, 40, 30, 30, 20, 30, 10), Some(Halberdier), false),
            Fighter => ("Fighter", &[Axe], 5, Mountaineer, s(24, 7, 3, 4, 1, 3, 0), s(90, 55, 30, 30, 20, 20, 5), Some(Warrior), false),
            Brigand => ("Brigand", &[Axe], 5, Mountaineer, s(22, 6, 2, 3, 0, 3, 0), s(85, 50, 25, 25, 10, 20, 5), Some(Warrior), false),
            Knight => ("Knight", &[Lance], 4, Infantry, s(18, 6, 3, 1, 1, 10, 1), s(80, 40, 30, 15, 20, 45, 10), Some(General), false),
            Archer => ("Archer", &[Bow], 5, Infantry, s(17, 5, 6, 5, 2, 3, 2), s(70, 45, 50, 45, 30, 20, 20), Some(Sniper), false),
            Mage => ("Mage", &[Magic], 5, Infantry, s(16, 6, 5, 5, 2, 2, 5), s(55, 55, 45, 45, 25, 15, 40), Some(Sage), false),
            Cleric => ("Cleric", &[Staff], 5, Infantry, s(15, 5, 3, 6, 6, 1, 7), s(50, 50, 30, 50, 55, 10, 55), Some(Bishop), false),
            Cavalier => ("Cavalier", &[Sword, Lance], 7, Mounted, s(20, 6, 5, 6, 3, 6, 1), s(80, 45, 40, 45, 35, 30, 15), Some(Paladin), false),
            PegasusKnight => ("Pegasus Knight", &[Lance], 7, Flying, s(16, 5, 6, 8, 5, 4, 6), s(60, 40, 45, 60, 50, 15, 40), Some(FalconKnight), false),
            Thief => ("Thief", &[Sword], 6, Infantry, s(16, 4, 6, 9, 4, 2, 1), s(60, 35, 50, 60, 45, 15, 20), Some(Rogue), false),
            Highlord => ("Highlord", &[Sword, Lance], 6, Infantry, s(24, 8, 9, 10, 6, 8, 5), s(80, 45, 50, 55, 45, 30, 25), None, true),
            Hero => ("Hero", &[Sword, Axe], 6, Infantry, s(26, 8, 11, 10, 3, 7, 3), s(80, 40, 45, 45, 25, 25, 15), None, true),
            Halberdier => ("Halberdier", &[Lance, Sword], 6, Infantry, s(26, 9, 7, 8, 3, 9, 3), s(85, 45, 35, 35, 25, 35, 10), None, true),
            Warrior => ("Warrior", &[Axe, Bow], 6, Mountaineer, s(30, 10, 6, 6, 2, 6, 2), s(90, 55, 30, 30, 20, 20, 5), None, true),
            General => ("General", &[Lance, Axe], 5, Infantry, s(24, 9, 6, 3, 2, 13, 4), s(80, 40, 30, 15, 20, 45, 10), None, true),
            Sniper => ("Sniper", &[Bow], 6, Infantry, s(22, 7, 10, 8, 3, 6, 4), s(70, 45, 50, 45, 30, 20, 20), None, true),
            Sage => ("Sage", &[Magic, Staff], 6, Infantry, s(21, 9, 8, 8, 3, 4, 8), s(55, 55, 45, 45, 25, 15, 40), None, true),
            Bishop => ("Bishop", &[Staff, Magic], 6, Infantry, s(20, 8, 5, 8, 7, 3, 10), s(50, 50, 30, 50, 55, 10, 55), None, true),
            Paladin => ("Paladin", &[Sword, Lance, Axe], 8, Mounted, s(26, 9, 8, 9, 4, 9, 4), s(80, 45, 40, 45, 35, 30, 15), None, true),
            FalconKnight => ("Falcon Knight", &[Lance, Sword], 8, Flying, s(22, 8, 10, 12, 6, 6, 9), s(60, 40, 45, 60, 50, 15, 40), None, true),
            Rogue => ("Rogue", &[Sword], 7, Infantry, s(22, 7, 11, 13, 6, 5, 4), s(60, 35, 50, 60, 45, 15, 20), None, true),
            Warlord => ("Warlord", &[Axe, Sword], 6, Mountaineer, s(30, 10, 8, 7, 3, 8, 3), s(80, 45, 30, 30, 20, 30, 15), None, true),
            Sorcerer => ("Sorcerer", &[Magic], 5, Infantry, s(30, 12, 10, 8, 5, 7, 12), s(60, 55, 40, 40, 30, 25, 45), None, true),
            Monk => ("Monk", &[Fist], 5, Infantry, s(20, 6, 8, 9, 5, 4, 4), s(80, 50, 55, 60, 45, 30, 30), None, false),
            Shapeshifter => ("Shapeshifter", &[Dragon], 5, Infantry, s(23, 7, 5, 5, 4, 6, 4), s(90, 55, 40, 35, 35, 45, 30), None, false),
            SiegeEngineer => ("Siege Engineer", &[Siege], 4, Infantry, s(20, 7, 8, 3, 5, 5, 2), s(75, 55, 60, 30, 40, 35, 20), None, false),
            Grandmaster => ("Grandmaster", &[Fist], 6, Infantry, s(26, 9, 12, 13, 7, 7, 7), s(80, 50, 55, 60, 45, 30, 30), None, true),
            Dragonlord => ("Dragonlord", &[Dragon], 6, Infantry, s(30, 11, 8, 8, 5, 10, 6), s(90, 55, 40, 35, 35, 45, 30), None, true),
            SiegeMaster => ("Siege Master", &[Siege], 5, Infantry, s(26, 10, 12, 6, 6, 8, 4), s(75, 55, 60, 30, 40, 35, 20), None, true),
        };
        ClassInfo { name, kinds, mov, move_type: mt, base, growth, promotes_to, promoted }
    }

    pub fn name(self) -> &'static str {
        self.info().name
    }

    pub fn move_range(self) -> i32 {
        self.info().mov
    }

    pub fn move_type(self) -> MoveType {
        self.info().move_type
    }

    pub fn is_promoted(self) -> bool {
        self.info().promoted
    }

    pub fn can_wield(self, kind: WeaponKind) -> bool {
        self.info().kinds.contains(&kind)
    }

    pub fn is_flying(self) -> bool {
        self.info().move_type == MoveType::Flying
    }

    /// Thieves pick locks and steal.
    pub fn is_thief(self) -> bool {
        matches!(self, Class::Thief | Class::Rogue)
    }

    pub fn uses_magic(self) -> bool {
        self.info().kinds.iter().any(|k| k.is_magic())
    }

    /// Unpromoted class whose sprite this class builds on.
    pub fn base_look(self) -> Class {
        use Class::*;
        match self {
            Highlord => Lord,
            Hero => Mercenary,
            Halberdier => Lancer,
            Warrior => Fighter,
            General => Knight,
            Sniper => Archer,
            Sage => Mage,
            Bishop => Cleric,
            Paladin => Cavalier,
            FalconKnight => PegasusKnight,
            Rogue => Thief,
            Grandmaster => Monk,
            Dragonlord => Shapeshifter,
            SiegeMaster => SiegeEngineer,
            c => c,
        }
    }
}

/// Total weapon experience needed for ranks E, D, C, B, A, S.
pub const RANK_EXP: [i32; 6] = [0, 20, 50, 90, 140, 200];
pub const RANK_NAMES: [&str; 6] = ["E", "D", "C", "B", "A", "S"];

pub const STAT_NAMES: [&str; 7] = ["HP", "Str", "Skl", "Spd", "Lck", "Def", "Res"];
pub const STAT_CAPS: [i32; 7] = [60, 30, 30, 30, 30, 30, 30];
pub const MAX_LEVEL: i32 = 20;
/// Legendary heroes never promote; they level on to 30 instead.
pub const LEGEND_MAX_LEVEL: i32 = 30;
pub const PROMOTE_LEVEL: i32 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub hp: i32,
    /// Strength or Magic depending on class.
    pub pow: i32,
    pub skl: i32,
    pub spd: i32,
    pub lck: i32,
    pub def: i32,
    pub res: i32,
}

impl Stats {
    pub const fn new(hp: i32, pow: i32, skl: i32, spd: i32, lck: i32, def: i32, res: i32) -> Self {
        Stats { hp, pow, skl, spd, lck, def, res }
    }

    pub fn to_array(self) -> [i32; 7] {
        [self.hp, self.pow, self.skl, self.spd, self.lck, self.def, self.res]
    }

    pub fn from_array(a: [i32; 7]) -> Self {
        Stats::new(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelUp {
    pub new_level: i32,
    pub gains: Stats,
    /// Stats after the level-up, for display.
    pub after: Stats,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AiMode {
    /// Attack if possible, otherwise march on the nearest foe.
    #[default]
    Aggressive,
    /// Attack anything that comes within reach, but don't advance.
    Guard,
    /// Never moves; attacks what is already in range.
    Stationary,
}

/// A well-mixed number from a unit's name, starting tile and level (never 0).
fn look_seed(name: &str, pos: Pos, level: i32) -> u32 {
    let mut h: u32 = 2166136261;
    for b in name.bytes().chain(pos.x.to_le_bytes()).chain(pos.y.to_le_bytes()).chain(level.to_le_bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b3c6d);
    h ^= h >> 12;
    h.max(1)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Unit {
    pub name: String,
    pub class: Class,
    pub team: Team,
    pub level: i32,
    pub xp: i32,
    pub hp: i32,
    pub stats: Stats,
    /// Growth rates in percent.
    pub growths: Stats,
    /// Inventory; the first usable attack weapon is the equipped one.
    pub items: Vec<Item>,
    pub pos: Pos,
    pub is_lord: bool,
    pub is_boss: bool,
    pub ai: AiMode,
    /// Can be recruited by the lord with Talk.
    /// Weapon experience per weapon kind (Sword, Lance, Axe, Bow, Magic, Staff), on top of the
    /// baseline every unit has from its level and class.
    #[serde(default)]
    pub wexp: [u16; 6],
    /// Battle index of the ally this unit is carrying (rescue), if any.
    #[serde(default)]
    pub carrying: Option<usize>,
    /// Being carried by another unit: off the map until dropped.
    #[serde(default)]
    pub carried: bool,
    /// Personal skill, if any.
    #[serde(default)]
    pub skill: Option<super::skills::Skill>,
    /// Career record: kills, battles fought, times named MVP.
    #[serde(default)]
    pub record: Record,
    /// Dragon form (Korrath's Transform): player phases left, 0 = human form.
    #[serde(default)]
    pub dragon_turns: u8,
    /// Transform already used this battle.
    #[serde(default)]
    pub transformed: bool,
    /// Where the unit stood when its phase began, once it has moved (siege weapons
    /// can't fire after moving).
    #[serde(default)]
    pub phase_start: Option<Pos>,
    /// Fixed at creation from name, starting tile and level: picks the look of generic
    /// soldiers (e.g. male or female) so it never changes between turns or loads.
    /// 0 in saves from before 22 Dec (drawn as before).
    #[serde(default)]
    pub look: u32,
    pub talk: bool,
    /// Has acted this phase.
    pub done: bool,
    pub alive: bool,
}

/// A unit's career record, shown on the Status screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub kills: u32,
    pub battles: u32,
    /// Battles where this unit defeated the most enemies.
    pub mvp: u32,
    /// Arena bouts won (sets the arena rank).
    #[serde(default)]
    pub arena_wins: u32,
    /// HP restored to allies with staves, and how many heals.
    #[serde(default)]
    pub healed: u32,
    #[serde(default)]
    pub heals: u32,
    /// Heals on an ally below a third of their HP.
    #[serde(default)]
    pub saves: u32,
    /// Allies carried out of danger (Rescue).
    #[serde(default)]
    pub rescues: u32,
    /// Bosses defeated.
    #[serde(default)]
    pub boss_kills: u32,
}

impl Record {
    /// MVP points earned between two snapshots of a unit's record: a defeated enemy
    /// 3, a boss 5 more, every 10 HP healed 1, a save 2 more, a rescue 2.
    pub fn points_since(&self, before: &Record) -> u32 {
        let d = |a: u32, b: u32| a.saturating_sub(b);
        3 * d(self.kills, before.kills) + 5 * d(self.boss_kills, before.boss_kills) + d(self.healed, before.healed) / 10 + 2 * d(self.saves, before.saves) + 2 * d(self.rescues, before.rescues)
    }
}

/// Arena rank from bouts won: 0 = Bronze (0-2), 1 = Silver (3-5), 2 = Gold (6+).
pub fn arena_rank(wins: u32) -> usize {
    match wins {
        0..=2 => 0,
        3..=5 => 1,
        _ => 2,
    }
}

pub const ARENA_RANKS: [&str; 3] = ["Bronze", "Silver", "Gold"];

#[derive(Clone, Debug, PartialEq)]
pub struct Promotion {
    pub from: Class,
    pub to: Class,
    pub gains: Stats,
}

impl Unit {
    #[allow(clippy::too_many_arguments)]
    pub fn new(name: &str, class: Class, team: Team, level: i32, stats: Stats, growths: Stats, items: &[ItemId], pos: Pos) -> Unit {
        Unit {
            name: name.to_string(),
            class,
            team,
            level,
            xp: 0,
            hp: stats.hp,
            stats,
            growths,
            items: items.iter().map(|i| Item::new(*i)).collect(),
            pos,
            is_lord: false,
            is_boss: false,
            ai: AiMode::Aggressive,
            talk: false,
            done: false,
            alive: true,
            skill: super::skills::hero_skill(name),
            wexp: [0; 6],
            carrying: None,
            carried: false,
            record: Record::default(),
            dragon_turns: 0,
            transformed: false,
            phase_start: None,
            look: look_seed(name, pos, level),
        }
    }

    /// One of the legendary heroes: never lost for good (they retreat instead).
    pub fn is_legend(&self) -> bool {
        self.class.is_legend()
    }

    /// Level cap: 20, but legendary heroes (who never promote) grow to 30.
    pub fn max_level(&self) -> i32 {
        if self.is_legend() { LEGEND_MAX_LEVEL } else { MAX_LEVEL }
    }

    /// Whether this unit could use its weapons from `from` this phase: siege weapons
    /// only fire from where the unit started its phase.
    pub fn fires_from(&self, w: &Weapon, from: Pos) -> bool {
        w.kind != WeaponKind::Siege || from == self.phase_start.unwrap_or(self.pos)
    }

    /// A generic soldier whose stats are the class base plus average growths.
    pub fn generic(name: &str, class: Class, team: Team, level: i32, items: &[ItemId], pos: Pos) -> Unit {
        let info = class.info();
        let base = info.base.to_array();
        let growth = info.growth.to_array();
        let mut st = [0; 7];
        for i in 0..7 {
            st[i] = (base[i] + growth[i] * (level - 1) / 100).min(STAT_CAPS[i]);
        }
        Unit::new(name, class, team, level, Stats::from_array(st), info.growth, items, pos)
    }

    pub fn lord(mut self) -> Self {
        self.is_lord = true;
        self
    }

    pub fn boss(mut self) -> Self {
        self.is_boss = true;
        self.ai = AiMode::Stationary;
        self
    }

    pub fn with_ai(mut self, ai: AiMode) -> Self {
        self.ai = ai;
        self
    }

    pub fn talkable(mut self) -> Self {
        self.talk = true;
        self.ai = AiMode::Guard;
        self
    }

    pub fn mov(&self) -> i32 {
        if self.ai == AiMode::Stationary {
            0
        } else {
            self.class.move_range()
        }
    }

    pub fn pow_label(&self) -> &'static str {
        if self.class.uses_magic() {
            "Mag"
        } else {
            "Str"
        }
    }

    /// Level used for experience math (promoted units count as 10 higher).
    pub fn effective_level(&self) -> i32 {
        self.level + if self.class.is_promoted() { 10 } else { 0 }
    }

    /// Weapon rank (0 = E ... 5 = S) with weapons of `kind`.
    pub fn rank(&self, kind: WeaponKind) -> usize {
        let base = 16 + 3 * self.level + if self.class.is_promoted() { 50 } else { 0 };
        let total = base + self.wexp.get(kind as usize).copied().unwrap_or(0) as i32;
        RANK_EXP.iter().rposition(|t| total >= *t).unwrap_or(0)
    }

    /// Experience toward the next rank: (current, needed), or None at S.
    pub fn rank_progress(&self, kind: WeaponKind) -> Option<(i32, i32)> {
        let base = 16 + 3 * self.level + if self.class.is_promoted() { 50 } else { 0 };
        let total = base + self.wexp.get(kind as usize).copied().unwrap_or(0) as i32;
        let r = self.rank(kind);
        (r + 1 < RANK_EXP.len()).then(|| (total - RANK_EXP[r], RANK_EXP[r + 1] - RANK_EXP[r]))
    }

    pub fn gain_wexp(&mut self, kind: WeaponKind, n: u16) {
        if self.team == Team::Player && (kind as usize) < WEXP_KINDS {
            let k = kind as usize;
            self.wexp[k] = self.wexp[k].saturating_add(n);
        }
    }

    /// Player units need the item's weapon rank; enemies and allies always qualify.
    /// What makes this unit's class special, kept to the essentials, for the Status screen.
    pub fn class_notes(&self) -> Vec<String> {
        use super::terrain::MoveType;
        let c = self.class;
        let info = c.info();
        let mut v = Vec::new();
        let kinds: Vec<&str> = info.kinds.iter().map(|k| k.name()).collect();
        // Move is shown beside HP on the Status screen, so it isn't repeated here.
        if self.mov() == 0 {
            v.push(format!("Can use: {}. Holds this position (does not move).", kinds.join(", ")));
        } else {
            v.push(format!("Can use: {}.", kinds.join(", ")));
        }
        if self.is_lord {
            v.push(format!("Leader: Talks and Seizes. If {} falls, the battle is lost.", self.name));
        }
        match info.move_type {
            MoveType::Flying => v.push("Flies over water and mountains. Can Rescue. Weak to bows.".into()),
            MoveType::Mounted => v.push("Mounted: can Rescue. Slow in forests, no mountains.".into()),
            MoveType::Mountaineer => v.push("Climbs mountains easily.".into()),
            _ => {}
        }
        if c.is_thief() {
            v.push("Steals items. Opens doors and chests.".into());
        }
        if info.kinds.contains(&WeaponKind::Staff) {
            v.push("Heals allies with staves.".into());
        }
        if info.kinds == [WeaponKind::Bow] {
            v.push("Can't counter adjacent foes.".into());
        }
        if matches!(c, Class::Knight | Class::General) {
            v.push("High Defence, weak to magic.".into());
        }
        if c.is_legend() {
            v.push("Legendary hero: joins in an extra slot, promotes free at Lv 10, never lost (retreats instead).".into());
        }
        match info.kinds.first() {
            Some(WeaponKind::Fist) => v.push("Fights with fists: no weapon triangle, never breaks.".into()),
            Some(WeaponKind::Dragon) => v.push("Can Transform into a dragon once per battle.".into()),
            Some(WeaponKind::Siege) => v.push("Ballista: range 3-6, moves OR fires each turn, can't counter up close.".into()),
            _ => {}
        }
        v
    }

    /// Restores every weapon and staff this unit carries to full uses.
    pub fn repair_weapons(&mut self) {
        for it in self.items.iter_mut().filter(|it| it.weapon().is_some()) {
            it.uses = it.id.info().uses;
        }
    }

    pub fn meets_rank(&self, id: ItemId) -> bool {
        match id.weapon() {
            Some(w) if self.team == Team::Player => self.rank(w.kind) >= super::items::rank_needed(id),
            _ => true,
        }
    }

    pub fn can_use(&self, id: ItemId) -> bool {
        match id.info().kind {
            ItemKind::Weapon(w) => self.class.can_wield(w.kind) && self.meets_rank(id),
            ItemKind::Heal(_) | ItemKind::Key(_) | ItemKind::Boost(..) => true,
            ItemKind::Seal => self.class.info().promotes_to.is_some(),
        }
    }

    /// Indices and stats of all usable attack weapons, in inventory order.
    pub fn attack_weapons(&self) -> Vec<(usize, Weapon)> {
        self.items
            .iter()
            .enumerate()
            .filter_map(|(i, it)| it.weapon().filter(|w| w.can_attack() && self.class.can_wield(w.kind) && self.meets_rank(it.id)).map(|w| (i, w)))
            .map(|(i, w)| if self.dragon_turns > 0 && w.kind == WeaponKind::Dragon { (i, super::items::DRAGON_BREATH) } else { (i, w) })
            // A legendary hero's own weapon grows with them: +1 Mt every 4 levels.
            .map(|(i, mut w)| {
                if matches!(w.kind, WeaponKind::Fist | WeaponKind::Dragon | WeaponKind::Siege) {
                    w.might += self.level / 4;
                }
                (i, w)
            })
            .collect()
    }

    pub fn weapon_index(&self) -> Option<usize> {
        self.attack_weapons().first().map(|(i, _)| *i)
    }

    /// The equipped weapon: first usable attack weapon.
    pub fn weapon(&self) -> Option<Weapon> {
        self.attack_weapons().into_iter().next().map(|(_, w)| w)
    }

    pub fn staff_index(&self) -> Option<usize> {
        self.items.iter().position(|it| it.id.weapon().is_some_and(|w| w.kind == WeaponKind::Staff && self.class.can_wield(w.kind)) && self.meets_rank(it.id))
    }

    pub fn staff(&self) -> Option<Weapon> {
        self.staff_index().and_then(|i| self.items[i].weapon())
    }

    /// Combined min/max attack range over all usable weapons.
    pub fn attack_range(&self) -> Option<(i32, i32)> {
        let ws = self.attack_weapons();
        if ws.is_empty() {
            return None;
        }
        let min = ws.iter().map(|(_, w)| w.min_range).min().unwrap();
        let max = ws.iter().map(|(_, w)| w.max_range).max().unwrap();
        Some((min, max))
    }

    /// Moves item `idx` to the front of the inventory (equipping it if it's a weapon).
    pub fn equip(&mut self, idx: usize) {
        if idx < self.items.len() {
            let it = self.items.remove(idx);
            self.items.insert(0, it);
        }
    }

    /// Equips the first usable weapon that can hit at `dist`. Returns false if none can.
    pub fn equip_for_range(&mut self, dist: i32) -> bool {
        if self.weapon().is_some_and(|w| w.in_range(dist)) {
            return true;
        }
        match self.attack_weapons().into_iter().find(|(_, w)| w.in_range(dist)) {
            Some((i, _)) => {
                self.equip(i);
                true
            }
            None => false,
        }
    }

    /// Spends one use of item `idx`. Returns the item's name if it broke / ran out.
    pub fn spend(&mut self, idx: usize) -> Option<&'static str> {
        let it = self.items.get_mut(idx)?;
        if it.id.unbreakable() {
            return None;
        }
        it.uses -= 1;
        if it.uses <= 0 {
            let name = it.id.name();
            self.items.remove(idx);
            Some(name)
        } else {
            None
        }
    }

    pub fn give(&mut self, id: ItemId) -> bool {
        if self.items.len() >= MAX_ITEMS {
            return false;
        }
        self.items.push(Item::new(id));
        true
    }

    /// Applies a stat booster: `stat` (as in `Stats::to_array`) rises by `amount`, up to its
    /// cap; extra max HP is also healed. Returns the gain, or None if already capped.
    pub fn boost(&mut self, stat: usize, amount: i32) -> Option<i32> {
        let mut st = self.stats.to_array();
        let stat = stat.min(6);
        let gain = (STAT_CAPS[stat] - st[stat]).clamp(0, amount);
        if gain == 0 {
            return None;
        }
        st[stat] += gain;
        self.stats = Stats::from_array(st);
        if stat == 0 {
            self.hp += gain;
        }
        Some(gain)
    }

    pub fn can_promote(&self) -> bool {
        self.level >= PROMOTE_LEVEL && self.class.info().promotes_to.is_some()
    }

    /// Changes class, raising stats to at least the new class's base plus a flat bonus. Level resets to 1.
    pub fn promote(&mut self) -> Option<Promotion> {
        let to = self.class.info().promotes_to?;
        let from = self.class;
        let bonus = [4, 2, 2, 2, 0, 2, 2];
        let base = to.info().base.to_array();
        let mut st = self.stats.to_array();
        let mut gains = [0; 7];
        for i in 0..7 {
            let new = (st[i] + bonus[i]).max(base[i]).min(STAT_CAPS[i]);
            gains[i] = new - st[i];
            st[i] = new;
        }
        self.stats = Stats::from_array(st);
        self.hp = (self.hp + gains[0]).min(self.stats.hp);
        self.class = to;
        self.level = 1;
        self.xp = 0;
        Some(Promotion { from, to, gains: Stats::from_array(gains) })
    }

    /// Adds experience; at 100 the unit levels up (at most once per call).
    pub fn gain_xp(&mut self, amount: i32, rng: &mut Rng) -> Option<LevelUp> {
        if self.level >= self.max_level() {
            self.xp = 0;
            return None;
        }
        self.xp += amount.clamp(0, 100);
        if self.xp >= 100 {
            self.xp -= 100;
            let lv = self.level_up(rng);
            if self.level >= self.max_level() {
                self.xp = 0;
            }
            Some(lv)
        } else {
            None
        }
    }

    /// Rolls each stat against its growth rate. If nothing grows, the stat
    /// with the highest growth gets +1 so a level is never empty.
    pub fn level_up(&mut self, rng: &mut Rng) -> LevelUp {
        let growths = self.growths.to_array();
        let mut stats = self.stats.to_array();
        let mut gains = [0; 7];
        for i in 0..7 {
            if stats[i] < STAT_CAPS[i] && rng.roll(growths[i]) {
                gains[i] = 1;
            }
        }
        if gains.iter().all(|g| *g == 0) {
            let best = (0..7).filter(|&i| stats[i] < STAT_CAPS[i]).max_by_key(|&i| (growths[i], -(i as i32)));
            if let Some(i) = best {
                gains[i] = 1;
            }
        }
        for i in 0..7 {
            stats[i] += gains[i];
        }
        self.level += 1;
        self.stats = Stats::from_array(stats);
        self.hp += gains[0];
        LevelUp { new_level: self.level, gains: Stats::from_array(gains), after: self.stats }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn dummy(class: Class, team: Team, stats: Stats, weapon: ItemId) -> Unit {
        Unit::new("Test", class, team, 1, stats, Stats::new(50, 50, 50, 50, 50, 50, 50), &[weapon], Pos::new(0, 0))
    }

    #[test]
    fn weapon_triangle() {
        use WeaponKind::*;
        assert_eq!(Sword.triangle(Axe), 1);
        assert_eq!(Axe.triangle(Lance), 1);
        assert_eq!(Lance.triangle(Sword), 1);
        assert_eq!(Axe.triangle(Sword), -1);
        assert_eq!(Lance.triangle(Axe), -1);
        assert_eq!(Sword.triangle(Lance), -1);
        assert_eq!(Sword.triangle(Sword), 0);
        assert_eq!(Bow.triangle(Sword), 0);
        assert_eq!(Magic.triangle(Axe), 0);
    }

    #[test]
    fn level_up_with_full_growths_raises_everything() {
        let mut u = dummy(Class::Lord, Team::Player, Stats::new(20, 5, 5, 5, 5, 5, 5), ItemId::IronSword);
        u.growths = Stats::new(100, 100, 100, 100, 100, 100, 100);
        u.hp = 10;
        let lv = u.level_up(&mut Rng::new(1));
        assert_eq!(lv.new_level, 2);
        assert_eq!(lv.gains, Stats::new(1, 1, 1, 1, 1, 1, 1));
        assert_eq!(u.stats, Stats::new(21, 6, 6, 6, 6, 6, 6));
        assert_eq!(u.hp, 11, "current HP rises with max HP");
    }

    #[test]
    fn level_up_never_empty() {
        let mut u = dummy(Class::Lord, Team::Player, Stats::new(20, 5, 5, 5, 5, 5, 5), ItemId::IronSword);
        u.growths = Stats::default();
        let lv = u.level_up(&mut Rng::new(3));
        assert_eq!(lv.gains.to_array().iter().sum::<i32>(), 1);
    }

    #[test]
    fn stats_respect_caps() {
        let mut u = dummy(Class::Lord, Team::Player, Stats::new(60, 30, 30, 30, 30, 30, 29), ItemId::IronSword);
        u.growths = Stats::new(100, 100, 100, 100, 100, 100, 100);
        let lv = u.level_up(&mut Rng::new(9));
        assert_eq!(lv.gains, Stats::new(0, 0, 0, 0, 0, 0, 1));
    }

    #[test]
    fn xp_rolls_over_into_level() {
        let mut u = dummy(Class::Lord, Team::Player, Stats::new(20, 5, 5, 5, 5, 5, 5), ItemId::IronSword);
        let mut rng = Rng::new(5);
        u.xp = 95;
        assert!(u.gain_xp(4, &mut rng).is_none());
        assert!(u.gain_xp(10, &mut rng).is_some());
        assert_eq!((u.level, u.xp), (2, 9));
    }

    #[test]
    fn no_xp_at_max_level() {
        let mut u = dummy(Class::Lord, Team::Player, Stats::new(20, 5, 5, 5, 5, 5, 5), ItemId::IronSword);
        u.level = MAX_LEVEL;
        assert!(u.gain_xp(100, &mut Rng::new(1)).is_none());
        assert_eq!(u.xp, 0);
    }

    #[test]
    fn equipped_weapon_skips_unusable_and_staves() {
        let mut u = Unit::generic("B", Class::Bishop, Team::Player, 1, &[ItemId::IronSword, ItemId::Mend, ItemId::Ember], Pos::new(0, 0));
        assert_eq!(u.weapon().unwrap().name, "Ember");
        assert_eq!(u.staff().unwrap().name, "Mend Staff");
        assert_eq!(u.attack_range(), Some((1, 2)));
        u.equip(2);
        assert_eq!(u.items[0].id, ItemId::Ember);
        let c = Unit::generic("C", Class::Cleric, Team::Player, 1, &[ItemId::Mend], Pos::new(0, 0));
        assert!(c.weapon().is_none());
        assert_eq!(c.attack_range(), None);
    }

    #[test]
    fn equip_for_range_picks_ranged_weapon() {
        let mut u = Unit::generic("L", Class::Lancer, Team::Player, 1, &[ItemId::IronLance, ItemId::Javelin], Pos::new(0, 0));
        assert_eq!(u.attack_range(), Some((1, 2)));
        assert!(u.equip_for_range(2));
        assert_eq!(u.weapon().unwrap().name, "Javelin");
        assert!(u.equip_for_range(1), "javelin also reaches 1");
        assert!(!u.equip_for_range(3));
    }

    #[test]
    fn durability_breaks_weapons() {
        let mut u = Unit::generic("L", Class::Lancer, Team::Player, 1, &[ItemId::IronLance], Pos::new(0, 0));
        u.items[0].uses = 2;
        assert_eq!(u.spend(0), None);
        assert_eq!(u.spend(0), Some("Iron Lance"));
        assert!(u.items.is_empty());
        assert!(u.weapon().is_none());
    }

    #[test]
    fn class_notes_cover_every_class() {
        for c in Class::all() {
            let u = Unit::generic("x", c, Team::Player, 1, &[], Pos::new(0, 0));
            let notes = u.class_notes();
            assert!(notes[0].starts_with("Can use:"), "{:?}", c);
            if std::env::var("PRINT_CLASS_NOTES").is_ok() {
                println!("\n## {}", c.name());
                for n in &notes {
                    println!("- {}", n);
                }
            }
        }
        let mut lord = Unit::generic("K", Class::Lord, Team::Player, 1, &[], Pos::new(0, 0));
        lord.is_lord = true;
        assert!(lord.class_notes().iter().any(|n| n.starts_with("Leader")));
    }

    #[test]
    fn promotion() {
        let mut u = Unit::generic("K", Class::Lord, Team::Player, 9, &[ItemId::IronSword], Pos::new(0, 0));
        assert!(!u.can_promote());
        u.level = 10;
        assert!(u.can_promote());
        let before = u.stats;
        let p = u.promote().unwrap();
        assert_eq!((p.from, p.to), (Class::Lord, Class::Highlord));
        assert_eq!(u.level, 1);
        assert!(u.stats.hp >= before.hp + 4);
        assert!(u.stats.spd >= Class::Highlord.info().base.spd);
        assert!(u.class.can_wield(WeaponKind::Lance));
        assert_eq!(u.effective_level(), 11);
        assert!(u.promote().is_none(), "can't promote twice");
    }

    #[test]
    fn soldiers_with_one_name_get_their_own_fixed_look() {
        let a = Unit::generic("Brigand", Class::Brigand, Team::Enemy, 3, &[], Pos::new(4, 5));
        let b = Unit::generic("Brigand", Class::Brigand, Team::Enemy, 3, &[], Pos::new(5, 5));
        assert_ne!(a.look, b.look);
        let again = Unit::generic("Brigand", Class::Brigand, Team::Enemy, 3, &[], Pos::new(4, 5));
        assert_eq!(a.look, again.look);
        // Roughly a third of a large group is drawn female (look % 3 == 1).
        let women = (0..300).filter(|i| Unit::generic("Soldier", Class::Lancer, Team::Enemy, 5, &[], Pos::new(i % 20, i / 20)).look % 3 == 1).count();
        assert!((70..130).contains(&women), "{}", women);
    }

    #[test]
    fn generic_stats_scale_with_level() {
        let a = Unit::generic("a", Class::Fighter, Team::Enemy, 1, &[], Pos::new(0, 0));
        let b = Unit::generic("b", Class::Fighter, Team::Enemy, 11, &[], Pos::new(0, 0));
        assert_eq!(a.stats, Class::Fighter.info().base);
        assert_eq!(b.stats.hp, 24 + 9);
        assert_eq!(b.stats.pow, 7 + 5);
    }

    #[test]
    fn inventory_limit() {
        let mut u = Unit::generic("a", Class::Fighter, Team::Player, 1, &[], Pos::new(0, 0));
        for _ in 0..MAX_ITEMS {
            assert!(u.give(ItemId::Vulnerary));
        }
        assert!(!u.give(ItemId::Vulnerary));
    }
}
