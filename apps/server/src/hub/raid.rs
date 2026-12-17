//! Global events and the ghost raid (#286): the checks of what the Hub admin
//! sets, and a hit on the raid boss.

use crate::battle;
use crate::protocol::battle::{BattleEvent, Fighter};
use crate::protocol::hub::{
    MAX_EVENT_GOAL, MAX_EVENT_TITLE_CHARS, MAX_EVENT_WEEKS, MAX_RAID_DAYS, MAX_RAID_HEALTH,
    NewEvent, NewRaid, Reward, RewardKind,
};
use crate::quests::{CATALOG, LEVEL_CAP};

/// Whether a reward names a chest or a piece that exists.
pub fn valid_reward(reward: &Reward) -> bool {
    match reward.kind {
        RewardKind::Chest => CATALOG.chest(&reward.key).is_some(),
        RewardKind::Piece => crate::house::piece_def(&reward.key).is_some(),
    }
}

fn title_ok(title: &str) -> bool {
    let title = title.trim();
    !title.is_empty()
        && title.chars().count() <= MAX_EVENT_TITLE_CHARS
        && !title.chars().any(char::is_control)
}

fn date(day: &str) -> Option<jiff::civil::Date> {
    day.parse().ok()
}

/// The last day (a Sunday) of an event, or why it is refused. `today` is
/// `YYYY-MM-DD`; an event may not start in the past.
pub fn check_event(event: &NewEvent, today: &str) -> Result<String, &'static str> {
    if !title_ok(&event.title) {
        return Err("title");
    }
    if !(1..=MAX_EVENT_GOAL).contains(&event.goal) {
        return Err("goal");
    }
    if !(1..=MAX_EVENT_WEEKS).contains(&event.weeks) {
        return Err("weeks");
    }
    if !valid_reward(&event.reward) {
        return Err("reward");
    }
    let start = date(&event.starts_on).ok_or("start")?;
    if start.weekday() != jiff::civil::Weekday::Monday {
        return Err("start is not a Monday");
    }
    // The current week may be chosen, so an event can start now.
    let monday = crate::quests::week_of(today)
        .map(|(monday, _)| monday)
        .ok_or("today")?;
    if event.starts_on.as_str() < monday.as_str() {
        return Err("start in the past");
    }
    let days = i64::from(event.weeks) * 7 - 1;
    start
        .checked_add(jiff::Span::new().days(days))
        .map(|d| d.to_string())
        .map_err(|_| "start")
}

/// Why a raid that starts `today` is refused.
pub fn check_raid(raid: &NewRaid, today: &str) -> Result<(), &'static str> {
    if !title_ok(&raid.title) {
        return Err("title");
    }
    if CATALOG.creature(&raid.species).is_none() {
        return Err("species");
    }
    if !(1..=LEVEL_CAP).contains(&raid.level) {
        return Err("level");
    }
    if !(1..=MAX_RAID_HEALTH).contains(&raid.health) {
        return Err("health");
    }
    if !valid_reward(&raid.reward) {
        return Err("reward");
    }
    let start = date(today).ok_or("today")?;
    let end = date(&raid.ends_on).ok_or("end")?;
    let days = start.until(end).map_err(|_| "end")?.get_days();
    if days < 0 || i64::from(days) >= i64::from(MAX_RAID_DAYS) {
        return Err("end");
    }
    Ok(())
}

/// The boss of a raid, from the Hub's own catalog.
pub fn boss(species: &str, level: u32) -> Option<Fighter> {
    let def = CATALOG.creature(species)?;
    Some(Fighter::new(
        def.key,
        def.element,
        level,
        def.stats_at(level),
        true,
    ))
}

/// A hit: the team fights the boss once, and the damage is the health the
/// boss lost in that fight.
pub fn hit(team: Vec<Fighter>, boss: Fighter, seed: u64) -> (u64, Vec<BattleEvent>) {
    let (state, events) = battle::simulate(team, vec![boss], seed);
    let damage = state.sides[1]
        .fighters
        .first()
        .map_or(0, |b| b.max_health.saturating_sub(b.health));
    (u64::from(damage), events)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reward() -> Reward {
        Reward {
            kind: RewardKind::Chest,
            key: "wooden".into(),
        }
    }

    fn event() -> NewEvent {
        NewEvent {
            title: "Spring cleaning".into(),
            metric: crate::protocol::hub::EventMetric::TasksDone,
            goal: 1000,
            starts_on: "2027-01-04".into(),
            weeks: 2,
            reward: reward(),
        }
    }

    #[test]
    fn an_event_ends_on_the_sunday_of_its_last_week() {
        assert_eq!(check_event(&event(), "2027-01-01").unwrap(), "2027-01-17");
        // This week's Monday is fine even on a Wednesday.
        assert!(check_event(&event(), "2027-01-06").is_ok());
        assert_eq!(
            check_event(&event(), "2027-01-11"),
            Err("start in the past")
        );
        let tuesday = NewEvent {
            starts_on: "2027-01-05".into(),
            ..event()
        };
        assert!(check_event(&tuesday, "2027-01-01").is_err());
        for bad in [
            NewEvent {
                weeks: 0,
                ..event()
            },
            NewEvent { goal: 0, ..event() },
            NewEvent {
                title: " ".into(),
                ..event()
            },
            NewEvent {
                reward: Reward {
                    kind: RewardKind::Piece,
                    key: "nothing".into(),
                },
                ..event()
            },
        ] {
            assert!(check_event(&bad, "2027-01-01").is_err());
        }
    }

    #[test]
    fn a_raid_needs_a_known_boss_and_a_near_end() {
        let species = CATALOG.creatures[0].key.to_owned();
        let raid = NewRaid {
            title: "The ghost".into(),
            species,
            level: 20,
            health: 50_000,
            ends_on: "2027-01-10".into(),
            reward: reward(),
        };
        assert!(check_raid(&raid, "2027-01-03").is_ok());
        assert!(
            check_raid(
                &NewRaid {
                    ends_on: "2027-01-02".into(),
                    ..raid.clone()
                },
                "2027-01-03"
            )
            .is_err()
        );
        assert!(
            check_raid(
                &NewRaid {
                    ends_on: "2027-03-01".into(),
                    ..raid.clone()
                },
                "2027-01-03"
            )
            .is_err()
        );
        assert!(
            check_raid(
                &NewRaid {
                    species: "nobody".into(),
                    ..raid
                },
                "2027-01-03"
            )
            .is_err()
        );
    }

    #[test]
    fn a_hit_is_the_health_the_boss_lost_and_the_same_for_a_seed() {
        let def = &CATALOG.creatures[0];
        let team = vec![Fighter::new(
            def.key,
            def.element,
            10,
            def.stats_at(10),
            false,
        )];
        let boss = boss(def.key, 10).unwrap();
        let max = u64::from(boss.max_health);
        let (damage, events) = hit(team.clone(), boss.clone(), 7);
        assert!(damage > 0 && damage <= max);
        assert!(!events.is_empty());
        assert_eq!(hit(team, boss, 7).0, damage);
    }
}
