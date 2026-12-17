//! Async PvP (#283): the checks a team snapshot must pass, the fighters the
//! Hub builds from it, and the rating.
//!
//! The Hub never fights with the numbers an instance sends. It recomputes
//! every creature from the catalog and refuses a snapshot whose numbers
//! differ, because the difference can only come from a changed database.

use std::collections::HashSet;

use crate::protocol::battle::{Fighter, Outcome, TEAM_SIZE};
use crate::protocol::hub::SnapshotCreature;
use crate::protocol::quest::Stats;
use crate::quests::{CATALOG, LEVEL_CAP, STAT_BONUS_CAP, experience_to_next};

/// The most experience a person's whole collection can gain in a day:
/// three daily quests (at most 40 each), a share of the weekly quests, a
/// duplicate from each chest of the day (at most 80 each) and the food and
/// potions those chests may hold, with room to spare.
pub const EXPERIENCE_PER_DAY: u64 = 600;

const DAY_MS: u64 = 24 * 3600 * 1000;

/// The experience a creature took to reach `level`.
pub fn experience_for(level: u32) -> u64 {
    (1..level.clamp(1, LEVEL_CAP))
        .filter_map(experience_to_next)
        .map(u64::from)
        .sum()
}

/// Why a snapshot is refused. The text is noted against the instance.
pub fn check_team(
    team: &[SnapshotCreature],
    collection_experience: u64,
) -> Result<(), &'static str> {
    if team.is_empty() || team.len() > TEAM_SIZE {
        return Err("team size");
    }
    let mut seen = HashSet::new();
    for creature in team {
        if !seen.insert(creature.species.as_str()) {
            return Err("species twice");
        }
        let def = CATALOG
            .creature(&creature.species)
            .ok_or("unknown species")?;
        if !(1..=LEVEL_CAP).contains(&creature.level) {
            return Err("level out of range");
        }
        let b = creature.bonus;
        if [b.health, b.attack, b.defense, b.speed]
            .iter()
            .any(|v| *v > STAT_BONUS_CAP)
        {
            return Err("stat bonus above the cap");
        }
        if creature.stats != add(def.stats_at(creature.level), b) {
            return Err("stats do not match the level");
        }
        if experience_for(creature.level) > collection_experience {
            return Err("level above the collection's experience");
        }
    }
    Ok(())
}

/// Whether the collection's experience could have grown from `before`, saved
/// at `before_ms`, to `now` by `now_ms`. Shrinking is fine (a creature traded
/// away); growing gets a day's worth plus a day of room for time zones.
pub fn check_growth(
    before: u64,
    before_ms: u64,
    now: u64,
    now_ms: u64,
) -> Result<(), &'static str> {
    let elapsed = now_ms.saturating_sub(before_ms);
    let allowed = before + EXPERIENCE_PER_DAY * (elapsed + DAY_MS) / DAY_MS;
    if now <= allowed {
        Ok(())
    } else {
        Err("experience grew too fast")
    }
}

fn add(a: Stats, b: Stats) -> Stats {
    Stats {
        health: a.health + b.health,
        attack: a.attack + b.attack,
        defense: a.defense + b.defense,
        speed: a.speed + b.speed,
    }
}

/// The fighters of a checked team, from the Hub's own catalog.
pub fn fighters(team: &[SnapshotCreature]) -> Vec<Fighter> {
    team.iter()
        .filter_map(|c| {
            let def = CATALOG.creature(&c.species)?;
            let stats = add(def.stats_at(c.level), c.bonus);
            Some(Fighter::new(def.key, def.element, c.level, stats, false))
        })
        .collect()
}

/// How much each rating changes after a duel of `a` against `b`: Elo with a
/// K of 32, rounded so that what one gains the other loses.
pub fn rating_change(a: i32, b: i32, outcome: Outcome) -> i32 {
    let score = match outcome {
        Outcome::Won => 1.0,
        Outcome::Lost | Outcome::Fled => 0.0,
        Outcome::Draw => 0.5,
    };
    let expected = 1.0 / (1.0 + 10_f64.powf(f64::from(b - a) / 400.0));
    (32.0 * (score - expected)).round() as i32
}

/// The outcome seen from the other side.
pub fn flip(outcome: Outcome) -> Outcome {
    match outcome {
        Outcome::Won => Outcome::Lost,
        Outcome::Lost | Outcome::Fled => Outcome::Won,
        Outcome::Draw => Outcome::Draw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn creature(species: &str, level: u32, bonus: Stats) -> SnapshotCreature {
        let def = CATALOG.creature(species).unwrap();
        SnapshotCreature {
            species: species.to_owned(),
            level,
            bonus,
            stats: add(def.stats_at(level), bonus),
        }
    }

    fn any_species() -> Vec<&'static str> {
        CATALOG.creatures.iter().map(|c| c.key).take(4).collect()
    }

    #[test]
    fn honest_teams_pass() {
        let s = any_species();
        let team = vec![
            creature(s[0], 5, Stats::default()),
            creature(
                s[1],
                1,
                Stats {
                    attack: 3,
                    ..Stats::default()
                },
            ),
        ];
        assert_eq!(check_team(&team, experience_for(5)), Ok(()));
    }

    #[test]
    fn made_up_teams_fail() {
        let s = any_species();
        let mut strong = creature(s[0], 5, Stats::default());
        strong.stats.attack += 1;
        assert!(check_team(&[strong], 10_000).is_err());
        let capped = creature(
            s[0],
            5,
            Stats {
                speed: STAT_BONUS_CAP + 1,
                ..Stats::default()
            },
        );
        assert!(check_team(&[capped], 10_000).is_err());
        assert!(check_team(&[creature(s[0], 10, Stats::default())], 50).is_err());
        let twice = vec![
            creature(s[0], 1, Stats::default()),
            creature(s[0], 1, Stats::default()),
        ];
        assert!(check_team(&twice, 0).is_err());
        assert!(check_team(&[], 0).is_err());
        let four: Vec<_> = s.iter().map(|k| creature(k, 1, Stats::default())).collect();
        assert!(check_team(&four, 0).is_err());
        let mut unknown = creature(s[0], 1, Stats::default());
        unknown.species = "dragon_of_lies".into();
        assert!(check_team(&[unknown], 0).is_err());
    }

    #[test]
    fn experience_grows_at_most_a_day_at_a_time() {
        assert_eq!(experience_for(1), 0);
        assert_eq!(experience_for(2), 20);
        assert_eq!(experience_for(LEVEL_CAP), 2610);
        assert!(check_growth(100, 0, 100 + EXPERIENCE_PER_DAY, 0).is_ok());
        assert!(check_growth(100, 0, 101 + EXPERIENCE_PER_DAY, 0).is_err());
        assert!(check_growth(100, 0, 100 + 3 * EXPERIENCE_PER_DAY, 2 * DAY_MS).is_ok());
        assert!(check_growth(500, 0, 10, 0).is_ok());
    }

    #[test]
    fn ratings_move_by_elo() {
        assert_eq!(rating_change(1000, 1000, Outcome::Won), 16);
        assert_eq!(rating_change(1000, 1000, Outcome::Lost), -16);
        assert_eq!(rating_change(1000, 1000, Outcome::Draw), 0);
        assert!(rating_change(1400, 1000, Outcome::Won) < 4);
        assert!(rating_change(1000, 1400, Outcome::Won) > 28);
        assert_eq!(flip(Outcome::Won), Outcome::Lost);
    }
}
