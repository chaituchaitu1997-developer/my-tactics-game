//! The campaign "Emberfall": 16 chapters in two acts, the story, and the
//! persistent army. Chapters 1-4 use hand-made small maps; the rest are
//! generated (deterministically) at medium, large and extra-large sizes.

use serde::{Deserialize, Serialize};

use super::battle::{Battle, Objective, Reward, Village};
use super::items::{Item, ItemId, MAX_ITEMS};
use super::map::Map;
use super::mapgen::{self, Generated, Layout, MapSpec, Theme};
use super::rng::Rng;
use super::supports::{self, SupportState};
use super::terrain::Terrain;
use super::unit::{AiMode, Class, Stats, Team, Unit};
use super::Pos;

#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// Character name ("" for narration).
    pub speaker: &'static str,
    pub text: &'static str,
}

const fn l(speaker: &'static str, text: &'static str) -> Line {
    Line { speaker, text }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Tier::Small => "Small",
            Tier::Medium => "Medium",
            Tier::Large => "Large",
            Tier::ExtraLarge => "Extra Large",
        }
    }

    pub fn size(self) -> (i32, i32) {
        match self {
            Tier::Small => (16, 12),
            Tier::Medium => (22, 15),
            Tier::Large => (28, 18),
            Tier::ExtraLarge => (34, 22),
        }
    }

    pub fn deploy(self) -> usize {
        match self {
            Tier::Small => 8,
            Tier::Medium => 10,
            Tier::Large => 12,
            Tier::ExtraLarge => 14,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Boss,
    Rout,
    /// Seize the throne tile of the map.
    Seize,
    Survive(u32),
}

/// Where a generated squad is placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Front,
    Mid,
    Rear,
    Castle,
    Throne,
    /// Map edges on the enemy side (used for reinforcements).
    Edge,
}

#[derive(Clone, Copy, Debug)]
pub struct Squad {
    pub name: &'static str,
    pub class: Class,
    pub level: i32,
    pub items: &'static [ItemId],
    pub count: usize,
    pub zone: Zone,
    pub ai: AiMode,
}

const fn sq(name: &'static str, class: Class, level: i32, items: &'static [ItemId], count: usize, zone: Zone) -> Squad {
    Squad { name, class, level, items, count, zone, ai: AiMode::Aggressive }
}

const fn guard(name: &'static str, class: Class, level: i32, items: &'static [ItemId], count: usize, zone: Zone) -> Squad {
    Squad { name, class, level, items, count, zone, ai: AiMode::Guard }
}

pub enum Field {
    Fixed {
        rows: [&'static str; 12],
        starts: Vec<Pos>,
        enemies: Vec<Unit>,
        reinforcements: Vec<(u32, Unit)>,
        villages: Vec<(Pos, Reward)>,
    },
    Generated {
        spec: MapSpec,
        squads: Vec<Squad>,
        /// Bosses and named characters with their zones.
        named: Vec<(Unit, Zone)>,
        reinforcements: Vec<(u32, Squad)>,
        rewards: Vec<Reward>,
    },
}

pub struct ChapterDef {
    pub title: &'static str,
    pub tier: Tier,
    pub goal: Goal,
    pub field: Field,
    /// Allies who join the army at the start of this chapter.
    pub joins: Vec<Unit>,
    pub intro: Vec<Line>,
    pub outro: Vec<Line>,
    /// Conversation when the lord talks to a recruitable enemy (by name).
    pub talks: Vec<(&'static str, Vec<Line>)>,
    pub reward_gold: i32,
}

/// Everything needed to start a battle.
pub struct Setup {
    pub map: Map,
    pub chests: Vec<(Pos, Reward)>,
    pub fog: bool,
    pub starts: Vec<Pos>,
    pub enemies: Vec<Unit>,
    pub reinforcements: Vec<(u32, Unit)>,
    pub villages: Vec<(Pos, Reward)>,
    pub objective: Objective,
    /// Green allied troops.
    pub allies: Vec<Unit>,
}

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

fn e(name: &str, class: Class, level: i32, items: &[ItemId], x: i32, y: i32) -> Unit {
    Unit::generic(name, class, Team::Enemy, level, items, p(x, y))
}

fn ally(name: &str, class: Class, level: i32, stats: Stats, growths: Stats, items: &[ItemId]) -> Unit {
    Unit::new(name, class, Team::Player, level, stats, growths, items, p(0, 0))
}

/// The three legendary heroes, in shop order.
/// Chapters (from the first) in which every legendary hero can be tried for free.
pub const LEGEND_TRIAL_CHAPTERS: usize = 3;
/// Chapters (0-based) where a hero not owned can be tried for one chapter by watching an
/// ad: Chapters 4 to 6. Outside these (and the free Chapters 1-3), only bought heroes show.
pub const LEGEND_AD_CHAPTERS: std::ops::Range<usize> = 3..6;

/// In New Game+, the regular enemies of chapters before this (0-based) come promoted.
pub const NG_PROMOTED_UNTIL: usize = 14;

pub const LEGENDS: [&str; 3] = ["Ren", "Korrath", "Hilde"];

/// A legendary hero at level 1 (see `Campaign::sync_legends` for catching up).
pub fn legend_unit(name: &str) -> Option<Unit> {
    use Class::*;
    use ItemId::*;
    Some(match name {
        "Ren" => ally("Ren", Monk, 1, s(22, 7, 8, 10, 6, 5, 5), s(80, 50, 55, 60, 45, 30, 30), &[Gauntlets, Vulnerary]),
        "Korrath" => ally("Korrath", Shapeshifter, 1, s(25, 8, 6, 6, 5, 7, 4), s(90, 55, 40, 35, 35, 45, 30), &[DragonHeart, Vulnerary]),
        "Hilde" => ally("Hilde", SiegeEngineer, 1, s(22, 8, 9, 4, 6, 6, 3), s(75, 55, 60, 30, 40, 35, 20), &[Ballista, Vulnerary]),
        _ => return None,
    })
}

/// Full name and title for menus.
pub fn legend_title(name: &str) -> &'static str {
    match name {
        "Ren" => "Ren Ashpalm, the Monk",
        "Korrath" => "Korrath Emberscale, the Shapeshifter",
        "Hilde" => "Hilde Gearwright, the Siege Engineer",
        _ => "",
    }
}

/// Raises a unit to `target` effective level with its average growths (no luck involved),
/// promoting at level 10 like a legendary hero does.
fn catch_up(u: &mut Unit, target: i32) {
    let mut carry = [0i32; 7];
    while u.effective_level() < target {
        if u.level >= u.max_level() && !u.can_promote() {
            break;
        }
        let g = u.growths.to_array();
        let mut st = u.stats.to_array();
        for i in 0..7 {
            carry[i] += g[i];
            if carry[i] >= 100 {
                carry[i] -= 100;
                st[i] = (st[i] + 1).min(super::unit::STAT_CAPS[i]);
            }
        }
        u.stats = super::unit::Stats::from_array(st);
        u.level += 1;
    }
    u.hp = u.stats.hp;
}

fn boss(name: &str, class: Class, level: i32, items: &[ItemId]) -> Unit {
    Unit::generic(name, class, Team::Enemy, level, items, p(0, 0)).boss()
}

fn s(hp: i32, pow: i32, skl: i32, spd: i32, lck: i32, def: i32, res: i32) -> Stats {
    Stats::new(hp, pow, skl, spd, lck, def, res)
}

#[allow(clippy::too_many_arguments)]
fn spec(tier: Tier, seed: u64, theme: Theme, layout: Layout, river: bool, castle: bool, villages: usize, forts: usize) -> MapSpec {
    let (w, h) = tier.size();
    MapSpec { w, h, seed, theme, layout, river, castle, villages, forts, starts: tier.deploy() }
}

pub const CHAPTER_COUNT: usize = 24;

pub fn starting_army() -> Vec<Unit> {
    use Class::*;
    use ItemId::*;
    vec![
        ally("Kael", Lord, 1, s(20, 6, 7, 8, 6, 5, 2), s(80, 50, 55, 60, 50, 30, 25), &[Oathblade, Vulnerary]).lord(),
        ally("Brenna", Lancer, 2, s(24, 7, 5, 5, 3, 7, 1), s(85, 50, 40, 40, 35, 40, 15), &[IronLance, Javelin]),
        ally("Tamsin", Archer, 1, s(18, 6, 7, 6, 4, 4, 2), s(65, 45, 55, 50, 40, 20, 20), &[ShortBow]),
        ally("Orrin", Mage, 1, s(17, 7, 6, 6, 3, 2, 6), s(55, 60, 45, 50, 30, 15, 45), &[Ember]),
        ally("Liese", Cleric, 1, s(16, 5, 4, 7, 7, 1, 7), s(50, 50, 30, 55, 60, 10, 55), &[Mend, Vulnerary]),
    ]
}

fn zone_ok(g: &Generated, sp: &MapSpec, zone: Zone, q: Pos) -> bool {
    let fx = q.x as f32 / sp.w as f32;
    let in_castle = g.castle.is_some_and(|c| c.contains(q));
    let edge = q.x == sp.w - 1 || q.y == 0 || q.y == sp.h - 1 || q.x == 0;
    match sp.layout {
        Layout::March => match zone {
            Zone::Front => (0.33..0.62).contains(&fx),
            Zone::Mid => (0.5..0.82).contains(&fx),
            Zone::Rear => fx >= 0.72,
            Zone::Castle => in_castle,
            Zone::Throne => Some(q) == g.throne,
            Zone::Edge => edge && fx > 0.6,
        },
        Layout::Defend => {
            let c = g.starts[0];
            let d = q.manhattan(c) as f32 / ((sp.w + sp.h) as f32 / 2.0);
            match zone {
                Zone::Front => (0.3..0.5).contains(&d),
                Zone::Mid => (0.42..0.68).contains(&d),
                Zone::Rear => d >= 0.6,
                Zone::Castle => in_castle,
                Zone::Throne => Some(q) == g.throne,
                Zone::Edge => edge,
            }
        }
    }
}

/// Picks free tiles in `zone` for `n` units of `class`.
fn place(g: &Generated, sp: &MapSpec, zone: Zone, class: Class, n: usize, taken: &mut Vec<Pos>, rng: &mut Rng) -> Vec<Pos> {
    let mut cands: Vec<Pos> = g
        .reachable
        .iter()
        .copied()
        .filter(|q| zone_ok(g, sp, zone, *q))
        .filter(|q| g.map.at(*q).move_cost(class.move_type()).is_some() && g.map.at(*q) != Terrain::Village)
        .filter(|q| !taken.contains(q) && g.starts.iter().all(|s| s.manhattan(*q) >= 5))
        .collect();
    cands.sort();
    // Fall back to anywhere on the enemy side if the zone is too crowded.
    if cands.len() < n && zone != Zone::Throne {
        let more: Vec<Pos> = g
            .reachable
            .iter()
            .copied()
            .filter(|q| g.map.at(*q).move_cost(class.move_type()).is_some() && !taken.contains(q) && g.starts.iter().all(|s| s.manhattan(*q) >= 7))
            .collect();
        cands.extend(more);
        cands.sort();
        cands.dedup();
    }
    let mut out = Vec::new();
    for _ in 0..n {
        if cands.is_empty() {
            break;
        }
        let i = rng.next_u64() as usize % cands.len();
        let q = cands.swap_remove(i);
        taken.push(q);
        out.push(q);
    }
    out
}

fn throne_of(map: &Map) -> Option<Pos> {
    (0..map.height).flat_map(|y| (0..map.width).map(move |x| Pos::new(x, y))).find(|q| map.at(*q) == Terrain::Throne)
}

fn objective(goal: Goal, map: &Map) -> Objective {
    match goal {
        Goal::Boss => Objective::Boss,
        Goal::Rout => Objective::Rout,
        Goal::Survive(n) => Objective::Survive(n),
        Goal::Seize => Objective::Seize(throne_of(map).expect("seize map needs a throne")),
    }
}

/// Builds the concrete map and placed units for chapter `n`.
/// The region each chapter takes place in (drawing palette).
pub fn biome(n: usize) -> super::terrain::Biome {
    use super::terrain::Biome::*;
    match n {
        0..=2 => Meadow,
        3 | 4 => Marsh,
        5 => Meadow,
        6 | 7 => Snow,
        8..=11 => Autumn,
        12 => Ash,
        13 | 14 => Desert,
        15 | 16 => Ash,
        17..=19 => Snow,
        20 | 21 => Marsh,
        _ => Snow,
    }
}

/// Which pre-expansion chapter (0..16) a chapter of the 24-chapter campaign reuses.
fn legacy(n: usize) -> Option<usize> {
    Some(match n {
        0..=4 => n,
        6 => 5,
        7 => 6,
        9 => 7,
        11 => 8,
        12 => 9,
        16 => 10,
        18 => 11,
        19 => 12,
        20 => 13,
        22 => 14,
        23 => 15,
        _ => return None,
    })
}

/// Computer-controlled green allies that fight beside the player in chapter `n`.
pub fn allies_for(n: usize) -> Vec<Squad> {
    use Class::*;
    use ItemId::*;
    let a = |name, class, level, items, count| Squad { name, class, level, items, count, zone: Zone::Front, ai: AiMode::Aggressive };
    let g = |name, class, level, items, count| Squad { name, class, level, items, count, zone: Zone::Front, ai: AiMode::Guard };
    match n {
        2 => vec![g("Hollowmere Militia", Soldier, 2, &[IronLance], 2), g("Hollowmere Bow", Archer, 2, &[ShortBow], 1)],
        5 => vec![g("Ashford Guard", Soldier, 5, &[SteelLance], 3), g("Ashford Bow", Archer, 5, &[ShortBow], 1)],
        8 => vec![g("Captain Marta", Knight, 10, &[SteelLance, Javelin], 1), a("Dawnhold Militia", Soldier, 8, &[SteelLance], 3), a("Dawnhold Bow", Archer, 8, &[SteelBow], 2)],
        11 => vec![g("Captain Marta", General, 2, &[SteelLance, Javelin], 1), g("Dawnhold Militia", Halberdier, 1, &[SteelLance], 2), g("Dawnhold Bow", Sniper, 1, &[SteelBow], 1)],
        13 => vec![a("Khadra", Paladin, 6, &[SteelLance, Javelin], 1), a("Sand Rider", Paladin, 3, &[SteelLance], 2), a("Dune Archer", Sniper, 3, &[SteelBow], 2)],
        14 => vec![a("Khadra", Paladin, 7, &[SteelLance, Javelin], 1), a("Sand Rider", Paladin, 4, &[SteelSword], 2), a("Dune Archer", Sniper, 4, &[Longbow], 1)],
        17 => vec![g("Ashen Knight", General, 5, &[SteelLance], 2), g("Ashen Blade", Hero, 5, &[SteelSword], 1)],
        21 => vec![a("Ashen Knight", General, 8, &[SilverLance], 2), a("Ashen Blade", Hero, 8, &[SilverSword], 1), a("Ashen Bow", Sniper, 8, &[Longbow], 1)],
        _ => vec![],
    }
}

/// Free tiles 2-4 steps from the player's start tiles, for allied troops.
fn place_allies(map: &Map, starts: &[Pos], enemies: &[Unit], squads: &[Squad], seed: u64) -> Vec<Unit> {
    let mut rng = Rng::new(seed ^ 0x5EED_A11E);
    let mut taken: Vec<Pos> = starts.to_vec();
    taken.extend(enemies.iter().map(|e| e.pos));
    let mut out = Vec::new();
    for sqd in squads {
        for _ in 0..sqd.count {
            let mut cands: Vec<Pos> = (0..map.height)
                .flat_map(|y| (0..map.width).map(move |x| Pos::new(x, y)))
                .filter(|q| {
                    let d = starts.iter().map(|s| s.manhattan(*q)).min().unwrap_or(99);
                    (2..=4).contains(&d) && !taken.contains(q) && map.at(*q).move_cost(sqd.class.move_type()).is_some() && !matches!(map.at(*q), Terrain::Village | Terrain::Chest)
                })
                .filter(|q| enemies.iter().all(|e| e.pos.manhattan(*q) >= 4))
                .collect();
            cands.sort();
            if cands.is_empty() {
                break;
            }
            let q = cands.swap_remove(rng.next_u64() as usize % cands.len());
            taken.push(q);
            out.push(Unit::generic(sqd.name, sqd.class, Team::Ally, sqd.level, sqd.items, q).with_ai(sqd.ai));
        }
    }
    out
}

pub fn setup(n: usize) -> Setup {
    let def = chapter(n);
    match def.field {
        Field::Fixed { rows, starts, enemies, reinforcements, villages } => {
            let map = Map::from_rows(&rows);
            let objective = objective(def.goal, &map);
            let chests = chest_rewards(n, &map);
            let allies = place_allies(&map, &starts, &enemies, &allies_for(n), n as u64);
            Setup { map, chests, fog: fog_chapter(n), starts, enemies, reinforcements, villages, objective, allies }
        }
        Field::Generated { spec: sp, squads, named, reinforcements, rewards } => {
            let g = mapgen::generate(&sp);
            // Enemy numbers follow the map size.
            let f = match def.tier {
                Tier::Small => 0.6,
                Tier::Medium => 0.85,
                Tier::Large => 1.0,
                Tier::ExtraLarge => 1.25,
            };
            let scaled = |n: usize| ((n as f32 * f).round() as usize).max(1);
            let mut rng = Rng::new(sp.seed ^ 0xA5A5);
            let mut taken: Vec<Pos> = Vec::new();
            let mut enemies = Vec::new();
            for (u, zone) in named {
                let at = place(&g, &sp, zone, u.class, 1, &mut taken, &mut rng);
                let mut u = u;
                u.pos = at.first().copied().unwrap_or(Pos::new(sp.w - 2, sp.h / 2));
                enemies.push(u);
            }
            for sqd in squads {
                for at in place(&g, &sp, sqd.zone, sqd.class, scaled(sqd.count), &mut taken, &mut rng) {
                    enemies.push(Unit::generic(sqd.name, sqd.class, Team::Enemy, sqd.level, sqd.items, at).with_ai(sqd.ai));
                }
            }
            let mut reinf = Vec::new();
            for (turn, sqd) in reinforcements {
                let mut taken_r = taken.clone();
                for at in place(&g, &sp, sqd.zone, sqd.class, scaled(sqd.count), &mut taken_r, &mut rng) {
                    reinf.push((turn, Unit::generic(sqd.name, sqd.class, Team::Enemy, sqd.level, sqd.items, at).with_ai(sqd.ai)));
                }
            }
            let villages = g.villages.iter().copied().zip(rewards).collect();
            let objective = objective(def.goal, &g.map);
            let chests = chest_rewards(n, &g.map);
            let allies = place_allies(&g.map, &g.starts, &enemies, &allies_for(n), sp.seed);
            Setup { map: g.map, chests, fog: fog_chapter(n), starts: g.starts, enemies, reinforcements: reinf, villages, objective, allies }
        }
    }
}

/// Chapters with fog of war: marsh mist, a blizzard, a night landing.
pub fn fog_chapter(n: usize) -> bool {
    matches!(n, 4 | 18 | 20)
}

/// Chance (percent) of each kind of skirmish / Daily reward, by story stage
/// (Chapters 1-7, 8-13, 14-24). Rows add up to 100.
#[derive(Clone, Copy, Debug)]
pub struct RewardOdds {
    pub gold: u32,
    pub vulnerary: u32,
    pub elixir: u32,
    /// Door Key or Chest Key, half each.
    pub key: u32,
    /// Village smith (repairs the visitor's weapons); villages only.
    pub smith: u32,
    /// A weapon from the stage's list, all equally likely.
    pub weapon: u32,
    pub seal: u32,
}

pub const VILLAGE_ODDS: [RewardOdds; 3] = [
    RewardOdds { gold: 40, vulnerary: 25, elixir: 5, key: 5, smith: 5, weapon: 20, seal: 0 },
    RewardOdds { gold: 35, vulnerary: 15, elixir: 10, key: 5, smith: 5, weapon: 25, seal: 5 },
    RewardOdds { gold: 30, vulnerary: 10, elixir: 10, key: 5, smith: 5, weapon: 30, seal: 10 },
];

pub const CHEST_ODDS: [RewardOdds; 3] = [
    RewardOdds { gold: 20, vulnerary: 10, elixir: 10, key: 5, smith: 0, weapon: 55, seal: 0 },
    RewardOdds { gold: 15, vulnerary: 5, elixir: 10, key: 5, smith: 0, weapon: 55, seal: 10 },
    RewardOdds { gold: 10, vulnerary: 5, elixir: 10, key: 5, smith: 0, weapon: 55, seal: 15 },
];

/// Weapons a skirmish reward can be, by story stage (equal chance each).
pub fn reward_weapons(stage: usize) -> &'static [ItemId] {
    use ItemId::*;
    match stage {
        0 => &[SteelSword, SteelLance, SteelAxe, SteelBow, Blaze, Javelin, HandAxe],
        1 => &[SilverSword, SilverLance, SilverAxe, Longbow, Blaze, Thunderbolt, Renew],
        _ => &[SilverSword, SilverLance, SilverAxe, KeenSword, Longbow, Inferno, Stormcall, Renew],
    }
}

/// Story stage of chapter `n` (0-based) for reward odds: 0 = Ch 1-7, 1 = Ch 8-13, 2 = Ch 14-24.
pub fn reward_stage(n: usize) -> usize {
    match n {
        0..=6 => 0,
        7..=12 => 1,
        _ => 2,
    }
}

/// A random skirmish reward for chapter `n` (0-based) and army level `lvl`, using
/// the village or chest odds above.
pub fn random_reward(n: usize, lvl: i32, chest: bool, rng: &mut Rng) -> Reward {
    use ItemId::*;
    let stage = reward_stage(n);
    let o = if chest { CHEST_ODDS[stage] } else { VILLAGE_ODDS[stage] };
    let mut roll = (rng.next_u64() % 100) as u32;
    let mut pick = |chance: u32| {
        if roll < chance {
            true
        } else {
            roll -= chance;
            false
        }
    };
    if pick(o.gold) {
        return Reward::Gold(300 + 50 * lvl + 50 * (rng.next_u64() % 6) as i32);
    }
    if pick(o.vulnerary) {
        return Reward::Item(Vulnerary);
    }
    if pick(o.elixir) {
        return Reward::Item(Elixir);
    }
    if pick(o.key) {
        return Reward::Item(if rng.next_u64().is_multiple_of(2) { DoorKey } else { ChestKey });
    }
    if pick(o.smith) {
        return Reward::Repair;
    }
    if pick(o.weapon) {
        let list = reward_weapons(stage);
        return Reward::Item(list[(rng.next_u64() % list.len() as u64) as usize]);
    }
    Reward::Item(MasterSeal)
}

/// Rewards for every chest tile on the map, in reading order.
fn chest_rewards(n: usize, map: &Map) -> Vec<(Pos, Reward)> {
    use ItemId::*;
    let pool = [
        Reward::Item(Elixir),
        Reward::Gold(1500 + 250 * n as i32),
        Reward::Item(MasterSeal),
        Reward::Item(if n < 11 { SteelSword } else { SilverSword }),
        Reward::Item(if n < 11 { SteelLance } else { SilverLance }),
        Reward::Item(if n < 11 { Blaze } else { Inferno }),
    ];
    let mut out = Vec::new();
    for y in 0..map.height {
        for x in 0..map.width {
            if map.at(Pos::new(x, y)) == Terrain::Chest {
                let mut r = pool[(n + out.len()) % pool.len()];
                // Gold found in the final battle could never be spent: a Power Ring, usable on the spot.
                if n + 1 == CHAPTER_COUNT && matches!(r, Reward::Gold(_)) {
                    r = Reward::Item(PowerRing);
                }
                out.push((Pos::new(x, y), r));
            }
        }
    }
    out
}

pub fn chapter(n: usize) -> ChapterDef {
    use Class::*;
    use ItemId::*;
    use Zone::*;
    let Some(o) = legacy(n) else {
        let mut d = new_chapter(n);
        if fog_chapter(n) {
            d.intro.push(l("", "Fog of war: you can only see enemies near your units. Thieves and fliers see farther."));
        }
        return d;
    };
    let mut d = chapter_base(o);
    act_markers(n, &mut d);
    // New recruits: cavalry, a thief and a pegasus knight.
    match o {
        2 => {
            d.joins.push(ally("Garrett", Cavalier, 4, s(24, 8, 6, 7, 4, 7, 1), s(80, 45, 40, 45, 35, 30, 15), &[IronLance, IronSword]));
            d.intro.insert(1, l("Garrett", "Garrett, Hollowmere's last rider. My horse and I are yours, my lord. We're fast on open ground, slower in the woods."));
        }
        3 => {
            d.joins.push(ally("Pip", Thief, 3, s(18, 5, 8, 12, 7, 3, 2), s(60, 35, 50, 65, 50, 15, 25), &[IronSword, ChestKey]));
            d.intro.insert(1, l("Pip", "Name's Pip. I can open any lock in that keep, and lift a purse or two off the guards. Thieves move freely in the dark, too."));
        }
        5 => {
            d.joins.push(ally("Skye", PegasusKnight, 5, s(20, 7, 9, 13, 8, 5, 8), s(60, 40, 45, 60, 55, 15, 40), &[IronLance, Javelin]));
            d.intro.insert(1, l("Skye", "Skye, of the cloud riders! My pegasus can fly over these peaks. Just keep me away from their archers. Arrows are our bane."));
        }
        _ => {}
    }
    if fog_chapter(n) {
        d.intro.push(l("", "Fog of war: you can only see enemies near your units. Thieves and fliers see farther."));
    }
    // Enemy cavalry and fliers.
    if let Field::Generated { squads, .. } = &mut d.field {
        let extra: &[Squad] = match o {
            4 => &[sq("Cavalier", Cavalier, 5, &[IronLance], 2, Mid)],
            5 => &[sq("Pegasus Knight", PegasusKnight, 6, &[IronLance], 2, Rear)],
            7 => &[sq("Paladin", Paladin, 2, &[SteelSword], 2, Mid)],
            8 => &[sq("Falcon Knight", FalconKnight, 3, &[SteelLance], 2, Rear)],
            9 => &[sq("Paladin", Paladin, 4, &[SteelLance], 2, Front), sq("Falcon Knight", FalconKnight, 4, &[SteelLance], 2, Mid)],
            11 | 13 => &[sq("Pale Rider", Paladin, 7, &[SilverLance], 2, Mid), sq("Pale Wing", FalconKnight, 7, &[SteelLance], 2, Rear)],
            14 | 15 => &[sq("Pale Rider", Paladin, 10, &[SilverLance], 2, Mid), sq("Pale Wing", FalconKnight, 10, &[SilverLance], 2, Mid)],
            _ => &[],
        };
        squads.extend_from_slice(extra);
    }
    d
}

fn chapter_base(n: usize) -> ChapterDef {
    use Class::*;
    use ItemId::*;
    use Zone::*;
    match n {
        0 => ChapterDef {
            title: "The Ashford Crossing",
            field: Field::Fixed {
                rows: [
                "MMM..FF..~~..MMM",
                "MM...VF..~~...TM",
                "M..F.....==.F..M",
                "..FF..M..~~..F..",
                "......MM.~~.....",
                "..T......~~..FF.",
                ".F...F...==...F.",
                ".....FF..~~.M...",
                "..M......~~.MM..",
                "..MM..F..~~.....",
                "...T....F==..F..",
                "........FF~~~...",
            ],
            starts: vec![p(1, 10), p(2, 10), p(0, 10), p(1, 11), p(0, 11), p(2, 11), p(3, 11), p(0, 9)],
            enemies: vec![
                // A gentle first battle: two raiders come at you, the rest hold their ground
                // until you approach (Guard), so the army fights a few at a time.
                e("Brigand", Brigand, 1, &[IronAxe], 6, 3),
                e("Brigand", Brigand, 1, &[IronAxe], 6, 7),
                e("Soldier", Soldier, 1, &[IronLance], 11, 6).with_ai(AiMode::Guard),
                e("Soldier", Soldier, 1, &[IronLance], 11, 2).with_ai(AiMode::Guard),
                e("Sellsword", Mercenary, 1, &[IronSword], 13, 10).with_ai(AiMode::Guard),
                e("Bowman", Archer, 1, &[ShortBow], 12, 7).with_ai(AiMode::Guard),
                Unit::new("Varga", Warlord, Team::Enemy, 4, s(26, 7, 4, 3, 2, 5, 1), Stats::default(), &[Cleaver], p(14, 1)).boss(),
            ],
            reinforcements: vec![],
            villages: vec![(p(5, 1), Reward::Item(Vulnerary))],
            },
            goal: Goal::Boss,
            tier: Tier::Small,
            joins: vec![],
            intro: vec![
                l("", "The realm of Emberfall. For three hundred years the Dawn Flame burned in the capital, and the kingdom knew peace."),
                l("", "Then the Ashen Legion came out of the north. Their king, Morvaine, put out the Flame in a single night."),
                l("", "Kael, heir of the Ashford March, rides south with what is left of his household guard."),
                l("Brenna", "The bridges at Ashford are held, my lord. Raiders flying Legion colours."),
                l("Kael", "Then we take them back. If the March falls, there is nothing between Morvaine and the southern villages."),
                l("Varga", "Hah! A boy and a handful of guards? Bring me his head, and the bounty is yours!"),
                l("Liese", "Stay near me and I can keep you standing. Please don't do anything reckless."),
            ],
            outro: vec![
                l("Varga", "Morvaine... will burn... you all..."),
                l("Orrin", "His orders bear the Legion seal. They want the old roads south kept open."),
                l("Kael", "Then we close them. We make for the Ember Woods and the free villages beyond."),
            ],
            talks: vec![],
            reward_gold: 1800,
        },
        1 => ChapterDef {
            title: "Ember Woods",
            field: Field::Fixed {
                rows: [
                "FF..FFF...FF..FF",
                "F...F.....F...MF",
                "..FF..V..FFF....",
                ".F...FF.......F.",
                "...F....FF..F...",
                "..F..M....F...FF",
                ".....MM.F...F...",
                "..F......F..FF..",
                ".FF..F.......V..",
                "....FFF..FF.....",
                "F.......F...F.FF",
                "FF..F..FF....FFF",
            ],
            starts: vec![p(1, 5), p(0, 5), p(1, 6), p(0, 6), p(1, 4), p(0, 4), p(1, 7), p(0, 7)],
            enemies: vec![
                // Eased after playtesting: fewer, weaker brigands; no Hexer; one late reinforcement.
                e("Brigand", Brigand, 2, &[IronAxe], 5, 3),
                e("Brigand", Brigand, 2, &[IronAxe], 6, 7),
                e("Brigand", Brigand, 3, &[HandAxe], 9, 4),
                e("Archer", Archer, 2, &[ShortBow], 8, 6),
                // Dain is a reluctant hire: he holds his ground instead of hunting Kael.
                Unit::new("Dain", Mercenary, Team::Enemy, 5, s(23, 7, 11, 10, 4, 5, 1), s(80, 40, 55, 55, 30, 25, 15), &[SteelSword], p(8, 5)).talkable().with_ai(AiMode::Guard),
                e("Brigand", Brigand, 3, &[IronAxe], 12, 6),
                e("Brigand", Brigand, 2, &[IronAxe], 13, 3),
                Unit::generic("Grell", Fighter, Team::Enemy, 6, &[SteelAxe, HandAxe], p(14, 7)).boss(),
            ],
            // Three low-level brigands on Normal and Hard, two on Easy (see `battle`).
            reinforcements: vec![
                (4, e("Brigand", Brigand, 1, &[IronAxe], 15, 10)),
                (4, e("Brigand", Brigand, 1, &[IronAxe], 15, 0)),
                (5, e("Brigand", Brigand, 1, &[HandAxe], 15, 9)),
                (5, e("Brigand", Brigand, 1, &[IronAxe], 15, 1)),
            ],
            villages: vec![(p(6, 2), Reward::Item(Elixir)), (p(13, 8), Reward::Gold(1000))],
            },
            goal: Goal::Rout,
            tier: Tier::Small,
            joins: vec![ally("Holt", Fighter, 4, s(28, 9, 5, 6, 3, 4, 0), s(90, 60, 35, 35, 30, 25, 5), &[IronAxe, HandAxe])],
            intro: vec![
                l("", "The Ember Woods. Bandit gangs have grown bold since the Flame went out."),
                l("Holt", "You're the Ashford lad? I'm Holt. The brigands burned my mill, and I'd like to return the favour."),
                l("Kael", "Glad to have you. What are we up against?"),
                l("Holt", "Grell's gang. And a hired sword they brought in from the coast, name of Dain. He doesn't look happy about the company he's keeping."),
                l("Tamsin", "If he's only in it for the coin, maybe he can be talked round."),
                l("", "Hint: move Kael next to Dain and choose Talk."),
            ],
            outro: vec![
                l("Holt", "The woods will breathe easier tonight."),
                l("Kael", "Scouts say the Legion is marching on Hollowmere. The village has no walls to speak of."),
                l("Brenna", "Then we'll be its wall."),
            ],
            talks: vec![(
                "Dain",
                vec![
                    l("Kael", "You don't fight like a bandit. Why are you with them?"),
                    l("Dain", "Grell paid in advance. Then he started burning farms with children still inside."),
                    l("Kael", "Then stop taking his gold. Fight with us. We pay worse, but we sleep better."),
                    l("Dain", "...Ha. Fair enough. My sword is yours, Ashford."),
                ],
            )],
            reward_gold: 2200,
        },
        2 => ChapterDef {
            title: "Hollowmere Must Stand",
            field: Field::Fixed {
                rows: [
                "MM..FF....FF..MM",
                "M......FF......M",
                "..F..........F..",
                "....V..##..V....",
                ".F....#,,#....F.",
                "......#,,#......",
                "..F...##G##..F..",
                "......T..T......",
                ".V..F......F..V.",
                "....F..T.....F..",
                "M.......FF.....M",
                "MM....FFFF....MM",
            ],
            starts: vec![p(7, 7), p(8, 7), p(6, 7), p(9, 7), p(7, 8), p(8, 8), p(6, 8), p(9, 8), p(7, 9), p(8, 9)],
            enemies: vec![
                e("Brigand", Brigand, 4, &[IronAxe], 2, 1),
                e("Brigand", Brigand, 4, &[IronAxe], 13, 1),
                e("Fighter", Fighter, 3, &[IronAxe], 7, 1),
                e("Soldier", Soldier, 4, &[IronLance], 4, 0),
                e("Soldier", Soldier, 4, &[Javelin], 11, 0),
                e("Archer", Archer, 3, &[ShortBow], 1, 2),
                e("Archer", Archer, 3, &[ShortBow], 14, 2),
                e("Knight", Knight, 4, &[IronLance], 8, 2),
                Unit::generic("Sable", Mercenary, Team::Enemy, 6, &[SteelSword], p(8, 0)),
            ],
            // Eased after playtesting: 5 reinforcements instead of 8, and only one from behind.
            reinforcements: vec![
                (2, e("Brigand", Brigand, 3, &[IronAxe], 0, 5)),
                (3, e("Soldier", Soldier, 3, &[IronLance], 15, 9)),
                (3, e("Soldier", Soldier, 3, &[IronLance], 0, 9)),
                (4, e("Brigand", Brigand, 3, &[IronAxe], 15, 5)),
                (5, e("Fighter", Fighter, 3, &[HandAxe], 7, 11)),
                (5, e("Mercenary", Mercenary, 4, &[IronSword], 0, 2)),
            ],
            villages: vec![
                (p(4, 3), Reward::Item(Vulnerary)),
                (p(11, 3), Reward::Item(SteelLance)),
                (p(1, 8), Reward::Gold(1500)),
                (p(14, 8), Reward::Item(Elixir)),
            ],
            },
            goal: Goal::Survive(6),
            tier: Tier::Small,
            joins: vec![ally("Sera", Knight, 5, s(22, 8, 5, 3, 3, 12, 2), s(85, 45, 35, 25, 35, 45, 15), &[IronLance, Javelin])],
            intro: vec![
                l("", "Hollowmere. A village of farmers and one tired old keep."),
                l("Sera", "Lord Kael! Sera, last knight of the Hollowmere watch. The Legion's vanguard will be here by dusk."),
                l("Kael", "How long until the villagers are clear of the valley?"),
                l("Sera", "Six turns of the watch, perhaps. They're slow, there are children and carts..."),
                l("Kael", "Then we hold for six. Everyone, dig in around the keep. Nobody gets past."),
                l("Sable", "Burn the village. Leave nothing the boy can use."),
            ],
            outro: vec![
                l("Sera", "The last cart is over the ridge. They're safe... because of you."),
                l("Orrin", "Look at these maps the Legion left behind. Saltmarsh Keep is their staging fort."),
                l("Kael", "If we take Saltmarsh, we cut their supply line to the south. We march at dawn."),
            ],
            talks: vec![],
            reward_gold: 2600,
        },
        3 => ChapterDef {
            title: "Saltmarsh Keep",
            field: Field::Fixed {
                rows: [
                "~~~~....FF.#####",
                "~~~...F....#,,H#",
                "~~.......F.#CP,#",
                "~...FF.....,,,,#",
                "~.......T..#,,,#",
                "....F......##G##",
                "......FF........",
                "..F.......F.....",
                "~.....T.....FF..",
                "~~.F.....F......",
                "~~~.....V.....F.",
                "~~~~..FF....F...",
            ],
            starts: vec![p(4, 10), p(5, 10), p(4, 11), p(5, 11), p(3, 10), p(6, 10), p(3, 9), p(2, 9), p(7, 10), p(6, 11)],
            enemies: vec![
                // Eased after playtesting: lower levels, fewer steel weapons, one archer less.
                e("Soldier", Soldier, 4, &[IronLance], 12, 3),
                e("Soldier", Soldier, 4, &[IronLance], 13, 4),
                e("Mage", Mage, 4, &[Ember], 12, 1),
                e("Archer", Archer, 4, &[ShortBow], 13, 2),
                e("Fighter", Fighter, 4, &[SteelAxe], 8, 4),
                e("Brigand", Brigand, 4, &[HandAxe], 5, 3),
                e("Mercenary", Mercenary, 4, &[IronSword], 9, 7),
                e("Mercenary", Mercenary, 3, &[IronSword], 10, 7),
                // Ilse serves the Legion unwillingly: she holds her post rather than charge.
                Unit::new("Ilse", Mage, Team::Enemy, 6, s(20, 9, 8, 8, 4, 3, 8), s(55, 60, 50, 50, 35, 15, 50), &[Spark, Ember], p(10, 2)).talkable().with_ai(AiMode::Guard),
                Unit::generic("Hask", Knight, Team::Enemy, 7, &[SteelLance, Javelin], p(14, 1)).boss(),
            ],
            reinforcements: vec![
                (6, e("Soldier", Soldier, 4, &[IronLance], 15, 6)),
                (8, e("Knight", Knight, 4, &[IronLance], 15, 6)),
            ],
            villages: vec![(p(8, 10), Reward::Item(MasterSeal))],
            },
            goal: Goal::Seize,
            tier: Tier::Small,
            joins: vec![],
            intro: vec![
                l("", "Saltmarsh Keep, a grey fortress above the tidal flats. Its stores feed the Legion's whole southern army."),
                l("Kael", "If I take the throne room, the garrison will lose heart."),
                l("Dain", "Their commander's Hask. Thick armour, thick head. Hit him with magic."),
                l("Orrin", "There's a mage in their ranks... I know her. Ilse. We studied together at the Dawn College."),
                l("Kael", "Then maybe she'll listen to us."),
                l("", "Hint: Kael can talk to Ilse. Objective: Kael must stand on the throne and choose Seize."),
            ],
            outro: vec![
                l("Kael", "Saltmarsh is ours. Raise the March banner over the gate."),
                l("Ilse", "The Legion shipped prisoners out of here yesterday. They're marching them north along the Drowned Road."),
                l("Liese", "There's a Master Seal in the keep's treasury. A seasoned warrior could grow stronger with it."),
            ],
            talks: vec![(
                "Ilse",
                vec![
                    l("Kael", "Ilse? Orrin says you were the best student the Dawn College ever had."),
                    l("Ilse", "Then Orrin still lies badly. The Legion took the College. I serve or my teachers hang."),
                    l("Kael", "We'll free them. You have my word, as heir of Ashford."),
                    l("Ilse", "...Words are cheap. But yours sound true. Fine. I'm with you."),
                ],
            )],
            reward_gold: 3000,
        },
        4 => ChapterDef {
            title: "The Drowned Road",
            tier: Tier::Medium,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Medium, 501, Theme::Marsh, Layout::March, false, false, 3, 2),
                // Eased after testing (fog makes every enemy a surprise): 9 instead of 13,
                // and one late pair of reinforcements instead of two.
                squads: vec![
                    sq("Brigand", Brigand, 5, &[IronAxe], 3, Front),
                    sq("Soldier", Soldier, 5, &[IronLance], 2, Mid),
                    sq("Archer", Archer, 5, &[ShortBow], 2, Mid),
                    guard("Mage", Mage, 5, &[Ember], 1, Rear),
                    guard("Fighter", Fighter, 6, &[SteelAxe], 1, Rear),
                ],
                named: vec![(boss("Oskar", Fighter, 8, &[SteelAxe, HandAxe]), Rear)],
                reinforcements: vec![(6, sq("Brigand", Brigand, 5, &[IronAxe], 2, Edge))],
                rewards: vec![Reward::Item(Vulnerary), Reward::Gold(1500), Reward::Item(SteelSword)],
            },
            joins: vec![ally("Wren", Cleric, 5, s(19, 7, 6, 10, 8, 3, 9), s(55, 50, 35, 60, 55, 15, 50), &[Mend, Vulnerary])],
            intro: vec![
                l("", "South of Saltmarsh the old causeway sinks into the fens. The Legion uses it to march prisoners north."),
                l("Wren", "Please! You're the March lord? They took everyone from my village. They're dragging them up the Drowned Road!"),
                l("Kael", "Then we'll get them back. Can you fight?"),
                l("Wren", "I trained at the Dawn Chapel with Liese. I can heal, and I run very fast."),
                l("Liese", "Wren! Thank the Flame you're safe. Stay close to me."),
                l("Oskar", "Prisoners fetch good silver in the north. Nobody touches the cargo."),
            ],
            outro: vec![
                l("", "The prisoners are freed. Among them is a young monk, half frozen. Before he faints, he whispers one word: 'Vigil'."),
                l("Orrin", "The Vigil Monastery, high in the Ironpeaks. If the Legion went there, the monks are in danger."),
                l("Kael", "Then we take the pass."),
            ],
            talks: vec![],
            reward_gold: 2800,
        },
        5 => ChapterDef {
            title: "Ironpeak Pass",
            tier: Tier::Small,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Small, 602, Theme::Highlands, Layout::March, false, false, 2, 3),
                squads: vec![
                    sq("Fighter", Fighter, 7, &[SteelAxe], 3, Front),
                    sq("Mercenary", Mercenary, 7, &[SteelSword], 3, Front),
                    sq("Archer", Archer, 7, &[SteelBow], 3, Mid),
                    sq("Knight", Knight, 7, &[SteelLance], 2, Mid),
                    guard("Mage", Mage, 7, &[Blaze], 2, Rear),
                    guard("Brigand", Brigand, 8, &[SteelAxe], 2, Rear),
                ],
                named: vec![(boss("Thorne", Warlord, 2, &[SilverAxe, HandAxe]), Rear)],
                reinforcements: vec![
                    (3, sq("Fighter", Fighter, 7, &[IronAxe], 2, Edge)),
                    (3, sq("Mage", Mage, 7, &[Ember], 1, Edge)),
                    (6, sq("Archer", Archer, 7, &[SteelBow], 2, Edge)),
                ],
                rewards: vec![Reward::Item(SilverLance), Reward::Item(Elixir)],
            },
            joins: vec![ally("Maeve", Lancer, 7, s(26, 9, 8, 10, 6, 8, 3), s(80, 45, 45, 55, 45, 30, 20), &[SteelLance, Javelin])],
            intro: vec![
                l("", "The Ironpeak Pass. A narrow road through frozen mountains, and the only way to the Vigil Monastery."),
                l("Maeve", "You must be the March lord everyone's whispering about. Maeve. I guided caravans through here until Thorne arrived."),
                l("Kael", "Will you guide an army?"),
                l("Maeve", "If that army is going to knock Thorne off his mountain, gladly."),
                l("Holt", "Axe-folk move well on the peaks. Watch your flanks."),
            ],
            outro: vec![
                l("Thorne", "The Legion... is endless..."),
                l("Maeve", "The pass is open. Listen. The monastery bells have stopped ringing."),
                l("Kael", "Then we climb, and fast."),
            ],
            talks: vec![],
            reward_gold: 3000,
        },
        6 => ChapterDef {
            title: "The Frozen Vigil",
            tier: Tier::Medium,
            goal: Goal::Seize,
            field: Field::Generated {
                spec: spec(Tier::Medium, 703, Theme::Ruins, Layout::March, false, true, 2, 2),
                squads: vec![
                    sq("Soldier", Soldier, 8, &[SteelLance], 3, Front),
                    sq("Mercenary", Mercenary, 8, &[SteelSword], 2, Front),
                    sq("Fighter", Fighter, 8, &[SteelAxe], 2, Mid),
                    sq("Archer", Archer, 8, &[SteelBow], 2, Mid),
                    guard("Knight", Knight, 8, &[SteelLance], 2, Castle),
                    guard("Mage", Mage, 8, &[Blaze], 2, Castle),
                ],
                named: vec![(boss("Vorn", Halberdier, 3, &[SilverLance, Javelin]), Throne)],
                reinforcements: vec![(5, sq("Soldier", Soldier, 8, &[IronLance], 3, Edge))],
                rewards: vec![Reward::Item(MasterSeal), Reward::Repair],
            },
            joins: vec![ally("Aldous", Bishop, 3, s(26, 10, 8, 9, 8, 5, 14), s(45, 50, 35, 40, 45, 15, 55), &[Mend, Ember])],
            intro: vec![
                l("", "The Vigil Monastery clings to the mountainside. For a thousand years its monks have kept the histories of Emberfall."),
                l("Aldous", "Lord Kael... I am Aldous, last abbot of the Vigil. The Legion holds the chapel, and they are burning our books."),
                l("Kael", "What could Morvaine want with old books?"),
                l("Aldous", "Not the books. What is written in them. Take back the chapel and I will show you."),
                l("", "Objective: Kael must stand on the chapel altar (the throne) and choose Seize."),
            ],
            outro: vec![
                l("Aldous", "Here. The oldest chronicle. It says the Dawn Flame was never just a symbol of kings. It was a seal."),
                l("Ilse", "A seal? Against what?"),
                l("Aldous", "Against something in the far north. The rest of the page is torn out. I fear Morvaine tore it."),
                l("Kael", "Then we'll ask Morvaine. The Ashen Wall is all that stands between us and the capital."),
            ],
            talks: vec![],
            reward_gold: 3200,
        },
        7 => ChapterDef {
            title: "The Ashen Wall",
            tier: Tier::Large,
            goal: Goal::Rout,
            field: Field::Generated {
                spec: spec(Tier::Large, 804, Theme::Grass, Layout::March, true, false, 2, 3),
                squads: vec![
                    sq("Warrior", Warrior, 2, &[SteelAxe], 3, Front),
                    sq("Halberdier", Halberdier, 2, &[SteelLance], 3, Front),
                    sq("Hero", Hero, 1, &[SteelSword], 2, Mid),
                    sq("General", General, 2, &[SteelLance], 3, Mid),
                    sq("Sniper", Sniper, 2, &[SteelBow], 2, Rear),
                    sq("Sage", Sage, 2, &[Blaze], 2, Rear),
                ],
                named: vec![(boss("Vex", Hero, 5, &[SilverSword]), Rear)],
                reinforcements: vec![(3, sq("Hero", Hero, 1, &[SteelSword], 2, Edge)), (5, sq("Warrior", Warrior, 2, &[SteelAxe], 1, Edge)), (5, sq("Sage", Sage, 2, &[Ember], 1, Edge))],
                rewards: vec![Reward::Item(SilverSword), Reward::Item(Elixir)],
            },
            joins: vec![ally("Bram", General, 3, s(30, 12, 9, 5, 4, 16, 5), s(70, 35, 30, 15, 25, 35, 15), &[SteelLance, SteelAxe])],
            intro: vec![
                l("", "The Ashen Wall. Black stone and a frozen moat, raised in a single season by Morvaine's sorcery."),
                l("Bram", "Ashford's boy, grown up. I served your grandfather. The name's Bram. The Legion forgot to finish me off."),
                l("Kael", "General Bram! Will you stand with us?"),
                l("Bram", "Stand? Lad, I'll stand in front of you. That's what armour is for."),
                l("Vex", "So this is the little lord. Kill every one of them. Leave none to sing about it."),
            ],
            outro: vec![
                l("Vex", "Morvaine... promised me... a kingdom..."),
                l("Bram", "Past this wall runs the Cinder River. He'll try to burn the bridge with us on it."),
                l("Kael", "Let him try."),
            ],
            talks: vec![],
            reward_gold: 3500,
        },
        8 => ChapterDef {
            title: "The Burning Bridge",
            tier: Tier::Large,
            goal: Goal::Survive(7),
            field: Field::Generated {
                spec: spec(Tier::Large, 905, Theme::Woods, Layout::March, true, false, 2, 4),
                squads: vec![
                    sq("Warrior", Warrior, 3, &[SteelAxe], 3, Front),
                    sq("Hero", Hero, 3, &[SteelSword], 3, Mid),
                    sq("Halberdier", Halberdier, 3, &[SteelLance], 3, Mid),
                    sq("Sage", Sage, 3, &[Blaze], 2, Mid),
                    sq("Sniper", Sniper, 3, &[Longbow], 2, Rear),
                ],
                named: vec![
                    (Unit::new("Corvin", Sniper, Team::Enemy, 4, s(27, 10, 13, 12, 5, 7, 5), s(70, 45, 55, 50, 30, 20, 20), &[SteelBow, Longbow], p(0, 0)).talkable(), Front),
                    (Unit::generic("Ruk", Warrior, Team::Enemy, 6, &[SilverAxe], p(0, 0)), Mid),
                ],
                reinforcements: vec![
                    (2, sq("Hero", Hero, 2, &[SteelSword], 2, Edge)),
                    (3, sq("General", General, 3, &[SteelLance], 2, Edge)),
                    (4, sq("Sage", Sage, 3, &[Blaze], 2, Edge)),
                    (5, sq("Warrior", Warrior, 3, &[SteelAxe], 3, Edge)),
                    (6, sq("Halberdier", Halberdier, 4, &[SteelLance], 2, Edge)),
                ],
                rewards: vec![Reward::Item(Renew), Reward::Gold(2500)],
            },
            joins: vec![],
            intro: vec![
                l("", "The Cinder River. Stone bridges, and on the far bank the whole strength of the Legion's field army."),
                l("Ruk", "Hold them at the river! When the sorcerers finish the ritual, every bridge burns!"),
                l("Ilse", "The ritual needs seven turns. If we survive that long, it collapses and their army is stranded."),
                l("Kael", "Then we hold. Bram, Sera, plug the bridges. Archers and mages behind them."),
                l("Captain Marta", "The Dawnhold militia will hold the near bank. You promised us our city, Lord Kael. We came to collect."),
                l("Tamsin", "There's a Legion sniper out there who keeps missing on purpose. I think he wants out."),
                l("", "Hint: Corvin can be recruited if Kael talks to him."),
            ],
            outro: vec![
                l("", "The ritual collapses. On the far bank the Legion's banners waver, then scatter."),
                l("Corvin", "Dawnhold lies beyond. Marshal Kreth holds the outer city for Morvaine."),
                l("Kael", "Then we take the capital back, street by street."),
            ],
            talks: vec![(
                "Corvin",
                vec![
                    l("Kael", "You've been firing wide all day. Why?"),
                    l("Corvin", "Because I'm from Hollowmere. You saved my mother and sisters. I won't shoot their saviour."),
                    l("Kael", "Then come home. Fight for your village instead of against it."),
                    l("Corvin", "Thought you'd never ask."),
                ],
            )],
            reward_gold: 4000,
        },
        9 => ChapterDef {
            title: "Siege of Dawnhold",
            tier: Tier::ExtraLarge,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::ExtraLarge, 1006, Theme::Ruins, Layout::March, false, true, 3, 3),
                squads: vec![
                    sq("Halberdier", Halberdier, 4, &[SteelLance], 3, Front),
                    sq("Hero", Hero, 4, &[SteelSword], 3, Front),
                    sq("Warrior", Warrior, 4, &[SteelAxe], 2, Mid),
                    sq("Sniper", Sniper, 4, &[SteelBow], 3, Mid),
                    sq("Sage", Sage, 4, &[Blaze], 2, Mid),
                    guard("General", General, 5, &[SilverLance], 3, Castle),
                    guard("Sage", Sage, 5, &[Inferno], 1, Castle),
                ],
                named: vec![
                    (boss("Kreth", General, 7, &[SilverLance, SteelAxe]), Throne),
                    (Unit::new("Rhea", Hero, Team::Enemy, 4, s(31, 11, 13, 13, 7, 9, 5), s(75, 45, 50, 50, 40, 30, 20), &[SilverSword, HandAxe], p(0, 0)).talkable(), Front),
                ],
                reinforcements: vec![(4, sq("Hero", Hero, 4, &[SteelSword], 2, Edge)), (6, sq("General", General, 4, &[SteelLance], 2, Edge))],
                rewards: vec![Reward::Item(MasterSeal), Reward::Gold(3000), Reward::Item(Elixir)],
            },
            joins: vec![],
            intro: vec![
                l("", "Dawnhold, the capital. Its outer district is a maze of broken walls held by the Legion's best."),
                l("Bram", "Marshal Kreth commands here. A cold one. He hanged the city council from the gatehouse."),
                l("Corvin", "There's a captain on the barricades, Rhea. She led the old city guard. They're holding her children."),
                l("Kael", "Then we give her a reason to change sides. Talk first, fight second."),
                l("", "Hint: Kael can talk to Rhea. Objective: defeat Marshal Kreth."),
            ],
            outro: vec![
                l("Kreth", "Fools... the Sovereign is coming... Morvaine was only the herald..."),
                l("Kael", "The Sovereign?"),
                l("Aldous", "The torn page. We need to hear the rest from Morvaine himself."),
            ],
            talks: vec![(
                "Rhea",
                vec![
                    l("Kael", "Captain Rhea. Your city needs its guard back."),
                    l("Rhea", "My children are in Kreth's dungeons. If I lower my sword, they die."),
                    l("Kael", "Maeve and Dain are already in the dungeons. Your children will be free before sunset."),
                    l("Rhea", "...Then my blade belongs to the March. Let's take back Dawnhold."),
                ],
            )],
            reward_gold: 4000,
        },
        10 => ChapterDef {
            title: "Throne of Ash",
            tier: Tier::Medium,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Medium, 1107, Theme::Fortress, Layout::March, false, true, 0, 0),
                squads: vec![
                    sq("Hero", Hero, 6, &[SilverSword], 3, Front),
                    sq("Warrior", Warrior, 6, &[SilverAxe], 2, Front),
                    sq("Halberdier", Halberdier, 6, &[SilverLance], 3, Mid),
                    sq("Sniper", Sniper, 6, &[Longbow], 2, Mid),
                    sq("Sage", Sage, 6, &[Inferno], 2, Rear),
                    guard("General", General, 6, &[SilverLance], 3, Rear),
                ],
                named: vec![(Unit::new("Morvaine", Sorcerer, Team::Enemy, 10, s(42, 15, 13, 10, 6, 10, 14), Stats::default(), &[Umbra], p(0, 0)).boss(), Throne)],
                reinforcements: vec![(3, sq("Hero", Hero, 5, &[SteelSword], 2, Edge)), (5, sq("Sage", Sage, 5, &[Blaze], 2, Edge))],
                rewards: vec![],
            },
            joins: vec![],
            intro: vec![
                l("", "The Ember Throne. Ash lies on the floors like snow. In the great hall, the brazier of the Dawn Flame stands cold."),
                l("Morvaine", "Little lord of Ashford. You've come a long way just to die in the dark."),
                l("Kael", "The Flame isn't dead, Morvaine. It lives in every village that stood when you said it would kneel."),
                l("Morvaine", "Pretty words. Let's see how they burn."),
                l("", "Defeat Morvaine."),
            ],
            outro: vec![
                l("Morvaine", "You think... I wanted this? I only... opened the door..."),
                l("Kael", "What door, Morvaine?"),
                l("Morvaine", "The Flame was a lock. I put it out. Now Vaelith, the Pale Sovereign, will walk south. Laugh, boy. You've won nothing."),
                l("", "Morvaine is dead, but the brazier stays cold. From the north, a bitter wind begins to blow."),
                l("Aldous", "If the Flame was a seal, it must be relit. The chronicle speaks of an Ember Heart, kept in a vault beyond the Frostmarch."),
                l("Kael", "Then we go north. All of us."),
                l("", "END OF ACT I"),
            ],
            talks: vec![],
            reward_gold: 5000,
        },
        11 => ChapterDef {
            title: "The Frostmarch",
            tier: Tier::Large,
            goal: Goal::Survive(8),
            field: Field::Generated {
                spec: spec(Tier::Large, 1208, Theme::Highlands, Layout::Defend, false, false, 4, 4),
                squads: vec![
                    sq("Pale Axe", Warrior, 6, &[SteelAxe], 2, Front),
                    sq("Pale Blade", Hero, 6, &[SteelSword], 2, Front),
                    sq("Pale Knight", General, 6, &[SteelLance], 3, Mid),
                    sq("Pale Blade", Hero, 6, &[SteelSword], 4, Mid),
                    sq("Pale Archer", Sniper, 6, &[SteelBow], 3, Rear),
                    sq("Pale Seer", Sage, 6, &[Blaze], 2, Rear),
                ],
                named: vec![],
                reinforcements: vec![
                    (2, sq("Pale Blade", Hero, 6, &[SteelSword], 3, Edge)),
                    (3, sq("Pale Axe", Warrior, 6, &[SteelAxe], 3, Edge)),
                    (4, sq("Pale Seer", Sage, 6, &[Blaze], 2, Edge)),
                    (5, sq("Pale Knight", General, 7, &[SteelLance], 3, Edge)),
                    (6, sq("Pale Blade", Hero, 7, &[SilverSword], 3, Edge)),
                    (7, sq("Pale Archer", Sniper, 7, &[Longbow], 2, Edge)),
                ],
                rewards: vec![Reward::Item(Elixir), Reward::Item(MasterSeal), Reward::Gold(3000), Reward::Item(SilverAxe)],
            },
            joins: vec![ally("Toma", Warrior, 6, s(40, 15, 10, 10, 5, 10, 3), s(85, 55, 35, 35, 30, 30, 10), &[SilverAxe, SteelBow])],
            intro: vec![
                l("", "ACT II - The Frostmarch. A frozen moor where the old roads vanish under the snow."),
                l("Toma", "Southerners! You'll freeze out here. I'm Toma, of the moor clans. Something is hunting my people. Pale things in armour."),
                l("Kael", "The Sovereign's army. How long until this storm passes?"),
                l("Toma", "Eight turns of the watch, if the spirits are kind. Make a ring around the old forts and hold."),
                l("Bram", "They don't bleed, and they don't run. Stay in formation."),
            ],
            outro: vec![
                l("Toma", "You held. The clans will remember this."),
                l("", "The storm breaks. Beyond the moor, half buried in ice, the Vault of Embers waits."),
            ],
            talks: vec![],
            reward_gold: 4500,
        },
        12 => ChapterDef {
            title: "Vault of Embers",
            tier: Tier::Medium,
            goal: Goal::Seize,
            field: Field::Generated {
                spec: spec(Tier::Medium, 1309, Theme::Ruins, Layout::March, false, true, 3, 3),
                squads: vec![
                    sq("Pale Blade", Hero, 7, &[SilverSword], 3, Front),
                    sq("Pale Axe", Warrior, 7, &[SteelAxe], 2, Front),
                    sq("Pale Knight", General, 7, &[SilverLance], 3, Mid),
                    sq("Pale Archer", Sniper, 7, &[Longbow], 2, Mid),
                    sq("Pale Seer", Sage, 7, &[Blaze], 3, Mid),
                    guard("Pale Knight", General, 8, &[SilverLance], 2, Castle),
                    guard("Pale Seer", Sage, 8, &[Inferno], 2, Castle),
                ],
                named: vec![
                    (boss("Grimhal", Warlord, 8, &[SilverAxe, HandAxe]), Throne),
                    (Unit::new("Seren", Sage, Team::Enemy, 8, s(30, 15, 14, 13, 8, 7, 14), s(55, 55, 45, 45, 35, 15, 45), &[Inferno, Mend], p(0, 0)).talkable(), Mid),
                ],
                reinforcements: vec![(4, sq("Pale Blade", Hero, 7, &[SteelSword], 3, Edge)), (7, sq("Pale Knight", General, 8, &[SteelLance], 3, Edge))],
                rewards: vec![Reward::Item(SilverLance), Reward::Repair, Reward::Item(Elixir)],
            },
            joins: vec![],
            intro: vec![
                l("", "The Vault of Embers. Built by the first kings to guard the Ember Heart, the spark that once lit the Dawn Flame."),
                l("Seren", "Turn back. No one has entered the Vault in four hundred years. I am its keeper, and I will not fail now."),
                l("Kael", "The Sovereign's army is already inside. If they take the Heart, no one can ever relight the Flame."),
                l("Seren", "Pretty words. Thieves always have them."),
                l("", "Hint: Kael can talk to Seren. Objective: seize the inner sanctum."),
            ],
            outro: vec![
                l("", "In the sanctum, the Ember Heart pulses like a living coal."),
                l("Seren", "Vaelith will feel it wake. He will send everything he has to stop us."),
                l("Kael", "Then we meet him at the coast. The fishermen of Greyhaven can carry us to his citadel."),
            ],
            talks: vec![(
                "Seren",
                vec![
                    l("Kael", "I'm not here to steal the Heart. I'm here to carry it home and light the Flame again."),
                    l("Seren", "...You bear the Ashford crest. The founders' line. The chronicles said one of you would come."),
                    l("Seren", "Very well. The keeper goes wherever the Heart goes."),
                ],
            )],
            reward_gold: 4500,
        },
        13 => ChapterDef {
            title: "The Shattered Coast",
            tier: Tier::ExtraLarge,
            goal: Goal::Rout,
            field: Field::Generated {
                spec: spec(Tier::ExtraLarge, 1410, Theme::Marsh, Layout::March, true, false, 4, 4),
                squads: vec![
                    sq("Pale Blade", Hero, 8, &[SilverSword], 4, Front),
                    sq("Pale Axe", Warrior, 8, &[SilverAxe], 4, Front),
                    sq("Pale Knight", General, 8, &[SilverLance], 3, Mid),
                    sq("Pale Archer", Sniper, 8, &[Longbow], 4, Mid),
                    sq("Pale Seer", Sage, 8, &[Inferno], 3, Rear),
                    guard("Pale Lancer", Halberdier, 8, &[SilverLance], 4, Rear),
                ],
                named: vec![(boss("Captain Hrolf", Warrior, 10, &[SilverAxe, HandAxe]), Rear)],
                reinforcements: vec![(3, sq("Pale Blade", Hero, 8, &[SteelSword], 3, Edge)), (6, sq("Pale Seer", Sage, 8, &[Blaze], 2, Edge))],
                rewards: vec![Reward::Item(MasterSeal), Reward::Item(Elixir), Reward::Gold(5000), Reward::Item(SilverSword)],
            },
            joins: vec![],
            intro: vec![
                l("", "Greyhaven was a fishing port. Now ships of black ice crowd its harbour: the Pale Fleet."),
                l("Maeve", "Clear the docks and the fishermen will give us their boats."),
                l("Rhea", "Every last one of them, then. No retreat."),
                l("Captain Hrolf", "The Heart-thief comes! Break the southerners on the shore!"),
            ],
            outro: vec![
                l("", "The harbour is free. Fishermen raise their sails, and the army of the March sets out across the grey sea."),
                l("Kael", "Vaelith's citadel. The Hollow Bastion. One more wall."),
            ],
            talks: vec![],
            reward_gold: 5000,
        },
        14 => ChapterDef {
            title: "The Hollow Bastion",
            tier: Tier::Large,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Large, 1511, Theme::Fortress, Layout::March, false, true, 0, 0),
                squads: vec![
                    sq("Pale Blade", Hero, 9, &[SilverSword], 4, Front),
                    sq("Pale Axe", Warrior, 9, &[SilverAxe], 4, Front),
                    sq("Pale Lancer", Halberdier, 9, &[SilverLance], 4, Mid),
                    sq("Pale Archer", Sniper, 9, &[Longbow], 3, Mid),
                    sq("Pale Seer", Sage, 9, &[Inferno], 3, Rear),
                    guard("Pale Knight", General, 10, &[SilverLance], 4, Rear),
                ],
                named: vec![(boss("Ysolde", General, 12, &[SilverLance, SilverAxe]), Throne)],
                reinforcements: vec![(3, sq("Pale Blade", Hero, 9, &[SilverSword], 3, Edge)), (5, sq("Pale Seer", Sage, 9, &[Inferno], 2, Edge))],
                rewards: vec![],
            },
            joins: vec![],
            intro: vec![
                l("Ysolde", "I was a knight of Emberfall once, before the cold took my heart. Turn back, heir of Ashford."),
                l("Sera", "Ysolde? The Hollowmere histories speak of you. The knight who never came back from the north."),
                l("Ysolde", "I came back. I simply forgot why I ever left."),
                l("Kael", "Then let us remind you."),
            ],
            outro: vec![
                l("Ysolde", "Warm... I remember now... Finish it, Ashford. Free us all."),
                l("Seren", "The Heart is burning hotter. Vaelith's throne lies just beyond these halls."),
            ],
            talks: vec![],
            reward_gold: 5000,
        },
        _ => ChapterDef {
            title: "Heart of Winter",
            tier: Tier::ExtraLarge,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::ExtraLarge, 1612, Theme::Fortress, Layout::March, false, true, 0, 0),
                squads: vec![
                    sq("Pale Blade", Hero, 11, &[SilverSword], 5, Front),
                    sq("Pale Axe", Warrior, 11, &[SilverAxe], 4, Front),
                    sq("Pale Lancer", Halberdier, 11, &[SilverLance], 4, Mid),
                    sq("Pale Archer", Sniper, 11, &[Longbow], 4, Mid),
                    sq("Pale Seer", Sage, 11, &[Inferno], 4, Rear),
                    guard("Pale Knight", General, 12, &[SilverLance], 4, Rear),
                ],
                named: vec![(Unit::new("Vaelith", Sorcerer, Team::Enemy, 20, s(55, 19, 16, 13, 10, 13, 18), Stats::default(), &[Umbra], p(0, 0)).boss(), Throne)],
                reinforcements: vec![(3, sq("Pale Blade", Hero, 10, &[SilverSword], 3, Edge)), (5, sq("Pale Seer", Sage, 10, &[Inferno], 3, Edge)), (7, sq("Pale Knight", General, 11, &[SilverLance], 3, Edge))],
                rewards: vec![],
            },
            joins: vec![],
            intro: vec![
                l("", "At the heart of the Bastion, under a sky of frozen stars, the Pale Sovereign waits."),
                l("Vaelith", "For a thousand years I slept beneath your little candle. Now the world will be quiet, and cold, and still."),
                l("Kael", "Not while one of us is still standing."),
                l("Liese", "Whatever happens, we're with you. Every one of us."),
                l("", "Final battle: defeat Vaelith."),
            ],
            outro: vec![
                l("Vaelith", "The cold... always... returns..."),
                l("Kael", "Then we'll always be here to light the Flame."),
                l("", "Kael raises the Ember Heart. Golden light pours across the ice, and far to the south, in Dawnhold, the great brazier roars back to life."),
                l("Orrin", "The Dawn Flame... it's burning again."),
                l("Brenna", "My lord. Let's go home."),
            ],
            talks: vec![],
            reward_gold: 0,
        },
    }
}

pub const EPILOGUE: [&str; 5] = [
    "With the Flame rekindled, the Pale Sovereign's armies melted like frost at dawn.",
    "Kael refused the crown until every village burned in the war had been rebuilt.",
    "Aldous and Seren restored the Vigil's chronicles, so the truth of the Flame would never be lost again.",
    "The companions of the March scattered across Emberfall. Wherever they went, songs followed.",
    "And the Dawn Flame has burned ever since.",
];

/// The persistent state between chapters (saved to disk).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Campaign {
    pub chapter: usize,
    pub army: Vec<Unit>,
    pub gold: i32,
    pub permadeath: bool,
    pub fallen: Vec<String>,
    /// Number of chapters whose joins have been applied.
    pub joined_through: usize,
    pub finished: bool,
    #[serde(default)]
    pub supports: Vec<SupportState>,
    #[serde(default = "yes")]
    pub battle_scenes: bool,
    #[serde(default)]
    pub difficulty: Difficulty,
    /// New Game+ cycle (0 = first playthrough).
    #[serde(default)]
    pub ng_plus: u32,
    /// Shared item storage at camp.
    #[serde(default)]
    pub convoy: Vec<Item>,
    /// The arena bout being fought, if any.
    #[serde(default)]
    pub arena_pending: Option<ArenaBout>,
    /// Day number (days since 1970) whose Daily Challenge was won.
    #[serde(default)]
    pub daily_done: Option<u64>,
    /// The battle in progress is that day's Daily Challenge.
    #[serde(default)]
    pub daily_pending: Option<u64>,
    /// Daily Challenges won on consecutive days (bonus on days 3 and 7 of each week).
    #[serde(default)]
    pub daily_streak: u32,
    /// A skirmish was already fought during this camp (one per chapter break).
    #[serde(default)]
    pub skirmish_used: bool,
    /// Names of mercenaries already hired (they leave the hire list).
    #[serde(default)]
    pub hired: Vec<String>,
    /// A battle in progress, saved at the start of each player phase.
    #[serde(default)]
    pub suspended: Option<Suspended>,
    /// Best rating per chapter (index = chapter), ' ' = not yet rated.
    #[serde(default)]
    pub ratings: Vec<char>,
    /// Chapters whose side quest was completed.
    #[serde(default)]
    pub quests_done: Vec<usize>,
    /// Camp conversations already heard (by id).
    #[serde(default)]
    pub talks_seen: Vec<String>,
    /// Units the player picked to deploy, in pick order (None = automatic, army order).
    /// Required units are always deployed on top of this.
    #[serde(default)]
    pub deploy: Option<Vec<String>>,
    /// Legendary heroes who have fought with this army (their levels and records).
    /// They are not part of `army`: one at a time joins a chapter in an extra slot.
    #[serde(default)]
    pub legends: Vec<Unit>,
    /// The legendary hero picked for the next chapter, if any.
    #[serde(default)]
    pub legend_pick: Option<String>,
    /// A free trial (one chapter, unlocked by a rewarded ad): hero name and chapter.
    #[serde(default)]
    pub legend_trial: Option<(String, usize)>,
    /// Rewarded ads already watched, as "placement@chapter" (each is once per camp or
    /// chapter, and the limit survives saving).
    #[serde(default)]
    pub ads_used: Vec<String>,
    /// The shop's next purchase is 20% off (from a rewarded ad).
    #[serde(default)]
    pub shop_discount: bool,
}

/// A battle saved mid-way so the app can be closed and resumed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Suspended {
    pub battle: Battle,
    /// None for a skirmish.
    pub chapter: Option<usize>,
}

/// Camp facilities that open up as the story goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    Skirmish,
    Arena,
    Forge,
    Hire,
}

impl Feature {
    /// First camp (0-based chapter about to be played) where the feature is open.
    pub fn opens_at(self) -> usize {
        match self {
            Feature::Skirmish => 2,
            Feature::Arena => 1,
            // Hire and Forge before Chapter 5.
            Feature::Forge | Feature::Hire => 4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Feature::Skirmish => "Skirmish",
            Feature::Arena => "Arena",
            Feature::Forge => "Forge",
            Feature::Hire => "Hire",
        }
    }
}

pub const CONVOY_MAX: usize = 100;
/// Daily Challenge bonus: this much gold plus 150 per army level, and an Elixir.
pub const DAILY_GOLD_BASE: i32 = 1000;

pub const ARMY_MAX: usize = 50;

/// A mercenary for hire at camp.
#[derive(Clone, Debug)]
pub struct HireOffer {
    pub unit: Unit,
    pub price: i32,
}

const MERC_NAMES: [&str; 24] = [
    "Aldric", "Bryn", "Cade", "Dara", "Edda", "Fenn", "Gisla", "Hale", "Ivo", "Jory", "Kesta", "Lorne", "Mira", "Nils", "Odo", "Perrin",
    "Quill", "Runa", "Soren", "Tilde", "Ulric", "Vala", "Wynn", "Yara",
];

fn yes() -> bool {
    true
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Difficulty {
    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Hard",
        }
    }

    pub fn next(self) -> Difficulty {
        match self {
            Difficulty::Easy => Difficulty::Normal,
            Difficulty::Normal => Difficulty::Hard,
            Difficulty::Hard => Difficulty::Easy,
        }
    }
}

/// Balance tables for story battles. `Tuning` is the difficulty, one step up in New Game+.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tuning {
    Easy,
    Normal,
    Hard,
    /// Normal New Game+: plays like Hard did before the 22 Dec Hard pass (own tables).
    NormalPlus,
    HardPlus,
}

/// Foes added (positive: copies of the chapter's regular troops) or left out
/// (negative: the last-listed regular foes) per chapter (index = chapter - 1), tuned
/// per difficulty with the careful-player simulation.
pub fn foe_adjust(t: Tuning, chapter: usize) -> i32 {
    const EASY: [i32; 24] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    const NORMAL: [i32; 24] = [0, 0, -1, -2, 1, 6, 10, 4, 10, 2, 8, 8, -5, 10, 10, 8, 10, 10, 10, 10, 3, 10, 10, 0];
    const HARD_BEFORE_22_DEC: [i32; 24] = [2, 1, -1, -2, 3, 6, 1, -2, 9, -8, 5, 0, -10, 10, 9, 6, 7, 5, 9, 10, -4, 10, 10, -5];
    const HARD: [i32; 24] = [4, 4, 0, -2, 8, 6, 0, -2, 10, -6, 5, 0, -11, 9, 9, 6, 8, 5, 9, 9, -4, 8, 8, -3];
    let table = match t {
        Tuning::Easy => &EASY,
        Tuning::Normal => &NORMAL,
        Tuning::Hard | Tuning::HardPlus => &HARD,
        Tuning::NormalPlus => &HARD_BEFORE_22_DEC,
    };
    table.get(chapter).copied().unwrap_or(0)
}

/// How many levels below their template the extra foes are.
pub fn extra_foe_level_drop(t: Tuning) -> i32 {
    match t {
        Tuning::Easy | Tuning::Normal => 2,
        Tuning::Hard | Tuning::NormalPlus | Tuning::HardPlus => 0,
    }
}

/// Levels added to every non-boss story enemy (from Chapter 6).
pub fn enemy_level_bonus(t: Tuning, chapter: usize) -> i32 {
    if chapter < 5 {
        return 0;
    }
    let late = chapter >= 10;
    // The final battle's foes are already the strongest: a smaller boost there.
    let last = chapter + 1 >= CHAPTER_COUNT;
    // The two biggest late maps (Chapters 13 and 23) already field the most foes.
    let ease = if matches!(chapter + 1, 13 | 23) && matches!(t, Tuning::Hard | Tuning::NormalPlus | Tuning::HardPlus) { 2 } else { 0 };
    let bonus = match t {
        Tuning::Easy => 0,
        Tuning::Normal if last => 3,
        Tuning::Hard | Tuning::NormalPlus if last => 3,
        Tuning::HardPlus if last => 4,
        Tuning::Normal => if late { 7 } else { 1 },
        Tuning::Hard | Tuning::NormalPlus => if late { 8 } else { 2 },
        Tuning::HardPlus => if late { 8 } else { 3 },
    };
    (bonus - ease + chapter_level_boost(t, chapter)).max(0)
}

/// Extra enemy levels per chapter (index = chapter - 1) where the most extra foes are
/// not enough against the deployed army; tuned with the careful-player simulation.
pub fn chapter_level_boost(t: Tuning, chapter: usize) -> i32 {
    const LV_NORMAL: [i32; 24] = [0, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 3, 0, 0, 2, 0, 1, 5, 0, 5, 1, 0];
    const LV_HARD: [i32; 24] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 0, 0, 1, 0, 3, 0, 3, 2, 0];
    // New Game+ (Normal and Hard) keeps the levels it was tuned with (the 22 Dec Hard
    // pass changed LV_HARD).
    const LV_HARD_PLUS: [i32; 24] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 1, 0];
    let table = match t {
        Tuning::Easy => return 0,
        Tuning::Normal => &LV_NORMAL,
        Tuning::Hard => &LV_HARD,
        Tuning::NormalPlus | Tuning::HardPlus => &LV_HARD_PLUS,
    };
    table.get(chapter).copied().unwrap_or(0)
}

/// Raises a unit by `n` levels with average growths (no randomness), up to its cap.
pub fn add_levels(u: &mut Unit, n: i32) {
    let g = u.growths.to_array();
    let mut st = u.stats.to_array();
    for _ in 0..n {
        if u.level >= u.max_level() {
            break;
        }
        u.level += 1;
        for i in 0..7 {
            // Average growth: a point whenever the running total passes a whole 100.
            if g[i] * u.level / 100 > g[i] * (u.level - 1) / 100 {
                st[i] = (st[i] + 1).min(super::unit::STAT_CAPS[i]);
            }
        }
    }
    u.stats = Stats::from_array(st);
    u.hp = u.stats.hp;
}

/// Adjusts an enemy for difficulty and New Game+ cycles. Hard builds up in three
/// steps (Chapters 1-3, 4-6, then 7 onward) so the army has time to grow.
pub fn toughen(u: &mut Unit, d: Difficulty, ng: u32, chapter: usize) {
    let mut st = u.stats.to_array();
    match d {
        Difficulty::Easy if chapter < 10 => {
            // Clearly gentler than Normal: less HP, weaker and less accurate hits.
            st[0] = st[0] * 75 / 100;
            st[1] = (st[1] - 2).max(0);
            st[2] = (st[2] - 2).max(0);
            st[3] = (st[3] - 1).max(0);
            st[5] = (st[5] - 1).max(0);
        }
        Difficulty::Easy => {
            // The late story stays gentle on Easy too.
            st[0] = st[0] * 70 / 100;
            st[1] = (st[1] - 3).max(0);
            st[2] = (st[2] - 2).max(0);
            st[3] = (st[3] - 1).max(0);
            st[5] = (st[5] - 2).max(0);
        }
        Difficulty::Normal if chapter < 10 => {}
        Difficulty::Normal => {
            // The late story asks a little more on Normal.
            st[0] = st[0] * 115 / 100;
            st[1] += 2;
            st[2] += 1;
            st[3] += 1;
        }
        Difficulty::Hard if chapter < 3 => {
            st[0] = st[0] * 105 / 100;
        }
        Difficulty::Hard if chapter < 6 => {
            st[0] = st[0] * 110 / 100;
            st[1] += 1;
            st[2] += 1;
        }
        Difficulty::Hard => {
            st[0] = st[0] * 120 / 100;
            st[1] += 2;
            st[2] += 2;
            st[3] += 2;
            st[5] += 1;
        }
    }
    let n = ng as i32;
    let ngb = [3 * n, 2 * n, n, n, 0, n, n];
    for i in 0..7 {
        st[i] = (st[i] + ngb[i]).min(super::unit::STAT_CAPS[i]);
    }
    u.stats = Stats::from_array(st);
    u.hp = u.stats.hp;
}

/// One offer on the arena board: difficulty label, the gladiator (two for a 2-vs-2
/// bout) and the bet.
#[derive(Clone, Debug)]
pub struct ArenaOffer {
    pub label: &'static str,
    pub foe: Unit,
    /// The second gladiator of a 2-vs-2 bout.
    pub foe2: Option<Unit>,
    pub bet: i32,
}

/// The arena bout in progress: who fights and the gold staked.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArenaBout {
    pub name: String,
    pub bet: i32,
    /// The second fighter of a 2-vs-2 bout.
    #[serde(default)]
    pub partner: Option<String>,
}

/// A rank prize: who reached which rank, and the item won (None: paid in gold).
#[derive(Clone, Debug, PartialEq)]
pub struct ArenaPrize {
    pub name: String,
    pub rank: &'static str,
    pub item: Option<ItemId>,
}

/// What an arena bout paid: gold, a prize for each fighter who first reached Silver
/// (an Elixir) or Gold rank (a Power Ring), and for a 2-vs-2 win one random reward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaPayout {
    pub gold: i32,
    pub prizes: Vec<ArenaPrize>,
    /// A 2-vs-2 win's extra reward (an item that found no room is paid as gold).
    pub bonus: Option<Reward>,
    /// Permadeath: fighters who fell in the bout and are gone for good.
    pub fallen: Vec<String>,
    /// Permadeath: Kael fell in the bout, so the campaign is over (nothing is paid).
    pub game_over: bool,
}

/// The Test build (`--features test-build`, the "Emberfall Test" APK): every camp
/// facility is open from the first camp and the title screen has Chapter Select. The
/// Real build keeps the story unlocks below.
pub const TEST_BUILD: bool = cfg!(feature = "test-build");

/// 2-vs-2 arena bouts open at this camp (0-based chapter: the camp before Chapter 3).
pub const ARENA_TEAM_FROM: usize = 2;

/// The three arena offers: label, gladiator level change, bet in percent.
const ARENA_LEVELS: [(&str, i32, i32); 3] = [("Easy", -2, 60), ("Even", 0, 100), ("Hard", 2, 160)];

/// The arena: an oval wooden fighting floor with four posts for cover, ringed by
/// tiered spectator stands (walls; the battle screen paints the planks and the crowd).
pub fn arena_map() -> Map {
    Map::from_rows(&[
        "###################",
        "###################",
        "#######.....#######",
        "#####.........#####",
        "####...........####",
        "####..P.....P..####",
        "###.............###",
        "####..P.....P..####",
        "####...........####",
        "#####.........#####",
        "#######.....#######",
        "###################",
        "###################",
    ])
}

/// Result of one instant arena bout (kept for the economy tests).
#[cfg(test)]
#[derive(Clone, Debug)]
pub struct ArenaResult {
    pub won: bool,
    pub bet: i32,
    pub log: Vec<String>,
    pub level_up: Option<super::unit::LevelUp>,
}

impl Campaign {
    #[cfg(test)]
    pub fn new(permadeath: bool) -> Campaign {
        Campaign::new_with(permadeath, Difficulty::Normal)
    }

    pub fn new_with(permadeath: bool, difficulty: Difficulty) -> Campaign {
        Campaign {
            chapter: 0,
            army: starting_army(),
            gold: 0,
            permadeath,
            fallen: Vec::new(),
            joined_through: 0,
            finished: false,
            supports: Vec::new(),
            battle_scenes: true,
            difficulty,
            ng_plus: 0,
            convoy: Vec::new(),
            skirmish_used: false,
            daily_done: None,
            arena_pending: None,
            daily_pending: None,
            daily_streak: 0,
            hired: Vec::new(),
            suspended: None,
            ratings: Vec::new(),
            quests_done: Vec::new(),
            talks_seen: Vec::new(),
            deploy: None,
            legends: Vec::new(),
            legend_pick: None,
            legend_trial: None,
            ads_used: Vec::new(),
            shop_discount: false,
        }
    }

    /// New Game+: keep the finished army, gold and bonds; enemies grow stronger.
    pub fn new_game_plus(prev: &Campaign) -> Campaign {
        let mut c = Campaign::new_with(prev.permadeath, prev.difficulty);
        c.army = prev.army.clone();
        for u in c.army.iter_mut() {
            u.hp = u.stats.hp;
            u.alive = true;
        }
        c.gold = prev.gold;
        c.supports = prev.supports.clone();
        c.battle_scenes = prev.battle_scenes;
        c.ng_plus = prev.ng_plus + 1;
        c.convoy = prev.convoy.clone();
        c.hired = prev.hired.clone();
        c
    }

    /// Brings a campaign loaded from an older save up to date (e.g. heroes saved before
    /// personal skills existed get theirs).
    pub fn upgrade(&mut self) {
        for u in self.army.iter_mut() {
            if u.skill.is_none() {
                u.skill = super::skills::hero_skill(&u.name);
            }
        }
        // Weapon uses were lowered (29 Nov 2026): items saved before keep at most the new maximum.
        let cap = |it: &mut Item| it.uses = it.uses.min(it.id.info().uses);
        for u in self.army.iter_mut() {
            u.items.iter_mut().for_each(cap);
        }
        self.convoy.iter_mut().for_each(cap);
        if let Some(s) = self.suspended.as_mut() {
            for u in s.battle.units.iter_mut() {
                u.items.iter_mut().for_each(cap);
            }
        }
    }

    /// Camp conversations available now: both speakers in the army and the story far enough.
    pub fn camp_talks(&self) -> Vec<super::stories::BaseTalk> {
        let has = |n: &str| self.army.iter().any(|u| u.name == n);
        super::stories::base_talks().into_iter().filter(|t| t.from <= self.chapter && has(t.a) && has(t.b)).collect()
    }

    /// Marks a camp conversation as heard; the first time, the pair's bond grows a little.
    pub fn hear_talk(&mut self, id: &str) {
        if self.talks_seen.iter().any(|t| t == id) {
            return;
        }
        self.talks_seen.push(id.to_string());
        if let Some(t) = super::stories::base_talks().into_iter().find(|t| t.id == id) {
            if let Some(mut st) = self.support_list().into_iter().find(|s| s.is(t.a, t.b)) {
                st.points = (st.points + 2).min(supports::THRESHOLDS[2] + 5);
                self.store_support(st);
            }
        }
    }

    /// Whether a camp facility is open (everything is open in New Game+).
    pub fn unlocked(&self, f: Feature) -> bool {
        TEST_BUILD || self.ng_plus > 0 || self.chapter >= f.opens_at()
    }

    /// True on the camp where the feature first opens (for a "New!" tag).
    pub fn newly_unlocked(&self, f: Feature) -> bool {
        self.ng_plus == 0 && self.chapter == f.opens_at()
    }

    /// Starts this camp's one skirmish, if allowed. Skirmish left the camp menu on
    /// 15 Dec (the Arena replaced it); kept for tests and older saves' rewards logic.
    #[cfg(test)]
    pub fn start_skirmish(&mut self, seed: u64) -> Option<Battle> {
        if !self.unlocked(Feature::Skirmish) || self.skirmish_used {
            return None;
        }
        self.skirmish_used = true;
        self.daily_pending = None;
        Some(self.skirmish(seed))
    }

    /// Moves item `idx` of unit `u` into the convoy.
    pub fn store(&mut self, u: usize, idx: usize) -> bool {
        if self.convoy.len() >= CONVOY_MAX || idx >= self.army[u].items.len() || self.army[u].items[idx].id.unbreakable() {
            return false;
        }
        let it = self.army[u].items.remove(idx);
        self.convoy.push(it);
        true
    }

    /// Gives convoy item `ci` to unit `u`.
    pub fn withdraw(&mut self, ci: usize, u: usize) -> bool {
        if ci >= self.convoy.len() || self.army[u].items.len() >= MAX_ITEMS {
            return false;
        }
        let it = self.convoy.remove(ci);
        self.army[u].items.push(it);
        true
    }

    /// Hands item `idx` from unit `a` to unit `b` at camp.
    pub fn give(&mut self, a: usize, idx: usize, b: usize) -> bool {
        if a == b || idx >= self.army[a].items.len() || self.army[b].items.len() >= MAX_ITEMS || self.army[a].items[idx].id.unbreakable() {
            return false;
        }
        let it = self.army[a].items.remove(idx);
        self.army[b].items.push(it);
        true
    }

    /// Puts an item in a unit's bag, or the convoy when the bag is full.
    /// Returns false if both are full.
    pub fn receive(&mut self, u: usize, item: Item) -> bool {
        if self.army[u].items.len() < MAX_ITEMS {
            self.army[u].items.push(item);
        } else if self.convoy.len() < CONVOY_MAX {
            self.convoy.push(item);
        } else {
            return false;
        }
        true
    }

    /// This camp's mercenaries (fixed per chapter, minus those already hired).
    pub fn hire_offers(&self) -> Vec<HireOffer> {
        use Class::*;
        use ItemId::*;
        if !self.unlocked(Feature::Hire) {
            return Vec::new();
        }
        let roster: [(Class, &[ItemId]); 10] = [
            (Mercenary, &[SteelSword, Vulnerary]),
            (Lancer, &[SteelLance, Javelin]),
            (Fighter, &[SteelAxe, HandAxe]),
            (Archer, &[SteelBow]),
            (Mage, &[Blaze, Ember]),
            (Cleric, &[Mend, Vulnerary]),
            (Cavalier, &[SteelSword, IronLance]),
            (Knight, &[SteelLance]),
            (PegasusKnight, &[SteelLance, Vulnerary]),
            (Thief, &[IronSword, ChestKey]),
        ];
        let mut rng = Rng::new(0x41D3 + self.chapter as u64 * 7919 + self.ng_plus as u64 * 104_729);
        let taken = |n: &str| self.hired.iter().any(|h| h == n) || self.fallen.iter().any(|f| f == n) || self.army.iter().any(|a| a.name == n);
        let level = (self.army_level() - 2).clamp(1, 18);
        let mut offers = Vec::new();
        let mut used_names = Vec::new();
        let mut used_classes = Vec::new();
        for _ in 0..40 {
            if offers.len() == 3 {
                break;
            }
            let name = MERC_NAMES[(rng.next_u64() % MERC_NAMES.len() as u64) as usize];
            let (class, items) = roster[(rng.next_u64() % roster.len() as u64) as usize];
            if used_names.contains(&name) || used_classes.contains(&class) {
                continue;
            }
            used_names.push(name);
            used_classes.push(class);
            if taken(name) {
                continue; // hired already: this camp offers one fewer
            }
            let mut unit = Unit::generic(name, class, Team::Player, level, items, Pos::new(0, 0));
            let mut price = 1500 + 250 * level;
            // Some mercenaries come with a personal skill (and cost more).
            if rng.next_u64() % 100 < super::skills::MERC_SKILL_CHANCE {
                let pool = super::skills::MERC_SKILLS;
                unit.skill = Some(pool[(rng.next_u64() % pool.len() as u64) as usize]);
                price += super::skills::MERC_SKILL_PRICE;
            }
            offers.push(HireOffer { unit, price });
        }
        offers
    }

    /// Orders the convoy: weapons by type (swords, lances, axes, bows, tomes, staves),
    /// then healing items, seals and keys; same items together, fullest first.
    pub fn sort_convoy(&mut self) {
        use crate::logic::items::ItemKind;
        let rank = |it: &Item| -> (u8, u8, usize, i32) {
            let info = it.id.info();
            let (group, sub) = match info.kind {
                ItemKind::Weapon(w) => (0, w.kind as u8),
                ItemKind::Heal(_) => (1, 0),
                ItemKind::Seal => (2, 0),
                ItemKind::Key(_) => (3, 0),
                ItemKind::Boost(s, _) => (4, s as u8),
            };
            (group, sub, it.id as usize, -it.uses)
        };
        self.convoy.sort_by_key(rank);
    }

    /// Hires offer `i` from `hire_offers`.
    pub fn hire(&mut self, i: usize) -> Result<String, &'static str> {
        let offer = self.hire_offers().into_iter().nth(i).ok_or("No such mercenary.")?;
        if self.army.len() >= ARMY_MAX {
            return Err("The army is full.");
        }
        if self.gold < offer.price {
            return Err("Not enough gold.");
        }
        self.gold -= offer.price;
        let name = offer.unit.name.clone();
        self.hired.push(name.clone());
        if let Some(p) = self.deploy.as_mut() {
            p.push(name.clone());
        }
        self.army.push(offer.unit);
        Ok(name)
    }

    /// Story battles: difficulty and NG+ (`harden`), plus the difficulty's level bonus.
    fn story_harden(&self, u: &mut Unit) {
        self.harden(u);
        // New Game+: the early story's troops come back promoted, to meet a finished army.
        if self.ng_plus > 0 && self.chapter < NG_PROMOTED_UNTIL {
            if u.class.info().promotes_to.is_some() {
                u.promote();
            }
            if u.is_boss {
                add_levels(u, (20 - 2 * self.chapter as i32).max(0));
            }
            // A finished army hits hard: these troops are drilled to match.
            let mut st = u.stats.to_array();
            let add = [6, 4, 4, 3, 0, 3, 2];
            for i in 0..7 {
                st[i] = (st[i] + add[i]).min(crate::logic::unit::STAT_CAPS[i]);
            }
            u.stats = Stats::from_array(st);
            u.hp = u.stats.hp;
        }
        let mut bonus = enemy_level_bonus(self.tuning_difficulty(), self.chapter);
        if self.ng_plus > 0 {
            if self.chapter + 1 >= CHAPTER_COUNT {
                // The finished army already meets New Game+'s strongest final battle.
                bonus = 0;
            } else {
                // The early chapters catch up with the finished army.
                bonus += (20 - 2 * self.chapter as i32).max(0);
            }
        }
        if bonus > 0 && !u.is_boss {
            add_levels(u, bonus);
        }
    }

    /// This chapter's foe adjustment: the difficulty's table, plus in New Game+ more foes
    /// in the early chapters (the army is already finished) and fewer in the final battle.
    fn foe_adjust_now(&self) -> i32 {
        let base = foe_adjust(self.tuning_difficulty(), self.chapter);
        if self.ng_plus == 0 {
            return base;
        }
        // New Game+ per chapter and difficulty (index = chapter - 1), tuned with the
        // careful-player simulation: positive adds foes, negative leaves some out.
        const NG_EASY: [i32; 24] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        const NG_NORMAL: [i32; 24] = [0, 0, 0, 0, 0, 2, 0, 10, 5, 10, 5, 2, 2, -5, 5, 0, 2, 2, -2, -2, 1, -6, -8, -1];
        // NG+ Hard is tuned on top of HARD: when HARD changes, this changes the other way.
        const NG_HARD: [i32; 24] = [4, 2, 4, 2, -1, -5, 5, 5, -6, 8, 4, 10, 3, -6, 6, 7, 9, 0, -7, -5, 1, 5, -8, -2];
        let table = match self.difficulty {
            Difficulty::Easy => &NG_EASY,
            Difficulty::Normal => &NG_NORMAL,
            Difficulty::Hard => &NG_HARD,
        };
        base + table.get(self.chapter).copied().unwrap_or(0)
    }

    /// The difficulty whose extra-foe table applies: one step up in New Game+.
    fn tuning_difficulty(&self) -> Tuning {
        match (self.difficulty, self.ng_plus > 0) {
            (Difficulty::Easy, false) => Tuning::Easy,
            (Difficulty::Easy, true) | (Difficulty::Normal, false) => Tuning::Normal,
            (Difficulty::Normal, true) => Tuning::NormalPlus,
            (Difficulty::Hard, false) => Tuning::Hard,
            (Difficulty::Hard, true) => Tuning::HardPlus,
        }
    }

    /// Extra foes for this chapter's difficulty: copies of the chapter's regular troops
    /// (a few levels lower on Normal), placed near the existing enemy groups and well
    /// away from the player's start tiles. The same for every attempt at a chapter.
    fn extra_foes(&self, map: &Map, starts: &[Pos], enemies: &[Unit], taken: &[Pos]) -> Vec<Unit> {
        let t = self.tuning_difficulty();
        let count = self.foe_adjust_now().max(0) as usize;
        let templates: Vec<&Unit> = enemies.iter().filter(|e| !e.is_boss && !e.talk && e.ai != AiMode::Stationary).collect();
        if count == 0 || templates.is_empty() {
            return Vec::new();
        }
        let mut rng = Rng::new(0xE47A + self.chapter as u64 * 7919 + t as u64 * 104_729);
        let mut used: Vec<Pos> = taken.iter().copied().chain(enemies.iter().map(|e| e.pos)).collect();
        let far = (map.width.max(map.height) / 3).max(6);
        let mut out = Vec::new();
        for k in 0..count {
            let tpl = templates[(rng.next_u64() % templates.len() as u64) as usize];
            let mt = tpl.class.move_type();
            // Free tiles within 4 of a regular enemy and far from every start tile.
            let mut spots = Vec::new();
            for y in 0..map.height {
                for x in 0..map.width {
                    let p = Pos::new(x, y);
                    if used.contains(&p) || map.at(p).move_cost(mt).is_none() {
                        continue;
                    }
                    if starts.iter().any(|s| s.manhattan(p) < far) {
                        continue;
                    }
                    if templates.iter().any(|e| e.pos.manhattan(p) <= 4) {
                        spots.push(p);
                    }
                }
            }
            if spots.is_empty() {
                break;
            }
            let at = spots[(rng.next_u64() % spots.len() as u64) as usize];
            used.push(at);
            let level = (tpl.level - extra_foe_level_drop(t)).max(1);
            let items: Vec<ItemId> = tpl.items.iter().map(|i| i.id).collect();
            let ai = if k % 2 == 0 { AiMode::Guard } else { AiMode::Aggressive };
            out.push(Unit::generic(tpl.class.name(), tpl.class, Team::Enemy, level, &items, at).with_ai(ai));
        }
        out
    }

    fn harden(&self, u: &mut Unit) {
        toughen(u, self.difficulty, self.ng_plus, self.chapter);
        if self.ng_plus > 0 {
            u.level = (u.level + 3 * self.ng_plus as i32).min(super::unit::MAX_LEVEL);
        }
    }

    /// Average effective level of the army (for skirmishes and the arena).
    pub fn army_level(&self) -> i32 {
        if self.army.is_empty() {
            return 1;
        }
        self.army.iter().map(|u| u.effective_level()).sum::<i32>() / self.army.len() as i32
    }

    /// An optional battle on a random generated map, scaled to the army.
    pub fn skirmish(&self, seed: u64) -> Battle {
        use Class::*;
        use ItemId::*;
        let mut rng = Rng::new(seed);
        let themes = [Theme::Grass, Theme::Woods, Theme::Highlands, Theme::Marsh, Theme::Ruins];
        let theme = themes[rng.next_u64() as usize % themes.len()];
        let tier = if self.army.len() > 10 { Tier::Large } else { Tier::Medium };
        let river = theme != Theme::Highlands && rng.roll(40);
        let castle = theme == Theme::Ruins || rng.roll(25);
        let sp = spec(tier, seed, theme, Layout::March, river, castle, 2, 2);
        let g = mapgen::generate(&sp);
        let lvl = self.army_level();
        let promoted = lvl >= 12;
        let level = if promoted { (lvl - 10).max(1) } else { (lvl - 1).max(1) };
        let pool: [(Class, &[ItemId]); 6] = if promoted {
            [(Hero, &[SteelSword]), (Warrior, &[SteelAxe]), (Halberdier, &[SteelLance]), (Sniper, &[SteelBow]), (Sage, &[Blaze]), (Paladin, &[SteelLance])]
        } else {
            [(Mercenary, &[IronSword]), (Brigand, &[IronAxe]), (Soldier, &[IronLance]), (Archer, &[ShortBow]), (Mage, &[Ember]), (Cavalier, &[IronLance])]
        };
        let count = if tier == Tier::Large { 16 } else { 12 };
        let mut taken = Vec::new();
        let mut enemies = Vec::new();
        for i in 0..count {
            let (class, items) = pool[i % pool.len()];
            let zone = [Zone::Front, Zone::Mid, Zone::Rear][i % 3];
            for at in place(&g, &sp, zone, class, 1, &mut taken, &mut rng) {
                let mut u = Unit::generic(class.name(), class, Team::Enemy, level, items, at);
                self.harden(&mut u);
                enemies.push(u);
            }
        }
        let mut units = Vec::new();
        for (slot, idx) in self.deployment(g.starts.len()).into_iter().enumerate() {
            let mut u = self.army[idx].clone();
            u.hp = u.stats.hp;
            u.done = false;
            u.alive = true;
            u.team = Team::Player;
            u.pos = g.starts[slot];
            units.push(u);
        }
        units.extend(enemies);
        // Skirmish (and Daily) rewards are a surprise: drawn at random from what suits
        // this point in the story (the same seed always gives the same draws).
        let chest_spots: Vec<Pos> = chest_rewards(self.chapter, &g.map).into_iter().map(|(p, _)| p).collect();
        let villages: Vec<Village> = g.villages.iter().map(|p| Village { pos: *p, reward: random_reward(self.chapter, lvl, false, &mut rng), visited: false }).collect();
        let chests: Vec<super::battle::Chest> = chest_spots.into_iter().map(|pos| super::battle::Chest { pos, reward: random_reward(self.chapter, lvl, true, &mut rng), opened: false }).collect();
        self.give_loot(&mut units, seed);
        let mut b = Battle::new(g.map, units, seed, self.permadeath);
        // Fought in the region the story has reached (snow in winter chapters, and so on).
        b.biome = biome(self.chapter);
        b.objective = Objective::Rout;
        b.supports = self.support_list();
        b.villages = villages;
        b.chests = chests;
        b
    }

    /// Applies a won skirmish: experience, items, gold and losses, without advancing the story.
    pub fn finish_skirmish(&mut self, b: &Battle) {
        self.merge_units(b);
        self.gold += b.gold + 400 + 60 * self.army_level();
        // A won Daily Challenge pays its bonus once for that day.
        if let Some(day) = self.daily_pending.take() {
            if self.daily_done != Some(day) {
                // Streak: one more if yesterday's was won too, otherwise start again.
                self.daily_streak = if day > 0 && self.daily_done == Some(day - 1) { self.daily_streak + 1 } else { 1 };
                self.daily_done = Some(day);
                let bonus = match self.daily_streak % 7 {
                    3 => Some(ItemId::Elixir),
                    0 => Some(ItemId::MasterSeal),
                    _ => None,
                };
                if let Some(b) = bonus {
                    if self.convoy.len() < CONVOY_MAX {
                        self.convoy.push(Item::new(b));
                    }
                }
                self.gold += DAILY_GOLD_BASE + 150 * self.army_level();
                let elixir = Item::new(ItemId::Elixir);
                if self.convoy.len() < CONVOY_MAX {
                    self.convoy.push(elixir);
                } else {
                    self.gold += super::items::sell_price(&elixir);
                }
            }
        }
    }

    /// A Skirmish or Daily Challenge retreated from (lost): the fighters keep the wear on
    /// their weapons and staves (and anything used up), like the arena - only the reward
    /// and EXP are lost. A lost story chapter is retried from its start instead.
    pub fn keep_wear(&mut self, b: &Battle) {
        for u in b.units.iter().filter(|u| u.team == Team::Player) {
            if let Some(home) = self.army.iter_mut().find(|a| a.name == u.name) {
                home.items = u.items.clone();
            }
        }
    }

    /// Whether today's Daily Challenge can still pay its bonus.
    pub fn daily_open(&self, day: u64) -> bool {
        self.unlocked(Feature::Skirmish) && self.daily_done != Some(day)
    }

    /// Today's Daily Challenge: one map per day, chapter and difficulty, with enemies two
    /// levels stronger than a normal skirmish. Losing it may be retried the same day.
    pub fn start_daily(&mut self, day: u64) -> Option<Battle> {
        if !self.daily_open(day) {
            return None;
        }
        self.daily_pending = Some(day);
        // A generated map (never a chapter map) that changes with the day, the chapter
        // the player has reached and the difficulty.
        let key = day.wrapping_mul(2_654_435_761) ^ (self.chapter as u64) << 40 ^ (self.difficulty as u64) << 56;
        let mut b = self.skirmish(0xDA17_0000 ^ key);
        let mut rng = Rng::new(day);
        for u in b.units.iter_mut().filter(|u| u.team == Team::Enemy) {
            for _ in 0..2 {
                u.level_up(&mut rng);
            }
            u.hp = u.stats.hp;
        }
        Some(b)
    }

    /// Gold staked on an arena bout for army unit `idx`.
    pub fn arena_bet(&self, idx: usize) -> i32 {
        300 + 40 * self.army[idx].effective_level()
    }

    /// Weapon tier of arena gladiators: 0 iron (chapters 1-8), 1 steel (9-16), 2 silver
    /// (17+). Promoted gladiators and New Game+ start at steel.
    pub fn arena_tier(&self, promoted: bool) -> usize {
        let t = match self.chapter {
            0..=8 => 0,
            9..=16 => 1,
            _ => 2,
        };
        if promoted || self.ng_plus > 0 { t.max(1) } else { t }
    }

    /// The weapon a gladiator of `class` carries at weapon tier `tier`. Late archers
    /// carry a Longbow (range 2-3) or a Steel Bow, half and half.
    fn arena_weapon(class: Class, tier: usize, rng: &mut Rng) -> ItemId {
        use ItemId::*;
        let set = match class {
            Class::Mercenary | Class::Hero => [IronSword, SteelSword, SilverSword],
            Class::Fighter | Class::Warrior => [IronAxe, SteelAxe, SilverAxe],
            Class::Soldier | Class::Halberdier => [IronLance, SteelLance, SilverLance],
            Class::Mage | Class::Sage => [Ember, Blaze, Inferno],
            _ => [ShortBow, SteelBow, if rng.next_u64().is_multiple_of(2) { Longbow } else { SteelBow }],
        };
        set[tier.min(2)]
    }

    /// Fights a one-on-one arena bout. Losing costs the bet, never the unit.
    /// The gladiator waiting for army unit `idx`: a class picked by `seed`, about the
    /// unit's level (promoted classes face promoted foes).
    #[cfg(test)]
    pub fn arena_challenger(&self, idx: usize, seed: u64) -> Unit {
        self.arena_gladiator(idx, seed, self.army[idx].class.is_promoted())
    }

    /// A gladiator for army unit `idx`, promoted or not. A promoted gladiator facing an
    /// unpromoted unit is 10 levels lower (the same effective level).
    fn arena_gladiator(&self, idx: usize, seed: u64, promoted: bool) -> Unit {
        let mut rng = Rng::new(seed);
        let me = &self.army[idx];
        let picks: [Class; 5] = if promoted {
            [Class::Hero, Class::Warrior, Class::Halberdier, Class::Sage, Class::Sniper]
        } else {
            [Class::Mercenary, Class::Fighter, Class::Soldier, Class::Mage, Class::Archer]
        };
        let class = picks[rng.next_u64() as usize % picks.len()];
        let base = if promoted && !me.class.is_promoted() { me.level - 10 } else { me.level };
        let lvl = (base + (rng.next_u64() % 3) as i32 - 1).clamp(1, super::unit::MAX_LEVEL);
        let item = Self::arena_weapon(class, self.arena_tier(promoted), &mut rng);
        let mut foe = Unit::generic("Gladiator", class, Team::Enemy, lvl, &[item], Pos::new(0, 0));
        self.harden(&mut foe);
        foe
    }

    /// Whether the Hard offer for army unit `idx` is a promoted gladiator: only for
    /// unpromoted units of level 12+, from chapter 11; half the time up to chapter 16,
    /// always after.
    fn arena_hard_promoted(&self, idx: usize, seed: u64) -> bool {
        let me = &self.army[idx];
        if me.class.is_promoted() || me.level < 12 || self.chapter < 11 {
            return false;
        }
        self.chapter >= 17 || Rng::new(seed ^ 0xA2E4A).next_u64().is_multiple_of(2)
    }

    /// Three gladiators to choose from: Easy (2 levels weaker, 60% bet), Even, and
    /// Hard (2 levels stronger, 160% bet). Higher arena ranks face stronger foes for
    /// bigger stakes (Silver: +2 levels, x1.5; Gold: +4 levels, x2). From chapter 11
    /// the Hard gladiator of an unpromoted unit may be a promoted class.
    pub fn arena_offers(&self, idx: usize, seed: u64) -> Vec<ArenaOffer> {
        let rank = super::unit::arena_rank(self.army[idx].record.arena_wins);
        let base = self.arena_bet(idx) * (2 + rank as i32) / 2;
        ARENA_LEVELS
            .into_iter()
            .enumerate()
            .map(|(k, (label, dl, pct))| {
                let s = seed.wrapping_add(k as u64 * 7_919);
                ArenaOffer { label, foe: self.offer_foe(idx, s, k == 2, dl, rank), foe2: None, bet: (base * pct / 100).max(50) }
            })
            .collect()
    }

    /// Whether 2-vs-2 bouts are open (from the camp before Chapter 3; always in New Game+).
    pub fn arena_team_open(&self) -> bool {
        TEST_BUILD || self.ng_plus > 0 || self.chapter >= ARENA_TEAM_FROM
    }

    /// Test build: a new game that starts at the camp of chapter `n` (0-based), with every
    /// hero who has joined by then, levelled for that chapter (about 2 + 1.6 levels per
    /// chapter, counting a promotion as 10; units promote once the target passes 17),
    /// and 20,000 G + 3,000 per chapter for the shop.
    pub fn test_start(n: usize, permadeath: bool, difficulty: Difficulty) -> Campaign {
        let mut c = Campaign::new_with(permadeath, difficulty);
        for k in 0..=n.min(CHAPTER_COUNT - 1) {
            c.chapter = k;
            c.begin_chapter();
        }
        let target = (2.0 + c.chapter as f32 * 1.6).round() as i32;
        let mut rng = Rng::new(0x7E57 + c.chapter as u64);
        for u in c.army.iter_mut() {
            for _ in 0..200 {
                if u.effective_level() >= target {
                    break;
                }
                if !u.class.is_promoted() && target > 17 && u.level >= 12 && u.can_promote() {
                    u.promote();
                } else if u.level < super::unit::MAX_LEVEL {
                    u.level_up(&mut rng);
                } else {
                    break;
                }
            }
            u.hp = u.stats.hp;
        }
        c.gold = 20_000 + 3_000 * c.chapter as i32;
        // Five Master Seals to try promotions with (the Test shop sells more).
        for _ in 0..5 {
            c.convoy.push(Item::new(ItemId::MasterSeal));
        }
        c
    }

    /// A 2-vs-2 bout's base bet: three quarters of the two fighters' 1-vs-1 bets.
    pub fn arena_team_bet(&self, idx: usize, partner: usize) -> i32 {
        (self.arena_bet(idx) + self.arena_bet(partner)) * 3 / 4
    }

    /// Three 2-vs-2 offers (Easy / Even / Hard as for 1-vs-1). Each gladiator is matched
    /// to one of the pair: the first to the fighter, the second to the partner. The
    /// fighter's arena rank sets the stakes for both.
    pub fn arena_team_offers(&self, idx: usize, partner: usize, seed: u64) -> Vec<ArenaOffer> {
        let rank = super::unit::arena_rank(self.army[idx].record.arena_wins);
        let base = self.arena_team_bet(idx, partner) * (2 + rank as i32) / 2;
        ARENA_LEVELS
            .into_iter()
            .enumerate()
            .map(|(k, (label, dl, pct))| {
                let s = seed.wrapping_add(k as u64 * 7_919);
                let foe = self.offer_foe(idx, s, k == 2, dl, rank);
                let foe2 = self.offer_foe(partner, s ^ 0x5EED_2B2B, k == 2, dl, rank);
                ArenaOffer { label, foe, foe2: Some(foe2), bet: (base * pct / 100).max(50) }
            })
            .collect()
    }

    /// One offered gladiator for army unit `idx`: `dl` levels from it, plus 2 per rank.
    fn offer_foe(&self, idx: usize, seed: u64, hard: bool, dl: i32, rank: usize) -> Unit {
        let promoted = self.army[idx].class.is_promoted() || (hard && self.arena_hard_promoted(idx, seed));
        let pick = self.arena_gladiator(idx, seed, promoted);
        let target = (pick.level + dl + 2 * rank as i32).clamp(1, super::unit::MAX_LEVEL);
        let items: Vec<ItemId> = pick.items.iter().map(|i| i.id).collect();
        let mut foe = Unit::generic("Gladiator", pick.class, Team::Enemy, target, &items, Pos::new(0, 0));
        self.harden(&mut foe);
        foe
    }

    /// Starts a hand-played arena bout of unit `idx` against `foe` for `bet` gold on
    /// the arena map. Takes the bet now; `finish_arena` pays out. None if it can't be paid.
    /// An `easy` bout (the Easy offer) gives half EXP.
    pub fn start_arena(&mut self, idx: usize, foe: Unit, bet: i32, seed: u64, easy: bool) -> Option<Battle> {
        self.start_bout(idx, None, foe, None, bet, seed, easy)
    }

    /// Starts the bout for a chosen offer: 2 vs 2 when it has a partner and a second
    /// gladiator, else 1 vs 1. The Easy offer gives half EXP.
    pub fn start_bout_from(&mut self, idx: usize, partner: Option<usize>, offer: ArenaOffer, seed: u64) -> Option<Battle> {
        let easy = offer.label == "Easy";
        match (partner, offer.foe2) {
            (Some(p), Some(foe2)) => self.start_arena_team(idx, p, offer.foe, foe2, offer.bet, seed, easy),
            _ => self.start_arena(idx, offer.foe, offer.bet, seed, easy),
        }
    }

    /// Starts a 2-vs-2 bout: unit `idx` (who needs a weapon) and `partner` (any unit,
    /// healers too) against two gladiators. Lost only when both fighters are down.
    #[allow(clippy::too_many_arguments)]
    pub fn start_arena_team(&mut self, idx: usize, partner: usize, foe: Unit, foe2: Unit, bet: i32, seed: u64, easy: bool) -> Option<Battle> {
        if !self.arena_team_open() || partner == idx || partner >= self.army.len() {
            return None;
        }
        self.start_bout(idx, Some(partner), foe, Some(foe2), bet, seed, easy)
    }

    #[allow(clippy::too_many_arguments)]
    fn start_bout(&mut self, idx: usize, partner: Option<usize>, mut foe: Unit, foe2: Option<Unit>, bet: i32, seed: u64, easy: bool) -> Option<Battle> {
        let me = self.army.get(idx)?;
        if self.gold < bet || me.weapon().is_none() {
            return None;
        }
        self.gold -= bet;
        let team = partner.is_some();
        // Permadeath: Kael may fight, but if he falls the campaign ends (in 2-vs-2 too).
        let leader = self.army.iter().find(|a| a.is_lord).map(|a| a.name.clone());
        let fighters: Vec<String> = std::iter::once(idx).chain(partner).map(|i| self.army[i].name.clone()).collect();
        let leader = leader.filter(|l| self.permadeath && fighters.contains(l));
        let ready = |u: &Unit, pos: Pos| {
            let mut m = u.clone();
            m.team = Team::Player;
            m.hp = m.stats.hp;
            m.done = false;
            m.alive = true;
            m.pos = pos;
            // 1-vs-1: the fighter's fall ends the bout. 2-vs-2: the bout is lost when both
            // are down, or at once if Kael falls with permadeath on.
            m.is_lord = !team || leader.as_deref() == Some(u.name.as_str());
            m
        };
        let mut units = vec![ready(&self.army[idx], if team { Pos::new(5, 5) } else { Pos::new(5, 6) })];
        if let Some(p) = partner {
            units.push(ready(&self.army[p], Pos::new(5, 7)));
        }
        foe.pos = if team { Pos::new(13, 5) } else { Pos::new(13, 6) };
        foe.ai = AiMode::Aggressive;
        foe.is_boss = !team;
        units.push(foe);
        if let Some(mut f) = foe2 {
            f.pos = Pos::new(13, 7);
            f.ai = AiMode::Aggressive;
            f.is_boss = false;
            units.push(f);
        }
        self.arena_pending = Some(ArenaBout { name: self.army[idx].name.clone(), bet, partner: partner.map(|p| self.army[p].name.clone()) });
        let mut b = Battle::new(arena_map(), units, seed, self.permadeath);
        b.objective = if team { Objective::Rout } else { Objective::Boss };
        b.arena = true;
        b.arena_leader = leader;
        b.arena_easy = easy;
        b.biome = super::terrain::Biome::Desert;
        Some(b)
    }

    /// Ends an arena bout: the fighters keep EXP, ranks and weapon wear and return at full
    /// HP, and a win pays double the bet. With permadeath on, a fighter who fell is gone
    /// for good (even after a win or a Give Up), and if Kael fell the campaign is over. The first win that brings a
    /// fighter to Silver or Gold rank also gives a prize (into their items, else the
    /// convoy, else its value in gold). A 2-vs-2 win adds one random reward from the
    /// village table (gold, items, keys, a weapon repair for both, or a Master Seal).
    pub fn finish_arena(&mut self, b: &Battle, won: bool) -> ArenaPayout {
        let Some(bout) = self.arena_pending.take() else { return ArenaPayout::default() };
        let mut pay = ArenaPayout::default();
        for fought in b.units.iter().filter(|u| u.team == Team::Player) {
            if !fought.alive && self.permadeath {
                match self.army.iter().position(|a| a.name == fought.name) {
                    Some(i) if self.army[i].is_lord => pay.game_over = true,
                    Some(i) => {
                        self.army.remove(i);
                        self.fallen.push(fought.name.clone());
                        pay.fallen.push(fought.name.clone());
                    }
                    None => {}
                }
                continue;
            }
            if let Some(home) = self.army.iter_mut().find(|a| a.name == fought.name) {
                let lord = home.is_lord;
                let pos = home.pos;
                *home = fought.clone();
                home.is_lord = lord;
                home.pos = pos;
                home.alive = true;
                home.hp = home.stats.hp;
                home.done = false;
            }
        }
        if !won || pay.game_over {
            return pay;
        }
        pay.gold = bout.bet * 2;
        let names: Vec<String> = std::iter::once(bout.name.clone()).chain(bout.partner.clone()).collect();
        for name in &names {
            let Some(i) = self.army.iter().position(|a| &a.name == name) else { continue };
            let before = super::unit::arena_rank(self.army[i].record.arena_wins);
            self.army[i].record.arena_wins += 1;
            let after = super::unit::arena_rank(self.army[i].record.arena_wins);
            if after > before {
                let prize = if after == 1 { ItemId::Elixir } else { ItemId::PowerRing };
                let item = if self.receive(i, Item::new(prize)) {
                    Some(prize)
                } else {
                    pay.gold += prize.info().price;
                    None
                };
                pay.prizes.push(ArenaPrize { name: name.clone(), rank: super::unit::ARENA_RANKS[after], item });
            }
        }
        if bout.partner.is_some() {
            let mut rng = Rng::new((bout.bet as u64).wrapping_mul(0x9E37_79B9) ^ (b.turn as u64) << 20 ^ self.gold as u64);
            let mut bonus = random_reward(self.chapter, self.army_level(), false, &mut rng);
            match bonus {
                Reward::Gold(g) => pay.gold += g,
                Reward::Item(it) => {
                    let lead = self.army.iter().position(|a| a.name == bout.name).unwrap_or(0);
                    if !self.receive(lead, Item::new(it)) {
                        pay.gold += it.info().price;
                        bonus = Reward::Gold(it.info().price);
                    }
                }
                Reward::Repair => {
                    for name in &names {
                        if let Some(u) = self.army.iter_mut().find(|a| &a.name == name) {
                            u.repair_weapons();
                        }
                    }
                }
            }
            pay.bonus = Some(bonus);
        }
        self.gold += pay.gold;
        pay
    }

    #[cfg(test)]
    pub fn arena(&mut self, idx: usize, seed: u64) -> Option<ArenaResult> {
        use super::combat::{forecast, resolve, Combatant};
        let bet = self.arena_bet(idx);
        if self.gold < bet || self.army[idx].weapon().is_none() {
            return None;
        }
        self.gold -= bet;
        let mut rng = Rng::new(seed);
        let me = self.army[idx].clone();
        let mut foe = self.arena_challenger(idx, seed);
        let class = foe.class;
        let mut mine = me.clone();
        let dist = if mine.weapon().is_some_and(|w| w.min_range > 1) { 2 } else { 1 };
        mine.equip_for_range(dist);
        let mut log = vec![format!("{} faces a level {} {}!", me.name, foe.level, class.name())];
        let mut won = false;
        for round in 0..10 {
            let f = forecast(&Combatant::new(&mine, Terrain::Plains), &Combatant::new(&foe, Terrain::Plains), dist);
            let out = resolve(&f, &mut rng);
            mine.hp = out.attacker_hp;
            foe.hp = out.defender_hp;
            log.push(format!("Round {}: {} {} HP, {} {} HP", round + 1, me.name, mine.hp, class.name(), foe.hp));
            if foe.hp == 0 {
                won = true;
                break;
            }
            if mine.hp == 0 {
                break;
            }
        }
        let mut level_up = None;
        if won {
            self.gold += bet * 2;
            let xp = super::combat::combat_xp(me.effective_level(), foe.effective_level(), true, true, false);
            level_up = self.army[idx].gain_xp(xp, &mut rng);
            log.push(format!("Victory! +{} gold, +{} EXP.", bet, xp));
        } else if mine.hp == 0 {
            log.push(format!("{} is carried from the arena. The bet is lost.", me.name));
        } else {
            log.push("The bout ends in a draw. The bet is lost.".to_string());
        }
        Some(ArenaResult { won, bet, log, level_up })
    }

    /// Spends gold to forge item `item` of unit `idx` one level higher.
    pub fn forge(&mut self, idx: usize, item: usize) -> Result<i32, &'static str> {
        let it = self.army.get(idx).and_then(|u| u.items.get(item)).copied().ok_or("No such item.")?;
        if !it.can_forge() {
            return Err("This can't be forged any further.");
        }
        let cost = it.forge_cost();
        if self.gold < cost {
            return Err("Not enough gold.");
        }
        self.gold -= cost;
        self.army[idx].items[item].forge += 1;
        Ok(cost)
    }

    pub fn def(&self) -> ChapterDef {
        chapter(self.chapter)
    }

    /// Legendary heroes this campaign can field now: the ones `owned` (bought) plus a
    /// trial hero for this chapter. Newcomers arrive at the army's level; a hero who
    /// has fallen behind catches up (they share the army's experience).
    pub fn sync_legends(&mut self, owned: &[String]) -> Vec<String> {
        // Chapters 1-3 are a free trial of every hero; after that only bought ones.
        let trial = self.chapter < LEGEND_TRIAL_CHAPTERS;
        let mut avail: Vec<String> = LEGENDS.iter().filter(|n| trial || owned.iter().any(|o| o == *n)).map(|n| n.to_string()).collect();
        if let Some((n, ch)) = &self.legend_trial {
            if *ch == self.chapter && !avail.contains(n) {
                avail.push(n.clone());
            }
        }
        let target = (self.army_level() - 1).max(1);
        for n in &avail {
            if !self.legends.iter().any(|u| &u.name == n) {
                if let Some(u) = legend_unit(n) {
                    self.legends.push(u);
                }
            }
            if let Some(u) = self.legends.iter_mut().find(|u| &u.name == n) {
                catch_up(u, target);
            }
        }
        if self.legend_pick.as_ref().is_some_and(|p| !avail.contains(p)) {
            self.legend_pick = None;
        }
        avail
    }

    /// Whether the rewarded ad `key` was already used at this chapter's camp.
    pub fn ad_used(&self, key: &str) -> bool {
        let k = format!("{}@{}", key, self.chapter);
        self.ads_used.contains(&k)
    }

    /// Records the rewarded ad `key` as used for this chapter.
    pub fn mark_ad(&mut self, key: &str) {
        if !self.ad_used(key) {
            self.ads_used.push(format!("{}@{}", key, self.chapter));
        }
    }

    /// The camp's rewarded-ad gift: 500 gold plus 50 per army level.
    pub fn camp_gift(&self) -> i32 {
        500 + 50 * self.army_level()
    }

    /// A shop price with the ad discount (20% off) applied when it is waiting.
    pub fn shop_cost(&self, price: i32) -> i32 {
        if self.shop_discount { price * 4 / 5 } else { price }
    }

    /// A trial legend for this chapter (from a rewarded ad).
    pub fn start_legend_trial(&mut self, name: &str) {
        self.legend_trial = Some((name.to_string(), self.chapter));
        self.mark_ad("legend_trial");
    }

    /// Picks (or with None, clears) the legendary hero for the next chapter.
    pub fn pick_legend(&mut self, name: Option<&str>) {
        self.legend_pick = name.filter(|n| self.legends.iter().any(|u| u.name == *n)).map(|n| n.to_string());
    }

    /// The picked legendary hero, ready for battle.
    fn legend_for_battle(&self) -> Option<Unit> {
        let name = self.legend_pick.as_ref()?;
        self.legends.iter().find(|u| &u.name == name).cloned()
    }

    /// Adds this chapter's new allies to the army (idempotent).
    pub fn begin_chapter(&mut self) {
        if self.joined_through > self.chapter {
            return;
        }
        for u in self.def().joins {
            if !self.army.iter().any(|a| a.name == u.name) && !self.fallen.contains(&u.name) {
                if let Some(p) = self.deploy.as_mut() {
                    p.push(u.name.clone());
                }
                self.army.push(u);
            }
        }
        self.joined_through = self.chapter + 1;
    }

    /// Lord first, then the rest of the army, up to the number of start tiles.
    pub fn deployment(&self, slots: usize) -> Vec<usize> {
        let mut order = self.required();
        match &self.deploy {
            Some(picked) => {
                for name in picked {
                    if let Some(i) = self.army.iter().position(|u| &u.name == name) {
                        if !order.contains(&i) {
                            order.push(i);
                        }
                    }
                }
            }
            None => order.extend((0..self.army.len()).filter(|i| !order.contains(i)).collect::<Vec<_>>()),
        }
        order.truncate(slots);
        order
    }

    /// Units that must fight this chapter: the lord, plus anyone who joins in it
    /// (the story introduces them on the battlefield).
    pub fn required(&self) -> Vec<usize> {
        let d = self.def();
        // Who the story needs on the field: newcomers, and anyone with lines in this
        // chapter's opening or ending (the scene would make no sense without them).
        let mut story: Vec<String> = d.joins.iter().map(|u| u.name.clone()).collect();
        story.extend(d.intro.iter().chain(d.outro.iter()).map(|l| l.speaker.to_string()));
        let mut r: Vec<usize> = (0..self.army.len()).filter(|&i| self.army[i].is_lord).collect();
        r.extend((0..self.army.len()).filter(|&i| !self.army[i].is_lord && story.contains(&self.army[i].name)));
        r
    }

    /// Story lines that make sense for this army: lines by heroes who have fallen or haven't
    /// joined yet are dropped. Villains, allies and narration always stay.
    pub fn present_lines(&self, lines: Vec<Line>) -> Vec<Line> {
        let heroes = all_hero_names();
        // This chapter's talk recruits still speak from the enemy side.
        let recruits: Vec<&str> = self.def().talks.iter().map(|(t, _)| *t).collect();
        lines
            .into_iter()
            .filter(|l| !heroes.iter().any(|h| h == l.speaker) || recruits.contains(&l.speaker) || self.army.iter().any(|u| u.name == l.speaker))
            .collect()
    }

    /// Adds or removes unit `idx` from the deployment. Fails for required units or when full.
    pub fn toggle_deploy(&mut self, idx: usize, slots: usize) -> Result<bool, &'static str> {
        if self.required().contains(&idx) {
            return Err("Required for this chapter.");
        }
        let current: Vec<String> = self.deployment(slots).into_iter().map(|i| self.army[i].name.clone()).collect();
        let name = self.army[idx].name.clone();
        let mut picked: Vec<String> = current.into_iter().filter(|n| !self.required().iter().any(|&r| &self.army[r].name == n)).collect();
        if let Some(k) = picked.iter().position(|n| *n == name) {
            picked.remove(k);
            self.deploy = Some(picked);
            Ok(false)
        } else if self.deployment(slots).len() >= slots {
            Err("The deployment is full. Remove someone first.")
        } else {
            picked.push(name);
            self.deploy = Some(picked);
            Ok(true)
        }
    }

    /// Picks the strongest units automatically (highest effective level first).
    pub fn auto_deploy(&mut self) {
        let mut idx: Vec<usize> = (0..self.army.len()).collect();
        idx.sort_by_key(|&i| std::cmp::Reverse(self.army[i].effective_level()));
        self.deploy = Some(idx.into_iter().map(|i| self.army[i].name.clone()).collect());
    }

    /// Deploys only the required units.
    pub fn clear_deploy(&mut self) {
        self.deploy = Some(Vec::new());
    }

    /// 1-2 random ordinary enemies carry an item (thieves can take it; the bearer may drink
    /// a potion when hurt). What they carry depends on how far the story has come.
    /// Gives enemies a fuller kit, like a real army: every boss carries 2-3 weapons and a
    /// healing item; from Chapter 4 (Normal and Hard) some regular troops carry a second
    /// weapon (the class's other weapon type, a throwing weapon or a second tome) and some
    /// a Vulnerary, more of them as the story goes on. These are not loot: only a thief
    /// can take them (a boss's unused healing item is left behind when it falls).
    fn equip_enemies(&self, units: &mut [Unit], seed: u64) {
        let n = self.chapter;
        let mut rng = Rng::new(seed ^ 0x6b17_ee70 ^ ((n as u64 + 1) << 24));
        rng.next_u64();
        let hard = self.difficulty == Difficulty::Hard;
        // (second weapon %, vulnerary %) for regular troops.
        let (mut wpn, mut vul) = match n + 1 {
            0..=3 => (0, 0),
            4..=9 => (20, 12),
            10..=16 => (25, 16),
            _ => (33, 20),
        };
        if hard && wpn > 0 {
            wpn += 5;
            vul += 5;
        }
        if self.difficulty == Difficulty::Easy {
            wpn = 0;
            vul = 0;
        }
        for u in units.iter_mut().filter(|u| u.team == Team::Enemy && !u.talk) {
            if u.is_boss {
                for _ in 0..2 {
                    if !add_spare_weapon(u, n, &mut rng) {
                        break;
                    }
                }
                if u.items.len() < MAX_ITEMS {
                    u.items.push(Item::new(if n + 1 <= 10 { ItemId::Vulnerary } else { ItemId::Elixir }));
                }
                continue;
            }
            if u.ai == AiMode::Stationary || wpn == 0 {
                continue;
            }
            // From Chapter 10 about 1 in 10 are veterans with both; the rest roll each on their own.
            let veteran = n + 1 >= 10 && rng.next_u64() % 10 == 0;
            if veteran || (rng.next_u64() % 100) < wpn {
                add_spare_weapon(u, n, &mut rng);
            }
            if (veteran || (rng.next_u64() % 100) < vul) && u.items.len() < MAX_ITEMS {
                u.items.push(Item::new(ItemId::Vulnerary));
            }
        }
    }

    fn give_loot(&self, units: &mut [Unit], seed: u64) {
        use ItemId::*;
        let n = self.chapter;
        let mut rng = Rng::new(seed ^ 0x5eed_1007 ^ ((n as u64 + 1) << 32));
        rng.next_u64();
        let picks: Vec<usize> = (0..units.len()).filter(|&i| units[i].team == Team::Enemy && !units[i].is_boss && units[i].items.len() < MAX_ITEMS).collect();
        if picks.is_empty() {
            return;
        }
        let count = 1 + (rng.next_u64() % 2) as usize;
        let mut taken = Vec::new();
        for _ in 0..count.min(picks.len()) {
            let mut i = picks[(rng.next_u64() % picks.len() as u64) as usize];
            while taken.contains(&i) {
                i = picks[(rng.next_u64() % picks.len() as u64) as usize];
            }
            taken.push(i);
            let roll = (rng.next_u64() % 100) as i32;
            // From Chapter 9 some carry a slayer weapon they can wield (and will use on you).
            let slayer = [Armorslayer, Hammer, Horseslayer, WingSpear, WyvernBow].into_iter().find(|id| units[i].can_use(*id));
            let item = match roll {
                _ if n >= 7 && roll < 4 => MasterSeal,
                _ if n >= 5 && roll < 16 => Elixir,
                _ if roll < 26 => DoorKey,
                _ if roll < 36 => ChestKey,
                _ if n >= 8 && roll < 46 && slayer.is_some() => slayer.unwrap_or(Vulnerary),
                _ => Vulnerary,
            };
            units[i].items.push(Item::new(item));
        }
    }

    /// How many units may deploy this chapter: the map's start tiles, raised on some
    /// chapters (and difficulties) to bring more of the army.
    pub fn deploy_slots(&self) -> usize {
        let base = setup(self.chapter).starts.len();
        base.max(deploy_target(self.chapter, self.difficulty))
    }

    /// The chapter's setup with enough start tiles for `deploy_slots`: extra tiles are the
    /// free ones closest to the map's own start tiles (never on a foe, ally or each other).
    pub fn setup_now(&self) -> Setup {
        let mut def = setup(self.chapter);
        let want = self.deploy_slots();
        while def.starts.len() < want {
            let taken: Vec<Pos> = def.enemies.iter().chain(def.allies.iter()).map(|e| e.pos).chain(def.starts.iter().copied()).chain(def.villages.iter().map(|v| v.0)).collect();
            match extra_start(&def.map, &def.starts, &taken, super::terrain::MoveType::Mounted) {
                Some(at) => def.starts.push(at),
                None => break,
            }
        }
        def
    }

    pub fn battle(&self, seed: u64) -> Battle {
        let def = self.setup_now();
        let mut units = Vec::new();
        for (slot, idx) in self.deployment(def.starts.len()).into_iter().enumerate() {
            let mut u = self.army[idx].clone();
            u.hp = u.stats.hp;
            u.done = false;
            u.alive = true;
            u.team = Team::Player;
            u.pos = def.starts[slot];
            units.push(u);
        }
        // The legendary hero's extra slot: the free tile closest to the start tiles.
        if let Some(mut u) = self.legend_for_battle() {
            let taken: Vec<Pos> = def.enemies.iter().chain(def.allies.iter()).map(|e| e.pos).chain(def.starts.iter().copied()).collect();
            if let Some(at) = extra_start(&def.map, &def.starts, &taken, u.class.move_type()) {
                u.hp = u.stats.hp;
                u.done = false;
                u.alive = true;
                u.team = Team::Player;
                u.pos = at;
                units.push(u);
            }
        }
        let mut enemies = def.enemies;
        // Some maps leave a few regular foes out (the last listed, never a boss).
        for _ in 0..(-self.foe_adjust_now()).max(0) {
            if let Some(i) = enemies.iter().rposition(|e| !e.is_boss && !e.talk) {
                enemies.remove(i);
            }
        }
        // Difficulty's extra foes: copies of this chapter's regular troops.
        let taken: Vec<Pos> = units.iter().map(|u| u.pos).chain(def.allies.iter().map(|a| a.pos)).collect();
        let extra = self.extra_foes(&def.map, &def.starts, &enemies, &taken);
        enemies.extend(extra);
        for e in enemies.iter_mut() {
            self.story_harden(e);
        }
        units.extend(enemies);
        units.extend(def.allies);
        self.equip_enemies(&mut units, seed);
        self.give_loot(&mut units, seed);
        let mut b = Battle::new(def.map, units, seed, self.permadeath);
        b.supports = self.support_list();
        b.objective = def.objective;
        b.reinforcements = def.reinforcements;
        // Chapter 2's reinforcements scale with difficulty: 2 / 3 / 3 (Hard's bonus makes them tougher).
        if self.chapter == 1 {
            let keep = match self.difficulty {
                Difficulty::Easy => 2,
                Difficulty::Normal => 2,
                Difficulty::Hard => 2,
            };
            b.reinforcements.truncate(keep);
        }
        for (_, e) in b.reinforcements.iter_mut() {
            self.story_harden(e);
        }
        b.villages = def.villages.into_iter().map(|(pos, reward)| Village { pos, reward, visited: false }).collect();
        b.chests = def.chests.into_iter().map(|(pos, reward)| super::battle::Chest { pos, reward, opened: false }).collect();
        b.fog = def.fog;
        b.biome = biome(self.chapter);
        b
    }

    /// Camp hint about the next battle: the enemy type it is heavy in (3+ foes, or the
    /// boss) and the slayer weapons the shop sells against it. None if nothing stands out.
    pub fn scout_report(&self) -> Option<String> {
        use super::terrain::MoveType;
        use ItemId::*;
        let b = self.battle(0);
        let foes: Vec<&Unit> = b.units.iter().filter(|u| u.team == Team::Enemy).chain(b.reinforcements.iter().map(|(_, u)| u)).collect();
        let armour = |u: &Unit| matches!(u.class, Class::Knight | Class::General);
        let mounted = |u: &Unit| u.class.move_type() == MoveType::Mounted;
        let flying = |u: &Unit| u.class.is_flying();
        let dark = |u: &Unit| u.class == Class::Sorcerer || u.weapon().is_some_and(|w| w.element == super::unit::Element::Dark);
        type Kind<'a> = (&'a str, &'a dyn Fn(&Unit) -> bool, &'a [ItemId]);
        // (plural, one of them, check, weapons that answer it)
        let kinds: [Kind; 4] = [
            ("armoured knights", &armour, &[Armorslayer, Hammer]),
            ("cavalry", &mounted, &[Horseslayer, WingSpear]),
            ("fliers", &flying, &[WyvernBow, WingSpear, Gale]),
            ("dark mages", &dark, &[Lumen]),
        ];
        let single = |name: &str| match name {
            "armoured knights" => "an armoured knight",
            "cavalry" => "a cavalry rider",
            "fliers" => "a flier",
            _ => "a dark mage",
        };
        let stock = super::items::shop_for(self.chapter);
        let mut best: Option<(usize, bool, &str, &[ItemId])> = None;
        for (name, test, weapons) in kinds {
            let n = foes.iter().filter(|u| test(u)).count();
            let boss = foes.iter().any(|u| u.is_boss && test(u));
            if (n >= 3 || boss) && best.is_none_or(|b| n > b.0) {
                best = Some((n, boss, name, weapons));
            }
        }
        let (n, boss, name, weapons) = best?;
        let sold: Vec<&str> = weapons.iter().filter(|w| stock.contains(w)).map(|w| w.name()).collect();
        let what = if boss && n < 3 { format!("the enemy commander is {}", single(name)) } else { format!("{} {} ahead{}", n, name, if boss { ", their commander among them" } else { "" }) };
        let tip = match sold.as_slice() {
            [] => String::new(),
            [one] => format!(" The shop's {} would help.", one),
            [rest @ .., last] => format!(" The shop's {} or {} would help.", rest.join(", "), last),
        };
        Some(format!("Scouts report {}.{}", what, tip))
    }

    /// Support bonds between current army members (missing ones start at zero).
    pub fn support_list(&self) -> Vec<SupportState> {
        let has = |n: &str| self.army.iter().any(|u| u.name == n);
        supports::pairs()
            .into_iter()
            .filter(|p| has(p.a) && has(p.b))
            .map(|p| self.supports.iter().find(|s| s.is(p.a, p.b)).cloned().unwrap_or_else(|| SupportState::new(p.a, p.b)))
            .collect()
    }

    /// Views the next conversation of support `i` (from `support_list`), raising its level.
    pub fn view_support(&mut self, a: &str, b: &str) -> Option<Vec<Line>> {
        let mut st = self.support_list().into_iter().find(|s| s.is(a, b))?;
        if !st.ready() {
            return None;
        }
        let lines = supports::conversation(a, b, st.level)?;
        st.level += 1;
        self.store_support(st);
        Some(lines)
    }

    fn store_support(&mut self, st: SupportState) {
        match self.supports.iter_mut().find(|s| s.is(&st.a, &st.b)) {
            Some(s) => *s = st,
            None => self.supports.push(st),
        }
    }

    /// Copies the battle's results back into the army and advances the chapter.
    pub fn finish_chapter(&mut self, b: &Battle) {
        // Rating and side quest before the army changes.
        let n = self.chapter;
        let rep = battle_report(n, b);
        if self.ratings.len() <= n {
            self.ratings.resize(n + 1, ' ');
        }
        self.ratings[n] = if self.ratings[n] == ' ' { rep.rating } else { best_rating(self.ratings[n], rep.rating) };
        if rep.quest.is_some_and(|q| q.1) && !self.quests_done.contains(&n) {
            self.quests_done.push(n);
            match side_quest(n).map(|q| q.1) {
                Some(Reward::Gold(g)) => self.gold += g,
                Some(Reward::Repair) => {}
                Some(Reward::Item(i)) => {
                    if self.convoy.len() < CONVOY_MAX {
                        self.convoy.push(Item::new(i));
                    } else {
                        self.gold += super::items::sell_price(&Item::new(i));
                    }
                }
                None => {}
            }
        }
        self.merge_units(b);
        self.gold += b.gold + self.def().reward_gold;
        self.shop_discount = false;
        self.skirmish_used = false;
        if self.chapter + 1 >= CHAPTER_COUNT {
            self.finished = true;
        } else {
            self.chapter += 1;
        }
    }

    fn merge_units(&mut self, b: &Battle) {
        // Rewards that didn't fit in a bag go to the convoy (sold if it is full too).
        for it in &b.overflow {
            if self.convoy.len() < CONVOY_MAX {
                self.convoy.push(*it);
            } else {
                self.gold += super::items::sell_price(it);
            }
        }
        for st in &b.supports {
            self.store_support(st.clone());
        }
        // Career records: one more battle for everyone who fought, MVP for the most
        // points this battle (kills, bosses, healing, saves, rescues).
        let starts: Vec<(String, super::unit::Record)> = self.army.iter().map(|a| (a.name.clone(), a.record)).collect();
        let mvp = battle_mvp(b, &starts);
        for u in b.units.iter().filter(|u| u.team == Team::Player) {
            let mut kept = u.clone();
            kept.record.battles += 1;
            if mvp.as_deref() == Some(u.name.as_str()) {
                kept.record.mvp += 1;
            }
            kept.hp = kept.stats.hp;
            kept.done = false;
            kept.talk = false;
            kept.alive = true;
            kept.ai = AiMode::Aggressive;
            kept.carrying = None;
            kept.carried = false;
            kept.dragon_turns = 0;
            kept.transformed = false;
            kept.phase_start = None;
            if kept.is_legend() {
                // Legendary heroes are never lost (and never promote).
                match self.legends.iter().position(|a| a.name == kept.name) {
                    Some(i) => self.legends[i] = kept,
                    None => self.legends.push(kept),
                }
                continue;
            }
            let lost = !u.alive && self.permadeath;
            match self.army.iter().position(|a| a.name == u.name) {
                Some(i) if lost => {
                    self.army.remove(i);
                    self.fallen.push(u.name.clone());
                }
                Some(i) => self.army[i] = kept,
                None if lost => self.fallen.push(u.name.clone()),
                None => self.army.push(kept),
            }
        }
    }
}

/// The free tile nearest the start tiles (not one of them, not `taken`), passable for `mt`:
/// where a legendary hero's extra slot goes.
/// Adds one more weapon the unit can use, matched to the chapter: the class's other weapon
/// type first, then a throwing weapon (Hand Axe, Javelin) or another tome. False if none fits.
fn add_spare_weapon(u: &mut Unit, chapter: usize, rng: &mut Rng) -> bool {
    use ItemId::*;
    if u.items.len() >= MAX_ITEMS {
        return false;
    }
    let tier = match chapter + 1 {
        0..=8 => 0,
        9..=16 => 1,
        _ => 2,
    };
    let pool: &[ItemId] = match tier {
        0 => &[IronSword, IronLance, IronAxe, ShortBow, Ember, Spark, Gloom, HandAxe, Javelin],
        1 => &[SteelSword, SteelLance, SteelAxe, SteelBow, Blaze, Thunderbolt, Gloom, HandAxe, Javelin],
        _ => &[SilverSword, SilverLance, SilverAxe, Longbow, Inferno, Stormcall, Umbra, HandAxe, Javelin],
    };
    let held_kinds: Vec<_> = u.items.iter().filter_map(|i| i.weapon()).map(|w| w.kind).collect();
    let held: Vec<ItemId> = u.items.iter().map(|i| i.id).collect();
    let usable: Vec<ItemId> = pool.iter().copied().filter(|id| u.can_use(*id) && !held.contains(id)).collect();
    // A weapon of a kind not carried yet, else any new usable weapon.
    let new_kind: Vec<ItemId> = usable.iter().copied().filter(|id| id.weapon().is_some_and(|w| !held_kinds.contains(&w.kind))).collect();
    let from = if new_kind.is_empty() { &usable } else { &new_kind };
    if from.is_empty() {
        return false;
    }
    let pick = from[(rng.next_u64() % from.len() as u64) as usize];
    u.items.push(Item::new(pick));
    true
}

/// Deploy slots asked for per chapter (0 = the map's own start tiles).
pub fn deploy_target(chapter: usize, d: Difficulty) -> usize {
    let not_easy = d != Difficulty::Easy;
    match chapter + 1 {
        8 => 11,
        9 if not_easy => 12,
        17 => 12,
        19 if not_easy => 15,
        20 => 12,
        21 => 16,
        22 => 12,
        23 => 13,
        24 => 16,
        _ => 0,
    }
}

fn extra_start(map: &super::map::Map, starts: &[Pos], taken: &[Pos], mt: super::terrain::MoveType) -> Option<Pos> {
    let mut best: Option<(i32, Pos)> = None;
    for y in 0..map.height {
        for x in 0..map.width {
            let p = Pos::new(x, y);
            if taken.contains(&p) || map.at(p).move_cost(mt).is_none() {
                continue;
            }
            let d = starts.iter().map(|s| s.manhattan(p)).min().unwrap_or(i32::MAX);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, p));
            }
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::battle::Outcome;
    use std::collections::HashSet;

    #[test]
    fn enemies_carry_fuller_kits_like_a_real_army() {
        let weapons = |u: &Unit| u.items.iter().filter(|i| i.weapon().is_some()).count();
        let heals = |u: &Unit| u.items.iter().filter(|i| matches!(i.id.info().kind, crate::logic::items::ItemKind::Heal(_))).count();
        for d in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
            let (mut regular, mut two, mut vul) = (0, 0, 0);
            for ch in 0..CHAPTER_COUNT {
                let c = Campaign::test_start(ch, false, d);
                let plain: Vec<Unit> = c.setup_now().enemies.into_iter().filter(|u| !u.talk).collect();
                let mut kit = plain.clone();
                c.equip_enemies(&mut kit, 3);
                for (u, p) in kit.iter().zip(&plain) {
                    for it in u.items.iter().filter(|i| i.weapon().is_some()) {
                        assert!(u.can_use(it.id), "ch {} {}: can't use {:?}", ch + 1, u.name, it.id);
                    }
                    assert!(u.items.len() <= crate::logic::items::MAX_ITEMS);
                    if u.is_boss {
                        assert!(weapons(u) >= 2, "ch {} boss {} weapons {:?}", ch + 1, u.name, u.items);
                        assert!(heals(u) >= 1, "ch {} boss {} carries a healing item", ch + 1, u.name);
                    } else if u.ai != AiMode::Stationary {
                        if ch < 3 || d == Difficulty::Easy {
                            assert_eq!(u.items.len(), p.items.len(), "ch {} {:?}: regular troops keep their kit", ch + 1, d);
                        }
                        regular += 1;
                        two += (weapons(u) > weapons(p)) as usize;
                        vul += (u.items.len() > p.items.len() && u.items.iter().any(|i| i.id == ItemId::Vulnerary)) as usize;
                    }
                }
            }
            if d != Difficulty::Easy {
                let (pt, pv) = (100 * two / regular, 100 * vul / regular);
                println!("{d:?}: {pt}% second weapon, {pv}% vulnerary of {regular}");
                assert!((15..=45).contains(&pt), "{d:?}: {pt}% carry a second weapon");
                assert!((8..=35).contains(&pv), "{d:?}: {pv}% carry a Vulnerary");
            }
        }
    }

    #[test]
    fn a_fallen_boss_leaves_its_healing_item_for_the_convoy() {
        let c = Campaign::test_start(4, false, Difficulty::Normal);
        let mut b = c.battle(1);
        let boss = b.units.iter().position(|u| u.team == Team::Enemy && u.is_boss).expect("chapter 5 has a boss");
        let before = b.overflow.len();
        b.units[boss].hp = 1;
        let hero = b.units.iter().position(|u| u.team == Team::Player).unwrap();
        b.units[hero].pos = Pos::new(b.units[boss].pos.x, b.units[boss].pos.y);
        // Defeat it directly.
        b.units[boss].hp = 0;
        b.debug_kill(boss);
        assert_eq!(b.overflow.len(), before + 1, "its Vulnerary goes to the convoy");
        assert_eq!(b.boss_drops.len(), 1);
    }

    #[test]
    fn bigger_chapters_deploy_more_units_and_nobody_overlaps() {
        let want = [(8, Difficulty::Easy, 11), (9, Difficulty::Easy, 10), (9, Difficulty::Normal, 12), (9, Difficulty::Hard, 12), (17, Difficulty::Normal, 12), (19, Difficulty::Hard, 15), (19, Difficulty::Easy, 12), (20, Difficulty::Easy, 12), (21, Difficulty::Normal, 16), (22, Difficulty::Hard, 12), (23, Difficulty::Normal, 13), (24, Difficulty::Hard, 16)];
        for (ch, d, n) in want {
            let mut c = Campaign::test_start(ch - 1, false, d);
            // Bring a legendary hero too: their extra slot must not land on anyone.
            c.sync_legends(&["Ren".to_string()]);
            c.pick_legend(Some("Ren"));
            assert_eq!(c.deploy_slots(), n, "chapter {ch} {d:?}");
            let b = c.battle(1);
            let mine = b.units.iter().filter(|u| u.team == Team::Player && !u.is_legend()).count();
            assert_eq!(mine, n.min(c.army.len()), "chapter {ch} {d:?}: deployed");
            assert!(b.units.iter().any(|u| u.team == Team::Player && u.is_legend()), "chapter {ch}: the legend joins");
            println!("ARMY ch{ch} {d:?}: army {} slots {} deployed {}", c.army.len(), n, mine);
            let mut seen = HashSet::new();
            for u in &b.units {
                assert!(seen.insert(u.pos), "chapter {ch} {d:?}: two units on {:?}", u.pos);
                assert!(b.map.at(u.pos).move_cost(u.class.move_type()).is_some(), "chapter {ch}: {} stands on impassable ground", u.name);
            }
        }
    }

    #[test]
    fn legendary_hero_joins_in_an_extra_slot_at_the_armys_level() {
        let mut c = Campaign::new(false);
        c.chapter = 6;
        c.begin_chapter();
        for later in 1..=6 {
            for j in chapter(later).joins {
                if !c.army.iter().any(|a| a.name == j.name) {
                    c.army.push(j);
                }
            }
        }
        for u in c.army.iter_mut() {
            u.level = 8;
        }
        assert!(c.sync_legends(&[]).is_empty(), "nothing owned");
        let avail = c.sync_legends(&["Ren".to_string()]);
        assert_eq!(avail, vec!["Ren".to_string()]);
        let ren = c.legends.iter().find(|u| u.name == "Ren").unwrap();
        assert_eq!(ren.level, 7, "one below the army's level");
        assert!(ren.stats.spd > 10 && ren.hp == ren.stats.hp);
        assert_eq!(ren.skill, Some(crate::logic::skills::Skill::FlowingStrikes));
        // Without a pick, no extra unit; with one, Ren stands next to the start tiles.
        let starts = setup(c.chapter).starts.len();
        let count = |b: &Battle| b.units.iter().filter(|u| u.team == Team::Player).count();
        let n0 = count(&c.battle(1));
        assert!(n0 <= starts);
        c.pick_legend(Some("Ren"));
        let b = c.battle(1);
        assert_eq!(count(&b), n0 + 1);
        let r = b.units.iter().find(|u| u.name == "Ren").unwrap();
        assert!(!setup(c.chapter).starts.contains(&r.pos));
        assert!(b.units.iter().filter(|u| u.alive && u.pos == r.pos).count() == 1, "own tile");
        assert!(c.army.iter().all(|u| u.name != "Ren"), "not part of the army");
        // A hero no longer owned can't be picked.
        c.sync_legends(&[]);
        assert_eq!(c.legend_pick, None);
    }

    #[test]
    fn legend_ad_trial_only_in_chapters_4_to_6() {
        let shown: Vec<usize> = (0..CHAPTER_COUNT).filter(|c| LEGEND_AD_CHAPTERS.contains(c)).map(|c| c + 1).collect();
        assert_eq!(shown, vec![4, 5, 6]);
    }

    #[test]
    fn rewarded_ad_limits_and_rewards() {
        let mut c = Campaign::new(false);
        c.chapter = 5;
        assert!(!c.ad_used("camp_gift"));
        c.mark_ad("camp_gift");
        c.mark_ad("camp_gift");
        assert!(c.ad_used("camp_gift"));
        assert_eq!(c.ads_used.len(), 1);
        assert!(!c.ad_used("arena_refund"), "each placement has its own limit");
        c.chapter = 6;
        assert!(!c.ad_used("camp_gift"), "a new camp, a new gift");
        assert_eq!(c.camp_gift(), 500 + 50 * c.army_level());
        assert_eq!(c.shop_cost(1000), 1000);
        c.shop_discount = true;
        assert_eq!(c.shop_cost(1000), 800);
        c.start_legend_trial("Ren");
        assert!(c.ad_used("legend_trial"));
        assert_eq!(c.sync_legends(&[]), vec!["Ren".to_string()]);
        // Old saves without these fields still load.
        let mut v = serde_json::to_value(&c).unwrap();
        v.as_object_mut().unwrap().remove("ads_used");
        v.as_object_mut().unwrap().remove("shop_discount");
        let back: Campaign = serde_json::from_value(v).unwrap();
        assert!(back.ads_used.is_empty() && !back.shop_discount);
    }

    #[test]
    fn legendary_trial_lasts_one_chapter() {
        // The ad trial (after the free chapters): one hero, one chapter.
        let mut c = Campaign::new(false);
        let ch = LEGEND_TRIAL_CHAPTERS + 2;
        c.chapter = ch;
        c.legend_trial = Some(("Hilde".to_string(), ch));
        assert_eq!(c.sync_legends(&[]), vec!["Hilde".to_string()]);
        c.pick_legend(Some("Hilde"));
        assert_eq!(c.legend_pick.as_deref(), Some("Hilde"));
        c.chapter = ch + 1;
        assert!(c.sync_legends(&[]).is_empty());
        assert_eq!(c.legend_pick, None);
    }

    #[test]
    fn every_legend_is_free_to_try_for_three_chapters() {
        let mut c = Campaign::new(false);
        assert_eq!(c.sync_legends(&[]).len(), 3, "chapter 1: all three on trial");
        c.pick_legend(Some("Hilde"));
        c.chapter = LEGEND_TRIAL_CHAPTERS - 1;
        assert_eq!(c.sync_legends(&[]).len(), 3);
        assert_eq!(c.legend_pick.as_deref(), Some("Hilde"));
        c.chapter = LEGEND_TRIAL_CHAPTERS;
        assert!(c.sync_legends(&[]).is_empty(), "trial over");
        assert_eq!(c.legend_pick, None);
        assert_eq!(c.sync_legends(&["Ren".to_string()]), vec!["Ren".to_string()]);
    }

    #[test]
    fn a_legends_weapon_grows_with_them() {
        let mut r = legend_unit("Ren").unwrap();
        let base = r.weapon().unwrap().might;
        r.level = 28;
        assert_eq!(r.weapon().unwrap().might, base + 7);
        let mut k = legend_unit("Korrath").unwrap();
        k.level = 12;
        k.dragon_turns = 2;
        assert_eq!(k.weapon().unwrap().might, crate::logic::items::DRAGON_BREATH.might + 3);
    }

    #[test]
    fn a_legends_own_weapon_cannot_be_stored_or_given_away() {
        let mut c = Campaign::new(false);
        c.sync_legends(&["Ren".to_string()]);
        let n = c.army.len();
        c.army.append(&mut c.legends);
        assert_eq!(c.army[n].items[0].id, ItemId::Gauntlets);
        assert!(!c.store(n, 0), "personal weapon must stay out of the convoy");
        assert!(!c.give(n, 0, 0), "personal weapon must not be traded");
        // Other items still move freely.
        assert!(c.receive(n, Item::new(ItemId::Elixir)));
        let k = c.army[n].items.len() - 1;
        assert!(c.store(n, k));
    }

    #[test]
    fn legendary_heroes_are_never_lost_and_never_promote() {
        let mut c = Campaign::new(true);
        c.sync_legends(&["Korrath".to_string()]);
        c.pick_legend(Some("Korrath"));
        let mut b = c.battle(1);
        let k = b.units.iter().position(|u| u.name == "Korrath").unwrap();
        b.units[k].alive = false;
        b.units[k].hp = 0;
        b.units[k].level = 10;
        b.units[k].dragon_turns = 2;
        b.units[k].transformed = true;
        assert_eq!(last_words("Korrath", Team::Player, false, true), Some("The fire burns low... I'll return when it rekindles."));
        c.merge_units(&b);
        assert!(!c.fallen.contains(&"Korrath".to_string()), "permadeath doesn't take them");
        let k = c.legends.iter().find(|u| u.name == "Korrath").unwrap();
        assert_eq!(k.class, Class::Shapeshifter, "legendary heroes don't promote");
        assert!(!k.can_promote());
        assert_eq!((k.level, k.hp, k.dragon_turns, k.transformed), (10, k.stats.hp, 0, false));
    }

    #[test]
    fn legendary_powers_in_combat() {
        use crate::logic::combat::{doubles, effectiveness};
        use crate::logic::map::Map;
        use crate::logic::terrain::Terrain;
        let p = Pos::new;
        let mut ren = legend_unit("Ren").unwrap();
        let mut foe = Unit::generic("F", Class::Fighter, Team::Enemy, 1, &[ItemId::IronAxe], p(0, 0));
        ren.stats.spd = foe.stats.spd + 2;
        assert!(doubles(&ren, &foe), "Flowing Strikes: 2 faster is enough");
        foe.skill = None;
        let mut other = foe.clone();
        other.stats.spd = foe.stats.spd + 2;
        assert!(!doubles(&other, &foe), "everyone else needs 4");
        let g = ItemId::Gauntlets.weapon().unwrap();
        assert_eq!(g.kind.triangle(crate::logic::unit::WeaponKind::Axe), 0);
        assert_eq!(crate::logic::unit::WeaponKind::Lance.triangle(g.kind), 0, "fists sit outside the triangle");
        let knight = Unit::generic("K", Class::Knight, Team::Enemy, 1, &[ItemId::IronLance], p(0, 0));
        assert_eq!(effectiveness(&ItemId::Ballista.weapon().unwrap(), &knight), 2);
        assert_eq!(effectiveness(&ItemId::Ballista.weapon().unwrap(), &foe), 1);
        // Unbreakable.
        let mut h = legend_unit("Hilde").unwrap();
        assert_eq!(h.spend(0), None);
        assert_eq!(h.items[0].uses, 99);

        // A small field: Hilde at (0,0), a slow knight 4 tiles away.
        let map = Map::filled(12, 3, Terrain::Plains);
        h.pos = p(0, 1);
        h.team = Team::Player;
        h.stats.spd = 20;
        let mut kn = knight.clone();
        kn.pos = p(4, 1);
        let mut b = Battle::new(map, vec![h, kn], 3, false);
        assert_eq!(b.targets_from(0, p(0, 1)), vec![1], "fires from where she stands");
        // The red attack range only counts her start tile: 3-6 from (0,1), never 1-2.
        let reach = b.reach(0);
        let threat = b.threat_tiles(0, &reach);
        assert!(threat.contains(&p(6, 1)) && threat.contains(&p(3, 1)));
        assert!(!threat.contains(&p(7, 1)), "no move-then-fire range");
        assert!(!threat.contains(&p(1, 1)) && !threat.contains(&p(2, 1)));
        let f = b.forecast(0, 1);
        assert_eq!(f.attacker.strikes, 1, "a ballista never shoots twice");
        assert_eq!(f.defender.strikes, 0, "the knight can't reach back");
        assert!(b.targets_from(0, p(1, 1)).is_empty(), "can't move and fire");
        b.move_unit(0, p(1, 1));
        assert!(b.targets_from(0, p(1, 1)).is_empty());
        b.move_unit(0, p(0, 1));
        assert_eq!(b.targets_from(0, p(0, 1)), vec![1], "moving back undoes it");
        b.begin_phase(crate::logic::battle::Phase::Enemy);
        b.begin_phase(crate::logic::battle::Phase::Player);
        b.move_unit(0, p(1, 1));
        b.begin_phase(crate::logic::battle::Phase::Enemy);
        b.begin_phase(crate::logic::battle::Phase::Player);
        assert_eq!(b.targets_from(0, b.units[0].pos), vec![1], "a new turn, a new shot");
    }

    #[test]
    fn korrath_transforms_once_for_three_turns() {
        use crate::logic::battle::Phase;
        use crate::logic::map::Map;
        use crate::logic::terrain::Terrain;
        let mut k = legend_unit("Korrath").unwrap();
        k.pos = Pos::new(0, 0);
        let mut foe = Unit::generic("F", Class::Fighter, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(2, 0));
        foe.ai = AiMode::Stationary;
        let mut b = Battle::new(Map::filled(6, 2, Terrain::Plains), vec![k, foe], 1, false);
        assert_eq!(b.units[0].attack_range(), Some((1, 1)), "claws");
        let before = b.forecast_from(0, Pos::new(1, 0), 1);
        assert!(b.can_transform(0));
        assert!(b.transform(0));
        assert!(!b.transform(0), "once per battle");
        assert_eq!(b.units[0].attack_range(), Some((1, 2)), "fire breath");
        let after = b.forecast_from(0, Pos::new(1, 0), 1);
        assert!(after.attacker.damage >= before.attacker.damage + 8, "+5 Str and Mt 9 breath");
        assert!(after.defender.damage + 6 <= before.defender.damage.max(6), "+6 Def");
        for turn in 0..3 {
            assert!(b.units[0].dragon_turns > 0, "turn {}", turn);
            b.begin_phase(Phase::Enemy);
            b.begin_phase(Phase::Player);
        }
        assert_eq!(b.units[0].dragon_turns, 0, "back to human form");
        assert_eq!(b.units[0].attack_range(), Some((1, 1)));
        assert!(!b.can_transform(0));
    }

    #[test]
    fn slayers_triple_might_against_their_prey() {
        use crate::logic::combat::effectiveness;
        let p = Pos::new(0, 0);
        let knight = Unit::generic("K", Class::Knight, Team::Enemy, 5, &[ItemId::IronLance], p);
        let cav = Unit::generic("C", Class::Cavalier, Team::Enemy, 5, &[ItemId::IronLance], p);
        let peg = Unit::generic("P", Class::PegasusKnight, Team::Enemy, 5, &[ItemId::IronLance], p);
        let sorc = Unit::generic("S", Class::Sorcerer, Team::Enemy, 5, &[ItemId::Gloom], p);
        let w = |id: ItemId| id.weapon().unwrap();
        assert_eq!(effectiveness(&w(ItemId::Armorslayer), &knight), 3);
        assert_eq!(effectiveness(&w(ItemId::Armorslayer), &cav), 1);
        assert_eq!(effectiveness(&w(ItemId::Hammer), &knight), 3);
        assert_eq!(effectiveness(&w(ItemId::Horseslayer), &cav), 3);
        assert_eq!(effectiveness(&w(ItemId::WingSpear), &peg), 3);
        assert_eq!(effectiveness(&w(ItemId::WingSpear), &cav), 3);
        assert_eq!(effectiveness(&w(ItemId::Gale), &peg), 3);
        assert_eq!(effectiveness(&w(ItemId::Lumen), &sorc), 3);
        assert_eq!(effectiveness(&w(ItemId::WyvernBow), &peg), 4);
        assert_eq!(effectiveness(&w(ItemId::ShortBow), &peg), 3);
        assert_eq!(effectiveness(&w(ItemId::IronSword), &knight), 1);
    }

    #[test]
    fn stat_boosters_raise_a_stat_up_to_its_cap() {
        let mut u = Unit::generic("U", Class::Mercenary, Team::Player, 1, &[ItemId::IronSword, ItemId::Speedwing, ItemId::SeraphRobe], Pos::new(0, 0));
        let spd = u.stats.spd;
        assert_eq!(u.boost(3, 2), Some(2));
        assert_eq!(u.stats.spd, spd + 2);
        let (hp, max) = (u.hp, u.stats.hp);
        assert_eq!(u.boost(0, 5), Some(5));
        assert_eq!((u.hp, u.stats.hp), (hp + 5, max + 5), "max HP and current HP both rise");
        u.stats.spd = 29;
        assert_eq!(u.boost(3, 2), Some(1), "only up to the cap");
        assert_eq!(u.boost(3, 2), None, "already capped");
    }

    #[test]
    fn camp_scouts_point_to_the_right_shop_weapon() {
        let mut c = Campaign::new(false);
        for n in 0..CHAPTER_COUNT {
            c.chapter = n;
            if let Some(r) = c.scout_report() {
                assert!(r.starts_with("Scouts report"), "{}", r);
            }
        }
    }

    #[test]
    fn some_enemies_carry_loot() {
        let mut c = Campaign::new(false);
        c.begin_chapter();
        let plain = setup(0).enemies;
        for seed in 1..20 {
            let b = c.battle(seed);
            let foes: Vec<&Unit> = b.units.iter().filter(|u| u.team == Team::Enemy).collect();
            // (Bosses always carry a healing item now: only regular troops carry loot.)
            let carrying = foes.iter().zip(&plain).filter(|(u, p)| !u.is_boss && u.items.len() > p.items.len()).count();
            assert!((1..=2).contains(&carrying), "1-2 enemies carry loot, got {}", carrying);
            assert!(carrying < foes.len(), "not every enemy carries something");
        }
    }

    #[test]
    fn hurt_enemy_drinks_a_vulnerary() {
        use crate::logic::ai::{decide, AiAction};
        let map = Map::from_rows(&["......", "......", "......"]);
        let mut foe = Unit::generic("F", Class::Brigand, Team::Enemy, 1, &[ItemId::IronAxe, ItemId::Vulnerary], Pos::new(0, 0));
        foe.hp = 3;
        let me = Unit::generic("K", Class::Knight, Team::Player, 10, &[ItemId::IronLance], Pos::new(5, 2));
        let b = Battle::new(map, vec![foe, me], 1, true);
        assert_eq!(decide(&b, 0), AiAction::Heal { item: 1 });
    }

    #[test]
    fn weapon_wear_is_kept_after_chapters_skirmishes_and_the_arena() {
        // Every strike (hit or miss) costs a use, and the count carries over.
        let mut c = Campaign::new(false);
        c.begin_chapter();
        let kael = c.army.iter().position(|u| u.name == "Kael").unwrap();
        let full = c.army[kael].items[0].uses;
        let wear = |c: &Campaign| full - c.army[kael].items[0].uses;
        // A won chapter.
        let mut b = c.battle(1);
        let i = b.units.iter().position(|u| u.name == "Kael").unwrap();
        b.units[i].items[0].uses -= 6;
        c.finish_chapter(&b);
        assert_eq!(wear(&c), 6, "chapter wear kept");
        // A lost skirmish (retreat).
        let mut s = c.skirmish(7);
        let i = s.units.iter().position(|u| u.name == "Kael").unwrap();
        s.units[i].items[0].uses -= 2;
        c.keep_wear(&s);
        assert_eq!(wear(&c), 8, "lost skirmish wear kept");
        // A won skirmish.
        let mut s = c.skirmish(8);
        let i = s.units.iter().position(|u| u.name == "Kael").unwrap();
        s.units[i].items[0].uses -= 1;
        c.finish_skirmish(&s);
        assert_eq!(wear(&c), 9, "won skirmish wear kept");
        // The arena, lost.
        c.gold = 100_000;
        let foe = c.arena_challenger(kael, 3);
        let mut a = c.start_arena(kael, foe, 100, 3, false).unwrap();
        let i = a.units.iter().position(|u| u.team == Team::Player).unwrap();
        a.units[i].items[0].uses -= 3;
        c.finish_arena(&a, false);
        assert_eq!(wear(&c), 12, "arena wear kept");
        // The next chapter starts with the same worn weapon.
        c.begin_chapter();
        assert_eq!(wear(&c), 12, "no reset at the next chapter");
    }

    #[test]
    fn daily_challenge_pays_once_per_day() {
        let mut c = Campaign::new(false);
        c.chapter = 3;
        c.begin_chapter();
        let day = 20_000;
        assert!(c.daily_open(day));
        let a = c.start_daily(day).unwrap();
        let b = c.start_daily(day).unwrap();
        assert_eq!(a.map.width, b.map.width, "same map all day");
        let gold = c.gold;
        c.finish_skirmish(&a);
        assert!(c.gold > gold + DAILY_GOLD_BASE, "bonus paid");
        assert!(c.convoy.iter().any(|i| i.id == ItemId::Elixir));
        assert!(!c.daily_open(day) && c.start_daily(day).is_none(), "once per day");
        assert!(c.daily_open(day + 1), "a new challenge tomorrow");
        // Streak: days 2..7 in a row; day 3 adds an Elixir, day 7 a Master Seal.
        for d in 1..=6 {
            let b = c.start_daily(day + d).unwrap();
            c.finish_skirmish(&b);
        }
        assert_eq!(c.daily_streak, 7);
        assert!(c.convoy.iter().any(|i| i.id == ItemId::MasterSeal), "day-7 bonus");
        let b = c.start_daily(day + 9).unwrap();
        c.finish_skirmish(&b);
        assert_eq!(c.daily_streak, 1, "a missed day restarts the streak");
    }

    #[test]
    fn objectives_track_progress() {
        let mut c = Campaign::new(false);
        c.chapter = 1;
        c.begin_chapter();
        let mut b = c.battle(1);
        let lines = objectives(Some(1), &b);
        assert_eq!(lines[0].kind, "Main");
        assert!(lines.iter().any(|l| l.kind == "Side"));
        assert!(lines.iter().any(|l| l.kind == "Rank"));
        b.turn = 99;
        assert!(objectives(Some(1), &b).iter().any(|l| l.kind == "Rank" && l.state == GoalState::Failed));
        assert_eq!(objectives(None, &b).len(), 1, "skirmish: main goal only");
    }

    #[test]
    fn arena_bouts_are_played_and_never_cost_the_unit() {
        // Permadeath off: a fighter who falls comes home (see arena_permadeath_* for on).
        let mut c = Campaign::new(false);
        c.chapter = 3;
        c.begin_chapter();
        c.gold = 5000;
        let foe = c.arena_challenger(0, 7);
        let bet = c.arena_bet(0);
        let mut b = c.start_arena(0, foe, bet, 7, false).unwrap();
        assert_eq!(c.gold, 5000 - bet, "bet taken up front");
        assert_eq!(b.map.width, arena_map().width);
        assert_eq!(b.units.len(), 2);
        // Lose: the fighter falls but comes home at full HP.
        let me = b.units.iter().position(|u| u.team == Team::Player).unwrap();
        b.units[me].alive = false;
        b.units[me].hp = 0;
        assert_eq!(b.outcome(), Outcome::Defeat);
        assert_eq!(c.finish_arena(&b, false).gold, 0);
        assert!(c.army[0].alive && c.army[0].hp == c.army[0].stats.hp && c.fallen.is_empty());
        // Win: double the bet back.
        let foe = c.arena_challenger(0, 8);
        let mut b = c.start_arena(0, foe, bet, 8, false).unwrap();
        let them = b.units.iter().position(|u| u.team == Team::Enemy).unwrap();
        b.units[them].alive = false;
        assert_eq!(b.outcome(), Outcome::Victory);
        let gold = c.gold;
        assert_eq!(c.finish_arena(&b, true).gold, bet * 2);
        assert_eq!(c.gold, gold + bet * 2);
        assert!(c.arena_pending.is_none());
        assert_eq!(c.army[0].record.arena_wins, 1);
        // Three offers, easy to hard, with rising bets.
        let offers = c.arena_offers(0, 3);
        assert_eq!(offers.len(), 3);
        assert!(offers[0].bet < offers[1].bet && offers[1].bet < offers[2].bet);
        assert!(offers[0].foe.level <= offers[2].foe.level);
        // Gold rank raises the stakes.
        c.army[0].record.arena_wins = 6;
        assert!(c.arena_offers(0, 3)[1].bet > offers[1].bet);
    }

    #[test]
    fn skirmish_rewards_are_random_but_repeatable() {
        let mut c = Campaign::new(false);
        c.chapter = 8;
        c.begin_chapter();
        let rewards = |seed: u64| -> Vec<Reward> {
            let b = c.skirmish(seed);
            b.villages.iter().map(|v| v.reward).chain(b.chests.iter().map(|ch| ch.reward)).collect()
        };
        assert_eq!(rewards(5), rewards(5), "same seed, same rewards (the Daily stays fixed all day)");
        let kinds: std::collections::HashSet<String> = (0..20).flat_map(rewards).map(|r| format!("{:?}", r)).collect();
        assert!(kinds.len() > 4, "rewards vary between skirmishes: {kinds:?}");
        let mut rng = Rng::new(1);
        assert!((0..2000).all(|_| random_reward(2, 5, true, &mut rng) != Reward::Item(ItemId::MasterSeal)), "no seals before Chapter 8");
    }

    #[test]
    fn reward_odds_add_up_and_hold() {
        for o in VILLAGE_ODDS.iter().chain(CHEST_ODDS.iter()) {
            assert_eq!(o.gold + o.vulnerary + o.elixir + o.key + o.smith + o.weapon + o.seal, 100, "{o:?}");
        }
        assert!(CHEST_ODDS.iter().all(|o| o.smith == 0), "chests never hold a smith");
        // Over many draws the shares come out close to the table (Ch 15 chests).
        let mut rng = Rng::new(42);
        let n = 20_000;
        let draws: Vec<Reward> = (0..n).map(|_| random_reward(14, 20, true, &mut rng)).collect();
        let share = |f: &dyn Fn(&Reward) -> bool| draws.iter().filter(|r| f(r)).count() as f32 * 100.0 / n as f32;
        let weapon = share(&|r| matches!(r, Reward::Item(i) if reward_weapons(2).contains(i)));
        let seal = share(&|r| *r == Reward::Item(ItemId::MasterSeal));
        let gold = share(&|r| matches!(r, Reward::Gold(_)));
        assert!((weapon - 55.0).abs() < 2.0, "weapons {weapon}%");
        assert!((seal - 15.0).abs() < 2.0, "seals {seal}%");
        assert!((gold - 10.0).abs() < 2.0, "gold {gold}%");
    }

    #[test]
    fn healers_can_be_mvp() {
        use crate::logic::unit::Record;
        let mut c = Campaign::new(false);
        c.begin_chapter();
        let mut b = c.battle(1);
        let starts: Vec<(String, Record)> = c.army.iter().map(|a| (a.name.clone(), a.record)).collect();
        let fighter = b.units.iter().position(|u| u.name == "Brenna").unwrap();
        let healer = b.units.iter().position(|u| u.name == "Liese").unwrap();
        b.units[fighter].record.kills += 4; // 12 points
        b.units[healer].record.healed += 120; // 12 points
        b.units[healer].record.saves += 2; // +4
        assert_eq!(battle_mvp(&b, &starts).as_deref(), Some("Liese"));
        c.finish_chapter(&b);
        let l = c.army.iter().find(|u| u.name == "Liese").unwrap();
        assert_eq!((l.record.mvp, l.record.healed, l.record.saves), (1, 120, 2));
    }

    #[test]
    fn heals_are_recorded() {
        let mut c = Campaign::new(false);
        c.begin_chapter();
        let mut b = c.battle(1);
        let healer = b.units.iter().position(|u| u.name == "Liese").unwrap();
        let hurt = b.units.iter().position(|u| u.name == "Kael").unwrap();
        b.units[hurt].hp = 2; // below a third: a save
        let rep = b.heal(healer, hurt);
        let r = b.units[healer].record;
        assert_eq!((r.heals, r.healed, r.saves), (1, rep.amount as u32, 1));
    }

    #[test]
    fn convoy_sorts_by_type() {
        let mut c = Campaign::new(false);
        c.convoy = vec![Item::new(ItemId::Vulnerary), Item::new(ItemId::IronAxe), Item::new(ItemId::IronSword), Item::new(ItemId::MasterSeal), Item::new(ItemId::IronLance)];
        c.sort_convoy();
        let ids: Vec<ItemId> = c.convoy.iter().map(|i| i.id).collect();
        assert_eq!(ids, vec![ItemId::IronSword, ItemId::IronLance, ItemId::IronAxe, ItemId::Vulnerary, ItemId::MasterSeal]);
    }

    #[test]
    fn village_smiths_appear_in_several_chapters() {
        let n = (0..CHAPTER_COUNT).filter(|&c| setup(c).villages.iter().any(|(_, r)| *r == Reward::Repair)).count();
        assert!(n >= 3, "only {n} chapters have a village smith");
    }

    #[test]
    fn battles_and_mvp_are_recorded() {
        let mut c = Campaign::new(false);
        c.begin_chapter();
        let mut b = c.battle(1);
        let kael = b.units.iter().position(|u| u.name == "Kael").unwrap();
        b.units[kael].record.kills += 2;
        c.finish_chapter(&b);
        let k = c.army.iter().find(|u| u.name == "Kael").unwrap();
        assert_eq!((k.record.kills, k.record.battles, k.record.mvp), (2, 1, 1));
        assert!(c.army.iter().filter(|u| u.name != "Kael").all(|u| u.record.mvp == 0 && u.record.battles == 1));
    }

    #[test]
    fn every_chapter_is_valid() {
        use crate::logic::terrain::{MoveType, Terrain};
        for n in 0..CHAPTER_COUNT {
            let def = chapter(n);
            let st = setup(n);
            let map = &st.map;
            assert_eq!((map.width, map.height), def.tier.size(), "chapter {n}");
            let mut seen = HashSet::new();
            for &s in &st.starts {
                assert!(map.at(s).move_cost(MoveType::Infantry).is_some(), "chapter {n}: start {s:?} impassable");
                assert!(seen.insert(s), "chapter {n}: duplicate start {s:?}");
            }
            assert!(st.starts.len() >= def.tier.deploy().min(8), "chapter {n}: only {} starts", st.starts.len());
            for u in st.enemies.iter().chain(st.reinforcements.iter().map(|(_, u)| u)) {
                assert!(map.in_bounds(u.pos), "chapter {n}: {} off map", u.name);
                assert!(map.at(u.pos).move_cost(u.class.move_type()).is_some(), "chapter {n}: {} on impassable {:?}", u.name, u.pos);
                assert!(u.weapon().is_some(), "chapter {n}: {} has no usable weapon", u.name);
            }
            for u in &st.enemies {
                assert!(seen.insert(u.pos), "chapter {n}: {} overlaps at {:?}", u.name, u.pos);
            }
            for (v, _) in &st.villages {
                assert_eq!(map.at(*v), Terrain::Village, "chapter {n}: village tile {v:?}");
            }
            if let Objective::Seize(t) = st.objective {
                assert_eq!(map.at(t), Terrain::Throne);
                assert!(st.enemies.iter().any(|u| u.is_boss && u.pos == t), "chapter {n}: boss should hold the throne");
            }
            if matches!(st.objective, Objective::Boss) {
                assert_eq!(st.enemies.iter().filter(|u| u.is_boss).count(), 1, "chapter {n} needs one boss");
            }
            for (name, _) in &def.talks {
                assert!(st.enemies.iter().any(|u| u.name == *name && u.talk), "chapter {n}: talk target {name}");
            }
            for u in &def.joins {
                for k in &u.items {
                    assert!(u.can_use(k.id), "{} can't use {:?}", u.name, k.id);
                }
            }
            assert!(!def.intro.is_empty() && !def.outro.is_empty());
            let expected = match def.tier {
                Tier::Small => 7..=13,
                Tier::Medium => 11..=22,
                Tier::Large => 14..=28,
                Tier::ExtraLarge => 19..=38,
            };
            assert!(expected.contains(&st.enemies.len()), "chapter {n}: {} enemies for {:?}", st.enemies.len(), def.tier);
        }
    }

    #[test]
    fn allied_troops_are_placed_and_fight_for_the_player() {
        let mut with_allies = 0;
        for n in 0..CHAPTER_COUNT {
            let want: usize = allies_for(n).iter().map(|q| q.count).sum();
            let st = setup(n);
            assert_eq!(st.allies.len(), want, "chapter {n}: allies placed");
            for a in &st.allies {
                assert_eq!(a.team, Team::Ally);
                assert!(st.starts.iter().all(|s| *s != a.pos), "chapter {n}: ally on a start tile");
                assert!(st.enemies.iter().all(|e| e.pos != a.pos));
                for k in &a.items {
                    assert!(a.can_use(k.id), "{} can't use {:?}", a.name, k.id);
                }
            }
            if want > 0 {
                with_allies += 1;
            }
        }
        assert!(with_allies >= 6, "about six chapters have green allies");
        let mut c = Campaign::new(false);
        c.chapter = 2;
        c.begin_chapter();
        let b = c.battle(1);
        assert!(b.units.iter().any(|u| u.team == Team::Ally));
        let mut c2 = c.clone();
        c2.finish_chapter(&b);
        assert!(c2.army.iter().all(|u| u.team == Team::Player), "allies never join the army");
    }

    #[test]
    fn named_ally_leaders_lead_their_troops() {
        for (name, chapters) in [("Captain Marta", [8, 11]), ("Khadra", [13, 14])] {
            for n in chapters {
                let st = setup(n);
                assert!(st.allies.iter().any(|a| a.name == name), "{name} fights in chapter {}", n + 1);
                let d = chapter(n);
                assert!(d.intro.iter().chain(d.outro.iter()).any(|l| l.speaker == name), "{name} speaks in chapter {}", n + 1);
            }
        }
    }

    #[test]
    fn campaign_has_24_chapters_in_four_acts() {
        assert_eq!(CHAPTER_COUNT, 24);
        let mut markers = Vec::new();
        for n in 0..CHAPTER_COUNT {
            let d = chapter(n);
            for line in d.intro.iter().chain(d.outro.iter()) {
                if line.text.starts_with("ACT ") || line.text.starts_with("END OF ACT") {
                    markers.push((n, line.text.split(' ').take(4).collect::<Vec<_>>().join(" ")));
                }
            }
        }
        let ends: Vec<usize> = markers.iter().filter(|(_, t)| t.starts_with("END")).map(|(n, _)| *n).collect();
        assert_eq!(ends, vec![5, 11, 17], "acts end after chapters 6, 12 and 18");
        let titles: std::collections::HashSet<&str> = (0..CHAPTER_COUNT).map(|n| chapter(n).title).collect();
        assert_eq!(titles.len(), CHAPTER_COUNT, "every chapter has its own title");
    }

    #[test]
    fn all_four_map_sizes_are_used() {
        let tiers: Vec<Tier> = (0..CHAPTER_COUNT).map(|n| chapter(n).tier).collect();
        for t in [Tier::Small, Tier::Medium, Tier::Large, Tier::ExtraLarge] {
            assert!(tiers.contains(&t), "{t:?} unused");
        }
        assert_eq!(chapter(CHAPTER_COUNT - 1).tier, Tier::ExtraLarge, "finale is the biggest battle");
    }

    #[test]
    fn every_hero_has_last_words() {
        let mut heroes: Vec<String> = starting_army().into_iter().map(|u| u.name).collect();
        for n in 0..CHAPTER_COUNT {
            heroes.extend(chapter(n).joins.into_iter().map(|u| u.name));
            heroes.extend(setup(n).enemies.into_iter().filter(|u| u.talk).map(|u| u.name));
        }
        for h in heroes {
            assert!(last_words(&h, Team::Player, false, true).is_some(), "{} has no last words", h);
        }
        assert!(last_words("Soldier", Team::Enemy, false, true).is_none(), "generic foes stay silent");
    }

    #[test]
    fn a_battle_in_progress_survives_save_and_load() {
        let mut c = Campaign::new(true);
        c.chapter = 5;
        let mut b = c.battle(7);
        b.begin_phase(crate::logic::battle::Phase::Player);
        b.units[0].hp -= 3;
        b.turn = 4;
        c.suspended = Some(Suspended { battle: b.clone(), chapter: Some(5) });
        let json = serde_json::to_string(&c).unwrap();
        let back: Campaign = serde_json::from_str(&json).unwrap();
        let sb = back.suspended.unwrap();
        assert_eq!(sb.chapter, Some(5));
        assert_eq!(sb.battle.turn, 4);
        assert_eq!(sb.battle.units.len(), b.units.len());
        assert_eq!(sb.battle.units[0].hp, b.units[0].hp);
        assert_eq!(sb.battle.map.width, b.map.width);
        assert!(sb.battle.units.iter().any(|u| u.team == Team::Ally), "allies are saved too");
        // Old saves without the field still load.
        let legacy = json.replace(",\"suspended\":", ",\"_x\":");
        assert!(serde_json::from_str::<Campaign>(&legacy).is_ok());
    }

    #[test]
    fn the_final_battle_pays_in_things_you_can_use() {
        let last = CHAPTER_COUNT - 1;
        let s = setup(last);
        assert!(!s.chests.is_empty(), "the final map has chests");
        assert!(s.chests.iter().any(|(_, r)| *r == Reward::Item(ItemId::PowerRing)), "the old gold chest is a Power Ring");
        assert!(s.chests.iter().all(|(_, r)| !matches!(r, Reward::Gold(_))), "no unspendable gold in the final battle's chests");
        assert!(matches!(side_quest(last).unwrap().1, Reward::Item(_)), "the final side quest gives a keepsake for New Game+");
        assert!(side_reward_note(last).contains("New Game+"));
        assert!(side_reward_note(last - 1).is_empty());
    }

    #[test]
    fn side_quests_and_ratings() {
        for n in 0..CHAPTER_COUNT {
            assert!(side_quest(n).is_some(), "chapter {n} has a side quest");
        }
        let mut c = Campaign::new(false);
        c.begin_chapter();
        let mut b = c.battle(1);
        b.turn = 3;
        for v in b.villages.iter_mut() {
            v.visited = true;
        }
        let r = battle_report(0, &b);
        assert_eq!(r.losses, 0);
        assert!(matches!(r.rating, 'S' | 'A'), "fast, flawless win rates highly: {:?}", r);
        let gold = c.gold;
        let convoy = c.convoy.len();
        let quest_ok = r.quest.unwrap().1;
        c.finish_chapter(&b);
        assert_eq!(c.ratings[0], r.rating);
        if quest_ok {
            assert!(c.quests_done.contains(&0));
            assert!(c.convoy.len() > convoy || c.gold > gold + c.def().reward_gold * 0, "reward granted");
        }
        // A slow, costly win rates lower.
        let mut slow = c.battle(2);
        slow.turn = 30;
        for u in slow.units.iter_mut().filter(|u| u.team == Team::Player).take(2) {
            u.alive = false;
        }
        assert_eq!(battle_report(1, &slow).rating, 'D');
    }

    #[test]
    fn camp_features_unlock_with_the_story() {
        let mut c = Campaign::new(false);
        for f in [Feature::Arena, Feature::Forge, Feature::Hire] {
            if TEST_BUILD {
                break;
            }
            c.chapter = f.opens_at() - 1;
            assert!(!c.unlocked(f), "{:?} too early", f);
            c.chapter = f.opens_at();
            assert!(c.unlocked(f) && c.newly_unlocked(f));
            c.chapter += 1;
            assert!(c.unlocked(f) && !c.newly_unlocked(f));
        }
        let mut ng = Campaign::new(false);
        ng.ng_plus = 1;
        assert!(ng.unlocked(Feature::Hire), "New Game+ opens everything");
        assert!(ng.arena_team_open(), "New Game+ opens 2 vs 2 too");
        // Real build: Arena 1 vs 1 after Chapter 1, 2 vs 2 before Chapter 3, Hire and
        // Forge before Chapter 5. (The Test build opens everything at once.)
        assert_eq!(Feature::Arena.opens_at(), 1);
        assert_eq!(Feature::Hire.opens_at(), 4);
        assert_eq!(Feature::Forge.opens_at(), 4);
        assert_eq!(ARENA_TEAM_FROM, 2);
        let mut c = Campaign::new(false);
        assert_eq!(c.arena_team_open(), TEST_BUILD);
        c.chapter = ARENA_TEAM_FROM;
        assert!(c.arena_team_open());
    }

    #[test]
    fn test_start_builds_a_ready_army_for_every_chapter() {
        for n in 0..CHAPTER_COUNT {
            let c = Campaign::test_start(n, false, Difficulty::Normal);
            assert_eq!(c.chapter, n);
            assert!(c.army.iter().any(|u| u.is_lord), "chapter {}: Kael is there", n + 1);
            for j in chapter(n).joins {
                assert!(c.army.iter().any(|u| u.name == j.name), "chapter {}: {} joined", n + 1, j.name);
            }
            let target = (2.0 + n as f32 * 1.6).round() as i32;
            assert!(c.army.iter().all(|u| u.effective_level() >= target.min(30)), "chapter {}: levelled", n + 1);
            assert!(c.required().len() <= setup(n).starts.len());
            // A battle can start from it.
            let b = c.battle(1);
            assert!(b.units.iter().any(|u| u.team == Team::Player));
        }
        // Late chapters: the army is promoted.
        let first = Campaign::test_start(0, false, Difficulty::Normal);
        assert_eq!(first.convoy.iter().filter(|i| i.id == ItemId::MasterSeal).count(), 5);
        let late = Campaign::test_start(20, false, Difficulty::Normal);
        assert!(late.army.iter().filter(|u| u.class.is_promoted()).count() >= late.army.len() / 2);
    }

    #[test]
    fn one_skirmish_per_camp() {
        let mut c = Campaign::new(false);
        assert!(TEST_BUILD || c.start_skirmish(1).is_none(), "locked in chapter 1");
        c.chapter = 2;
        assert!(c.start_skirmish(1).is_some());
        assert!(c.start_skirmish(2).is_none(), "already used this camp");
        let b = c.battle(3);
        c.finish_chapter(&b);
        assert!(c.start_skirmish(4).is_some(), "resets after the next chapter");
    }

    #[test]
    fn shop_stock_grows_in_tiers() {
        use crate::logic::items::shop_stock as shop_for;
        let early = shop_for(0);
        assert!(early.contains(&ItemId::IronSword) && !early.contains(&ItemId::SteelSword));
        assert!(shop_for(2).contains(&ItemId::SteelSword));
        assert!(!shop_for(6).contains(&ItemId::SilverSword) && shop_for(7).contains(&ItemId::SilverSword));
        assert!(!shop_for(12).contains(&ItemId::KeenSword) && shop_for(13).contains(&ItemId::KeenSword));
        assert!((0..15).all(|n| !shop_for(n).contains(&ItemId::MasterSeal)), "seals on sale only after Chapter 15");
        for n in 1..CHAPTER_COUNT {
            assert!(shop_for(n - 1).iter().all(|i| shop_for(n).contains(i)), "stock never shrinks");
        }
    }

    #[test]
    fn convoy_store_withdraw_and_give() {
        let mut c = Campaign::new(false);
        let n = c.army[0].items.len();
        assert!(c.store(0, 0));
        assert_eq!(c.army[0].items.len(), n - 1);
        assert_eq!(c.convoy.len(), 1);
        assert!(c.withdraw(0, 1));
        assert!(c.convoy.is_empty());
        let before = c.army[2].items.len();
        assert!(c.give(1, 0, 2));
        assert_eq!(c.army[2].items.len(), before + 1);
        while c.army[3].items.len() < MAX_ITEMS {
            c.army[3].items.push(Item::new(ItemId::Vulnerary));
        }
        assert!(!c.give(0, 0, 3), "receiver full");
        assert!(c.receive(3, Item::new(ItemId::Elixir)), "full bag -> convoy");
        assert_eq!(c.convoy.last().unwrap().id, ItemId::Elixir);
    }

    #[test]
    fn full_bag_rewards_reach_the_convoy() {
        let mut c = Campaign::new(false);
        let mut b = c.battle(1);
        b.overflow.push(Item::new(ItemId::MasterSeal));
        c.finish_chapter(&b);
        assert!(c.convoy.iter().any(|i| i.id == ItemId::MasterSeal));
    }

    #[test]
    fn mercenary_names_never_clash_with_the_story() {
        let mut story: HashSet<String> = starting_army().into_iter().map(|u| u.name).collect();
        for n in 0..CHAPTER_COUNT {
            story.extend(chapter(n).joins.into_iter().map(|u| u.name));
            story.extend(setup(n).enemies.into_iter().map(|u| u.name));
        }
        for m in MERC_NAMES {
            assert!(!story.contains(m), "mercenary name {} is used by the story", m);
        }
    }

    #[test]
    fn some_heroes_and_some_mercenaries_have_skills() {
        use crate::logic::skills::{hero_skill, Skill};
        let mut heroes: Vec<Unit> = starting_army();
        for n in 0..CHAPTER_COUNT {
            heroes.extend(chapter(n).joins);
            heroes.extend(setup(n).enemies.into_iter().filter(|u| u.talk));
        }
        let skilled = heroes.iter().filter(|u| u.skill.is_some()).count();
        assert!(skilled > 5 && skilled < heroes.len(), "only some heroes have a skill ({skilled}/{})", heroes.len());
        assert_eq!(heroes[0].skill, Some(Skill::Charisma), "Kael leads with Charisma");
        assert_eq!(hero_skill("Soldier"), None, "generic soldiers have none");
        // Across many camps, some mercenaries are skilled and cost more.
        let mut c = Campaign::new(false);
        let (mut with, mut without) = (0, 0);
        for ch in Feature::Hire.opens_at()..CHAPTER_COUNT {
            c.chapter = ch;
            for o in c.hire_offers() {
                if o.unit.skill.is_some() {
                    with += 1;
                    assert!(crate::logic::skills::MERC_SKILLS.contains(&o.unit.skill.unwrap()));
                } else {
                    without += 1;
                }
            }
        }
        assert!(with > 0 && without > 0, "mercs: {with} skilled, {without} plain");
    }

    #[test]
    fn mercenaries_for_hire() {
        let mut c = Campaign::new(false);
        assert!(TEST_BUILD || c.hire_offers().is_empty(), "hiring opens later");
        c.chapter = Feature::Hire.opens_at();
        let offers = c.hire_offers();
        assert_eq!(offers.len(), 3);
        assert_eq!(c.hire_offers()[0].unit.name, offers[0].unit.name, "stable within a camp");
        assert!(c.hire(0).is_err(), "no gold yet");
        c.gold = 100_000;
        let size = c.army.len();
        let name = c.hire(0).unwrap();
        assert_eq!(c.army.len(), size + 1);
        assert_eq!(c.army.last().unwrap().team, Team::Player);
        assert!(c.hire_offers().iter().all(|o| o.unit.name != name), "hired mercs leave the list");
        for o in c.hire_offers() {
            for it in &o.unit.items {
                assert!(o.unit.can_use(it.id), "{} can't use {:?}", o.unit.name, it.id);
            }
        }
    }

    #[test]
    fn starting_army_can_use_its_items() {
        for u in starting_army() {
            for k in &u.items {
                assert!(u.can_use(k.id), "{} can't use {:?}", u.name, k.id);
            }
        }
    }

    #[test]
    fn carry_over_between_chapters() {
        let mut c = Campaign::new(true);
        c.begin_chapter();
        let mut b = c.battle(1);
        // Kael levels up; Tamsin falls; the boss dies.
        b.units[0].level = 3;
        b.units[0].hp = 1;
        let tamsin = b.units.iter().position(|u| u.name == "Tamsin").unwrap();
        b.units[tamsin].alive = false;
        let boss = b.units.iter().position(|u| u.is_boss).unwrap();
        b.units[boss].alive = false;
        b.gold = 100;
        assert_eq!(b.outcome(), Outcome::Victory);
        c.finish_chapter(&b);
        assert_eq!(c.chapter, 1);
        assert_eq!(c.army[0].level, 3);
        assert_eq!(c.army[0].hp, c.army[0].stats.hp, "healed between chapters");
        assert!(!c.army.iter().any(|u| u.name == "Tamsin"), "permadeath");
        assert_eq!(c.fallen, vec!["Tamsin".to_string()]);
        assert_eq!(c.gold, 100 + chapter(0).reward_gold);
        c.begin_chapter();
        c.begin_chapter();
        assert_eq!(c.army.iter().filter(|u| u.name == "Holt").count(), 1, "joins applied once");
    }

    #[test]
    fn casual_mode_keeps_fallen_and_recruits_join() {
        let mut c = Campaign::new(false);
        c.chapter = 1;
        c.begin_chapter();
        let mut b = c.battle(1);
        let dain = b.units.iter().position(|u| u.name == "Dain").unwrap();
        b.recruit(dain);
        let liese = b.units.iter().position(|u| u.name == "Liese").unwrap();
        b.units[liese].alive = false;
        c.finish_chapter(&b);
        assert!(c.army.iter().any(|u| u.name == "Liese"));
        let d = c.army.iter().find(|u| u.name == "Dain").unwrap();
        assert_eq!(d.team, Team::Player);
        assert!(!d.talk);
    }

    #[test]
    fn story_speakers_are_required_and_absent_heroes_stay_silent() {
        let mut c = Campaign::new(true);
        c.begin_chapter();
        let names: Vec<String> = c.required().iter().map(|&i| c.army[i].name.clone()).collect();
        for n in ["Kael", "Brenna", "Liese", "Orrin"] {
            assert!(names.contains(&n.to_string()), "{n} speaks in chapter 1");
        }
        for n in 0..CHAPTER_COUNT {
            c.chapter = n;
            assert!(c.required().len() <= setup(n).starts.len().saturating_sub(2), "chapter {} leaves room to choose", n + 1);
        }
        // Brenna fell: her lines disappear, narration and villains stay.
        c.chapter = 0;
        c.army.retain(|u| u.name != "Brenna");
        let lines = c.present_lines(chapter(0).intro);
        assert!(lines.iter().all(|l| l.speaker != "Brenna"));
        assert!(lines.iter().any(|l| l.speaker.is_empty()));
        assert!(c.present_lines(chapter(0).outro).iter().any(|l| l.speaker == "Varga") || chapter(0).outro.iter().all(|l| l.speaker != "Varga"));
        // A talk recruit speaks in her own chapter before joining.
        c.chapter = 19;
        assert!(c.present_lines(chapter(19).intro).iter().any(|l| l.speaker == "Seren"));
    }

    #[test]
    fn players_choose_who_deploys_and_required_units_stay() {
        let mut c = Campaign::new(true);
        c.chapter = 2;
        c.begin_chapter();
        c.chapter = 6; // Ironpeak Pass: Maeve and Skye join here
        c.begin_chapter();
        let slots = 6;
        let req: Vec<String> = c.required().iter().map(|&i| c.army[i].name.clone()).collect();
        assert!(req.contains(&"Kael".to_string()) && req.contains(&"Maeve".to_string()) && req.contains(&"Skye".to_string()));
        let kael = c.army.iter().position(|u| u.is_lord).unwrap();
        assert!(c.toggle_deploy(kael, slots).is_err(), "the lord can't be benched");
        c.clear_deploy();
        assert_eq!(c.deployment(slots).len(), req.len(), "only required units left");
        // pick until full
        let others: Vec<usize> = (0..c.army.len()).filter(|i| !c.required().contains(i)).collect();
        for &i in others.iter().take(slots - req.len()) {
            assert_eq!(c.toggle_deploy(i, slots), Ok(true));
        }
        assert_eq!(c.deployment(slots).len(), slots);
        let extra = others[slots - req.len()];
        assert!(c.toggle_deploy(extra, slots).is_err(), "can't go over the limit");
        assert_eq!(c.toggle_deploy(others[0], slots), Ok(false), "deselect frees a slot");
        assert_eq!(c.toggle_deploy(extra, slots), Ok(true));
        let d = c.deployment(slots);
        assert!(d.contains(&extra) && !d.contains(&others[0]));
        // the battle uses exactly this deployment
        let b = c.battle(1);
        let names: Vec<&str> = b.units.iter().filter(|u| u.team == Team::Player).map(|u| u.name.as_str()).collect();
        for &i in &d {
            if i < setup(c.chapter).starts.len().max(d.len()) {
                assert!(names.contains(&c.army[i].name.as_str()));
            }
        }
        // choice survives save/load
        let back: Campaign = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back.deployment(slots), d);
    }

    #[test]
    fn deployment_caps_and_lord_first() {
        let mut c = Campaign::new(true);
        c.army.rotate_left(2);
        let d = c.deployment(3);
        assert_eq!(d.len(), 3);
        assert!(c.army[d[0]].is_lord);
        let b = c.battle(1);
        assert!(b.units[0].is_lord);
        assert_eq!(b.units[0].pos, setup(0).starts[0]);
    }

    #[test]
    fn supports_persist_and_unlock() {
        let mut c = Campaign::new(true);
        c.begin_chapter();
        let mut b = c.battle(1);
        assert!(b.supports.iter().any(|s| s.is("Kael", "Brenna")));
        let i = b.supports.iter().position(|s| s.is("Kael", "Brenna")).unwrap();
        b.supports[i].points = 3;
        let boss = b.units.iter().position(|u| u.is_boss).unwrap();
        b.units[boss].alive = false;
        c.finish_chapter(&b);
        assert!(c.support_list().iter().any(|s| s.is("Kael", "Brenna") && s.ready()));
        let lines = c.view_support("Brenna", "Kael").expect("C conversation");
        assert!(!lines.is_empty());
        assert!(c.view_support("Kael", "Brenna").is_none(), "B needs more points");
        assert_eq!(c.battle(2).support_level("Kael", "Brenna"), 1);
    }

    #[test]
    fn old_saves_load_with_defaults() {
        let mut v: serde_json::Value = serde_json::to_value(Campaign::new(true)).unwrap();
        v.as_object_mut().unwrap().remove("supports");
        v.as_object_mut().unwrap().remove("battle_scenes");
        let c: Campaign = serde_json::from_value(v).unwrap();
        assert!(c.supports.is_empty());
        assert!(c.battle_scenes);
    }

    #[test]
    fn difficulty_scales_enemies() {
        let mut easy = Campaign::new_with(true, Difficulty::Easy);
        let mut hard = Campaign::new_with(true, Difficulty::Hard);
        easy.begin_chapter();
        hard.begin_chapter();
        let e = easy.battle(1);
        let h = hard.battle(1);
        let boss = |b: &Battle| b.units.iter().find(|u| u.is_boss).unwrap().stats;
        assert!(boss(&e).hp < boss(&h).hp);
        assert!(boss(&e).pow < boss(&h).pow);
    }

    #[test]
    fn new_game_plus_keeps_army_and_toughens_foes() {
        let mut c = Campaign::new(true);
        c.army[0].level = 15;
        c.gold = 9999;
        c.finished = true;
        let ng = Campaign::new_game_plus(&c);
        assert_eq!(ng.chapter, 0);
        assert_eq!(ng.ng_plus, 1);
        assert_eq!(ng.army[0].level, 15);
        assert_eq!(ng.gold, 9999);
        let base = Campaign::new(true).battle(1);
        let plus = { let mut n = ng.clone(); n.begin_chapter(); n.battle(1) };
        let boss = |b: &Battle| b.units.iter().find(|u| u.is_boss).unwrap().stats.hp;
        assert!(boss(&plus) > boss(&base));
    }

    #[test]
    fn skirmish_is_a_playable_rout() {
        let mut c = Campaign::new(true);
        c.begin_chapter();
        for seed in 0..5 {
            let b = c.skirmish(seed);
            assert_eq!(b.objective, Objective::Rout);
            assert!(b.living(Team::Enemy).count() >= 8);
            assert!(b.units[0].is_lord);
        }
        let mut b = c.skirmish(3);
        b.units[0].level = 9;
        let gold = c.gold;
        c.finish_skirmish(&b);
        assert_eq!(c.chapter, 0, "skirmishes don't advance the story");
        assert_eq!(c.army[0].level, 9);
        assert!(c.gold > gold);
    }

    #[test]
    fn arena_gladiators_carry_better_weapons_as_the_story_goes_on() {
        let mut c = Campaign::new(true);
        c.begin_chapter();
        let tier_of = |id: ItemId| match id {
            ItemId::IronSword | ItemId::IronAxe | ItemId::IronLance | ItemId::Ember | ItemId::ShortBow => 0,
            ItemId::SteelSword | ItemId::SteelAxe | ItemId::SteelLance | ItemId::Blaze => 1,
            ItemId::SteelBow => 1,
            ItemId::SilverSword | ItemId::SilverAxe | ItemId::SilverLance | ItemId::Inferno | ItemId::Longbow => 2,
            other => panic!("unexpected arena weapon {other:?}"),
        };
        for (chapter, want) in [(3, 0), (8, 0), (9, 1), (16, 1), (17, 2), (24, 2)] {
            c.chapter = chapter;
            let mut longbow = false;
            for seed in 0..40 {
                let foe = c.arena_challenger(0, seed);
                let id = foe.items[0].id;
                let tier = tier_of(id);
                // Late archers may keep a Steel Bow instead of a Longbow.
                if want == 2 && id == ItemId::SteelBow {
                    continue;
                }
                longbow |= id == ItemId::Longbow;
                assert_eq!(tier, want, "chapter {chapter}: {id:?}");
                assert!(foe.weapon().is_some(), "gladiator can use its {id:?}");
            }
            if want == 2 {
                assert!(longbow, "late archers sometimes carry a Longbow");
            }
        }
        // New Game+ starts at steel.
        c.chapter = 3;
        c.ng_plus = 1;
        assert_eq!(c.arena_tier(false), 1);
    }

    #[test]
    fn promoted_gladiators_appear_in_the_hard_offer_after_chapter_ten() {
        let mut c = Campaign::new(true);
        c.begin_chapter();
        c.army[0].level = 15;
        let promoted_hard = |c: &Campaign| (0..40u64).filter(|&s| c.arena_offers(0, s)[2].foe.class.is_promoted()).count();
        c.chapter = 10;
        assert_eq!(promoted_hard(&c), 0, "none up to chapter 10");
        c.chapter = 12;
        let some = promoted_hard(&c);
        assert!(some > 0 && some < 40, "sometimes in chapters 11-16 ({some}/40)");
        c.chapter = 17;
        assert_eq!(promoted_hard(&c), 40, "always from chapter 17");
        for s in 0..40 {
            let offers = c.arena_offers(0, s);
            assert!(!offers[0].foe.class.is_promoted() && !offers[1].foe.class.is_promoted(), "Easy and Even stay base classes");
            // Same strength: a promoted level ~7 against a level 15 base unit.
            let hard = &offers[2].foe;
            assert!((hard.effective_level() - (15 + 2)).abs() <= 1, "hard foe effective level {}", hard.effective_level());
        }
        // Low-level units never meet a promoted gladiator.
        c.army[0].level = 11;
        assert_eq!(promoted_hard(&c), 0);
    }

    #[test]
    fn arena_kills_give_no_boss_bonus() {
        let mut c = Campaign::new(true);
        c.chapter = 5;
        c.begin_chapter();
        c.gold = 100_000;
        let mut checked = false;
        for seed in 0..60 {
            let foe = c.arena_challenger(0, seed);
            let bet = c.arena_bet(0);
            let mut b = c.start_arena(0, foe, bet, seed, false).unwrap();
            assert!(b.arena);
            let me = b.units.iter().position(|u| u.team == Team::Player).unwrap();
            let them = b.units.iter().position(|u| u.team == Team::Enemy).unwrap();
            b.units[them].pos = Pos::new(b.units[me].pos.x + 1, b.units[me].pos.y);
            b.units[them].hp = 1;
            let (lv, flv) = (b.units[me].effective_level(), b.units[them].effective_level());
            let r = b.attack(me, them);
            if !b.units[them].alive {
                let xp = r.xp.expect("the fighter earns EXP");
                assert_eq!(xp.gained, crate::logic::combat::combat_xp(lv, flv, true, true, false));
                assert!(xp.gained < crate::logic::combat::combat_xp(lv, flv, true, true, true));
                checked = true;
                c.finish_arena(&b, true);
                break;
            }
            c.finish_arena(&b, false);
        }
        assert!(checked, "a kill happened");
    }

    #[test]
    fn easy_arena_bouts_give_half_exp() {
        let mut c = Campaign::new(true);
        c.chapter = 5;
        c.begin_chapter();
        c.gold = 100_000;
        let mut checked = false;
        for seed in 0..60 {
            let foe = c.arena_challenger(0, seed);
            let bet = c.arena_bet(0);
            let mut b = c.start_arena(0, foe, bet, seed, true).unwrap();
            assert!(b.arena_easy);
            let me = b.units.iter().position(|u| u.team == Team::Player).unwrap();
            let them = b.units.iter().position(|u| u.team == Team::Enemy).unwrap();
            b.units[them].pos = Pos::new(b.units[me].pos.x + 1, b.units[me].pos.y);
            b.units[them].hp = 1;
            let (lv, flv) = (b.units[me].effective_level(), b.units[them].effective_level());
            let r = b.attack(me, them);
            if !b.units[them].alive {
                let full = crate::logic::combat::combat_xp(lv, flv, true, true, false);
                assert_eq!(r.xp.expect("the fighter earns EXP").gained, ((full + 1) / 2).max(1));
                checked = true;
                c.finish_arena(&b, true);
                break;
            }
            c.finish_arena(&b, false);
        }
        assert!(checked, "a kill happened");
    }

    /// A camp (before Chapter 3) with plenty of gold and a healer (no weapon) in the army.
    /// A Chapter 3 camp (permadeath off) with a level-5 cleric for 2-vs-2 bouts.
    fn team_camp() -> (Campaign, usize) {
        let mut c = Campaign::new(false);
        c.chapter = 2;
        c.begin_chapter();
        c.gold = 100_000;
        let mut cleric = Unit::generic("Testa", Class::Cleric, Team::Player, 5, &[ItemId::Mend], Pos::new(0, 0));
        cleric.record.arena_wins = 2;
        c.army.push(cleric);
        let healer = c.army.len() - 1;
        (c, healer)
    }

    #[test]
    fn arena_permadeath_loses_a_fallen_fighter_for_good() {
        use super::super::battle::Outcome;
        let (mut c, healer) = team_camp();
        c.permadeath = true;
        // 1 vs 1: the cleric's partner-less bout needs a weapon, so use Brenna (not Kael).
        let brenna = c.army.iter().position(|u| u.name == "Brenna").unwrap();
        let foe = c.arena_challenger(brenna, 3);
        let bet = c.arena_bet(brenna);
        let mut b = c.start_arena(brenna, foe, bet, 3, false).unwrap();
        assert!(b.permadeath && b.arena_leader.is_none(), "Kael isn't fighting");
        let me = b.units.iter().position(|u| u.name == "Brenna").unwrap();
        b.units[me].alive = false;
        assert_eq!(b.outcome(), Outcome::Defeat);
        let pay = c.finish_arena(&b, false);
        assert_eq!(pay.fallen, vec!["Brenna".to_string()]);
        assert!(!pay.game_over && pay.gold == 0);
        assert!(!c.army.iter().any(|u| u.name == "Brenna") && c.fallen.contains(&"Brenna".to_string()));
        // 2 vs 2: the partner falls but the bout is won; the winner is paid, the partner is lost.
        let _ = healer;
        let healer = c.army.iter().position(|u| u.name == "Testa").unwrap(); // Brenna's removal moved it
        let o = c.arena_team_offers(0, healer, 4).remove(1);
        let mut b = c.start_arena_team(0, healer, o.foe, o.foe2.unwrap(), o.bet, 4, false).unwrap();
        assert_eq!(b.arena_leader.as_deref(), Some("Kael"));
        let hi = b.units.iter().position(|u| u.name == "Testa").unwrap();
        b.units[hi].alive = false;
        assert_eq!(b.outcome(), Outcome::Ongoing, "Kael fights on");
        for u in b.units.iter_mut().filter(|u| u.team == Team::Enemy) {
            u.alive = false;
        }
        assert_eq!(b.outcome(), Outcome::Victory);
        let pay = c.finish_arena(&b, true);
        assert_eq!(pay.fallen, vec!["Testa".to_string()]);
        assert!(pay.gold >= o.bet * 2 && !pay.game_over);
        assert!(!c.army.iter().any(|u| u.name == "Testa"));
        assert!(c.army.iter().any(|u| u.name == "Kael" && u.alive && u.hp == u.stats.hp));
    }

    #[test]
    fn arena_permadeath_kaels_fall_ends_the_campaign() {
        use super::super::battle::Outcome;
        let (mut c, healer) = team_camp();
        c.permadeath = true;
        // 2 vs 2: Kael falling ends the bout at once, even with the partner standing.
        let o = c.arena_team_offers(0, healer, 5).remove(1);
        let mut b = c.start_arena_team(0, healer, o.foe, o.foe2.unwrap(), o.bet, 5, false).unwrap();
        let k = b.units.iter().position(|u| u.name == "Kael").unwrap();
        b.units[k].alive = false;
        assert_eq!(b.outcome(), Outcome::Defeat);
        let gold = c.gold;
        let pay = c.finish_arena(&b, false);
        assert!(pay.game_over && pay.fallen.is_empty() && pay.gold == 0);
        assert_eq!(c.gold, gold, "nothing paid");
        assert!(c.army.iter().any(|u| u.name == "Testa"), "the partner who stood is safe");
        // Give Up with both standing: only the bet is lost.
        let o = c.arena_team_offers(0, healer, 6).remove(1);
        let b = c.start_arena_team(0, healer, o.foe, o.foe2.unwrap(), o.bet, 6, false).unwrap();
        let n = c.army.len();
        let pay = c.finish_arena(&b, false);
        assert!(!pay.game_over && pay.fallen.is_empty() && c.army.len() == n);
        // 1 vs 1 with Kael, permadeath off: he comes home as before.
        c.permadeath = false;
        let foe = c.arena_challenger(0, 7);
        let bet = c.arena_bet(0);
        let mut b = c.start_arena(0, foe, bet, 7, false).unwrap();
        assert!(!b.permadeath && b.arena_leader.is_none());
        let k = b.units.iter().position(|u| u.name == "Kael").unwrap();
        b.units[k].alive = false;
        let pay = c.finish_arena(&b, false);
        assert!(!pay.game_over && c.army.iter().any(|u| u.name == "Kael"));
    }

    #[test]
    fn team_bouts_open_before_chapter_3_and_take_a_healer() {
        let (mut c, healer) = team_camp();
        assert!(c.army[healer].weapon().is_none());
        let offers = c.arena_team_offers(0, healer, 9);
        assert_eq!(offers.len(), 3);
        assert!(offers.iter().all(|o| o.foe2.is_some()));
        let even = c.arena_team_bet(0, healer);
        assert_eq!(even, (c.arena_bet(0) + c.arena_bet(healer)) * 3 / 4);
        assert_eq!(offers[1].bet, even, "Bronze rank: the Even offer bets the base");
        assert!(offers[0].bet < offers[1].bet && offers[1].bet < offers[2].bet);
        // The healer can't lead (no weapon), but it can be the partner.
        let o = offers[1].clone();
        assert!(c.start_arena_team(healer, 0, o.foe.clone(), o.foe2.clone().unwrap(), o.bet, 1, false).is_none());
        assert!(c.start_arena_team(0, 0, o.foe.clone(), o.foe2.clone().unwrap(), o.bet, 1, false).is_none(), "partner must differ");
        let gold = c.gold;
        let b = c.start_arena_team(0, healer, o.foe.clone(), o.foe2.clone().unwrap(), o.bet, 1, false).unwrap();
        assert_eq!(c.gold, gold - o.bet);
        assert_eq!(b.units.iter().filter(|u| u.team == Team::Player).count(), 2);
        assert_eq!(b.units.iter().filter(|u| u.team == Team::Enemy).count(), 2);
        assert!(b.units.iter().all(|u| !u.is_lord && !u.is_boss));
        // Closed in the camp after Chapter 1 (Real build; the Test build opens it).
        let (mut early, h) = team_camp();
        early.chapter = 1;
        assert_eq!(early.arena_team_open(), TEST_BUILD);
        assert_eq!(early.start_arena_team(0, h, o.foe.clone(), o.foe2.unwrap(), o.bet, 1, false).is_some(), TEST_BUILD);
    }

    #[test]
    fn team_bout_is_lost_only_when_both_fall() {
        use super::super::battle::Outcome;
        let (mut c, healer) = team_camp();
        let o = c.arena_team_offers(0, healer, 3).remove(1);
        let mut b = c.start_arena_team(0, healer, o.foe, o.foe2.unwrap(), o.bet, 1, false).unwrap();
        let ours: Vec<usize> = (0..b.units.len()).filter(|&i| b.units[i].team == Team::Player).collect();
        let theirs: Vec<usize> = (0..b.units.len()).filter(|&i| b.units[i].team == Team::Enemy).collect();
        b.units[ours[0]].alive = false;
        assert_eq!(b.outcome(), Outcome::Ongoing, "one fighter down: the partner fights on");
        b.units[theirs[0]].alive = false;
        assert_eq!(b.outcome(), Outcome::Ongoing, "one gladiator left");
        b.units[theirs[1]].alive = false;
        assert_eq!(b.outcome(), Outcome::Victory);
        b.units[theirs[1]].alive = true;
        b.units[ours[1]].alive = false;
        assert_eq!(b.outcome(), Outcome::Defeat, "both down");
    }

    #[test]
    fn team_win_pays_double_plus_a_bonus_and_ranks_both() {
        let (mut c, healer) = team_camp();
        let lead_wins = c.army[0].record.arena_wins;
        let o = c.arena_team_offers(0, healer, 5).remove(1);
        let mut b = c.start_arena_team(0, healer, o.foe, o.foe2.unwrap(), o.bet, 1, false).unwrap();
        for u in b.units.iter_mut().filter(|u| u.team == Team::Enemy) {
            u.alive = false;
        }
        // The healer took a beating and fell; it still comes home at full HP.
        let hi = b.units.iter().position(|u| u.name == "Testa").unwrap();
        b.units[hi].hp = 0;
        b.units[hi].alive = false;
        let gold = c.gold;
        let pay = c.finish_arena(&b, true);
        assert!(pay.bonus.is_some(), "a team win adds a random reward");
        assert!(pay.gold >= o.bet * 2);
        assert_eq!(c.gold, gold + pay.gold);
        assert_eq!(c.army[0].record.arena_wins, lead_wins + 1);
        assert_eq!(c.army[healer].record.arena_wins, 3);
        assert_eq!(pay.prizes, vec![ArenaPrize { name: "Testa".into(), rank: "Silver", item: Some(ItemId::Elixir) }], "the healer reached Silver");
        assert!(c.army[healer].alive && c.army[healer].hp == c.army[healer].stats.hp);
        assert!(c.arena_pending.is_none());
        // A loss pays nothing and ranks no one.
        let o = c.arena_team_offers(0, healer, 6).remove(1);
        let b = c.start_arena_team(0, healer, o.foe, o.foe2.unwrap(), o.bet, 2, false).unwrap();
        let gold = c.gold;
        assert_eq!(c.finish_arena(&b, false), ArenaPayout::default());
        assert_eq!(c.gold, gold);
        assert_eq!(c.army[healer].record.arena_wins, 3);
    }

    #[test]
    fn reaching_silver_and_gold_rank_gives_a_prize_once() {
        let mut c = Campaign::new(true);
        c.chapter = 5;
        c.begin_chapter();
        c.gold = 100_000;
        let win = |c: &mut Campaign, seed: u64| {
            let foe = c.arena_challenger(0, seed);
            let bet = c.arena_bet(0);
            let mut b = c.start_arena(0, foe, bet, seed, false).unwrap();
            let them = b.units.iter().position(|u| u.team == Team::Enemy).unwrap();
            b.units[them].alive = false;
            (c.finish_arena(&b, true), bet)
        };
        c.army[0].items.truncate(1);
        let mut prizes = Vec::new();
        for seed in 0..7 {
            let (pay, _) = win(&mut c, seed);
            if let Some(p) = pay.prizes.first() {
                prizes.push((c.army[0].record.arena_wins, p.rank, p.item));
            }
        }
        assert_eq!(prizes, vec![(3, "Silver", Some(ItemId::Elixir)), (6, "Gold", Some(ItemId::PowerRing))]);
        assert!(c.army[0].items.iter().any(|i| i.id == ItemId::Elixir));
        assert!(c.army[0].items.iter().any(|i| i.id == ItemId::PowerRing));
        // With no room anywhere the prize is paid in gold instead.
        let mut c = Campaign::new(true);
        c.chapter = 5;
        c.begin_chapter();
        c.gold = 100_000;
        c.army[0].record.arena_wins = 2;
        while c.army[0].items.len() < MAX_ITEMS {
            c.army[0].items.push(Item::new(ItemId::Vulnerary));
        }
        while c.convoy.len() < CONVOY_MAX {
            c.convoy.push(Item::new(ItemId::Vulnerary));
        }
        let (pay, bet) = win(&mut c, 1);
        assert_eq!(pay.prizes.first().map(|p| (p.rank, p.item)), Some(("Silver", None)));
        assert_eq!(pay.gold, bet * 2 + ItemId::Elixir.info().price);
    }

    #[test]
    fn arena_costs_or_pays() {
        let mut c = Campaign::new(true);
        c.gold = 100;
        assert!(c.arena(0, 1).is_none(), "can't afford the bet");
        c.gold = 10_000;
        let mut wins = 0;
        for seed in 0..20 {
            let before = c.gold;
            let r = c.arena(0, seed).unwrap();
            if r.won {
                wins += 1;
                assert_eq!(c.gold, before + r.bet);
            } else {
                assert_eq!(c.gold, before - r.bet);
            }
            assert!(c.army[0].alive);
        }
        assert!(wins > 0);
    }

    #[test]
    fn forging_costs_gold_and_caps() {
        let mut c = Campaign::new(true);
        c.gold = 100_000;
        let start = c.gold;
        for _ in 0..crate::logic::items::MAX_FORGE {
            c.forge(0, 0).unwrap();
        }
        assert_eq!(c.army[0].items[0].forge, crate::logic::items::MAX_FORGE);
        assert!(c.forge(0, 0).is_err());
        assert!(c.gold < start);
        assert!(c.forge(0, 1).is_err(), "vulneraries can't be forged");
    }

    #[test]
    fn castle_maps_have_chests() {
        let with_chests = (0..CHAPTER_COUNT).filter(|n| !setup(*n).chests.is_empty()).count();
        assert!(with_chests >= 4, "{with_chests}");
        assert!(fog_chapter(4) && !fog_chapter(0));
        assert!(setup(4).fog);
    }

    #[test]
    fn save_roundtrip() {
        let mut c = Campaign::new(true);
        c.gold = 777;
        let json = serde_json::to_string(&c).unwrap();
        let back: Campaign = serde_json::from_str(&json).unwrap();
        assert_eq!(back.gold, 777);
        assert_eq!(back.army.len(), c.army.len());
        assert_eq!(back.army[0].items, c.army[0].items);
    }

    #[test]
    fn last_chapter_finishes_campaign() {
        let mut c = Campaign::new(true);
        c.chapter = CHAPTER_COUNT - 1;
        c.begin_chapter();
        let mut b = c.battle(1);
        let boss = b.units.iter().position(|u| u.is_boss).unwrap();
        b.units[boss].alive = false;
        c.finish_chapter(&b);
        assert!(c.finished);
        assert_eq!(c.chapter, CHAPTER_COUNT - 1);
    }
}

#[cfg(test)]
mod sim {
    //! Auto-battles every chapter with the enemy AI controlling both sides,
    //! as a smoke test for panics and a rough difficulty gauge.
    use super::*;
    use crate::logic::ai::{decide, AiAction};
    use std::collections::HashSet;
    use crate::logic::battle::{Outcome, Phase};

    /// How the careful sim player wants a unit to act.
    enum Plan {
        Ai(AiAction),
        /// Move, then heal an ally with the staff.
        HealFrom { dest: Pos, target: usize },
    }

    /// Expected damage `e` deals to `u` in one enemy phase (hit chance and doubling included).
    fn hit_on(b: &Battle, e: usize, u: usize) -> i32 {
        if b.units[e].weapon().is_none() {
            return 0;
        }
        let f = b.forecast_best(e, b.units[e].pos, u);
        f.attacker.damage * f.attacker.strikes.max(1) * f.attacker.hit.clamp(0, 100) / 100
    }

    /// Tiles each living enemy could strike next enemy phase.
    fn enemy_threats(b: &Battle) -> Vec<(usize, HashSet<Pos>)> {
        b.living(Team::Enemy)
            .filter(|&e| b.units[e].weapon().is_some())
            .map(|e| {
                let en = &b.units[e];
                let set: HashSet<Pos> = if en.ai == AiMode::Stationary || en.mov() == 0 {
                    let (lo, hi) = en.attack_range().unwrap_or((1, 1));
                    (0..b.map.height).flat_map(|y| (0..b.map.width).map(move |x| Pos::new(x, y))).filter(|p| (lo..=hi).contains(&p.manhattan(en.pos))).collect()
                } else {
                    b.threat_tiles(e, &b.reach(e))
                };
                (e, set)
            })
            .collect()
    }

    /// Expected damage `u` would take standing on `p` (at most three attackers), ignoring `skip`.
    fn danger(b: &Battle, threats: &[(usize, HashSet<Pos>)], u: usize, p: Pos, skip: Option<usize>) -> i32 {
        let mut hits: Vec<i32> = threats.iter().filter(|(e, set)| Some(*e) != skip && b.units[*e].alive && set.contains(&p)).map(|(e, _)| hit_on(b, *e, u)).collect();
        hits.sort_unstable_by(|a, b| b.cmp(a));
        hits.iter().take(3).sum()
    }

    /// A careful player: takes fights it survives, retreats when hurt, heals, and
    /// advances without walking into more than it can take. Risk tolerance grows with
    /// the turn so a battle never stalls.
    fn careful(b: &Battle, id: usize, threats: &[(usize, HashSet<Pos>)]) -> Plan {
        let u = &b.units[id];
        let reach = b.reach(id);
        let hp = u.hp;
        let max = u.stats.hp;
        // Later turns accept more risk (a human pushes on rather than waiting forever).
        let nerve = 1.0 + (b.turn as f32 - 6.0).max(0.0) * 0.08;
        let lord = u.is_lord;
        // Staff: heal the most hurt ally within move + range, from the safest tile.
        if let Some(staff) = u.staff() {
            let mut best: Option<(i32, Pos, usize)> = None;
            for &dest in &reach.stoppable {
                for t in b.heal_targets_from(id, dest) {
                    let missing = b.units[t].stats.hp - b.units[t].hp;
                    if missing < 6 {
                        continue;
                    }
                    let score = missing * 10 - danger(b, threats, id, dest, None) * 3;
                    if best.is_none_or(|(s, _, _)| score > s) {
                        best = Some((score, dest, t));
                    }
                }
            }
            let _ = staff;
            if let Some((_, dest, target)) = best {
                return Plan::HealFrom { dest, target };
            }
        }
        // Attacks worth taking.
        let mut best: Option<(f32, Pos, usize)> = None;
        for &dest in &reach.stoppable {
            for target in b.targets_from(id, dest) {
                let f = b.forecast_best(id, dest, target);
                if f.attacker.damage == 0 {
                    continue;
                }
                let t = &b.units[target];
                let sure = f.attacker.hit >= 75;
                let kill = sure && f.attacker.damage * f.attacker.strikes.max(1) >= t.hp;
                let one_shot = sure && f.attacker.damage >= t.hp;
                let counter = if one_shot { 0 } else { f.defender.damage * f.defender.strikes };
                if counter >= hp {
                    continue;
                }
                let after = hp - counter * f.defender.hit.clamp(0, 100) / 100;
                let risk = danger(b, threats, id, dest, if kill { Some(target) } else { None });
                let limit = if lord { after as f32 * 0.6 } else { after as f32 * nerve };
                if risk as f32 >= limit {
                    continue;
                }
                let dealt = (f.attacker.damage * f.attacker.strikes.max(1) * f.attacker.hit / 100).min(t.hp);
                let score = dealt as f32 + if kill { 40.0 } else { 0.0 } + if t.is_boss { 15.0 } else { 0.0 } - risk as f32 * 0.6 - counter as f32 * 0.4;
                if best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((score, dest, target));
                }
            }
        }
        if let Some((_, dest, target)) = best {
            return Plan::Ai(AiAction::Attack { dest, target });
        }
        // Hurt: drink a potion, or fall back to the safest tile (near a healer if any).
        if hp * 2 < max {
            if let Some(item) = crate::logic::ai::heal_choice(b, id) {
                return Plan::Ai(AiAction::Heal { item });
            }
            let healers: Vec<Pos> = b.living(Team::Player).filter(|&h| h != id && b.units[h].staff().is_some()).map(|h| b.units[h].pos).collect();
            let dest = reach.stoppable.iter().copied().min_by_key(|p| {
                let near = healers.iter().map(|h| h.manhattan(*p)).min().unwrap_or(0);
                (danger(b, threats, id, *p, None), near, *p)
            });
            if let Some(d) = dest {
                return Plan::Ai(AiAction::Move { dest: d });
            }
            return Plan::Ai(AiAction::Wait);
        }
        // Advance toward the foe, only onto tiles it can take.
        let foes: Vec<Pos> = b.living(Team::Enemy).map(|e| b.units[e].pos).collect();
        if foes.is_empty() || u.mov() == 0 {
            return Plan::Ai(AiAction::Wait);
        }
        let field = crate::logic::pathfinding::distance_field(&b.map, &foes, u.class.move_type());
        let cap = if lord { 0.0 } else { hp as f32 * 0.55 * nerve };
        let dest = reach
            .stoppable
            .iter()
            .copied()
            .filter(|p| (danger(b, threats, id, *p, None) as f32) <= cap)
            .min_by_key(|p| (*field.get(p).unwrap_or(&i32::MAX), reach.cost[p], *p));
        match dest {
            Some(d) => Plan::Ai(AiAction::Move { dest: d }),
            None => Plan::Ai(AiAction::Wait),
        }
    }

    fn run(c: &Campaign, seed: u64) -> (Outcome, u32, usize) {
        let mut b = c.battle(seed);
        if seed == 0 && std::env::var("EMBERFALL_SIM_COUNT").is_ok() {
            let mine = b.units.iter().filter(|u| u.team == Team::Player).count();
            let foes = b.units.iter().filter(|u| u.team == Team::Enemy).count();
            let bosses = b.units.iter().filter(|u| u.team == Team::Enemy && u.is_boss).count();
            println!("COUNT {} {} {} {} {}", c.chapter + 1, mine, foes, bosses, b.reinforcements.len());
        }
        if seed == 0 && std::env::var("EMBERFALL_SIM_DUMP").is_ok() {
            for u in &b.units {
                println!("DUMP {:?} {} {} L{} hp{} pow{} skl{} spd{} def{} res{} {:?}", u.team, u.name, u.class.name(), u.level, u.stats.hp, u.stats.pow, u.stats.skl, u.stats.spd, u.stats.def, u.stats.res, u.items.iter().map(|i| i.label()).collect::<Vec<_>>());
            }
        }
        b.begin_phase(Phase::Player);
        for _ in 0..40 {
            for team in [Team::Player, Team::Enemy] {
                if team == Team::Enemy {
                    b.begin_phase(Phase::Enemy);
                }
                let ids: Vec<usize> = b.living(team).collect();
                for id in ids {
                    if !b.units[id].alive || b.units[id].team != team {
                        continue;
                    }
                    // Players heal first if they can.
                    if team == Team::Player {
                        if std::env::var("EMBERFALL_SIM_PLAYER").as_deref() == Ok("rush") {
                            if let Some(&t) = b.heal_targets_from(id, b.units[id].pos).first() {
                                b.heal(id, t);
                                continue;
                            }
                        }
                        if let Some(&t) = b.talk_targets_from(id, b.units[id].pos).first() {
                            b.recruit(t);
                            continue;
                        }
                        // Korrath transforms once foes are close.
                        let here = b.units[id].pos;
                        if b.can_transform(id) && b.living(Team::Enemy).any(|e| b.units[e].pos.manhattan(here) <= 5) {
                            b.transform(id);
                            continue;
                        }
                    }
                    // Players: the careful policy (EMBERFALL_SIM_PLAYER=rush plays like before).
                    let action = if team == Team::Player && std::env::var("EMBERFALL_SIM_PLAYER").as_deref() != Ok("rush") {
                        let threats = enemy_threats(&b);
                        match careful(&b, id, &threats) {
                            Plan::Ai(a) => a,
                            Plan::HealFrom { dest, target } => {
                                b.move_unit(id, dest);
                                b.heal(id, target);
                                if b.outcome() != Outcome::Ongoing {
                                    return (b.outcome(), b.turn, b.fallen.len());
                                }
                                continue;
                            }
                        }
                    } else {
                        decide(&b, id)
                    };
                    // Seize maps: once the army has had two turns to clear the way,
                    // the lord heads for the throne whenever he is not attacking.
                    if let (Objective::Seize(throne), true, false) = (b.objective, b.units[id].is_lord && team == Team::Player && b.turn >= 3, matches!(action, AiAction::Attack { .. })) {
                        let dist = crate::logic::pathfinding::distance_field(&b.map, &[throne], b.units[id].class.move_type());
                        let reach = b.reach(id);
                        if let Some(&dest) = reach.stoppable.iter().min_by_key(|p| dist.get(p).copied().unwrap_or(i32::MAX)) {
                            b.move_unit(id, dest);
                        }
                        if b.can_seize(id) {
                            b.seize(id);
                        }
                        if b.outcome() != Outcome::Ongoing {
                            return (b.outcome(), b.turn, b.fallen.len());
                        }
                        continue;
                    }
                    match action {
                        AiAction::Attack { dest, target } => {
                            b.move_unit(id, dest);
                            b.attack(id, target);
                        }
                        AiAction::Move { .. } if b.units[id].is_lord && !matches!(b.objective, Objective::Seize(_)) => {}
                        AiAction::Move { dest } => {
                            b.move_unit(id, dest);
                            if b.can_visit(id) {
                                b.visit(id);
                            }
                            if b.can_seize(id) {
                                b.seize(id);
                            }
                        }
                        AiAction::Heal { item } => {
                            b.use_item(id, item);
                        }
                        AiAction::Wait => {}
                    }
                    if b.outcome() != Outcome::Ongoing {
                        if std::env::var("EMBERFALL_SIM_DEBUG").is_ok() {
                            let names: Vec<String> = b.fallen.iter().map(|&f| format!("{} {} L{} hp{}", b.units[f].name, b.units[f].class.name(), b.units[f].level, b.units[f].stats.hp)).collect();
                            let foes = b.units.iter().filter(|u| u.team == Team::Enemy).count();
                            println!("DEBUG seed {} turn {} foes total {} fallen: {:?}", seed, b.turn, foes, names);
                        }
                        return (b.outcome(), b.turn, b.fallen.len());
                    }
                }
            }
            b.begin_phase(Phase::Player);
            if b.outcome() != Outcome::Ongoing {
                return (b.outcome(), b.turn, b.fallen.len());
            }
        }
        (b.outcome(), b.turn, b.fallen.len())
    }

    /// Slow on big maps; run with `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn auto_battle_every_chapter() {
        // EMBERFALL_SIM=2,5 limits the run to those chapters (1-based).
        let only: Vec<usize> = std::env::var("EMBERFALL_SIM").map(|v| v.split(',').filter_map(|x| x.trim().parse::<usize>().ok()).collect()).unwrap_or_default();
        for n in 0..CHAPTER_COUNT {
            if !only.is_empty() && !only.contains(&(n + 1)) {
                continue;
            }
            let diff = match std::env::var("EMBERFALL_SIM_DIFF").as_deref() {
                Ok("easy") => Difficulty::Easy,
                Ok("hard") => Difficulty::Hard,
                _ => Difficulty::Normal,
            };
            // The army the game expects at this chapter (what Test: Chapter Select gives).
            let mut c = Campaign::test_start(n, false, diff);
            // EMBERFALL_SIM_NG=1 plays that New Game+ cycle with a finished army.
            let ng: u32 = std::env::var("EMBERFALL_SIM_NG").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            if ng > 0 {
                let done = Campaign::test_start(CHAPTER_COUNT - 1, false, diff);
                c.army = done.army;
                c.ng_plus = ng;
            }
            // EMBERFALL_SIM_LEGEND=Ren brings that legendary hero in the extra slot.
            if let Ok(l) = std::env::var("EMBERFALL_SIM_LEGEND") {
                c.sync_legends(std::slice::from_ref(&l));
                c.pick_legend(Some(&l));
            }
            let mut wins = 0;
            let (mut defeats, mut lost, mut turns) = (0, 0, 0);
            let mut summary = Vec::new();
            let runs: u64 = std::env::var("EMBERFALL_SIM_RUNS").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
            for seed in 0..runs {
                let (o, t, f) = run(&c, seed);
                if o == Outcome::Victory {
                    wins += 1;
                    turns += t;
                }
                if o == Outcome::Defeat {
                    defeats += 1;
                }
                lost += f;
                summary.push(format!("{:?}@{}({}lost)", o, t, f));
            }
            println!("chapter {}: {} wins/{}  {}", n + 1, wins, runs, summary.join(" "));
            // Machine-readable: CSV,chapter,wins,defeats,unfinished,avg units lost,avg turns to win
            println!(
                "CSV,{},{},{},{},{:.1},{}",
                n + 1,
                wins,
                defeats,
                runs as usize - wins - defeats,
                lost as f32 / runs as f32,
                if wins > 0 { format!("{:.1}", turns as f32 / wins as f32) } else { "-".into() }
            );
        }
    }
}

/// Last words when a named unit falls. With permadeath off, heroes retreat instead.
pub fn last_words(name: &str, team: Team, boss: bool, permadeath: bool) -> Option<&'static str> {
    // Legendary heroes always retreat, permadeath or not.
    if team == Team::Player {
        match name {
            "Ren" => return Some("My breath is broken... I must step back and find it again."),
            "Korrath" => return Some("The fire burns low... I'll return when it rekindles."),
            "Hilde" => return Some("Axle's cracked! Pulling the old girl back for repairs!"),
            _ => {}
        }
    }
    if team == Team::Player && !permadeath {
        return Some(match name {
            "Kael" => "Not... here...",
            "Brenna" => "I can't hold the line... falling back!",
            "Tamsin" => "Out of arrows and out of luck. Retreating!",
            "Orrin" => "My flame's guttering... I need to pull back.",
            "Liese" => "Forgive me... I can't go on.",
            _ => "I'm hurt... I have to fall back!",
        });
    }
    if team == Team::Player {
        return Some(match name {
            "Kael" => "Father... I'm sorry. The March...",
            "Brenna" => "Twelve years at your side, my lord... it was enough.",
            "Tamsin" => "I always said I'd die with my boots dry. Liar...",
            "Orrin" => "So cold... keep the Flame alive, Kael.",
            "Liese" => "Don't grieve... heal the ones who are left.",
            "Holt" => "Tell my brothers in the hills... I stood.",
            "Dain" => "First honest fight I ever picked... worth it.",
            "Sera" => "My shield... broke before my oath did.",
            "Garrett" => "Ride on without me... that's an order, for once.",
            "Pip" => "Heh... finally stole something I couldn't keep.",
            "Ilse" => "The books never said it would hurt like this...",
            "Wren" => "I'll pray for you... from wherever I'm going.",
            "Maeve" => "Brenna... the line is yours now.",
            "Skye" => "The sky's going dark... fly well, friends.",
            "Aldous" => "I have outlived too many already. It is my turn.",
            "Bram" => "An old wall... falls at last.",
            "Corvin" => "Should've kept my distance...",
            "Rhea" => "A hero's death... I never wanted one.",
            "Toma" => "Toma... does not kneel... even now.",
            "Seren" => "The stars warned me. I came anyway.",
            "Nadira" => "Tell my people... the water is theirs now...",
            "Leofric" => "One village... I didn't get to rebuild...",
            "Halvard" => "So cold again... but I remember my name...",
            _ => return None,
        });
    }
    if boss {
        return Some(match name {
            "Varga" => "A boy... beaten by a boy...",
            "Morvaine" => "Fool... you don't know what you've unleashed...",
            "Vaelith" => "The cold... was never the enemy...",
            _ => "Curse you... this isn't over...",
        });
    }
    None
}

/// Every hero who can be in the army (starting army, joiners and talk recruits).
pub fn all_hero_names() -> Vec<String> {
    let mut v: Vec<String> = starting_army().into_iter().map(|u| u.name).collect();
    for n in 0..CHAPTER_COUNT {
        let d = chapter_light(n);
        v.extend(d.0);
        v.extend(d.1);
    }
    v.sort();
    v.dedup();
    v
}

/// Joiners and talk-recruit names of chapter `n` (without building its map).
fn chapter_light(n: usize) -> (Vec<String>, Vec<String>) {
    let d = chapter(n);
    (d.joins.into_iter().map(|u| u.name).collect(), d.talks.into_iter().map(|(t, _)| t.to_string()).collect())
}

/// Act dividers for the 24-chapter campaign (patched onto the reused chapters).
fn act_markers(n: usize, d: &mut ChapterDef) {
    // The reused chapters were written for 16 chapters in two acts.
    d.outro.retain(|x| x.text != "END OF ACT I");
    for line in d.intro.iter_mut() {
        if line.text.starts_with("ACT II - The Frostmarch") {
            line.text = "ACT IV - The Pale Sovereign. The Frostmarch: a frozen moor where the old roads vanish under the snow.";
        }
    }
    match n {
        6 => d.intro.insert(0, l("", "ACT II - The Frost Border. With Ashford in ashes, the army climbs north into the mountains.")),
        11 => d.outro.push(l("", "END OF ACT II")),
        12 => d.intro.insert(0, l("", "ACT III - The Ashen Throne. The road to Morvaine runs through the capital, and then through the desert beyond.")),
        _ => {}
    }
}

/// The eight chapters added in the 24-chapter campaign.
fn new_chapter(n: usize) -> ChapterDef {
    use Class::*;
    use ItemId::*;
    use Zone::*;
    match n {
        5 => ChapterDef {
            title: "Ashford Burns",
            tier: Tier::Medium,
            goal: Goal::Survive(6),
            field: Field::Generated {
                spec: spec(Tier::Medium, 2105, Theme::Grass, Layout::Defend, false, false, 3, 3),
                squads: vec![
                    sq("Brigand", Brigand, 6, &[SteelAxe], 3, Front),
                    sq("Soldier", Soldier, 6, &[IronLance], 3, Front),
                    sq("Mercenary", Mercenary, 6, &[IronSword], 2, Mid),
                    sq("Archer", Archer, 6, &[ShortBow], 2, Mid),
                    sq("Mage", Mage, 6, &[Ember], 2, Rear),
                ],
                named: vec![],
                reinforcements: vec![
                    (2, sq("Brigand", Brigand, 6, &[IronAxe], 2, Edge)),
                    (3, sq("Cavalier", Cavalier, 5, &[IronLance], 2, Edge)),
                    (4, sq("Fighter", Fighter, 7, &[SteelAxe], 2, Edge)),
                    (5, sq("Mage", Mage, 6, &[Blaze], 1, Edge)),
                ],
                rewards: vec![Reward::Item(Vulnerary), Reward::Gold(1500), Reward::Item(Elixir)],
            },
            joins: vec![],
            intro: vec![
                l("", "Before the army can climb the Ironpeaks, smoke rises in the west. It comes from Ashford Keep, Kael's home."),
                l("Brenna", "They doubled back behind us. The keep's last guards are still inside, with the townsfolk."),
                l("Kael", "Then we hold the town until every family is through the north gate."),
                l("", "Green units are allies: the Ashford Guard. They act on their own before the enemy each turn."),
                l("", "Objective: survive 6 turns while the town evacuates."),
            ],
            outro: vec![
                l("", "The last cart rolls out of the north gate. Behind it, the roof of Ashford Keep falls in."),
                l("Kael", "My father built that hall. My grandfather before him."),
                l("Liese", "Halls can be rebuilt, my lord. The people walking north are Ashford now."),
                l("Kael", "...Then let's keep them alive. To the Ironpeaks."),
                l("", "END OF ACT I"),
            ],
            talks: vec![],
            reward_gold: 2900,
        },
        8 => ChapterDef {
            title: "Dawnhold's Banner",
            tier: Tier::Medium,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Medium, 2408, Theme::Woods, Layout::March, false, false, 3, 2),
                squads: vec![
                    sq("Cavalier", Cavalier, 9, &[SteelLance], 3, Front),
                    sq("Mercenary", Mercenary, 9, &[SteelSword], 3, Front),
                    sq("Archer", Archer, 9, &[SteelBow], 2, Mid),
                    sq("Fighter", Fighter, 9, &[SteelAxe], 2, Mid),
                    guard("Knight", Knight, 9, &[SteelLance], 2, Rear),
                    guard("Mage", Mage, 9, &[Blaze], 2, Rear),
                ],
                named: vec![(boss("Draven", Paladin, 4, &[SilverLance, Javelin]), Rear)],
                reinforcements: vec![(4, sq("Cavalier", Cavalier, 9, &[SteelLance], 2, Edge))],
                rewards: vec![Reward::Item(SteelSword), Reward::Gold(2500), Reward::Item(MasterSeal)],
            },
            joins: vec![],
            intro: vec![
                l("", "Down from the mountains, the forests have turned red and gold. Deep in them, a camp flies an old banner: the sun of Dawnhold."),
                l("Aldous", "The Dawnhold militia. When the capital fell, its guard fled here instead of kneeling."),
                l("Draven", "Burn the camp. Morvaine wants no free banner left in the north."),
                l("Kael", "Not while we're here. Help them, and they'll help us take back their city."),
                l("Captain Marta", "Whoever you are, you picked a fine day to arrive. I'm Marta, captain of what's left of Dawnhold's guard. Hold the left and we'll hold the camp."),
                l("", "Green units are allies: Captain Marta and the Dawnhold Militia. Keep them alive if you can."),
            ],
            outro: vec![
                l("", "Captain Marta clasps Kael's arm. Behind her, three hundred tired soldiers raise the sun banner."),
                l("Captain Marta", "We've been hiding in these woods for a year, waiting for someone worth following."),
                l("Kael", "Dawnhold will be yours again. You have my word."),
                l("Captain Marta", "Then the militia marches with you. Call when you need us."),
                l("", "The Ashen Wall lies ahead. Beyond it, the Cinder River and the road to the capital."),
            ],
            talks: vec![],
            reward_gold: 3400,
        },
        10 => ChapterDef {
            title: "Harvest of Crows",
            tier: Tier::Medium,
            goal: Goal::Rout,
            field: Field::Generated {
                spec: spec(Tier::Medium, 2610, Theme::Grass, Layout::March, true, false, 4, 2),
                squads: vec![
                    sq("Warrior", Warrior, 2, &[SteelAxe], 3, Front),
                    sq("Hero", Hero, 2, &[SteelSword], 2, Front),
                    sq("Paladin", Paladin, 2, &[SteelLance], 2, Mid),
                    sq("Sniper", Sniper, 2, &[SteelBow], 2, Mid),
                    sq("Sage", Sage, 2, &[Blaze], 1, Rear),
                ],
                named: vec![(boss("Corva", Sage, 5, &[Spark, Blaze]), Rear)],
                reinforcements: vec![],
                rewards: vec![Reward::Item(Elixir), Reward::Gold(3000), Reward::Item(SteelLance), Reward::Item(MasterSeal)],
            },
            joins: vec![],
            intro: vec![
                l("", "Past the Wall lie the orchard valleys, Emberfall's breadbasket. The Legion's foragers are stripping them bare."),
                l("Corva", "Take the grain, burn the trees. A starving land doesn't rebel."),
                l("Holt", "My mother had an orchard like these. Let's get them out."),
                l("Kael", "Visit the villages before the raiders reach them, and drive the foragers off."),
                l("", "Objective: defeat every enemy."),
            ],
            outro: vec![
                l("", "Villagers come out of their cellars to find the raiders gone and their orchards still standing."),
                l("Tamsin", "They're loading carts for us. Apples, bread, cheese. I could get used to being a hero."),
                l("Bram", "Eat up. Tomorrow we hold the Cinder River."),
            ],
            talks: vec![],
            reward_gold: 3700,
        },
        13 => ChapterDef {
            title: "The Glass Sea",
            tier: Tier::Large,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Large, 2913, Theme::Highlands, Layout::March, false, false, 2, 3),
                squads: vec![
                    sq("Warrior", Warrior, 5, &[SteelAxe], 3, Front),
                    sq("Hero", Hero, 5, &[SteelSword], 3, Front),
                    sq("Paladin", Paladin, 5, &[SteelLance], 2, Mid),
                    sq("Falcon Knight", FalconKnight, 5, &[SteelLance], 2, Mid),
                    sq("Sniper", Sniper, 5, &[Longbow], 2, Rear),
                    sq("Sage", Sage, 5, &[Blaze], 2, Rear),
                ],
                named: vec![(boss("Sandmaw", Warrior, 8, &[SilverAxe, HandAxe]), Rear)],
                reinforcements: vec![(3, sq("Falcon Knight", FalconKnight, 5, &[SteelLance], 2, Edge)), (5, sq("Hero", Hero, 5, &[SteelSword], 2, Edge))],
                rewards: vec![Reward::Item(Elixir), Reward::Repair],
            },
            joins: vec![],
            intro: vec![
                l("", "Morvaine has fled south to the Ember Throne, beyond the Glass Sea: a desert of sand melted into glass in an ancient war."),
                l("Rhea", "No army crosses the Glass Sea without the nomads. And the nomads hate everyone."),
                l("", "On the dunes ahead, desert riders are fighting a Legion column."),
                l("Kael", "Then let's give them a reason to hate someone else. Help the riders!"),
                l("Khadra", "Southerners on our dunes, fighting the Legion? Strange days. Prove you're worth the water, and the Sand Riders ride with you."),
                l("", "Green units are allies: Khadra and the Sand Riders."),
            ],
            outro: vec![
                l("", "Khadra, chief of the Sand Riders, plants her spear in the sand before Kael."),
                l("Khadra", "You bled for my people today. That buys you a guide across the Glass Sea."),
                l("Kael", "We need to reach the Ember Throne."),
                l("", "She points south, to a green smudge on the horizon: the Oasis of Kesh, where the Legion holds the only water for a hundred miles."),
            ],
            talks: vec![],
            reward_gold: 4000,
        },
        14 => ChapterDef {
            title: "Oasis of Knives",
            tier: Tier::Medium,
            goal: Goal::Seize,
            field: Field::Generated {
                spec: spec(Tier::Medium, 3014, Theme::Ruins, Layout::March, false, true, 2, 2),
                squads: vec![
                    sq("Hero", Hero, 6, &[SteelSword], 3, Front),
                    sq("Halberdier", Halberdier, 6, &[SteelLance], 2, Front),
                    sq("Sniper", Sniper, 6, &[SteelBow], 2, Mid),
                    sq("Rogue", Rogue, 6, &[SteelSword], 2, Mid),
                    guard("General", General, 6, &[SilverLance], 2, Castle),
                    guard("Sage", Sage, 6, &[Stormcall], 1, Castle),
                ],
                named: vec![
                    (boss("Ushar", General, 9, &[SilverLance, Javelin]), Throne),
                    (Unit::new("Nadira", FalconKnight, Team::Enemy, 4, s(30, 12, 13, 17, 9, 9, 12), s(65, 45, 50, 60, 45, 20, 40), &[SteelLance, Javelin], p(0, 0)).talkable(), Mid),
                ],
                reinforcements: vec![(4, sq("Hero", Hero, 6, &[SteelSword], 2, Edge))],
                rewards: vec![Reward::Item(SilverAxe), Reward::Repair],
            },
            joins: vec![],
            intro: vec![
                l("", "The Oasis of Kesh. Palm groves around a walled well-house, and the Legion's garrison behind it."),
                l("Ushar", "Whoever holds the water holds the desert. Let them die of thirst on the dunes."),
                l("Khadra", "That's my niece Nadira on his walls, flying for the Legion. Ushar pays her people in water. Talk sense into her, Kael. I couldn't."),
                l("Pip", "Walled well-house, eh? There'll be a chest or two in there. Just saying."),
                l("Nadira", "The Legion pays me in water. Without it my people die on the dunes. Stay out of my sky."),
                l("", "Hint: Kael can talk to Nadira. Objective: seize the well-house. The Sand Riders fight with you again."),
            ],
            outro: vec![
                l("", "Cold water for the army, and for the first time in weeks, laughter around the fires."),
                l("Aldous", "Beyond the oasis lies the Ashen Gate, the last wall before Morvaine's throne."),
                l("Rhea", "Then he'll hold it with everything he has left. Good. Let him spend it."),
            ],
            talks: vec![(
                "Nadira",
                vec![
                    l("Kael", "Nadira. When we take the well-house, the water belongs to your people. No one else's."),
                    l("Nadira", "Words are cheap in the desert. Water is not."),
                    l("Kael", "Then fly with us and see it done. The Sand Riders already have."),
                    l("Nadira", "...Very well. If you lie, I'll know from the sky."),
                ],
            )],
            reward_gold: 4200,
        },
        15 => ChapterDef {
            title: "The Ashen Gate",
            tier: Tier::Large,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Large, 3115, Theme::Ruins, Layout::March, false, true, 2, 2),
                squads: vec![
                    sq("Hero", Hero, 6, &[SilverSword], 3, Front),
                    sq("Warrior", Warrior, 6, &[SteelAxe], 3, Front),
                    sq("Halberdier", Halberdier, 6, &[SilverLance], 3, Mid),
                    sq("Sniper", Sniper, 6, &[Longbow], 2, Mid),
                    sq("Sage", Sage, 6, &[Stormcall], 2, Rear),
                    guard("General", General, 7, &[SilverLance], 3, Castle),
                ],
                named: vec![(boss("Malek", General, 10, &[SilverLance, SilverAxe]), Throne)],
                reinforcements: vec![(3, sq("Paladin", Paladin, 6, &[SteelLance], 2, Edge)), (5, sq("Sage", Sage, 6, &[Thunderbolt], 2, Edge))],
                rewards: vec![Reward::Item(MasterSeal), Reward::Gold(4500)],
            },
            joins: vec![],
            intro: vec![
                l("", "The Ashen Gate: black walls on a field of cinders. The air tastes of smoke."),
                l("Malek", "I have held this gate for twenty years. A boy with a stolen army will not pass it."),
                l("Bram", "Malek. We trained together, a lifetime ago. He's a good soldier serving a bad master."),
                l("Kael", "Then we'll beat him quickly, and maybe there's something left to save."),
            ],
            outro: vec![
                l("Malek", "Go on, then... Morvaine is not what you think... none of us are..."),
                l("", "The gate falls. Beyond it, the road climbs to the Ember Throne, where the Dawn Flame's brazier stands cold."),
            ],
            talks: vec![],
            reward_gold: 4500,
        },
        17 => ChapterDef {
            title: "Cinder Exodus",
            tier: Tier::Large,
            goal: Goal::Survive(7),
            field: Field::Generated {
                spec: spec(Tier::Large, 3417, Theme::Highlands, Layout::Defend, false, false, 3, 4),
                squads: vec![
                    sq("Pale Blade", Hero, 6, &[SteelSword], 3, Front),
                    sq("Pale Axe", Warrior, 6, &[SteelAxe], 2, Front),
                    sq("Pale Knight", General, 6, &[SteelLance], 2, Mid),
                    sq("Pale Archer", Sniper, 6, &[SteelBow], 2, Mid),
                    sq("Pale Lancer", Halberdier, 6, &[SteelLance], 3, Mid),
                    sq("Pale Seer", Sage, 6, &[Blaze], 2, Rear),
                    sq("Pale Wing", FalconKnight, 6, &[SteelLance], 2, Rear),
                ],
                named: vec![],
                reinforcements: vec![
                    (2, sq("Pale Blade", Hero, 6, &[SteelSword], 2, Edge)),
                    (3, sq("Pale Wing", FalconKnight, 6, &[SteelLance], 2, Edge)),
                    (5, sq("Pale Knight", General, 6, &[SteelLance], 2, Edge)),
                    (6, sq("Pale Seer", Sage, 6, &[Blaze], 2, Edge)),
                ],
                rewards: vec![Reward::Item(Elixir), Reward::Gold(3500), Reward::Item(SilverSword)],
            },
            joins: vec![ally("Leofric", Paladin, 5, s(38, 14, 12, 12, 7, 13, 6), s(70, 45, 40, 40, 30, 30, 20), &[SilverLance, SteelSword])],
            intro: vec![
                l("", "Morvaine is dead. Within an hour, snow begins to fall on the desert, and pale riders pour out of the storm."),
                l("", "Some of Morvaine's own knights throw down the ash banner and run to the March army's lines."),
                l("Leofric", "Leofric, captain of the Ember Throne knights. We served Morvaine because he swore the cold would never come south. Let us fight with you."),
                l("Kael", "Hold the camp with us. Every refugee gets out."),
                l("", "Green units are allies: Morvaine's former knights. Survive 7 turns."),
            ],
            outro: vec![
                l("", "The storm passes. Behind it, the desert is white, and the knights of the Ember Throne kneel to the heir of Ashford."),
                l("Aldous", "The Ember Heart. It lies in a vault beyond the Frostmarch. Only it can relight the Flame."),
                l("Kael", "Then we go north. All of us. Knights, nomads, militia, everyone."),
                l("", "END OF ACT III"),
            ],
            talks: vec![],
            reward_gold: 4500,
        },
        21 => ChapterDef {
            title: "The Last Lighthouse",
            tier: Tier::Medium,
            goal: Goal::Boss,
            field: Field::Generated {
                spec: spec(Tier::Medium, 3821, Theme::Marsh, Layout::March, true, true, 2, 2),
                squads: vec![
                    sq("Pale Blade", Hero, 9, &[SilverSword], 3, Front),
                    sq("Pale Axe", Warrior, 9, &[SilverAxe], 2, Front),
                    sq("Pale Lancer", Halberdier, 9, &[SilverLance], 3, Mid),
                    sq("Pale Archer", Sniper, 9, &[Longbow], 2, Mid),
                    guard("Pale Knight", General, 9, &[SilverLance], 2, Castle),
                    guard("Pale Seer", Sage, 9, &[Inferno], 2, Castle),
                ],
                named: vec![
                    (boss("Sken", Halberdier, 12, &[SilverLance, Javelin]), Throne),
                    (Unit::new("Halvard", Warrior, Team::Enemy, 9, s(46, 18, 12, 11, 5, 13, 4), s(80, 50, 35, 35, 25, 30, 10), &[SilverAxe, HandAxe], p(0, 0)).talkable(), Mid),
                ],
                reinforcements: vec![(4, sq("Pale Wing", FalconKnight, 9, &[SilverLance], 2, Edge))],
                rewards: vec![Reward::Item(Elixir), Reward::Gold(5000)],
            },
            joins: vec![],
            intro: vec![
                l("", "Halfway across the grey sea, the fleet must stop at Wyrmrock, an island with the last lighthouse before the Bastion."),
                l("Maeve", "The Pale Fleet has put out its light. Without it, our boats will break on the reefs in the dark."),
                l("Sken", "Let the sea take them. The Sovereign wants no witnesses."),
                l("Kael", "Retake the lighthouse and relight the beacon. The Ashen Knights will land with us."),
                l("Halvard", "...Warm. Why is it warm here? I... knew a fire like this, once."),
                l("", "Hint: Kael can talk to Halvard. Green units are allies. Defeat Sken."),
            ],
            outro: vec![
                l("", "The beacon flares. Across the water, a hundred boats turn toward the light."),
                l("Seren", "The Heart answered it. Did you feel that? The Flame wants to come home."),
                l("Kael", "Then let's take it there. The Hollow Bastion, at dawn."),
            ],
            talks: vec![(
                "Halvard",
                vec![
                    l("Kael", "You're not one of them. Not really. What's your name, soldier?"),
                    l("Halvard", "My name... Halvard. Halvard of Greyhaven. I was a fisherman. The cold took me off my boat."),
                    l("Kael", "Then come home, Halvard. There's a fire waiting."),
                    l("Halvard", "...I'll follow the warm light. Lead on."),
                ],
            )],
            reward_gold: 5000,
        },
        _ => unreachable!("chapter {} is reused from the original campaign", n),
    }
}

/// An optional extra objective for a chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideQuest {
    /// Visit every village before the battle ends.
    Villages,
    /// Win by the end of turn N.
    Turns(u32),
    /// Win without any unit falling.
    NoLosses,
}

impl SideQuest {
    pub fn text(self) -> String {
        match self {
            SideQuest::Villages => "Visit every village".into(),
            SideQuest::Turns(n) => format!("Win within {} turns", n),
            SideQuest::NoLosses => "Win with no one falling".into(),
        }
    }
}

/// Par turns for ratings by map size (survive maps use their own count).
fn par_turns(n: usize) -> u32 {
    let d = chapter(n);
    match d.goal {
        Goal::Survive(t) => t,
        _ => match d.tier {
            Tier::Small => 9,
            Tier::Medium => 11,
            Tier::Large => 13,
            Tier::ExtraLarge => 15,
        },
    }
}

/// The side quest of chapter `n` and its reward.
pub fn side_quest(n: usize) -> Option<(SideQuest, Reward)> {
    use ItemId::*;
    let d = chapter(n);
    let has_villages = setup(n).villages.len() >= 2;
    let quest = if has_villages && n % 3 != 1 {
        SideQuest::Villages
    } else if matches!(d.goal, Goal::Survive(_)) || n.is_multiple_of(2) {
        SideQuest::NoLosses
    } else {
        SideQuest::Turns(par_turns(n).saturating_sub(2).max(4))
    };
    // The last chapter's seal would come too late to use; Chapter 12 (end of Act II,
    // when units near level 10) gets it instead. The final battle's reward arrives after
    // the war is won, so it is a keepsake for New Game+ (the convoy carries over).
    let reward = match n % 5 {
        _ if n + 1 == CHAPTER_COUNT => Reward::Item(SeraphRobe),
        _ if n == 11 => Reward::Item(MasterSeal),
        0 => Reward::Item(Elixir),
        1 => Reward::Gold(1000 + 200 * n as i32),
        2 => Reward::Item(if n < 10 { SteelSword } else { SilverSword }),
        3 => Reward::Item(MasterSeal),
        _ => Reward::Item(if n < 10 { SteelLance } else { SilverLance }),
    };
    Some((quest, reward))
}

/// Note after a side quest's reward: the final battle's reward is for New Game+.
pub fn side_reward_note(n: usize) -> &'static str {
    if n + 1 == CHAPTER_COUNT { ", kept for New Game+" } else { "" }
}

/// How a won battle went.
#[derive(Clone, Debug, PartialEq)]
pub struct BattleReport {
    pub turns: u32,
    pub par: u32,
    pub losses: usize,
    pub quest: Option<(SideQuest, bool)>,
    /// 'S', 'A', 'B', 'C' or 'D'.
    pub rating: char,
}

/// Grades a won battle of chapter `n`.
pub fn battle_report(n: usize, b: &Battle) -> BattleReport {
    let losses = b.units.iter().filter(|u| u.team == Team::Player && !u.alive).count();
    let quest = side_quest(n).map(|(q, _)| {
        let done = match q {
            SideQuest::Villages => !b.villages.is_empty() && b.villages.iter().all(|v| v.visited),
            SideQuest::Turns(t) => b.turn <= t,
            SideQuest::NoLosses => losses == 0,
        };
        (q, done)
    });
    let par = par_turns(n);
    let mut score: i32 = 100 - 6 * (b.turn as i32 - par as i32).max(0) - 15 * losses as i32;
    if quest.is_some_and(|q| q.1) {
        score += 5;
    }
    let rating = match score {
        95.. => 'S',
        80..=94 => 'A',
        65..=79 => 'B',
        50..=64 => 'C',
        _ => 'D',
    };
    BattleReport { turns: b.turn, par, losses, quest, rating }
}

/// The unit that earned the most MVP points in battle `b`, given everyone's record
/// at the start (`starts`: name and record; units missing from it start at zero).
pub fn battle_mvp(b: &Battle, starts: &[(String, super::unit::Record)]) -> Option<String> {
    b.units
        .iter()
        .filter(|u| u.team == Team::Player)
        .map(|u| {
            let before = starts.iter().find(|(n, _)| *n == u.name).map(|(_, r)| *r).unwrap_or_default();
            (u.record.points_since(&before), u.name.clone())
        })
        .filter(|(p, _)| *p > 0)
        .fold(None::<(u32, String)>, |best, cur| match best {
            Some(b) if b.0 >= cur.0 => Some(b),
            _ => Some(cur),
        })
        .map(|(_, n)| n)
}

/// How a goal stands right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GoalState {
    Open,
    Done,
    Failed,
}

/// One line of the battle's objectives with live progress.
#[derive(Clone, Debug)]
pub struct ObjectiveLine {
    /// "Main", "Side" or "Rank".
    pub kind: &'static str,
    pub text: String,
    pub progress: String,
    pub state: GoalState,
}

/// The chapter's main goal, side quest and S-rank pace, with progress, for the
/// in-battle Objectives screen and HUD. `n` is the chapter (None = skirmish).
pub fn objectives(n: Option<usize>, b: &Battle) -> Vec<ObjectiveLine> {
    let mut v = Vec::new();
    let main_progress = match b.objective {
        Objective::Rout => format!("{} left", b.enemies_left()),
        Objective::Boss => if b.boss_name().is_some() { "still standing".into() } else { "defeated".into() },
        Objective::Seize(_) => "move the leader onto the throne, then Seize".into(),
        Objective::Survive(t) => format!("turn {} of {}", b.turn.min(t), t),
    };
    v.push(ObjectiveLine { kind: "Main", text: b.objective_text(), progress: main_progress, state: GoalState::Open });
    let Some(n) = n else { return v };
    if let Some((q, reward)) = side_quest(n) {
        let losses = b.units.iter().filter(|u| u.team == Team::Player && !u.alive).count();
        let (progress, state) = match q {
            SideQuest::Villages => {
                let seen = b.villages.iter().filter(|v| v.visited).count();
                (format!("{} of {} visited", seen, b.villages.len()), if seen == b.villages.len() && seen > 0 { GoalState::Done } else { GoalState::Open })
            }
            SideQuest::Turns(t) => (format!("turn {} of {}", b.turn, t), if b.turn > t { GoalState::Failed } else { GoalState::Open }),
            SideQuest::NoLosses => {
                if losses == 0 { ("no one has fallen".into(), GoalState::Open) } else { (format!("{} fallen", losses), GoalState::Failed) }
            }
        };
        let reward = match reward {
            Reward::Gold(g) => format!("{} G", g),
            Reward::Item(i) => i.name().to_string(),
            Reward::Repair => "weapon repair".into(),
        };
        v.push(ObjectiveLine { kind: "Side", text: format!("{} (reward: {}{})", q.text(), reward, side_reward_note(n)), progress, state });
    }
    let par = par_turns(n);
    let state = if b.turn > par { GoalState::Failed } else { GoalState::Open };
    v.push(ObjectiveLine { kind: "Rank", text: format!("S rank: win by turn {} with no losses", par), progress: format!("turn {}", b.turn), state });
    v
}

/// Better of two ratings.
fn best_rating(a: char, b: char) -> char {
    let rank = |c: char| "DCBAS".find(c).unwrap_or(0);
    if rank(a) >= rank(b) {
        a
    } else {
        b
    }
}
