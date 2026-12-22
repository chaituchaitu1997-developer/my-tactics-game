use std::collections::HashSet;

use super::combat::{self, Bonus, CombatOutcome, Combatant, Forecast, Side};
use super::supports::{self, SupportState};
use super::items::{ItemId, ItemKind, KeyKind, MAX_ITEMS};
use super::map::Map;
use super::pathfinding::{reachable, tiles_in_range, Occupant, Reach};
use super::rng::Rng;
use super::terrain::{MoveType, Terrain};
use super::unit::{AiMode, LevelUp, Promotion, Team, Unit, WeaponKind};
use super::Pos;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Phase {
    Player,
    Enemy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ongoing,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Objective {
    /// Defeat every enemy (including reinforcements still to come).
    Rout,
    /// Defeat the boss.
    Boss,
    /// The lord must stand on this tile and choose Seize.
    Seize(Pos),
    /// Hold out until this many turns have passed.
    Survive(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reward {
    Gold(i32),
    Item(ItemId),
    /// A village smith restores the visitor's weapons to full uses.
    Repair,
}

/// HP a village visit restores (the villagers tend the visitor's wounds).
pub const VILLAGE_HEAL: i32 = 10;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Village {
    pub pos: Pos,
    pub reward: Reward,
    pub visited: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Chest {
    pub pos: Pos,
    pub reward: Reward,
    pub opened: bool,
}

/// Things that happened during the battle (for achievements).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct BattleStats {
    pub chests: u32,
    pub steals: u32,
    pub promotions: u32,
}

#[derive(Clone, Debug)]
pub struct XpEvent {
    pub unit: usize,
    pub before: i32,
    pub gained: i32,
    pub level_up: Option<LevelUp>,
}

#[derive(Clone, Debug)]
pub struct CombatReport {
    pub attacker: usize,
    pub defender: usize,
    pub forecast: Forecast,
    pub outcome: CombatOutcome,
    pub xp: Option<XpEvent>,
    pub deaths: Vec<usize>,
    /// (unit, item name) of weapons that broke during the fight.
    pub broken: Vec<(usize, &'static str)>,
    /// The weapons attacker and defender fought with (before any broke).
    pub weapons: (Option<crate::logic::unit::Weapon>, Option<crate::logic::unit::Weapon>),
}

#[derive(Clone, Debug)]
pub struct HealReport {
    pub target: usize,
    pub amount: i32,
    pub hp_after: i32,
    pub xp: Option<XpEvent>,
    pub broken: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemUse {
    Healed { amount: i32, hp_after: i32 },
    Promoted(Promotion),
    /// A stat booster: stat index (as in `Stats::to_array`) and the gain.
    Boosted { stat: usize, gain: i32 },
    Equipped,
    CannotUse,
}

/// Fort/terrain healing applied at the start of a phase.
#[derive(Clone, Debug, PartialEq)]
pub struct TerrainHeal {
    pub unit: usize,
    pub amount: i32,
    pub hp_after: i32,
}

#[derive(Clone, Debug, Default)]
pub struct PhaseStart {
    pub heals: Vec<TerrainHeal>,
    /// Indices of reinforcements that just arrived.
    pub spawned: Vec<usize>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Battle {
    pub map: Map,
    pub units: Vec<Unit>,
    pub phase: Phase,
    pub turn: u32,
    pub permadeath: bool,
    pub rng: Rng,
    /// Player units that fell, in order.
    pub fallen: Vec<usize>,
    pub objective: Objective,
    /// (turn, unit): enemies that arrive at the start of that turn's enemy phase.
    pub reinforcements: Vec<(u32, Unit)>,
    pub villages: Vec<Village>,
    /// Gold picked up during this battle.
    pub gold: i32,
    /// Item rewards that didn't fit in a full bag; they go to the convoy after battle.
    pub overflow: Vec<super::items::Item>,
    /// (boss name, item) left behind by fallen bosses, for the on-screen notice.
    #[serde(default)]
    pub boss_drops: Vec<(String, super::items::ItemId)>,
    pub seized: bool,
    /// Support bonds between the deployed allies (points grow during battle).
    pub supports: Vec<SupportState>,
    pub chests: Vec<Chest>,
    /// Fog of war: the player only sees what their units can see.
    pub fog: bool,
    /// Region look for drawing.
    pub biome: super::terrain::Biome,
    pub stats: BattleStats,
    /// An arena bout: the gladiator ends the bout like a boss but gives no boss EXP.
    #[serde(default)]
    pub arena: bool,
    /// An Easy arena bout: every EXP gain is halved.
    #[serde(default)]
    pub arena_easy: bool,
    /// An arena bout with permadeath on that Kael (the army's leader) fights in: if he
    /// falls, the campaign is over.
    #[serde(default)]
    pub arena_leader: Option<String>,
    /// Undos spent in this battle (the battle screen allows `UNDOS_PER_BATTLE`).
    #[serde(default)]
    pub undos_used: u8,
}

/// How many actions the player may take back in one battle.
pub const UNDOS_PER_BATTLE: u8 = 3;

impl Battle {
    pub fn new(map: Map, units: Vec<Unit>, seed: u64, permadeath: bool) -> Battle {
        Battle {
            map,
            units,
            phase: Phase::Player,
            turn: 1,
            permadeath,
            rng: Rng::new(seed),
            fallen: Vec::new(),
            objective: Objective::Boss,
            reinforcements: Vec::new(),
            villages: Vec::new(),
            gold: 0,
            overflow: Vec::new(),
            boss_drops: Vec::new(),
            seized: false,
            supports: Vec::new(),
            chests: Vec::new(),
            fog: false,
            biome: super::terrain::Biome::Meadow,
            stats: BattleStats::default(),
            arena: false,
            arena_easy: false,
            arena_leader: None,
            undos_used: 0,
        }
    }

    pub fn unit_at(&self, p: Pos) -> Option<usize> {
        self.units.iter().position(|u| u.alive && u.pos == p)
    }

    pub fn living(&self, team: Team) -> impl Iterator<Item = usize> + '_ {
        self.units.iter().enumerate().filter(move |(_, u)| u.alive && u.team == team).map(|(i, _)| i)
    }

    pub fn village_at(&self, p: Pos) -> Option<&Village> {
        self.villages.iter().find(|v| v.pos == p)
    }

    pub fn occupant_for(&self, id: usize, p: Pos) -> Occupant {
        match self.unit_at(p) {
            None => Occupant::Empty,
            Some(o) if o == id => Occupant::Empty,
            Some(o) if !self.units[o].team.is_foe(self.units[id].team) => Occupant::Ally,
            Some(_) => Occupant::Foe,
        }
    }

    pub fn reach(&self, id: usize) -> Reach {
        let u = &self.units[id];
        reachable(&self.map, u.pos, u.mov(), u.class.move_type(), |p| self.occupant_for(id, p))
    }

    /// Every tile the unit could strike (or heal, for staff-only units) after moving.
    pub fn threat_tiles(&self, id: usize, reach: &Reach) -> HashSet<Pos> {
        let u = &self.units[id];
        let mut set = HashSet::new();
        let ws = u.attack_weapons();
        if ws.is_empty() {
            if let Some(s) = u.staff() {
                for &from in &reach.stoppable {
                    set.extend(tiles_in_range(&self.map, from, s.min_range, s.max_range));
                }
            }
            return set;
        }
        for (_, w) in &ws {
            for &from in &reach.stoppable {
                // A Siege weapon fires only from where its unit started the turn.
                if u.fires_from(w, from) {
                    set.extend(tiles_in_range(&self.map, from, w.min_range, w.max_range));
                }
            }
        }
        set
    }

    /// Living foes the unit could attack (with any of its weapons) from `from`.
    pub fn targets_from(&self, id: usize, from: Pos) -> Vec<usize> {
        let u = &self.units[id];
        let ws = u.attack_weapons();
        self.units
            .iter()
            .enumerate()
            .filter(|(_, t)| t.alive && u.team.is_foe(t.team) && ws.iter().any(|(_, w)| w.in_range(from.manhattan(t.pos)) && u.fires_from(w, from)))
            .map(|(i, _)| i)
            .collect()
    }

    /// Wounded allies a staff user could heal from `from`.
    pub fn heal_targets_from(&self, id: usize, from: Pos) -> Vec<usize> {
        let u = &self.units[id];
        let Some(staff) = u.staff() else { return Vec::new() };
        self.units
            .iter()
            .enumerate()
            .filter(|(i, t)| *i != id && t.alive && !t.team.is_foe(u.team) && t.hp < t.stats.hp && staff.in_range(from.manhattan(t.pos)))
            .map(|(i, _)| i)
            .collect()
    }

    /// Recruitable enemies adjacent to the lord.
    pub fn talk_targets_from(&self, id: usize, from: Pos) -> Vec<usize> {
        let u = &self.units[id];
        if !u.is_lord {
            return Vec::new();
        }
        self.units
            .iter()
            .enumerate()
            .filter(|(_, t)| t.alive && t.talk && t.team.is_foe(u.team) && from.manhattan(t.pos) == 1)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn can_visit(&self, id: usize) -> bool {
        let u = &self.units[id];
        u.team == Team::Player && self.village_at(u.pos).is_some_and(|v| !v.visited)
    }

    pub fn can_seize(&self, id: usize) -> bool {
        let u = &self.units[id];
        matches!(self.objective, Objective::Seize(p) if u.is_lord && u.pos == p)
    }

    /// Support level between two named units (0 = none).
    #[cfg(test)]
    pub fn support_level(&self, a: &str, b: &str) -> u8 {
        self.supports.iter().find(|s| s.is(a, b)).map_or(0, |s| s.level)
    }

    /// Bonus `id` gets from support partners near `at`.
    /// Skill bonuses for `u` (unit `id`) fighting at `at`: its own skill plus nearby Charisma.
    pub fn skill_bonus(&self, id: usize, u: &Unit, at: Pos) -> Bonus {
        use super::skills::{Skill, AURA_RANGE};
        let mut b = u.skill.map(|s| s.bonus(u.hp, u.stats.hp)).unwrap_or_default();
        if u.carrying.is_some() {
            // Carrying someone makes you clumsy.
            b.hit -= 15;
            b.avoid -= 15;
        }
        let inspired = self.units.iter().enumerate().any(|(i, o)| {
            i != id && o.alive && o.skill == Some(Skill::Charisma) && !o.team.is_foe(u.team) && o.pos.manhattan(at) <= AURA_RANGE
        });
        if inspired {
            b.hit += 10;
            b.avoid += 5;
        }
        if u.dragon_turns > 0 {
            b.might += 5;
            b.def += 6;
            b.res += 3;
        }
        b
    }

    pub fn support_bonus(&self, id: usize, at: Pos) -> Bonus {
        let u = &self.units[id];
        let mut total = Bonus::default();
        for s in self.supports.iter().filter(|s| s.level > 0 && s.involves(&u.name)) {
            let partner = s.partner(&u.name).unwrap_or("");
            if let Some(p) = self.units.iter().enumerate().find(|(i, p)| *i != id && p.alive && p.team == u.team && p.name == partner) {
                if p.1.pos.manhattan(at) <= supports::RANGE {
                    total = supports::add(total, supports::bonus_for(s.level));
                }
            }
        }
        total
    }

    /// Names of support partners currently close enough to help `id` at `at`.
    pub fn active_partners(&self, id: usize, at: Pos) -> Vec<(String, u8)> {
        let u = &self.units[id];
        self.supports
            .iter()
            .filter(|s| s.level > 0 && s.involves(&u.name))
            .filter_map(|s| {
                let partner = s.partner(&u.name)?;
                self.units
                    .iter()
                    .any(|p| p.alive && p.team == u.team && p.name == partner && p.pos.manhattan(at) <= supports::RANGE)
                    .then(|| (partner.to_string(), s.level))
            })
            .collect()
    }

    fn combatants(&self, a: &Unit, from: Pos, att: usize, def: usize) -> Forecast {
        let d = &self.units[def];
        let ca = Combatant::new(a, self.map.at(from)).with_bonus(self.support_bonus(att, from).plus(self.skill_bonus(att, a, from)));
        let cd = Combatant::new(d, self.map.at(d.pos)).with_bonus(self.support_bonus(def, d.pos).plus(self.skill_bonus(def, d, d.pos)));
        let mut f = combat::forecast(&ca, &cd, from.manhattan(d.pos));
        // A weapon can't strike more times than it has uses left: the strike that breaks
        // it is its last (so a 1-use weapon never doubles).
        let left = |u: &Unit| u.weapon_index().map_or(0, |i| u.items[i].uses.max(0));
        f.attacker.strikes = f.attacker.strikes.min(left(a));
        f.defender.strikes = f.defender.strikes.min(left(d));
        f
    }

    /// Forecast for `att` attacking `def` while standing on `from`, using equipped weapons.
    pub fn forecast_from(&self, att: usize, from: Pos, def: usize) -> Forecast {
        self.combatants(&self.units[att], from, att, def)
    }

    /// Forecast as if the attacker equipped the first weapon that reaches the target.
    pub fn forecast_best(&self, att: usize, from: Pos, def: usize) -> Forecast {
        let dist = from.manhattan(self.units[def].pos);
        let mut a = self.units[att].clone();
        a.equip_for_range(dist);
        self.combatants(&a, from, att, def)
    }

    /// End of the player phase: allies standing close together grow their bonds.
    fn grow_supports(&mut self) {
        let pos_of = |name: &str| self.units.iter().find(|u| u.alive && u.team == Team::Player && u.name == name).map(|u| u.pos);
        let gains: Vec<usize> = self
            .supports
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!((pos_of(&s.a), pos_of(&s.b)), (Some(a), Some(b)) if a.manhattan(b) <= 2))
            .map(|(i, _)| i)
            .collect();
        for i in gains {
            self.supports[i].gain(1);
        }
    }

    pub fn forecast(&self, att: usize, def: usize) -> Forecast {
        self.forecast_from(att, self.units[att].pos, def)
    }

    pub fn move_unit(&mut self, id: usize, dest: Pos) {
        let u = &mut self.units[id];
        if u.phase_start.is_none() {
            u.phase_start = Some(u.pos);
        }
        u.pos = dest;
    }

    /// Korrath's Transform (Dragonblood): possible once per battle, before acting.
    pub fn can_transform(&self, id: usize) -> bool {
        let u = &self.units[id];
        u.alive && !u.done && !u.transformed && u.skill == Some(super::skills::Skill::Dragonblood)
    }

    /// Dragon form for 3 turns (this one and the next two); the unit's action is spent.
    pub fn transform(&mut self, id: usize) -> bool {
        if !self.can_transform(id) {
            return false;
        }
        let u = &mut self.units[id];
        u.transformed = true;
        u.dragon_turns = 3;
        true
    }

    fn award_xp(&mut self, unit: usize, amount: i32) -> Option<XpEvent> {
        let u = &self.units[unit];
        if u.team != Team::Player || !u.alive || u.level >= u.max_level() {
            return None;
        }
        let before = u.xp;
        let level_up = self.units[unit].gain_xp(amount, &mut self.rng);
        Some(XpEvent { unit, before, gained: amount, level_up })
    }

    #[cfg(test)]
    pub fn debug_kill(&mut self, id: usize) {
        self.kill(id);
    }

    fn kill(&mut self, id: usize) {
        self.units[id].alive = false;
        self.units[id].hp = 0;
        // A fallen rescuer sets its passenger down nearby.
        if let Some(t) = self.units[id].carrying.take() {
            let at = self.units[id].pos;
            let spot = self.drop_tiles_for(t, at).into_iter().next().unwrap_or(at);
            self.units[t].carried = false;
            self.units[t].pos = spot;
        }
        if self.units[id].team == Team::Player {
            self.fallen.push(id);
        }
        // A fallen boss leaves its unused healing item behind (to the convoy after battle).
        if self.units[id].team == Team::Enemy && self.units[id].is_boss {
            if let Some(i) = self.units[id].items.iter().position(|it| matches!(it.id.info().kind, super::items::ItemKind::Heal(_))) {
                let it = self.units[id].items.remove(i);
                self.boss_drops.push((self.units[id].name.clone(), it.id));
                self.overflow.push(it);
            }
        }
    }

    /// Resolves a full exchange and applies HP, weapon wear, deaths and experience.
    /// The attacker should already have the weapon it wants equipped.
    pub fn attack(&mut self, att: usize, def: usize) -> CombatReport {
        let dist = self.units[att].pos.manhattan(self.units[def].pos);
        self.units[att].equip_for_range(dist);
        let forecast = self.forecast(att, def);
        let weapons = (self.units[att].weapon(), self.units[def].weapon());
        let outcome = combat::resolve(&forecast, &mut self.rng);
        self.units[att].hp = outcome.attacker_hp;
        self.units[def].hp = outcome.defender_hp;

        let mut broken = Vec::new();
        // Weapon experience: 2 per fight where the unit swung, 1 more per extra strike.
        for (id, side) in [(att, Side::Attacker), (def, Side::Defender)] {
            let n = outcome.strikes_by(side) as u16;
            if n > 0 {
                if let Some(w) = self.units[id].weapon() {
                    self.units[id].gain_wexp(w.kind, 1 + n);
                }
            }
        }
        for (id, side) in [(att, Side::Attacker), (def, Side::Defender)] {
            let n = outcome.strikes_by(side);
            for _ in 0..n {
                if let Some(idx) = self.units[id].weapon_index() {
                    if let Some(name) = self.units[id].spend(idx) {
                        broken.push((id, name));
                        break;
                    }
                }
            }
        }

        let mut deaths = Vec::new();
        if outcome.defender_hp == 0 {
            self.kill(def);
            deaths.push(def);
            if self.units[att].team == Team::Player {
                self.units[att].record.kills += 1;
                if self.units[def].is_boss {
                    self.units[att].record.boss_kills += 1;
                }
            }
        }
        if outcome.attacker_hp == 0 {
            if self.units[def].team == Team::Player {
                self.units[def].record.kills += 1;
                if self.units[att].is_boss {
                    self.units[def].record.boss_kills += 1;
                }
            }
            self.kill(att);
            deaths.push(att);
        }

        let (player, foe, side) = if self.units[att].team == Team::Player { (att, def, Side::Attacker) } else { (def, att, Side::Defender) };
        let xp = if self.units[player].alive && self.units[player].team == Team::Player {
            let p = &self.units[player];
            let f = &self.units[foe];
            let mut amount = combat::combat_xp(p.effective_level(), f.effective_level(), outcome.landed_damage(side), !f.alive, f.is_boss && !self.arena);
            if self.arena_easy {
                amount = ((amount + 1) / 2).max(1);
            }
            self.award_xp(player, amount)
        } else {
            None
        };

        CombatReport { attacker: att, defender: def, forecast, outcome, xp, deaths, broken, weapons }
    }

    pub fn heal(&mut self, healer: usize, target: usize) -> HealReport {
        let Some(idx) = self.units[healer].staff_index() else {
            return HealReport { target, amount: 0, hp_after: self.units[target].hp, xp: None, broken: None };
        };
        let staff = self.units[healer].items[idx].id.weapon().unwrap();
        let amount = combat::heal_amount(&self.units[healer], &staff);
        let t = &mut self.units[target];
        let healed = amount.min(t.stats.hp - t.hp);
        let save = t.hp * 3 < t.stats.hp;
        t.hp += healed;
        let hp_after = t.hp;
        if self.units[healer].team == Team::Player {
            let r = &mut self.units[healer].record;
            r.healed += healed.max(0) as u32;
            r.heals += 1;
            if save && healed > 0 {
                r.saves += 1;
            }
        }
        self.units[healer].gain_wexp(WeaponKind::Staff, 3);
        let broken = self.units[healer].spend(idx);
        let xp = self.award_xp(healer, combat::HEAL_XP);
        HealReport { target, amount: healed, hp_after, xp, broken }
    }

    /// Uses or equips inventory item `idx`.
    pub fn use_item(&mut self, id: usize, idx: usize) -> ItemUse {
        let u = &mut self.units[id];
        let Some(item) = u.items.get(idx).copied() else { return ItemUse::CannotUse };
        match item.id.info().kind {
            ItemKind::Weapon(w) => {
                if u.class.can_wield(w.kind) {
                    u.equip(idx);
                    ItemUse::Equipped
                } else {
                    ItemUse::CannotUse
                }
            }
            ItemKind::Heal(n) => {
                if u.hp >= u.stats.hp {
                    return ItemUse::CannotUse;
                }
                let amount = n.min(u.stats.hp - u.hp);
                u.hp += amount;
                let hp_after = u.hp;
                u.spend(idx);
                ItemUse::Healed { amount, hp_after }
            }
            ItemKind::Key(_) => ItemUse::CannotUse,
            ItemKind::Boost(stat, n) => match u.boost(stat, n) {
                Some(gain) => {
                    u.spend(idx);
                    ItemUse::Boosted { stat, gain }
                }
                None => ItemUse::CannotUse,
            },
            ItemKind::Seal => {
                if !u.can_promote() {
                    return ItemUse::CannotUse;
                }
                let p = u.promote().unwrap();
                u.spend(idx);
                self.stats.promotions += 1;
                ItemUse::Promoted(p)
            }
        }
    }

    /// Visits the village under the unit. Items go to the unit (or the convoy if its bag is full).
    pub fn visit(&mut self, id: usize) -> Option<Reward> {
        let pos = self.units[id].pos;
        let v = self.villages.iter_mut().find(|v| v.pos == pos && !v.visited)?;
        v.visited = true;
        let reward = v.reward;
        let u = &mut self.units[id];
        u.hp = (u.hp + VILLAGE_HEAL).min(u.stats.hp);
        match reward {
            Reward::Gold(g) => self.gold += g,
            Reward::Item(item) => {
                if !self.units[id].give(item) {
                    self.overflow.push(super::items::Item::new(item));
                }
            }
            Reward::Repair => self.units[id].repair_weapons(),
        }
        Some(reward)
    }

    fn key_index(&self, id: usize, kind: KeyKind) -> Option<usize> {
        self.units[id].items.iter().position(|it| it.id.info().kind == ItemKind::Key(kind))
    }

    pub fn chest_at(&self, p: Pos) -> Option<&Chest> {
        self.chests.iter().find(|c| c.pos == p)
    }

    /// Thieves open chests freely; others need a Chest Key.
    pub fn can_open_chest(&self, id: usize) -> bool {
        let u = &self.units[id];
        u.team == Team::Player && self.chest_at(u.pos).is_some_and(|c| !c.opened) && (u.class.is_thief() || self.key_index(id, KeyKind::Chest).is_some())
    }

    pub fn open_chest(&mut self, id: usize) -> Option<Reward> {
        if !self.can_open_chest(id) {
            return None;
        }
        if !self.units[id].class.is_thief() {
            let k = self.key_index(id, KeyKind::Chest)?;
            self.units[id].spend(k);
        }
        let pos = self.units[id].pos;
        let c = self.chests.iter_mut().find(|c| c.pos == pos)?;
        c.opened = true;
        let reward = c.reward;
        self.grant(id, reward);
        self.stats.chests += 1;
        Some(reward)
    }

    fn grant(&mut self, id: usize, reward: Reward) {
        match reward {
            Reward::Gold(g) => self.gold += g,
            Reward::Item(item) => {
                if !self.units[id].give(item) {
                    self.overflow.push(super::items::Item::new(item));
                }
            }
            Reward::Repair => self.units[id].repair_weapons(),
        }
    }

    /// Locked doors next to `from` that the unit can open.
    pub fn door_targets_from(&self, id: usize, from: Pos) -> Vec<Pos> {
        let u = &self.units[id];
        if u.team != Team::Player || !(u.class.is_thief() || self.key_index(id, KeyKind::Door).is_some()) {
            return Vec::new();
        }
        self.map.neighbors(from).filter(|n| self.map.at(*n) == Terrain::Door).collect()
    }

    pub fn unlock(&mut self, id: usize, door: Pos) -> bool {
        if !self.door_targets_from(id, self.units[id].pos).contains(&door) {
            return false;
        }
        if !self.units[id].class.is_thief() {
            if let Some(k) = self.key_index(id, KeyKind::Door) {
                self.units[id].spend(k);
            }
        }
        self.map.set(door, Terrain::Floor);
        true
    }

    /// Item a thief could steal from `target`: anything but the equipped weapon.
    /// Items a thief can try to take from `target`, best first: spare items by value,
    /// then the equipped weapon (harder to take).
    pub fn steal_options(&self, thief: usize, target: usize) -> Vec<usize> {
        if !self.units[thief].class.is_thief() {
            return Vec::new();
        }
        let t = &self.units[target];
        let eq = t.weapon_index();
        let mut spare: Vec<usize> = (0..t.items.len()).filter(|i| Some(*i) != eq).collect();
        spare.sort_by_key(|i| (std::cmp::Reverse(super::items::shop_price(t.items[*i].id)), *i));
        spare.extend(eq);
        spare
    }

    /// The item a thief would try for by default (see `steal_options`).
    pub fn stealable(&self, thief: usize, target: usize) -> Option<usize> {
        self.steal_options(thief, target).first().copied()
    }

    /// Chance (%) that `thief` takes item `idx` from `target`: 40 + Skill + 4 per point of
    /// Speed over the target (minus below it), plus the steal bonuses (see `steal_bonus`),
    /// halved against bosses, 10-95. The equipped weapon is held tight: half that, 5-60.
    pub fn steal_chance(&self, thief: usize, target: usize, idx: usize) -> i32 {
        let th = &self.units[thief];
        let t = &self.units[target];
        let (wounded, level) = self.steal_bonus(thief, target);
        let mut c = 40 + th.stats.skl + 4 * (th.stats.spd - t.stats.spd) + wounded + level;
        if t.is_boss {
            c /= 2;
        }
        if t.weapon_index() == Some(idx) {
            (c / 2).clamp(5, 60)
        } else {
            c.clamp(10, 95)
        }
    }

    /// Extra steal chance (before the boss halving): (wounded, level). A hurt target is
    /// easier to rob: + half the percentage of HP it has lost (half HP +25). A weaker one
    /// too: +3 per effective level the thief is above it, up to +30 (no penalty below).
    pub fn steal_bonus(&self, thief: usize, target: usize) -> (i32, i32) {
        let th = &self.units[thief];
        let t = &self.units[target];
        let max = t.stats.hp.max(1);
        let wounded = (max - t.hp.clamp(0, max)) * 50 / max;
        let level = (3 * (th.effective_level() - t.effective_level())).clamp(0, 30);
        (wounded, level)
    }

    /// Adjacent allies that `id` can trade items with (either side has something to pass).
    pub fn trade_targets_from(&self, id: usize, from: Pos) -> Vec<usize> {
        let u = &self.units[id];
        self.units
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                *i != id && t.alive && t.team == u.team && from.manhattan(t.pos) == 1 && !(u.items.is_empty() && t.items.is_empty())
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Hands item `idx` from unit `from` to adjacent ally `to`. Trading never ends a turn.
    pub fn trade_item(&mut self, from: usize, idx: usize, to: usize) -> bool {
        let ok = from != to
            && idx < self.units[from].items.len()
            && !self.units[from].items[idx].id.unbreakable()
            && self.units[to].items.len() < MAX_ITEMS
            && self.units[from].team == self.units[to].team
            && self.units[from].pos.manhattan(self.units[to].pos) == 1;
        if ok {
            let it = self.units[from].items.remove(idx);
            self.units[to].items.push(it);
        }
        ok
    }

    pub fn steal_targets_from(&self, id: usize, from: Pos) -> Vec<usize> {
        let u = &self.units[id];
        if !u.class.is_thief() {
            return Vec::new();
        }
        self.units
            .iter()
            .enumerate()
            .filter(|(i, t)| t.alive && t.team.is_foe(u.team) && from.manhattan(t.pos) == 1 && self.stealable(id, *i).is_some())
            .map(|(i, _)| i)
            .collect()
    }

    /// Tries to steal item `idx`; `Ok(item)` on success (into the bag, or the convoy if it
    /// is full), `Err(())` if the target noticed. Either way the thief's turn is over.
    #[allow(clippy::result_unit_err)]
    pub fn steal(&mut self, thief: usize, target: usize, idx: usize) -> Result<ItemId, ()> {
        if !self.steal_options(thief, target).contains(&idx) {
            return Err(());
        }
        let chance = self.steal_chance(thief, target, idx);
        if !self.rng.roll(chance) {
            return Err(());
        }
        let it = self.units[target].items.remove(idx);
        if self.units[thief].items.len() < MAX_ITEMS {
            self.units[thief].items.push(it);
        } else {
            self.overflow.push(it);
        }
        self.stats.steals += 1;
        Ok(it.id)
    }

    /// Tiles the player can see. Without fog, everything.
    pub fn visible(&self) -> Option<HashSet<Pos>> {
        if !self.fog {
            return None;
        }
        let mut seen = HashSet::new();
        for u in self.units.iter().filter(|u| u.alive && u.team != Team::Enemy) {
            let r = 3 + if u.class.is_thief() || u.class.is_flying() { 2 } else { 0 };
            seen.extend(tiles_in_range(&self.map, u.pos, 0, r));
        }
        Some(seen)
    }

    /// Whether the player can currently see the unit.
    pub fn unit_visible(&self, id: usize) -> bool {
        let u = &self.units[id];
        u.team != Team::Enemy || self.visible().is_none_or(|v| v.contains(&u.pos))
    }

    /// The lord persuades an enemy to join.
    pub fn recruit(&mut self, target: usize) {
        let u = &mut self.units[target];
        u.team = Team::Player;
        u.talk = false;
        u.ai = AiMode::Aggressive;
        u.done = true;
    }

    pub fn seize(&mut self, id: usize) {
        if self.can_seize(id) {
            self.seized = true;
        }
    }

    /// Mounted and flying units can carry an adjacent foot ally out of danger.
    pub fn rescue_targets_from(&self, id: usize, from: Pos) -> Vec<usize> {
        let u = &self.units[id];
        let carrier = matches!(u.class.move_type(), MoveType::Mounted | MoveType::Flying);
        if !carrier || u.carrying.is_some() || u.team != Team::Player {
            return Vec::new();
        }
        self.units
            .iter()
            .enumerate()
            .filter(|(i, t)| {
                *i != id
                    && t.alive
                    && !t.carried
                    && t.team == Team::Player
                    && t.carrying.is_none()
                    && !matches!(t.class.move_type(), MoveType::Mounted | MoveType::Flying)
                    && from.manhattan(t.pos) == 1
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn rescue(&mut self, id: usize, target: usize) -> bool {
        if !self.rescue_targets_from(id, self.units[id].pos).contains(&target) {
            return false;
        }
        self.units[target].carried = true;
        self.units[target].pos = Pos::new(-100, -100);
        self.units[id].carrying = Some(target);
        if self.units[id].team == Team::Player {
            self.units[id].record.rescues += 1;
        }
        true
    }

    /// Free tiles next to `at` where unit `t` can stand.
    fn drop_tiles_for(&self, t: usize, at: Pos) -> Vec<Pos> {
        let mt = self.units[t].class.move_type();
        self.map.neighbors(at).filter(|p| self.unit_at(*p).is_none() && self.map.at(*p).move_cost(mt).is_some()).collect()
    }

    /// Where the carrier at `from` can set its passenger down.
    pub fn drop_tiles_from(&self, id: usize, from: Pos) -> Vec<Pos> {
        match self.units[id].carrying {
            Some(t) => self.drop_tiles_for(t, from),
            None => Vec::new(),
        }
    }

    pub fn drop_carried(&mut self, id: usize, at: Pos) -> Option<usize> {
        if !self.drop_tiles_from(id, self.units[id].pos).contains(&at) {
            return None;
        }
        let t = self.units[id].carrying.take()?;
        self.units[t].carried = false;
        self.units[t].pos = at;
        Some(t)
    }

    pub fn finish_action(&mut self, id: usize) {
        self.units[id].done = true;
    }

    pub fn player_has_actions(&self) -> bool {
        self.units.iter().any(|u| u.alive && !u.carried && u.team == Team::Player && !u.done)
    }

    /// Switches to `phase`: resets action flags, spawns reinforcements (enemy
    /// phase) and applies fort healing to that side. Advances the turn counter
    /// when a new player phase begins.
    pub fn begin_phase(&mut self, phase: Phase) -> PhaseStart {
        if phase == Phase::Player && self.phase == Phase::Enemy {
            self.turn += 1;
        }
        self.phase = phase;
        let mut start = PhaseStart::default();
        if phase == Phase::Enemy {
            self.grow_supports();
            let turn = self.turn;
            let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.reinforcements).into_iter().partition(|(t, _)| *t <= turn);
            self.reinforcements = later;
            for (t, u) in now {
                if self.unit_at(u.pos).is_some() {
                    // Tile occupied: try again next turn.
                    self.reinforcements.push((t + 1, u));
                    continue;
                }
                self.units.push(u);
                start.spawned.push(self.units.len() - 1);
            }
        }
        for (i, u) in self.units.iter_mut().enumerate() {
            u.done = false;
            u.phase_start = None;
            // Dragon form wears off at the start of the third player phase after Transform.
            if phase == Phase::Player && u.team == Team::Player && u.dragon_turns > 0 {
                u.dragon_turns -= 1;
            }
            // Allies act (and heal) in the enemy phase, before the enemy.
            let acts = match phase {
                Phase::Player => u.team == Team::Player,
                Phase::Enemy => u.team != Team::Player,
            };
            if !u.alive || !acts {
                continue;
            }
            let pct = self.map.at(u.pos).heal_percent();
            if pct > 0 && u.hp < u.stats.hp {
                let amount = ((u.stats.hp * pct + 99) / 100).min(u.stats.hp - u.hp);
                u.hp += amount;
                start.heals.push(TerrainHeal { unit: i, amount, hp_after: u.hp });
            }
        }
        start
    }

    pub fn enemies_left(&self) -> usize {
        self.living(Team::Enemy).count() + self.reinforcements.len()
    }

    pub fn boss_name(&self) -> Option<&str> {
        self.units.iter().find(|u| u.is_boss).map(|u| u.name.as_str())
    }

    pub fn outcome(&self) -> Outcome {
        if self.units.iter().any(|u| u.is_lord && !u.alive) {
            return Outcome::Defeat;
        }
        // With no lord on the field (a 2-vs-2 arena bout), the side is lost when no one is left.
        if self.units.iter().any(|u| u.team == Team::Player) && !self.units.iter().any(|u| u.team == Team::Player && u.alive) {
            return Outcome::Defeat;
        }
        let routed = self.enemies_left() == 0;
        let won = match self.objective {
            Objective::Rout => routed,
            Objective::Boss => routed || self.units.iter().any(|u| u.is_boss && !u.alive),
            Objective::Seize(_) => self.seized,
            Objective::Survive(n) => routed || (self.phase == Phase::Player && self.turn > n),
        };
        if won {
            Outcome::Victory
        } else {
            Outcome::Ongoing
        }
    }

    pub fn objective_text(&self) -> String {
        match self.objective {
            Objective::Rout if self.arena => format!("Defeat the gladiators ({} left)", self.enemies_left()),
            Objective::Rout => format!("Rout the enemy ({} left)", self.enemies_left()),
            Objective::Boss => format!("Defeat {}", self.boss_name().unwrap_or("the commander")),
            Objective::Seize(_) => "Seize the throne".to_string(),
            Objective::Survive(n) => format!("Survive {} turns ({} left)", n, (n + 1).saturating_sub(self.turn)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_battle_copy_taken_before_an_action_brings_back_the_same_dice() {
        // Undo restores a copy of the battle, dice included: the same attack after an
        // undo gives the same result, so undo can't be used to re-roll a miss.
        let b = Battle::new(Map::from_rows(&["....", "...."]), Vec::new(), 7, true);
        let mut a = b.clone();
        let mut c = b.clone();
        let rolls_a: Vec<i32> = (0..5).map(|_| a.rng.percent()).collect();
        let rolls_c: Vec<i32> = (0..5).map(|_| c.rng.percent()).collect();
        assert_eq!(rolls_a, rolls_c);
        assert_eq!(b.undos_used, 0);
        let old: serde_json::Value = serde_json::to_value(&b).unwrap();
        let mut old = old.as_object().unwrap().clone();
        old.remove("undos_used");
        let back: Battle = serde_json::from_value(serde_json::Value::Object(old)).unwrap();
        assert_eq!(back.undos_used, 0, "saves from before Undo still load");
    }
    use crate::logic::campaign;
    use crate::logic::unit::{Class, Stats};

    fn plains(w: i32, h: i32) -> Map {
        Map::filled(w, h, Terrain::Plains)
    }

    fn unit(class: Class, team: Team, pos: Pos, hp: i32, pow: i32, spd: i32, w: ItemId) -> Unit {
        Unit::new("U", class, team, 1, Stats::new(hp, pow, 30, spd, 0, 0, 0), Stats::default(), &[w], pos)
    }

    fn first_battle() -> Battle {
        let mut c = campaign::Campaign::new(true);
        c.begin_chapter();
        c.battle(1)
    }

    #[test]
    fn lord_death_is_defeat() {
        let mut b = first_battle();
        assert_eq!(b.outcome(), Outcome::Ongoing);
        let lord = b.units.iter().position(|u| u.is_lord).unwrap();
        b.kill(lord);
        assert_eq!(b.outcome(), Outcome::Defeat);
    }

    #[test]
    fn boss_death_is_victory() {
        let mut b = first_battle();
        let boss = b.units.iter().position(|u| u.is_boss).unwrap();
        b.kill(boss);
        assert_eq!(b.outcome(), Outcome::Victory);
    }

    #[test]
    fn rout_waits_for_reinforcements() {
        let a = unit(Class::Lord, Team::Player, Pos::new(0, 0), 20, 5, 5, ItemId::IronSword).lord();
        let e = unit(Class::Brigand, Team::Enemy, Pos::new(5, 5), 20, 5, 5, ItemId::IronAxe);
        let mut b = Battle::new(plains(8, 8), vec![a, e.clone()], 1, true);
        b.objective = Objective::Rout;
        b.reinforcements.push((2, e.clone()));
        b.kill(1);
        assert_eq!(b.outcome(), Outcome::Ongoing, "one reinforcement still to come");
        b.begin_phase(Phase::Enemy); // turn 1: not yet
        assert_eq!(b.units.len(), 2);
        b.begin_phase(Phase::Player);
        let start = b.begin_phase(Phase::Enemy); // turn 2
        assert_eq!(start.spawned, vec![2]);
        assert_eq!(b.outcome(), Outcome::Ongoing);
        b.kill(2);
        assert_eq!(b.outcome(), Outcome::Victory);
    }

    #[test]
    fn blocked_reinforcement_is_delayed() {
        let a = unit(Class::Lord, Team::Player, Pos::new(5, 5), 20, 5, 5, ItemId::IronSword).lord();
        let e = unit(Class::Brigand, Team::Enemy, Pos::new(5, 5), 20, 5, 5, ItemId::IronAxe);
        let mut b = Battle::new(plains(8, 8), vec![a], 1, true);
        b.reinforcements.push((1, e));
        assert!(b.begin_phase(Phase::Enemy).spawned.is_empty());
        assert_eq!(b.reinforcements[0].0, 2);
    }

    #[test]
    fn survive_objective() {
        let a = unit(Class::Lord, Team::Player, Pos::new(0, 0), 20, 5, 5, ItemId::IronSword).lord();
        let e = unit(Class::Brigand, Team::Enemy, Pos::new(5, 5), 20, 5, 5, ItemId::IronAxe);
        let mut b = Battle::new(plains(8, 8), vec![a, e], 1, true);
        b.objective = Objective::Survive(2);
        b.begin_phase(Phase::Enemy);
        b.begin_phase(Phase::Player); // turn 2
        assert_eq!(b.outcome(), Outcome::Ongoing);
        b.begin_phase(Phase::Enemy);
        b.begin_phase(Phase::Player); // turn 3
        assert_eq!(b.outcome(), Outcome::Victory);
    }

    #[test]
    fn seize_needs_lord_on_tile() {
        let lord = unit(Class::Lord, Team::Player, Pos::new(0, 0), 20, 5, 5, ItemId::IronSword).lord();
        let other = unit(Class::Lancer, Team::Player, Pos::new(3, 3), 20, 5, 5, ItemId::IronLance);
        let e = unit(Class::Brigand, Team::Enemy, Pos::new(7, 7), 20, 5, 5, ItemId::IronAxe);
        let mut b = Battle::new(plains(8, 8), vec![lord, other, e], 1, true);
        b.objective = Objective::Seize(Pos::new(3, 3));
        assert!(!b.can_seize(1), "only the lord can seize");
        b.units[1].pos = Pos::new(4, 4);
        b.move_unit(0, Pos::new(3, 3));
        assert!(b.can_seize(0));
        b.seize(0);
        assert_eq!(b.outcome(), Outcome::Victory);
    }

    #[test]
    fn stealing_the_only_weapon_leaves_the_enemy_unarmed() {
        // A thief takes a Fighter's only axe: the Fighter can no longer attack or strike
        // back, and the game carries on.
        let mut thief = unit(Class::Thief, Team::Player, Pos::new(0, 0), 20, 99, 30, ItemId::IronSword);
        thief.stats.skl = 99;
        let foe = unit(Class::Fighter, Team::Enemy, Pos::new(1, 0), 20, 1, 0, ItemId::IronAxe);
        let mut b = Battle::new(plains(6, 6), vec![thief, foe], 1, true);
        let idx = b.steal_options(0, 1)[0];
        let mut got = b.steal(0, 1, idx);
        for _ in 0..50 {
            if got.is_ok() {
                break;
            }
            got = b.steal(0, 1, idx);
        }
        assert_eq!(got, Ok(ItemId::IronAxe));
        assert!(b.units[1].weapon().is_none());
        assert!(b.targets_from(1, Pos::new(1, 0)).is_empty(), "can't attack");
        assert_eq!(b.forecast(0, 1).defender.strikes, 0, "can't strike back");
    }

    #[test]
    fn a_weapon_with_one_use_left_strikes_only_once() {
        let p = Pos::new(0, 0);
        let mut a = Unit::generic("A", Class::Mercenary, Team::Player, 10, &[ItemId::IronSword, ItemId::SteelSword], p);
        a.stats.spd = 30;
        a.items[0].uses = 1;
        let mut d = Unit::generic("D", Class::Fighter, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(1, 0));
        d.stats.hp = 99;
        d.hp = 99;
        let mut b = Battle::new(plains(6, 6), vec![a, d], 1, false);
        assert_eq!(b.forecast(0, 1).attacker.strikes, 1, "no double with 1 use left");
        let r = b.attack(0, 1);
        assert!(r.outcome.strikes_by(Side::Attacker) <= 1);
        assert_eq!(r.broken, vec![(0, "Iron Sword")]);
        // The next weapon is equipped and doubles again.
        assert_eq!(b.units[0].weapon().map(|w| w.name), Some("Steel Sword"));
        assert_eq!(b.forecast(0, 1).attacker.strikes, 2);
    }

    #[test]
    fn attack_applies_damage_death_xp_and_wear() {
        let a = unit(Class::Lord, Team::Player, Pos::new(0, 0), 20, 30, 10, ItemId::IronSword);
        let d = unit(Class::Brigand, Team::Enemy, Pos::new(1, 0), 10, 1, 0, ItemId::IronAxe);
        let mut b = Battle::new(plains(6, 6), vec![a, d], 1, true);
        let r = b.attack(0, 1);
        assert_eq!(r.deaths, vec![1]);
        assert!(!b.units[1].alive);
        assert_eq!(b.unit_at(Pos::new(1, 0)), None);
        assert_eq!(r.xp.expect("player gets xp").gained, 30);
        assert_eq!(b.units[0].items[0].uses, 24, "one strike, one use");
    }

    #[test]
    fn weapons_break_mid_fight() {
        let a = unit(Class::Lord, Team::Player, Pos::new(0, 0), 40, 1, 10, ItemId::IronSword);
        let d = unit(Class::Brigand, Team::Enemy, Pos::new(1, 0), 40, 1, 0, ItemId::IronAxe);
        let mut b = Battle::new(plains(6, 6), vec![a, d], 1, true);
        b.units[0].items[0].uses = 1;
        let r = b.attack(0, 1);
        assert_eq!(r.broken, vec![(0, "Iron Sword")]);
        assert!(b.units[0].items.is_empty());
    }

    #[test]
    fn attack_auto_equips_weapon_for_range() {
        let mut a = unit(Class::Lancer, Team::Player, Pos::new(0, 0), 20, 5, 5, ItemId::IronLance);
        a.give(ItemId::Javelin);
        let d = unit(Class::Archer, Team::Enemy, Pos::new(2, 0), 20, 5, 5, ItemId::ShortBow);
        let mut b = Battle::new(plains(6, 6), vec![a, d], 1, true);
        assert_eq!(b.targets_from(0, Pos::new(0, 0)), vec![1]);
        b.attack(0, 1);
        assert_eq!(b.units[0].items[0].id, ItemId::Javelin);
    }

    #[test]
    fn defending_player_also_gains_xp() {
        let a = unit(Class::Brigand, Team::Enemy, Pos::new(1, 0), 30, 1, 0, ItemId::IronAxe);
        let d = unit(Class::Lord, Team::Player, Pos::new(0, 0), 30, 10, 0, ItemId::IronSword);
        let mut b = Battle::new(plains(6, 6), vec![a, d], 1, true);
        assert_eq!(b.attack(0, 1).xp.map(|x| x.unit), Some(1));
    }

    #[test]
    fn allies_and_foes_in_movement() {
        let mut b = first_battle();
        let reach = b.reach(0);
        assert!(!reach.can_stop(b.units[1].pos));
        assert!(reach.can_stop(b.units[0].pos));
        let foe = b.living(Team::Enemy).next().unwrap();
        let adj = Pos::new(b.units[0].pos.x, b.units[0].pos.y - 1);
        b.units[foe].pos = adj;
        assert_eq!(b.targets_from(0, b.units[0].pos), vec![foe]);
        assert!(!b.reach(0).cost.contains_key(&adj));
    }

    #[test]
    fn healing_uses_staff() {
        let healer = Unit::generic("L", Class::Cleric, Team::Player, 1, &[ItemId::Mend], Pos::new(0, 0));
        let mut hurt = Unit::generic("O", Class::Mage, Team::Player, 1, &[ItemId::Ember], Pos::new(1, 0));
        hurt.hp -= 10;
        let mut b = Battle::new(plains(4, 4), vec![healer, hurt], 1, true);
        assert_eq!(b.heal_targets_from(0, Pos::new(0, 0)), vec![1]);
        assert!(b.targets_from(0, Pos::new(0, 0)).is_empty(), "staff can't attack");
        let r = b.heal(0, 1);
        assert_eq!(r.amount, 10, "heal capped at missing HP");
        assert_eq!(b.units[1].hp, b.units[1].stats.hp);
        assert!(r.xp.is_some());
        assert_eq!(b.units[0].items[0].uses, 14);
    }

    #[test]
    fn items_heal_promote_and_equip() {
        let mut u = Unit::generic("K", Class::Lord, Team::Player, 10, &[ItemId::IronSword, ItemId::Vulnerary, ItemId::MasterSeal, ItemId::SteelSword], Pos::new(0, 0));
        u.hp -= 5;
        let mut b = Battle::new(plains(4, 4), vec![u], 1, true);
        assert!(matches!(b.use_item(0, 1), ItemUse::Healed { amount: 5, .. }));
        assert_eq!(b.units[0].items[1].uses, 2);
        assert_eq!(b.use_item(0, 1), ItemUse::CannotUse, "already at full HP");
        assert!(matches!(b.use_item(0, 2), ItemUse::Promoted(_)));
        assert_eq!(b.units[0].class, Class::Highlord);
        assert_eq!(b.units[0].items.len(), 3, "seal consumed");
        assert_eq!(b.use_item(0, 2), ItemUse::Equipped);
        assert_eq!(b.units[0].weapon().unwrap().name, "Steel Sword");
    }

    #[test]
    fn trading_between_adjacent_allies() {
        let a = Unit::generic("A", Class::Lord, Team::Player, 1, &[ItemId::IronSword, ItemId::Vulnerary], Pos::new(1, 1));
        let full = [ItemId::IronLance; MAX_ITEMS];
        let c = Unit::generic("C", Class::Lancer, Team::Player, 1, &full, Pos::new(1, 2));
        let far = Unit::generic("F", Class::Archer, Team::Player, 1, &[], Pos::new(3, 3));
        let foe = Unit::generic("E", Class::Fighter, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(2, 1));
        let mut b = Battle::new(plains(5, 5), vec![a, c, far, foe], 1, true);
        assert_eq!(b.trade_targets_from(0, Pos::new(1, 1)), vec![1], "only adjacent allies");
        assert!(!b.trade_item(0, 1, 1), "receiver is full");
        assert!(b.trade_item(1, 0, 0));
        assert_eq!(b.units[0].items.len(), 3);
        assert!(b.trade_item(0, 1, 1), "room again after giving");
        assert_eq!(b.units[1].items.last().unwrap().id, ItemId::Vulnerary);
        assert!(!b.trade_item(0, 0, 2), "not adjacent");
        assert!(!b.trade_item(0, 0, 3), "not an ally");
    }

    #[test]
    fn skills_change_the_forecast() {
        use crate::logic::skills::Skill;
        let mk = |name: &str, team, x| Unit::generic(name, Class::Mercenary, team, 5, &[ItemId::IronSword], Pos::new(x, 0));
        let base = Battle::new(plains(8, 3), vec![mk("A", Team::Player, 0), mk("E", Team::Enemy, 1)], 1, true);
        let f0 = base.forecast(0, 1);
        // Own skill
        let mut b = base.clone();
        b.units[0].skill = Some(Skill::SteadyAim);
        assert_eq!(b.forecast(0, 1).attacker.hit, (f0.attacker.hit + 15).min(100));
        b.units[1].skill = Some(Skill::Bulwark);
        assert_eq!(b.forecast(0, 1).attacker.damage, (f0.attacker.damage - 3).max(0));
        // Charisma aura from a nearby ally, but not from far away or from the enemy side
        let mut c = base.clone();
        let mut lord = mk("Kael", Team::Player, 2);
        lord.pos = Pos::new(0, 2);
        c.units.push(lord);
        assert_eq!(c.units[2].skill, Some(Skill::Charisma), "Kael's skill comes from his name");
        assert_eq!(c.forecast(0, 1).attacker.hit, (f0.attacker.hit + 10).min(100));
        c.units[2].pos = Pos::new(7, 2);
        assert_eq!(c.forecast(0, 1).attacker.hit, f0.attacker.hit, "out of range");
        // Mercy heals more
        let mut h = Unit::generic("H", Class::Cleric, Team::Player, 5, &[ItemId::Mend], Pos::new(0, 0));
        let staff = ItemId::Mend.weapon().unwrap();
        let plain = combat::heal_amount(&h, &staff);
        h.skill = Some(Skill::Mercy);
        assert_eq!(combat::heal_amount(&h, &staff), plain + 5);
    }

    #[test]
    fn weapon_ranks_grow_and_gate_silver_weapons() {
        use crate::logic::unit::WeaponKind;
        let mut u = Unit::generic("A", Class::Mercenary, Team::Player, 1, &[ItemId::SilverSword, ItemId::IronSword], Pos::new(0, 0));
        assert_eq!(u.rank(WeaponKind::Sword), 0, "level 1 starts at E");
        assert!(!u.can_use(ItemId::SilverSword), "silver needs rank C");
        assert_eq!(u.weapon().unwrap().name, "Iron Sword", "falls back to a weapon it can use");
        u.gain_wexp(WeaponKind::Sword, 40);
        assert_eq!(u.rank(WeaponKind::Sword), 2);
        assert!(u.can_use(ItemId::SilverSword));
        // Enemies are never blocked.
        let e = Unit::generic("E", Class::Mercenary, Team::Enemy, 1, &[ItemId::SilverSword], Pos::new(1, 0));
        assert!(e.can_use(ItemId::SilverSword));
        // Fighting earns experience.
        let a = Unit::generic("A", Class::Mercenary, Team::Player, 5, &[ItemId::IronSword], Pos::new(0, 0));
        let d = Unit::generic("D", Class::Brigand, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(1, 0));
        let mut b = Battle::new(plains(4, 4), vec![a, d], 3, true);
        b.attack(0, 1);
        assert!(b.units[0].wexp[WeaponKind::Sword as usize] >= 2);
    }

    #[test]
    fn riders_rescue_and_drop_allies() {
        let rider = Unit::generic("R", Class::Cavalier, Team::Player, 5, &[ItemId::IronLance], Pos::new(1, 1));
        let mage = Unit::generic("M", Class::Mage, Team::Player, 5, &[ItemId::Ember], Pos::new(2, 1));
        let knight = Unit::generic("K", Class::Knight, Team::Player, 5, &[ItemId::IronLance], Pos::new(1, 2));
        let foe = Unit::generic("E", Class::Fighter, Team::Enemy, 5, &[ItemId::IronAxe], Pos::new(4, 4));
        let mut b = Battle::new(plains(6, 6), vec![rider, mage, knight, foe], 1, true);
        assert_eq!(b.rescue_targets_from(0, Pos::new(1, 1)), vec![1, 2], "adjacent foot allies");
        assert!(b.rescue_targets_from(1, Pos::new(2, 1)).is_empty(), "a mage can't carry anyone");
        let before = b.forecast_from(0, Pos::new(3, 4), 3).attacker.hit;
        assert!(b.rescue(0, 1));
        assert!(b.units[1].carried && b.unit_at(Pos::new(2, 1)).is_none(), "the passenger leaves the map");
        assert!(b.rescue_targets_from(0, Pos::new(1, 1)).is_empty(), "one passenger at a time");
        let after = b.forecast_from(0, Pos::new(3, 4), 3).attacker.hit;
        assert_eq!(after, (before - 15).max(0), "carrying costs accuracy");
        let tiles = b.drop_tiles_from(0, Pos::new(1, 1));
        assert!(!tiles.contains(&Pos::new(1, 2)), "can't drop onto the knight");
        assert_eq!(b.drop_carried(0, tiles[0]), Some(1));
        assert!(!b.units[1].carried && b.units[1].pos == tiles[0]);
        // A fallen carrier sets the passenger down.
        assert!(b.rescue(0, 2));
        b.kill(0);
        assert!(!b.units[2].carried && b.units[2].pos.manhattan(Pos::new(1, 1)) <= 1);
    }

    #[test]
    fn villages_heal_and_smiths_repair() {
        let mut u = Unit::generic("K", Class::Lord, Team::Player, 1, &[ItemId::IronSword], Pos::new(1, 1));
        u.items[0].uses = 3;
        u.hp = 5;
        let mut b = Battle::new(plains(4, 4), vec![u], 1, true);
        b.villages.push(Village { pos: Pos::new(1, 1), reward: Reward::Repair, visited: false });
        assert_eq!(b.visit(0), Some(Reward::Repair));
        assert_eq!(b.units[0].items[0].uses, ItemId::IronSword.info().uses);
        assert_eq!(b.units[0].hp, (5 + VILLAGE_HEAL).min(b.units[0].stats.hp));
    }

    #[test]
    fn kills_are_recorded() {
        let mut b = Battle::new(plains(4, 1), vec![], 1, true);
        let hero = unit(Class::Mercenary, Team::Player, Pos::new(0, 0), 30, 30, 20, ItemId::IronSword);
        let foe = unit(Class::Fighter, Team::Enemy, Pos::new(1, 0), 1, 1, 1, ItemId::IronAxe);
        b.units = vec![hero, foe];
        for _ in 0..50 {
            if !b.units[1].alive {
                break;
            }
            b.units[0].done = false;
            b.attack(0, 1);
        }
        assert!(!b.units[1].alive);
        assert_eq!(b.units[0].record.kills, 1);
    }

    #[test]
    fn villages_reward_once() {
        let u = Unit::generic("K", Class::Lord, Team::Player, 1, &[ItemId::IronSword], Pos::new(1, 1));
        let mut b = Battle::new(plains(4, 4), vec![u], 1, true);
        b.villages.push(Village { pos: Pos::new(1, 1), reward: Reward::Item(ItemId::Elixir), visited: false });
        b.villages.push(Village { pos: Pos::new(2, 2), reward: Reward::Gold(500), visited: false });
        assert!(b.can_visit(0));
        assert_eq!(b.visit(0), Some(Reward::Item(ItemId::Elixir)));
        assert!(!b.can_visit(0));
        assert_eq!(b.units[0].items.len(), 2);
        b.move_unit(0, Pos::new(2, 2));
        b.visit(0);
        assert_eq!(b.gold, 500);
    }

    #[test]
    fn lord_recruits_adjacent_talker() {
        let lord = Unit::generic("K", Class::Lord, Team::Player, 1, &[ItemId::IronSword], Pos::new(0, 0)).lord();
        let other = Unit::generic("B", Class::Lancer, Team::Player, 1, &[ItemId::IronLance], Pos::new(2, 1));
        let merc = Unit::generic("D", Class::Mercenary, Team::Enemy, 3, &[ItemId::IronSword], Pos::new(1, 0)).talkable();
        let mut b = Battle::new(plains(4, 4), vec![lord, other, merc], 1, true);
        assert_eq!(b.talk_targets_from(0, Pos::new(0, 0)), vec![2]);
        assert!(b.talk_targets_from(1, Pos::new(1, 1)).is_empty(), "only the lord talks");
        b.recruit(2);
        assert_eq!(b.units[2].team, Team::Player);
        assert!(b.talk_targets_from(0, Pos::new(0, 0)).is_empty());
    }

    #[test]
    fn supports_grow_and_help() {
        let a = Unit::generic("Kael", Class::Lord, Team::Player, 1, &[ItemId::IronSword], Pos::new(0, 0)).lord();
        let b = Unit::generic("Brenna", Class::Lancer, Team::Player, 1, &[ItemId::IronLance], Pos::new(1, 0));
        let e = Unit::generic("Foe", Class::Brigand, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(0, 1));
        let mut bt = Battle::new(plains(8, 8), vec![a, b, e], 1, true);
        bt.supports.push(SupportState::new("Kael", "Brenna"));
        let before = bt.forecast(0, 2).attacker.hit;
        bt.begin_phase(Phase::Enemy);
        assert_eq!(bt.supports[0].points, 1, "adjacent at end of player phase");
        bt.supports[0].level = 2;
        assert_eq!(bt.support_bonus(0, Pos::new(0, 0)).hit, 10);
        assert_eq!(bt.active_partners(0, Pos::new(0, 0)), vec![("Brenna".to_string(), 2)]);
        let after = bt.forecast(0, 2).attacker.hit;
        assert_eq!(after, (before + 10).min(100));
        // Partner far away: no bonus.
        bt.units[1].pos = Pos::new(7, 7);
        assert_eq!(bt.support_bonus(0, Pos::new(0, 0)), Bonus::default());
    }

    #[test]
    fn stealing_is_easier_from_wounded_and_weaker_foes() {
        let map = Map::from_rows(&["...."]);
        let mut thief = Unit::generic("Pip", Class::Thief, Team::Player, 8, &[ItemId::IronSword], Pos::new(0, 0));
        thief.stats.skl = 10;
        thief.stats.spd = 12;
        let mut foe = Unit::generic("F", Class::Fighter, Team::Enemy, 5, &[ItemId::IronAxe, ItemId::Vulnerary], Pos::new(1, 0));
        foe.stats.spd = 8;
        foe.stats.hp = 30;
        foe.hp = 30;
        let mut b = Battle::new(map, vec![thief, foe], 1, true);
        // 40 + 10 + 4*4 = 66, +9 for three levels up.
        assert_eq!(b.steal_bonus(0, 1), (0, 9));
        assert_eq!(b.steal_chance(0, 1, 1), 75);
        assert_eq!(b.steal_chance(0, 1, 0), 37, "weapon in hand: half");
        b.units[1].hp = 15;
        assert_eq!(b.steal_bonus(0, 1), (25, 9), "half HP: +25");
        assert_eq!(b.steal_chance(0, 1, 1), 95, "capped");
        assert_eq!(b.steal_chance(0, 1, 0), 50);
        b.units[1].hp = 6;
        assert_eq!(b.steal_bonus(0, 1).0, 40, "20% HP: +40");
        assert_eq!(b.steal_chance(0, 1, 0), 57);
        // Bosses: the bonuses count, then everything is halved.
        b.units[1].hp = 15;
        b.units[1].is_boss = true;
        assert_eq!(b.steal_chance(0, 1, 1), 50);
        assert_eq!(b.steal_chance(0, 1, 0), 25);
        // A stronger target gives no level bonus and no penalty; a big gap caps at +30.
        b.units[1].is_boss = false;
        b.units[1].level = 12;
        assert_eq!(b.steal_bonus(0, 1).1, 0);
        b.units[1].level = 1;
        b.units[0].level = 20;
        assert_eq!(b.steal_bonus(0, 1).1, 30);
    }

    #[test]
    fn thieves_open_chests_doors_and_steal() {
        let rows = ["....", ".CD.", "...."];
        let map = Map::from_rows(&rows);
        let mut thief = Unit::generic("Pip", Class::Thief, Team::Player, 1, &[ItemId::IronSword], Pos::new(1, 1));
        thief.stats.spd = 15;
        let mut lancer = Unit::generic("B", Class::Lancer, Team::Player, 1, &[ItemId::IronLance], Pos::new(0, 0));
        lancer.stats.spd = 1;
        let mut foe = Unit::generic("F", Class::Brigand, Team::Enemy, 1, &[ItemId::IronAxe, ItemId::Vulnerary], Pos::new(1, 2));
        foe.stats.spd = 2;
        let mut b = Battle::new(map, vec![thief, lancer, foe], 1, true);
        b.chests.push(Chest { pos: Pos::new(1, 1), reward: Reward::Item(ItemId::Elixir), opened: false });
        assert!(b.can_open_chest(0));
        assert_eq!(b.open_chest(0), Some(Reward::Item(ItemId::Elixir)));
        assert!(!b.can_open_chest(0), "already open");
        assert_eq!(b.door_targets_from(0, Pos::new(1, 1)), vec![Pos::new(2, 1)]);
        assert!(b.door_targets_from(1, Pos::new(1, 0)).is_empty(), "no key, not a thief");
        assert!(b.unlock(0, Pos::new(2, 1)));
        assert_eq!(b.map.at(Pos::new(2, 1)), Terrain::Floor);
        assert_eq!(b.steal_targets_from(0, Pos::new(1, 1)), vec![2]);
        assert_eq!(b.steal_options(0, 2), vec![1, 0], "spare item first, then the weapon in hand");
        assert_eq!(b.steal_chance(0, 2, 1), 95, "fast, skilled thief: capped");
        assert_eq!(b.steal_chance(0, 2, 0), 49, "the weapon in hand: half the chance");
        assert_eq!(b.steal(0, 2, 1), Ok(ItemId::Vulnerary));
        assert_eq!(b.units[2].items.len(), 1);
        assert_eq!(b.steal_options(0, 2), vec![0], "only the weapon is left");
        assert_eq!((b.stats.chests, b.stats.steals), (1, 1));
    }

    #[test]
    fn keys_let_anyone_open() {
        let map = Map::from_rows(&["CD."]);
        let u = Unit::generic("K", Class::Lord, Team::Player, 1, &[ItemId::IronSword, ItemId::ChestKey, ItemId::DoorKey], Pos::new(0, 0));
        let mut b = Battle::new(map, vec![u], 1, true);
        b.chests.push(Chest { pos: Pos::new(0, 0), reward: Reward::Gold(500), opened: false });
        assert!(b.open_chest(0).is_some());
        assert_eq!(b.gold, 500);
        assert!(b.unlock(0, Pos::new(1, 0)));
        assert_eq!(b.units[0].items.len(), 1, "both keys used up");
    }

    #[test]
    fn fog_hides_distant_enemies() {
        let a = Unit::generic("K", Class::Lord, Team::Player, 1, &[ItemId::IronSword], Pos::new(0, 0)).lord();
        let near = Unit::generic("N", Class::Brigand, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(2, 0));
        let far = Unit::generic("F", Class::Brigand, Team::Enemy, 1, &[ItemId::IronAxe], Pos::new(9, 9));
        let mut b = Battle::new(plains(10, 10), vec![a, near, far], 1, true);
        assert!(b.unit_visible(2), "no fog: everything visible");
        b.fog = true;
        assert!(b.unit_visible(1));
        assert!(!b.unit_visible(2));
    }

    #[test]
    fn mounted_and_flying_movement() {
        let map = Map::from_rows(&["..M~..", "..F~.."]);
        let cav = Unit::generic("C", Class::Cavalier, Team::Player, 1, &[ItemId::IronLance], Pos::new(0, 0));
        let peg = Unit::generic("P", Class::PegasusKnight, Team::Player, 1, &[ItemId::IronLance], Pos::new(0, 1));
        let b = Battle::new(map, vec![cav, peg], 1, true);
        let rc = b.reach(0);
        assert!(!rc.cost.contains_key(&Pos::new(2, 0)), "horses can't climb");
        assert!(!rc.cost.contains_key(&Pos::new(3, 0)), "or swim");
        let rp = b.reach(1);
        assert!(rp.cost.contains_key(&Pos::new(3, 0)) && rp.cost.contains_key(&Pos::new(5, 1)), "fliers cross anything");
        assert_eq!(rp.cost[&Pos::new(2, 0)], 3, "every tile costs 1 for fliers");
    }

    #[test]
    fn forts_heal_at_phase_start() {
        let mut map = plains(4, 4);
        map = {
            let mut rows: Vec<String> = (0..4).map(|_| "....".to_string()).collect();
            rows[1] = ".T..".into();
            let r: Vec<&str> = rows.iter().map(|s| s.as_str()).collect();
            let _ = map;
            Map::from_rows(&r)
        };
        let mut u = Unit::generic("K", Class::Lord, Team::Player, 1, &[ItemId::IronSword], Pos::new(1, 1));
        u.hp = 5;
        u.done = true;
        let mut b = Battle::new(map, vec![u], 1, true);
        assert!(b.begin_phase(Phase::Enemy).heals.is_empty(), "only the phase owner heals");
        let s = b.begin_phase(Phase::Player);
        assert_eq!(s.heals, vec![TerrainHeal { unit: 0, amount: 4, hp_after: 9 }]);
        assert!(!b.units[0].done);
        assert_eq!(b.turn, 2);
    }
}
