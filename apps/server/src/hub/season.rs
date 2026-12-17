//! Seasons and household leagues (#284): pure rules.

use crate::protocol::hub::{
    DAILY_QUEST_POINTS, GROUP_SIZE, MAX_WEEK_MEALS, MAX_WEEK_QUESTS, MAX_WEEK_TASKS, MOVERS,
    Reward, RewardKind, WEEKLY_QUEST_POINTS, WeekStats,
};

/// Season points for what the Hub saw happen.
pub const POINTS_DUEL_WIN: u32 = 3;
pub const POINTS_DUEL_DRAW: u32 = 2;
pub const POINTS_DUEL_LOSS: u32 = 1;
/// For a hit on the ghost raid, a cooked copy of a shared recipe (to its
/// author) and a met global event (#286).
pub const POINTS_RAID_HIT: u32 = 2;
pub const POINTS_RECIPE_COOKED: u32 = 2;
pub const POINTS_EVENT: u32 = 5;
/// For the first three places of a league group at the week's close.
pub const POINTS_LEAGUE: [u32; 3] = [10, 6, 3];

/// The reward track of every season: points needed and what they give.
/// The pieces are furniture everyone can also craft; a season of its own
/// look needs models first (#279).
pub const TRACK: &[(u32, RewardKind, &str)] = &[
    (10, RewardKind::Chest, "wooden"),
    (25, RewardKind::Chest, "silver"),
    (45, RewardKind::Piece, "lamp_floor"),
    (70, RewardKind::Chest, "boost"),
    (100, RewardKind::Chest, "golden"),
    (140, RewardKind::Piece, "fireplace"),
    (190, RewardKind::Chest, "royal"),
    (250, RewardKind::Piece, "moon_lamp"),
];

pub fn reward(tier: u32) -> Option<(u32, Reward)> {
    let index = usize::try_from(tier).ok()?.checked_sub(1)?;
    let (points, kind, key) = TRACK.get(index)?;
    Some((
        *points,
        Reward {
            kind: *kind,
            key: (*key).to_owned(),
        },
    ))
}

/// The season of a day (`YYYY-MM-DD`): its key and its last day.
pub fn season_of(day: &str) -> Option<(String, String)> {
    let date: jiff::civil::Date = day.parse().ok()?;
    let quarter = (date.month() - 1) / 3;
    let last_month = quarter * 3 + 3;
    let last = jiff::civil::Date::new(date.year(), last_month, 1)
        .ok()?
        .last_of_month();
    Some((
        format!("{}-Q{}", date.year(), quarter + 1),
        last.to_string(),
    ))
}

/// Why a week's numbers are refused.
pub fn check_week(stats: &WeekStats) -> Result<(), &'static str> {
    if crate::quests::week_of(&stats.week)
        .map(|(monday, _)| monday)
        .as_deref()
        != Some(stats.week.as_str())
    {
        return Err("week is not a Monday");
    }
    if stats.tasks_done > MAX_WEEK_TASKS
        || stats.meals_cooked > MAX_WEEK_MEALS
        || stats.daily_quests > 21
        || stats.weekly_quests > 2
        || stats.daily_quests + stats.weekly_quests > MAX_WEEK_QUESTS
    {
        return Err("more done in a week than anyone can");
    }
    Ok(())
}

/// League points of a person's week.
pub fn quest_points(daily: u32, weekly: u32) -> u32 {
    daily * DAILY_QUEST_POINTS + weekly * WEEKLY_QUEST_POINTS
}

/// The groups of a division: its households in order of id, in chunks.
pub fn groups(households: &[u64]) -> Vec<Vec<u64>> {
    households.chunks(GROUP_SIZE).map(<[u64]>::to_vec).collect()
}

/// A closed group: each household's rank and whether it goes up (1), down
/// (-1) or stays (0). Equal points keep the older household ahead. Groups of
/// fewer than five do not move, so a nearly empty league stays put.
pub fn close_group(points: &[(u64, u32)]) -> Vec<(u64, u32, i32)> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let n = sorted.len();
    sorted
        .iter()
        .enumerate()
        .map(|(i, (id, _))| {
            let moved = if n < 5 {
                0
            } else if i < MOVERS {
                1
            } else if i >= n - MOVERS {
                -1
            } else {
                0
            };
            (*id, u32::try_from(i).unwrap_or(u32::MAX) + 1, moved)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasons_are_quarters() {
        assert_eq!(
            season_of("2026-12-17"),
            Some(("2026-Q4".into(), "2026-12-31".into()))
        );
        assert_eq!(
            season_of("2027-02-03"),
            Some(("2027-Q1".into(), "2027-03-31".into()))
        );
        assert_eq!(season_of("nonsense"), None);
    }

    #[test]
    fn the_track_rises() {
        assert!(TRACK.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(reward(1).unwrap().0, 10);
        assert!(reward(0).is_none());
        assert!(reward(99).is_none());
        for (_, kind, key) in TRACK {
            match kind {
                RewardKind::Chest => assert!(crate::quests::CATALOG.chest(key).is_some(), "{key}"),
                RewardKind::Piece => assert!(crate::house::piece_def(key).is_some(), "{key}"),
            }
        }
    }

    #[test]
    fn top_two_go_up_and_bottom_two_go_down() {
        let points: Vec<(u64, u32)> = (1..=6)
            .map(|i| (i, u32::try_from(i).unwrap() * 10))
            .collect();
        let closed = close_group(&points);
        assert_eq!(closed[0], (6, 1, 1));
        assert_eq!(closed[1], (5, 2, 1));
        assert_eq!(closed[2].2, 0);
        assert_eq!(closed[4], (2, 5, -1));
        assert_eq!(closed[5], (1, 6, -1));
        assert!(close_group(&[(1, 5), (2, 9)]).iter().all(|c| c.2 == 0));
        // A tie keeps the older household ahead.
        assert_eq!(close_group(&[(7, 3), (4, 3)])[0].0, 4);
    }

    #[test]
    fn a_week_has_limits() {
        let mut week = WeekStats {
            player: 1,
            week: "2026-12-14".into(),
            tasks_done: 30,
            meals_cooked: 5,
            daily_quests: 12,
            weekly_quests: 1,
            household: None,
        };
        assert!(check_week(&week).is_ok());
        week.week = "2026-12-15".into();
        assert!(check_week(&week).is_err());
        week.week = "2026-12-14".into();
        week.daily_quests = 22;
        assert!(check_week(&week).is_err());
        assert_eq!(quest_points(3, 1), 60);
        assert_eq!(groups(&(1..=23).collect::<Vec<_>>()).len(), 3);
    }
}
