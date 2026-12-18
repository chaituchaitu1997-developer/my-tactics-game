//! Simple enemy AI: attack the best target reachable this turn, otherwise
//! advance toward the nearest player unit. Stationary units (the boss) only
//! attack what is already in range.

use super::battle::Battle;
use super::combat::Forecast;
use super::pathfinding::distance_field;
use super::unit::AiMode;
use super::Pos;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiAction {
    Attack { dest: Pos, target: usize },
    Move { dest: Pos },
    /// Drink a healing item (bag index) where it stands.
    Heal { item: usize },
    Wait,
}

/// Bag index of a healing item `id` would drink: below 40% HP, with no kill on offer.
pub(crate) fn heal_choice(b: &Battle, id: usize) -> Option<usize> {
    let u = &b.units[id];
    if u.hp * 100 >= u.stats.hp * 40 {
        return None;
    }
    // Prefer the Vulnerary; save an Elixir for when it is really needed.
    let heal_of = |i: usize| match u.items[i].id {
        crate::logic::items::ItemId::Vulnerary => Some(1),
        crate::logic::items::ItemId::Elixir => Some(2),
        _ => None,
    };
    (0..u.items.len()).filter_map(|i| heal_of(i).map(|r| (r, i))).min().map(|(_, i)| i)
}

/// Heuristic value of an attack (higher is better).
pub fn score_attack(f: &Forecast, target_is_lord: bool, dest_avoid: i32) -> f32 {
    let a = &f.attacker;
    let d = &f.defender;
    let p = a.hit as f32 / 100.0;
    let expected = (a.damage * a.strikes).min(d.hp) as f32 * p;
    let kill = if a.damage >= d.hp {
        1.0 - (1.0 - p).powi(a.strikes)
    } else if a.strikes == 2 && a.damage * 2 >= d.hp {
        p * p
    } else {
        0.0
    };
    let taken = (d.damage * d.strikes) as f32 * d.hit as f32 / 100.0;
    expected + kill * 30.0 - taken * 0.5 + dest_avoid as f32 / 10.0 + if target_is_lord { 4.0 } else { 0.0 }
}

pub fn decide(b: &Battle, id: usize) -> AiAction {
    let u = &b.units[id];
    let reach = b.reach(id);

    let mut best: Option<(f32, Pos, usize)> = None;
    for &dest in &reach.stoppable {
        for target in b.targets_from(id, dest) {
            let f = b.forecast_best(id, dest, target);
            if f.attacker.damage == 0 {
                continue;
            }
            let score = score_attack(&f, b.units[target].is_lord, b.map.at(dest).avoid())
                - reach.cost[&dest] as f32 * 0.01;
            #[allow(clippy::unnecessary_map_or)]
            if best.as_ref().map_or(true, |b| score > b.0) {
                best = Some((score, dest, target));
            }
        }
    }
    // Badly hurt and carrying a potion: drink it, unless a kill is on offer.
    if let Some(item) = heal_choice(b, id) {
        let can_kill = best.as_ref().is_some_and(|(_, dest, target)| {
            let f = b.forecast_best(id, *dest, *target);
            f.attacker.damage >= f.defender.hp && f.attacker.hit >= 70
        });
        if !can_kill {
            return AiAction::Heal { item };
        }
    }
    if let Some((_, dest, target)) = best {
        return AiAction::Attack { dest, target };
    }
    // Disarmed (its weapon was stolen or broke) - a fighting class with nothing to fight
    // with: flee from the player's army instead of walking up to it. Bosses hold their
    // ground (they guard thrones and goals); staff-only healers behave as before.
    let fighter = u.class.info().kinds.iter().any(|k| *k != crate::logic::unit::WeaponKind::Staff);
    if fighter && u.team != crate::logic::unit::Team::Player && u.weapon().is_none() && !u.is_boss && u.mov() > 0 {
        let foes: Vec<Pos> = b.units.iter().filter(|f| f.alive && !f.carried && f.team.is_foe(u.team)).map(|f| f.pos).collect();
        if foes.is_empty() {
            return AiAction::Wait;
        }
        let field = distance_field(&b.map, &foes, u.class.move_type());
        let far = |p: &Pos| *field.get(p).unwrap_or(&0);
        let dest = reach
            .stoppable
            .iter()
            .copied()
            .max_by_key(|p| (far(p), b.map.at(*p).avoid(), std::cmp::Reverse(reach.cost[p]), std::cmp::Reverse(*p)));
        return match dest {
            Some(d) if d != u.pos && far(&d) > far(&u.pos) => AiAction::Move { dest: d },
            _ => AiAction::Wait,
        };
    }
    if u.mov() == 0 || u.ai != AiMode::Aggressive {
        return AiAction::Wait;
    }

    let foes: Vec<Pos> = b.units.iter().filter(|f| f.alive && !f.carried && f.team.is_foe(u.team)).map(|f| f.pos).collect();
    if foes.is_empty() {
        return AiAction::Wait;
    }
    let field = distance_field(&b.map, &foes, u.class.move_type());
    let here = *field.get(&u.pos).unwrap_or(&i32::MAX);
    let dest = reach
        .stoppable
        .iter()
        .copied()
        .min_by_key(|p| (*field.get(p).unwrap_or(&i32::MAX), reach.cost[p], *p));
    match dest {
        Some(d) if d != u.pos && *field.get(&d).unwrap_or(&i32::MAX) < here => AiAction::Move { dest: d },
        _ => AiAction::Wait,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::map::Map;
    use crate::logic::terrain::Terrain;
    use crate::logic::items::ItemId;
    use crate::logic::unit::{Class, Stats, Team, Unit};

    fn u(team: Team, class: Class, pos: Pos, hp: i32, w: ItemId) -> Unit {
        Unit::new("U", class, team, 1, Stats::new(hp, 6, 5, 5, 0, 2, 0), Stats::default(), &[w], pos)
    }

    #[test]
    fn a_disarmed_enemy_runs_away() {
        let mut units = vec![
            u(Team::Player, Class::Lancer, Pos::new(2, 0), 20, ItemId::IronLance),
            u(Team::Enemy, Class::Fighter, Pos::new(5, 0), 20, ItemId::IronAxe),
        ];
        units[1].items.clear();
        let b = Battle::new(Map::filled(16, 3, Terrain::Plains), units, 1, true);
        match decide(&b, 1) {
            AiAction::Move { dest } => assert!(dest.manhattan(Pos::new(2, 0)) > 3, "moves away, to {dest:?}"),
            other => panic!("expected a retreat, got {other:?}"),
        }
    }

    #[test]
    fn attacks_target_in_reach() {
        let units = vec![
            u(Team::Player, Class::Lancer, Pos::new(0, 0), 20, ItemId::IronLance),
            u(Team::Enemy, Class::Brigand, Pos::new(4, 0), 20, ItemId::IronAxe),
        ];
        let b = Battle::new(Map::filled(10, 10, Terrain::Plains), units, 1, true);
        match decide(&b, 1) {
            AiAction::Attack { dest, target } => {
                assert_eq!(target, 0);
                assert_eq!(dest.manhattan(Pos::new(0, 0)), 1);
            }
            other => panic!("expected attack, got {other:?}"),
        }
    }

    #[test]
    fn prefers_kill_and_weak_target() {
        let units = vec![
            u(Team::Player, Class::Lancer, Pos::new(0, 0), 30, ItemId::IronLance),
            u(Team::Player, Class::Cleric, Pos::new(0, 4), 5, ItemId::Mend),
            u(Team::Enemy, Class::Brigand, Pos::new(3, 2), 20, ItemId::IronAxe),
        ];
        let b = Battle::new(Map::filled(10, 10, Terrain::Plains), units, 1, true);
        assert!(matches!(decide(&b, 2), AiAction::Attack { target: 1, .. }));
    }

    #[test]
    fn advances_when_nothing_in_reach() {
        let units = vec![
            u(Team::Player, Class::Lord, Pos::new(0, 0), 20, ItemId::IronSword),
            u(Team::Enemy, Class::Soldier, Pos::new(14, 0), 20, ItemId::IronLance),
        ];
        let b = Battle::new(Map::filled(16, 3, Terrain::Plains), units, 1, true);
        match decide(&b, 1) {
            AiAction::Move { dest } => assert_eq!(dest, Pos::new(9, 0)),
            other => panic!("expected move, got {other:?}"),
        }
    }

    #[test]
    fn advances_around_water_via_bridge() {
        let map = Map::from_rows(&[
            ".....~......",
            ".....~......",
            ".....=......",
        ]);
        let units = vec![
            u(Team::Player, Class::Lord, Pos::new(0, 0), 20, ItemId::IronSword),
            u(Team::Enemy, Class::Mercenary, Pos::new(9, 0), 20, ItemId::IronSword),
        ];
        let b = Battle::new(map.clone(), units, 1, true);
        let AiAction::Move { dest } = decide(&b, 1) else { panic!("should move") };
        let field = distance_field(&map, &[Pos::new(0, 0)], Class::Mercenary.move_type());
        assert!(field[&dest] < field[&Pos::new(9, 0)]);
        assert!(dest.y > 0, "heads toward the bridge row");
    }

    #[test]
    fn guards_hold_position() {
        let units = vec![
            u(Team::Player, Class::Lord, Pos::new(0, 0), 20, ItemId::IronSword),
            u(Team::Enemy, Class::Mercenary, Pos::new(9, 0), 20, ItemId::IronSword).with_ai(AiMode::Guard),
        ];
        let mut b = Battle::new(Map::filled(12, 3, Terrain::Plains), units, 1, true);
        assert_eq!(decide(&b, 1), AiAction::Wait);
        b.units[0].pos = Pos::new(5, 0);
        assert!(matches!(decide(&b, 1), AiAction::Attack { target: 0, .. }));
    }

    #[test]
    fn stationary_boss_waits_unless_target_in_range() {
        let mut boss = u(Team::Enemy, Class::Warlord, Pos::new(5, 5), 30, ItemId::Cleaver).boss();
        boss.stats.pow = 10;
        let units = vec![u(Team::Player, Class::Lord, Pos::new(0, 0), 20, ItemId::IronSword), boss];
        let mut b = Battle::new(Map::filled(10, 10, Terrain::Plains), units, 1, true);
        assert_eq!(decide(&b, 1), AiAction::Wait);
        b.units[0].pos = Pos::new(5, 6);
        assert_eq!(decide(&b, 1), AiAction::Attack { dest: Pos::new(5, 5), target: 0 });
    }
}

#[cfg(test)]
mod ally_tests {
    use super::*;
    use crate::logic::battle::Battle;
    use crate::logic::items::ItemId;
    use crate::logic::map::Map;
    use crate::logic::terrain::Terrain;
    use crate::logic::unit::{Class, Team, Unit};
    use crate::logic::Pos;

    #[test]
    fn allies_fight_enemies_and_enemies_fight_allies() {
        let lord = Unit::generic("L", Class::Lord, Team::Player, 5, &[ItemId::IronSword], Pos::new(0, 0)).lord();
        let ally = Unit::generic("A", Class::Fighter, Team::Ally, 5, &[ItemId::IronAxe], Pos::new(5, 5));
        let foe = Unit::generic("E", Class::Soldier, Team::Enemy, 5, &[ItemId::IronLance], Pos::new(6, 5));
        let b = Battle::new(Map::filled(10, 10, Terrain::Plains), vec![lord, ally, foe], 1, false);
        assert!(Team::Ally.is_foe(Team::Enemy) && !Team::Ally.is_foe(Team::Player));
        assert!(matches!(decide(&b, 1), AiAction::Attack { target: 2, .. }), "ally attacks the adjacent enemy");
        assert!(matches!(decide(&b, 2), AiAction::Attack { target: 1, .. }), "enemy attacks the adjacent ally");
    }
}
