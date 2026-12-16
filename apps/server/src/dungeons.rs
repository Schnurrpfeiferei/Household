//! The dungeons of the world (#259) and their floors. Like the quest catalog
//! it is data: a new dungeon is an entry here, and the tables of the database
//! hold keys only. The foes are creatures of the quest catalog at fixed levels.
//!
//! The way through is meant to follow the levels that daily quests give: each
//! dungeon asks every creature on the team to be at least its level, and its
//! foes are a little above that. Battles give no experience themselves.

use crate::protocol::quest::Element;

#[derive(Debug, Clone, Copy)]
pub struct FoeDef {
    pub species: &'static str,
    pub level: u32,
    pub boss: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct FloorDef {
    pub foes: &'static [FoeDef],
    /// The chest the first clear of the floor gives.
    pub reward: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct DungeonDef {
    pub key: &'static str,
    /// The element most of its foes have; none for a mixed one.
    pub element: Option<Element>,
    /// Every creature on the team must be at least this level.
    pub min_level: u32,
    pub floors: &'static [FloorDef],
}

const fn foe(species: &'static str, level: u32) -> FoeDef {
    FoeDef {
        species,
        level,
        boss: false,
    }
}

const fn boss(species: &'static str, level: u32) -> FoeDef {
    FoeDef {
        species,
        level,
        boss: true,
    }
}

const fn floor(foes: &'static [FoeDef], reward: &'static str) -> FloorDef {
    FloorDef { foes, reward }
}

/// The dungeons, in the order they open: each one opens when the boss of the
/// one before it is beaten.
pub const DUNGEONS: &[DungeonDef] = &[
    DungeonDef {
        key: "mossy_burrow",
        element: Some(Element::Plant),
        min_level: 1,
        floors: &[
            floor(&[foe("mossling", 1)], "boost"),
            floor(&[foe("crumbbug", 2), foe("sprouty", 2)], "boost"),
            floor(&[foe("pebblet", 3), boss("mossling", 4)], "silver"),
        ],
    },
    DungeonDef {
        key: "tide_cave",
        element: Some(Element::Water),
        min_level: 5,
        floors: &[
            floor(&[foe("puddlefin", 5)], "boost"),
            floor(&[foe("drizzlet", 6), foe("puddlefin", 6)], "boost"),
            floor(&[foe("ladlepup", 7)], "boost"),
            floor(&[foe("drizzlet", 8), boss("saltwhale", 9)], "silver"),
        ],
    },
    DungeonDef {
        key: "ember_hollow",
        element: Some(Element::Fire),
        min_level: 10,
        floors: &[
            floor(&[foe("wickling", 10), foe("wickling", 10)], "boost"),
            floor(&[foe("kettlefox", 11)], "boost"),
            floor(&[foe("pantrycat", 12), foe("wickling", 12)], "boost"),
            floor(&[foe("kettlefox", 13), boss("hearthdrake", 14)], "golden"),
        ],
    },
    DungeonDef {
        key: "sky_spire",
        element: None,
        min_level: 18,
        floors: &[
            floor(&[foe("breadwing", 18), foe("thimbleowl", 18)], "boost"),
            floor(&[foe("cinderkit", 19)], "boost"),
            floor(&[foe("tidelantern", 20), foe("breadwing", 20)], "boost"),
            floor(&[foe("gildedstag", 21), foe("kettlefox", 21)], "boost"),
            floor(
                &[
                    foe("thimbleowl", 22),
                    foe("gildedstag", 22),
                    boss("aurora_stag", 23),
                ],
                "golden",
            ),
        ],
    },
    DungeonDef {
        key: "night_garden",
        element: None,
        min_level: 25,
        floors: &[
            floor(&[foe("gildedstag", 25), foe("tidelantern", 25)], "boost"),
            floor(&[foe("cinderkit", 26), foe("hearthdrake", 26)], "boost"),
            floor(&[foe("aurora_stag", 27)], "boost"),
            floor(&[foe("ember_wyrm", 28)], "boost"),
            floor(
                &[
                    foe("tidelantern", 29),
                    foe("cinderkit", 29),
                    boss("hearthkeeper", 30),
                ],
                "golden",
            ),
        ],
    },
];

pub fn dungeon(key: &str) -> Option<(usize, &'static DungeonDef)> {
    DUNGEONS.iter().enumerate().find(|(_, d)| d.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quests::{CATALOG, LEVEL_CAP};

    #[test]
    fn every_foe_and_reward_is_in_the_catalog() {
        for d in DUNGEONS {
            assert!(!d.floors.is_empty());
            for f in d.floors {
                assert!(CATALOG.chest(f.reward).is_some(), "{}", f.reward);
                assert!(!f.foes.is_empty() && f.foes.len() <= 3);
                for foe in f.foes {
                    let def = CATALOG.creature(foe.species).expect(foe.species);
                    assert!(def.season.is_none());
                    assert!(foe.level >= d.min_level && foe.level <= LEVEL_CAP);
                }
            }
            // Only the last floor has a boss.
            let last = d.floors.len() - 1;
            for (i, f) in d.floors.iter().enumerate() {
                assert_eq!(f.foes.iter().any(|f| f.boss), i == last, "{}", d.key);
            }
        }
    }

    #[test]
    fn dungeons_get_harder_and_keys_are_unique() {
        for pair in DUNGEONS.windows(2) {
            assert!(pair[0].min_level < pair[1].min_level);
            assert_ne!(pair[0].key, pair[1].key);
        }
        assert_eq!(dungeon("tide_cave").unwrap().0, 1);
        assert!(dungeon("nowhere").is_none());
    }
}
