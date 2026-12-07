//! What quests, chests and creatures exist, and the rules for picking and
//! rolling them. All of it is data: a holiday set is more entries here (and a
//! `Season`), not new code. The tables of the database hold keys only.

use crate::protocol::quest::{QuestKind, Rarity};

/// Basis points: the odds of one chest add up to this.
pub const ODDS_TOTAL: u32 = 10_000;

/// A yearly window of days, both ends included. `from` after `to` wraps over
/// New Year. Months and days are 1-based.
#[derive(Debug, Clone, Copy)]
pub struct Season {
    pub key: &'static str,
    pub from: (u8, u8),
    pub to: (u8, u8),
}

impl Season {
    pub fn contains(&self, month: u8, day: u8) -> bool {
        let at = (month, day);
        if self.from <= self.to {
            self.from <= at && at <= self.to
        } else {
            at >= self.from || at <= self.to
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ChestDef {
    pub key: &'static str,
    /// Chance of each rarity in [`Rarity::ALL`] order, in basis points.
    pub odds: [u32; 4],
    /// Only creatures of this season drop from it; none, only the others.
    pub season: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct CreatureDef {
    pub key: &'static str,
    pub rarity: Rarity,
    pub season: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct QuestDef {
    pub key: &'static str,
    pub kind: QuestKind,
    pub goal: u32,
    pub chest: &'static str,
    pub season: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct Catalog {
    pub seasons: &'static [Season],
    pub chests: &'static [ChestDef],
    pub creatures: &'static [CreatureDef],
    pub quests: &'static [QuestDef],
    /// The chests of the three daily quests, easiest first.
    pub tiers: [&'static str; 3],
}

const fn creature(key: &'static str, rarity: Rarity) -> CreatureDef {
    CreatureDef {
        key,
        rarity,
        season: None,
    }
}

const fn quest(key: &'static str, kind: QuestKind, goal: u32, chest: &'static str) -> QuestDef {
    QuestDef {
        key,
        kind,
        goal,
        chest,
        season: None,
    }
}

/// The catalog the server runs with.
pub const CATALOG: Catalog = Catalog {
    seasons: &[],
    chests: &[
        // The basic chest: one legendary in a hundred.
        ChestDef {
            key: "wooden",
            odds: [6200, 2700, 1000, 100],
            season: None,
        },
        ChestDef {
            key: "silver",
            odds: [3800, 3800, 2200, 200],
            season: None,
        },
        ChestDef {
            key: "golden",
            odds: [1500, 4000, 3900, 600],
            season: None,
        },
    ],
    creatures: &[
        creature("mossling", Rarity::Common),
        creature("puddlefin", Rarity::Common),
        creature("crumbbug", Rarity::Common),
        creature("dustbunny", Rarity::Common),
        creature("sprouty", Rarity::Common),
        creature("pebblet", Rarity::Common),
        creature("drizzlet", Rarity::Common),
        creature("wickling", Rarity::Common),
        creature("kettlefox", Rarity::Rare),
        creature("ladlepup", Rarity::Rare),
        creature("breadwing", Rarity::Rare),
        creature("thimbleowl", Rarity::Rare),
        creature("pantrycat", Rarity::Rare),
        creature("saltwhale", Rarity::Rare),
        creature("hearthdrake", Rarity::Epic),
        creature("cinderkit", Rarity::Epic),
        creature("tidelantern", Rarity::Epic),
        creature("gildedstag", Rarity::Epic),
        creature("ember_wyrm", Rarity::Legendary),
        creature("aurora_stag", Rarity::Legendary),
        creature("hearthkeeper", Rarity::Legendary),
    ],
    quests: &[
        quest("tasks_1", QuestKind::TaskDone, 1, "wooden"),
        quest("shopping_2", QuestKind::ShoppingAdded, 2, "wooden"),
        quest("expense_1", QuestKind::ExpenseLogged, 1, "wooden"),
        quest("note_1", QuestKind::NoteWritten, 1, "wooden"),
        quest("meal_1", QuestKind::MealPlanned, 1, "wooden"),
        quest("tasks_3", QuestKind::TaskDone, 3, "silver"),
        quest("shopping_5", QuestKind::ShoppingAdded, 5, "silver"),
        quest("expense_3", QuestKind::ExpenseLogged, 3, "silver"),
        quest("note_3", QuestKind::NoteWritten, 3, "silver"),
        quest("recipe_1", QuestKind::RecipeSaved, 1, "silver"),
        quest("meal_3", QuestKind::MealPlanned, 3, "silver"),
        quest("bill_1", QuestKind::BillPaid, 1, "silver"),
        quest("saving_1", QuestKind::SavingDeposited, 1, "silver"),
        quest("tasks_5", QuestKind::TaskDone, 5, "golden"),
        quest("shopping_8", QuestKind::ShoppingAdded, 8, "golden"),
        quest("expense_5", QuestKind::ExpenseLogged, 5, "golden"),
        quest("recipe_2", QuestKind::RecipeSaved, 2, "golden"),
        quest("meal_5", QuestKind::MealPlanned, 5, "golden"),
    ],
    tiers: ["wooden", "silver", "golden"],
};

/// Month and day of a day written `YYYY-MM-DD`.
pub fn month_day(day: &str) -> Option<(u8, u8)> {
    Some((day.get(5..7)?.parse().ok()?, day.get(8..10)?.parse().ok()?))
}

/// A number that depends on the user and the day only, so that the quests of a
/// day are the same on every device even before they are stored.
fn seed(user: u64, day: &str) -> u64 {
    // FNV-1a.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in user.to_le_bytes().iter().chain(day.as_bytes()) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

impl Catalog {
    pub fn season(&self, key: &str) -> Option<&Season> {
        self.seasons.iter().find(|s| s.key == key)
    }

    pub fn chest(&self, key: &str) -> Option<&ChestDef> {
        self.chests.iter().find(|c| c.key == key)
    }

    pub fn creature(&self, key: &str) -> Option<&CreatureDef> {
        self.creatures.iter().find(|c| c.key == key)
    }

    /// Whether things of `season` can be earned on `day`. Without a season
    /// always; a season the catalog does not know never.
    pub fn is_active(&self, season: Option<&str>, day: &str) -> bool {
        let Some(key) = season else { return true };
        let (Some(season), Some((month, date))) = (self.season(key), month_day(day)) else {
            return false;
        };
        season.contains(month, date)
    }

    /// The quests of `user` on `day`: one for each tier, no kind twice. While
    /// a season is on and has quests, one of them takes the place of the
    /// easiest, so a person never has more than three.
    pub fn daily_quests(&self, user: u64, day: &str) -> Vec<&QuestDef> {
        let mut picked: Vec<&QuestDef> = Vec::new();
        let mut hash = seed(user, day);
        for (slot, tier) in self.tiers.iter().enumerate() {
            let seasonal: Vec<&QuestDef> = if slot == 0 {
                self.quests
                    .iter()
                    .filter(|q| q.season.is_some() && self.is_active(q.season, day))
                    .collect()
            } else {
                Vec::new()
            };
            let regular = self
                .quests
                .iter()
                .filter(|q| q.season.is_none() && q.chest == *tier)
                .filter(|q| picked.iter().all(|p| p.kind != q.kind));
            let pool: Vec<&QuestDef> = if seasonal.is_empty() {
                regular.collect()
            } else {
                seasonal
            };
            if pool.is_empty() {
                continue;
            }
            picked.push(pool[(hash % pool.len() as u64) as usize]);
            hash = hash.rotate_left(17).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        }
        picked
    }

    /// What a chest gives for `roll`, a number that is uniform over `u64`.
    /// The rarity comes from the chest's odds. A rarity with no creature for
    /// this chest falls back to the next lower, then to any higher.
    pub fn open(&self, chest: &str, roll: u64) -> Option<&CreatureDef> {
        let chest = self.chest(chest)?;
        let mut left = (roll % u64::from(ODDS_TOTAL)) as u32;
        let mut rarity = Rarity::Legendary;
        for (r, odds) in Rarity::ALL.into_iter().zip(chest.odds) {
            if left < odds {
                rarity = r;
                break;
            }
            left -= odds;
        }
        let pick = roll / u64::from(ODDS_TOTAL);
        let pool = |r: Rarity| -> Vec<&CreatureDef> {
            self.creatures
                .iter()
                .filter(|c| c.rarity == r && c.season == chest.season)
                .collect()
        };
        let index = Rarity::ALL.iter().position(|r| *r == rarity)?;
        let order = (0..=index).rev().chain(index + 1..Rarity::ALL.len());
        for i in order {
            let pool = pool(Rarity::ALL[i]);
            if !pool.is_empty() {
                return Some(pool[(pick % pool.len() as u64) as usize]);
            }
        }
        None
    }

    /// The creatures a collection page lists on `day`: the ones that are not
    /// seasonal, those whose season is on, and the ones in `owned`.
    pub fn collection<'a>(
        &'a self,
        day: &'a str,
        owned: &'a [String],
    ) -> impl Iterator<Item = &'a CreatureDef> + 'a {
        self.creatures
            .iter()
            .filter(move |c| self.is_active(c.season, day) || owned.iter().any(|o| o == c.key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odds_add_up_and_the_basic_chest_gives_one_legendary_in_a_hundred() {
        for chest in CATALOG.chests {
            assert_eq!(chest.odds.iter().sum::<u32>(), ODDS_TOTAL, "{}", chest.key);
        }
        // Rolls 0..10000 meet every outcome of the odds exactly once.
        let legendary = (0..u64::from(ODDS_TOTAL))
            .filter_map(|roll| CATALOG.open("wooden", roll))
            .filter(|c| c.rarity == Rarity::Legendary)
            .count();
        assert_eq!(legendary, 100);
    }

    #[test]
    fn every_chest_and_quest_names_something_that_exists() {
        for quest in CATALOG.quests {
            assert!(CATALOG.chest(quest.chest).is_some(), "{}", quest.key);
        }
        for tier in CATALOG.tiers {
            assert!(CATALOG.chest(tier).is_some());
        }
        for rarity in Rarity::ALL {
            assert!(CATALOG.creatures.iter().any(|c| c.rarity == rarity));
        }
    }

    #[test]
    fn a_day_has_three_different_quests_that_stay_the_same() {
        for user in 1..40 {
            let first = CATALOG.daily_quests(user, "2026-12-07");
            assert_eq!(first.len(), 3);
            assert_eq!(
                first.iter().map(|q| q.chest).collect::<Vec<_>>(),
                CATALOG.tiers
            );
            for (i, a) in first.iter().enumerate() {
                assert!(first[i + 1..].iter().all(|b| a.kind != b.kind));
            }
            let again = CATALOG.daily_quests(user, "2026-12-07");
            assert_eq!(
                first.iter().map(|q| q.key).collect::<Vec<_>>(),
                again.iter().map(|q| q.key).collect::<Vec<_>>()
            );
        }
        let days: std::collections::HashSet<Vec<&str>> = (1..28)
            .map(|d| {
                CATALOG
                    .daily_quests(1, &format!("2026-12-{d:02}"))
                    .iter()
                    .map(|q| q.key)
                    .collect()
            })
            .collect();
        assert!(days.len() > 5, "quests should vary from day to day");
    }

    const WINTER: Catalog = Catalog {
        seasons: &[Season {
            key: "winter",
            from: (12, 20),
            to: (1, 6),
        }],
        chests: &[
            ChestDef {
                key: "plain",
                odds: [10_000, 0, 0, 0],
                season: None,
            },
            ChestDef {
                key: "winter",
                odds: [0, 0, 0, 10_000],
                season: Some("winter"),
            },
        ],
        creatures: &[
            creature("plain_one", Rarity::Common),
            CreatureDef {
                key: "snow_one",
                rarity: Rarity::Common,
                season: Some("winter"),
            },
            CreatureDef {
                key: "snow_two",
                rarity: Rarity::Rare,
                season: Some("winter"),
            },
        ],
        quests: &[
            quest("a", QuestKind::TaskDone, 1, "plain"),
            quest("b", QuestKind::NoteWritten, 1, "plain"),
            QuestDef {
                key: "snow_quest",
                kind: QuestKind::MealPlanned,
                goal: 1,
                chest: "winter",
                season: Some("winter"),
            },
        ],
        tiers: ["plain", "plain", "plain"],
    };

    #[test]
    fn a_season_has_a_window_that_may_wrap_over_new_year() {
        assert!(WINTER.is_active(Some("winter"), "2026-12-25"));
        assert!(WINTER.is_active(Some("winter"), "2027-01-06"));
        assert!(!WINTER.is_active(Some("winter"), "2027-01-07"));
        assert!(!WINTER.is_active(Some("winter"), "2026-12-19"));
        assert!(WINTER.is_active(None, "2026-07-01"));
        assert!(!WINTER.is_active(Some("unknown"), "2026-12-25"));
    }

    #[test]
    fn seasonal_quests_only_come_in_season_and_replace_the_first_slot() {
        let out = WINTER.daily_quests(1, "2026-07-01");
        assert!(out.iter().all(|q| q.season.is_none()));
        let on = WINTER.daily_quests(1, "2026-12-25");
        assert!(on.len() <= 3);
        assert_eq!(on[0].key, "snow_quest");
    }

    #[test]
    fn a_chest_drops_only_what_belongs_to_its_season() {
        for roll in 0..2000 {
            assert!(
                WINTER
                    .open("plain", roll)
                    .is_some_and(|c| c.season.is_none())
            );
            let drop = WINTER.open("winter", roll).unwrap();
            assert_eq!(drop.season, Some("winter"));
            // Legendary was rolled but there is none: the next lower rarity gives.
            assert_eq!(drop.rarity, Rarity::Rare);
        }
        assert!(WINTER.open("missing", 1).is_none());
    }

    #[test]
    fn collection_hides_seasonal_creatures_until_found_or_in_season() {
        let keys = |day: &str, owned: &[String]| -> Vec<&'static str> {
            WINTER.collection(day, owned).map(|c| c.key).collect()
        };
        assert_eq!(keys("2026-07-01", &[]), ["plain_one"]);
        assert_eq!(keys("2026-12-25", &[]).len(), 3);
        assert_eq!(
            keys("2026-07-01", &["snow_two".to_owned()]),
            ["plain_one", "snow_two"]
        );
    }
}
