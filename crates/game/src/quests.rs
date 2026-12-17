//! What quests, chests and creatures exist, and the rules for picking and
//! rolling them. All of it is data: a holiday set is more entries here (and a
//! `Season`), not new code. The tables of the database hold keys only.

use crate::protocol::avatar::Slot;
use crate::protocol::quest::{BoostKind, DropKind, Element, QuestKind, Rarity, StatKey, Stats};

/// Basis points: the odds of one chest add up to this.
pub const ODDS_TOTAL: u32 = 10_000;

/// The highest level a creature reaches. Experience at the cap is not kept.
pub const LEVEL_CAP: u32 = 30;

/// The experience a creature at `level` needs for the next one; none at the
/// cap. Level 1 asks for 20 and every level asks 5 more, so the whole way to
/// the cap is 2610.
pub fn experience_to_next(level: u32) -> Option<u32> {
    (level < LEVEL_CAP).then(|| 20 + 5 * level.saturating_sub(1))
}

/// The experience a duplicate of a creature of `rarity` gives its species.
pub fn duplicate_experience(rarity: Rarity) -> u32 {
    match rarity {
        Rarity::Common => 10,
        Rarity::Rare => 20,
        Rarity::Epic => 40,
        Rarity::Legendary => 80,
    }
}

/// The most that stat boosters can add to one stat of one creature, for good.
pub const STAT_BONUS_CAP: u32 = 10;

/// What adding experience did to a creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub level: u32,
    /// Experience towards the next level; 0 at the cap.
    pub experience: u32,
    /// The part of the gain that counted: 0 at the cap.
    pub gained: u32,
}

/// A creature at `level` with `experience` towards the next one gets `gain`
/// more. Levels roll over; at the cap the rest is dropped. A level or an
/// experience from storage that makes no sense is brought back into range.
pub fn add_experience(level: u32, experience: u32, gain: u32) -> Progress {
    let mut level = level.clamp(1, LEVEL_CAP);
    let mut experience = experience;
    let mut left = gain;
    let mut gained = 0;
    while let Some(need) = experience_to_next(level) {
        let room = need.saturating_sub(experience);
        if left < room {
            experience += left;
            gained += left;
            return Progress {
                level,
                experience,
                gained,
            };
        }
        left -= room;
        gained += room;
        level += 1;
        experience = 0;
    }
    Progress {
        level,
        experience: 0,
        gained,
    }
}

/// What using a boost item on a creature does, or why it does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoostEffect {
    pub blocked: Option<crate::protocol::boost::Blocked>,
    pub level: u32,
    pub experience: u32,
    pub experience_gained: u32,
    /// The permanent gains after the use.
    pub bonus: Stats,
    pub stat_gained: u32,
}

/// What `boost` does to a creature at `level` with `experience` towards the
/// next level and `bonus` from boosters so far. Food and potions give
/// experience and do nothing at the level cap; a booster adds to its stat up to
/// [`STAT_BONUS_CAP`] and does nothing at the cap. When nothing happens the
/// creature is left as it is, so the item is kept.
pub fn apply_boost(boost: &BoostDef, level: u32, experience: u32, bonus: Stats) -> BoostEffect {
    use crate::protocol::boost::Blocked;
    let rest = BoostEffect {
        blocked: None,
        level,
        experience,
        experience_gained: 0,
        bonus,
        stat_gained: 0,
    };
    match boost.kind {
        BoostKind::Food | BoostKind::Potion => {
            if level >= LEVEL_CAP {
                return BoostEffect {
                    blocked: Some(Blocked::MaxLevel),
                    ..rest
                };
            }
            let p = add_experience(level, experience, boost.value);
            BoostEffect {
                level: p.level,
                experience: p.experience,
                experience_gained: p.gained,
                ..rest
            }
        }
        BoostKind::Booster => {
            let Some(stat) = boost.stat else {
                return BoostEffect {
                    blocked: Some(Blocked::StatCap),
                    ..rest
                };
            };
            let have = bonus.get(stat);
            let gained = boost.value.min(STAT_BONUS_CAP.saturating_sub(have));
            if gained == 0 {
                return BoostEffect {
                    blocked: Some(Blocked::StatCap),
                    ..rest
                };
            }
            BoostEffect {
                bonus: bonus.with(stat, have + gained),
                stat_gained: gained,
                ..rest
            }
        }
    }
}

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
    /// The experience a quest that gives this chest gives the companion.
    pub companion_experience: u32,
    /// What the chest drops: creatures, clothing or boost items, one kind only.
    pub drops: DropKind,
    /// Only creatures of this season drop from it; none, only the others.
    pub season: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct CreatureDef {
    pub key: &'static str,
    pub rarity: Rarity,
    pub element: Element,
    /// The stats at level 1.
    pub base: Stats,
    /// What each level adds.
    pub growth: Stats,
    pub season: Option<&'static str>,
}

/// A piece of the 3D avatar's wardrobe: a hair style, or one colour of a top, a
/// bottom or shoes (a colour is its own item). The key is the id in
/// `apps/mobile/assets/avatar3d/export/manifest.json`. Like a creature it is
/// data: a holiday set is more entries with a season.
#[derive(Debug, Clone, Copy)]
pub struct ItemDef {
    pub key: &'static str,
    pub slot: Slot,
    pub rarity: Rarity,
    /// Owned by everyone from the start; never stored, never dropped.
    pub default_unlocked: bool,
    pub season: Option<&'static str>,
}

/// A one-use item for creatures. Like creatures it is data: a holiday set is
/// more entries with a season.
#[derive(Debug, Clone, Copy)]
pub struct BoostDef {
    pub key: &'static str,
    pub kind: BoostKind,
    pub rarity: Rarity,
    /// Experience for food and potions, the gain for a booster.
    pub value: u32,
    /// The stat a booster raises.
    pub stat: Option<StatKey>,
    pub season: Option<&'static str>,
}

/// The free colours of an avatar, as hex values from the manifest. Never
/// locked, so they are not part of the wardrobe. Faces are not here either:
/// nobody chooses them.
#[derive(Debug, Clone, Copy)]
pub struct LookCatalog {
    pub skin: &'static [&'static str],
    pub hair_color: &'static [&'static str],
    pub underwear_color: &'static [&'static str],
    pub default_skin: &'static str,
    pub default_hair_color: &'static str,
    pub default_underwear_color: &'static str,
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
    pub wardrobe: &'static [ItemDef],
    pub boosts: &'static [BoostDef],
    pub looks: LookCatalog,
    /// The chest a top-tier quest gives on some days, instead of its own.
    pub clothing_chest: Option<&'static str>,
    /// The chest a middle-tier quest gives on some days, instead of its own.
    pub boost_chest: Option<&'static str>,
    pub quests: &'static [QuestDef],
    /// The chests of the three daily quests, easiest first.
    pub tiers: [&'static str; 3],
    /// Weekly quests: one habit goal is picked from these, and the one of
    /// kind `dailies_cleared` always comes with it.
    pub weekly_quests: &'static [QuestDef],
}

const fn stats([health, attack, defense, speed]: [u32; 4]) -> Stats {
    Stats {
        health,
        attack,
        defense,
        speed,
    }
}

const fn creature(
    key: &'static str,
    rarity: Rarity,
    element: Element,
    base: [u32; 4],
    growth: [u32; 4],
) -> CreatureDef {
    CreatureDef {
        key,
        rarity,
        element,
        base: stats(base),
        growth: stats(growth),
        season: None,
    }
}

impl CreatureDef {
    /// The stats at `level`, which is brought into range.
    pub fn stats_at(&self, level: u32) -> Stats {
        let more = level.clamp(1, LEVEL_CAP) - 1;
        Stats {
            health: self.base.health + self.growth.health * more,
            attack: self.base.attack + self.growth.attack * more,
            defense: self.base.defense + self.growth.defense * more,
            speed: self.base.speed + self.growth.speed * more,
        }
    }
}

const fn item(key: &'static str, slot: Slot, rarity: Rarity, default_unlocked: bool) -> ItemDef {
    ItemDef {
        key,
        slot,
        rarity,
        default_unlocked,
        season: None,
    }
}

const fn boost(
    key: &'static str,
    kind: BoostKind,
    rarity: Rarity,
    value: u32,
    stat: Option<StatKey>,
) -> BoostDef {
    BoostDef {
        key,
        kind,
        rarity,
        value,
        stat,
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
            companion_experience: 10,
            drops: DropKind::Creature,
            season: None,
        },
        ChestDef {
            key: "silver",
            odds: [3800, 3800, 2200, 200],
            companion_experience: 20,
            drops: DropKind::Creature,
            season: None,
        },
        ChestDef {
            key: "golden",
            odds: [1500, 4000, 3900, 600],
            companion_experience: 40,
            drops: DropKind::Creature,
            season: None,
        },
        // Boost items only. A middle-tier quest gives it on one day in three.
        ChestDef {
            key: "boost",
            odds: [4500, 3000, 1800, 700],
            companion_experience: 20,
            drops: DropKind::Boost,
            season: None,
        },
        // One new piece of clothing. A top-tier quest gives it on one day in three.
        // The weekly chest: a rare at least nine times in ten, and much more
        // experience for the companion, which levels it for dungeons.
        ChestDef {
            key: "royal",
            odds: [1000, 4000, 3800, 1200],
            companion_experience: 120,
            drops: DropKind::Creature,
            season: None,
        },
        ChestDef {
            key: "clothing",
            odds: [5500, 3000, 1300, 200],
            companion_experience: 40,
            drops: DropKind::Clothing,
            season: None,
        },
    ],
    creatures: &[
        // Health, attack, defense and speed. Totals by rarity: Common 40
        // (+4 or 5 a level), Rare 60 (+7), Epic 84 (+9), Legendary 120 (+12).
        creature(
            "mossling",
            Rarity::Common,
            Element::Plant,
            [14, 8, 12, 6],
            [2, 1, 1, 1],
        ),
        creature(
            "puddlefin",
            Rarity::Common,
            Element::Water,
            [12, 8, 8, 12],
            [1, 1, 1, 2],
        ),
        creature(
            "crumbbug",
            Rarity::Common,
            Element::Plant,
            [12, 8, 14, 6],
            [1, 1, 2, 1],
        ),
        creature(
            "dustbunny",
            Rarity::Common,
            Element::Plant,
            [10, 8, 8, 14],
            [1, 1, 1, 2],
        ),
        creature(
            "sprouty",
            Rarity::Common,
            Element::Plant,
            [12, 8, 10, 10],
            [1, 1, 1, 1],
        ),
        creature(
            "pebblet",
            Rarity::Common,
            Element::Plant,
            [14, 8, 14, 4],
            [2, 1, 1, 1],
        ),
        creature(
            "drizzlet",
            Rarity::Common,
            Element::Water,
            [12, 10, 8, 10],
            [1, 1, 1, 1],
        ),
        creature(
            "wickling",
            Rarity::Common,
            Element::Fire,
            [10, 12, 6, 12],
            [1, 2, 1, 1],
        ),
        creature(
            "kettlefox",
            Rarity::Rare,
            Element::Fire,
            [16, 18, 10, 16],
            [2, 2, 1, 2],
        ),
        creature(
            "ladlepup",
            Rarity::Rare,
            Element::Water,
            [18, 14, 14, 14],
            [2, 2, 2, 1],
        ),
        creature(
            "breadwing",
            Rarity::Rare,
            Element::Plant,
            [14, 14, 12, 20],
            [1, 2, 1, 3],
        ),
        creature(
            "thimbleowl",
            Rarity::Rare,
            Element::Plant,
            [16, 16, 12, 16],
            [2, 2, 1, 2],
        ),
        creature(
            "pantrycat",
            Rarity::Rare,
            Element::Fire,
            [14, 20, 10, 16],
            [1, 3, 1, 2],
        ),
        creature(
            "saltwhale",
            Rarity::Rare,
            Element::Water,
            [26, 12, 16, 6],
            [3, 1, 2, 1],
        ),
        creature(
            "hearthdrake",
            Rarity::Epic,
            Element::Fire,
            [22, 26, 16, 20],
            [2, 3, 2, 2],
        ),
        creature(
            "cinderkit",
            Rarity::Epic,
            Element::Fire,
            [18, 26, 12, 28],
            [1, 3, 1, 4],
        ),
        creature(
            "tidelantern",
            Rarity::Epic,
            Element::Water,
            [26, 18, 22, 18],
            [3, 2, 3, 1],
        ),
        creature(
            "gildedstag",
            Rarity::Epic,
            Element::Plant,
            [22, 20, 18, 24],
            [2, 2, 2, 3],
        ),
        creature(
            "ember_wyrm",
            Rarity::Legendary,
            Element::Fire,
            [30, 40, 20, 30],
            [3, 4, 2, 3],
        ),
        creature(
            "aurora_stag",
            Rarity::Legendary,
            Element::Water,
            [32, 28, 28, 32],
            [3, 3, 3, 3],
        ),
        creature(
            "hearthkeeper",
            Rarity::Legendary,
            Element::Fire,
            [36, 30, 30, 24],
            [4, 3, 3, 2],
        ),
    ],
    // One source with the 3D avatar: `the_wardrobe_matches_the_manifest` fails
    // when this list and the manifest differ. Rarity is per piece (a stripes
    // colour one tier up); the plain T-shirt, jeans, sneakers and every hair
    // style are owned by everyone.
    wardrobe: &[
        item("hair_braids", Slot::Hair, Rarity::Common, true),
        item("hair_short", Slot::Hair, Rarity::Common, true),
        item("hair_buns", Slot::Hair, Rarity::Common, true),
        item("hair_spiky", Slot::Hair, Rarity::Common, true),
        item("top_tank", Slot::Top, Rarity::Common, false),
        item("top_tank_blue", Slot::Top, Rarity::Common, false),
        item("top_tank_red", Slot::Top, Rarity::Common, false),
        item("top_tank_black", Slot::Top, Rarity::Common, false),
        item("top_bunny_tshirt", Slot::Top, Rarity::Rare, false),
        item("top_bunny_tshirt_mint", Slot::Top, Rarity::Rare, false),
        item("top_bunny_tshirt_yellow", Slot::Top, Rarity::Rare, false),
        item("top_bunny_tshirt_stripes", Slot::Top, Rarity::Epic, false),
        item("top_hoodie", Slot::Top, Rarity::Rare, false),
        item("top_hoodie_red", Slot::Top, Rarity::Rare, false),
        item("top_hoodie_green", Slot::Top, Rarity::Rare, false),
        item("top_hoodie_stripes", Slot::Top, Rarity::Epic, false),
        item("top_open_hoodie", Slot::Top, Rarity::Epic, false),
        item("top_open_hoodie_grey", Slot::Top, Rarity::Epic, false),
        item("top_open_hoodie_orange", Slot::Top, Rarity::Epic, false),
        item("top_open_hoodie_teal", Slot::Top, Rarity::Epic, false),
        item("top_plain_tshirt", Slot::Top, Rarity::Common, true),
        item("top_plain_tshirt_navy", Slot::Top, Rarity::Common, true),
        item("top_plain_tshirt_yellow", Slot::Top, Rarity::Common, true),
        item("top_plain_tshirt_green", Slot::Top, Rarity::Common, true),
        item("top_striped_tshirt", Slot::Top, Rarity::Rare, false),
        item("top_striped_tshirt_blue", Slot::Top, Rarity::Rare, false),
        item("top_striped_tshirt_red", Slot::Top, Rarity::Rare, false),
        item("top_striped_tshirt_green", Slot::Top, Rarity::Rare, false),
        item("top_varsity_jacket", Slot::Top, Rarity::Epic, false),
        item("top_varsity_jacket_red", Slot::Top, Rarity::Epic, false),
        item("top_varsity_jacket_blue", Slot::Top, Rarity::Epic, false),
        item("top_varsity_jacket_black", Slot::Top, Rarity::Epic, false),
        item("bottom_briefs", Slot::Bottom, Rarity::Common, false),
        item("bottom_briefs_pink", Slot::Bottom, Rarity::Common, false),
        item("bottom_briefs_blue", Slot::Bottom, Rarity::Common, false),
        item("bottom_briefs_mint", Slot::Bottom, Rarity::Common, false),
        item("bottom_jeans", Slot::Bottom, Rarity::Common, true),
        item("bottom_jeans_black", Slot::Bottom, Rarity::Common, true),
        item("bottom_jeans_light", Slot::Bottom, Rarity::Common, true),
        item("bottom_jeans_olive", Slot::Bottom, Rarity::Common, true),
        item("bottom_cargo", Slot::Bottom, Rarity::Common, false),
        item("bottom_cargo_olive", Slot::Bottom, Rarity::Common, false),
        item("bottom_cargo_black", Slot::Bottom, Rarity::Common, false),
        item("bottom_cargo_navy", Slot::Bottom, Rarity::Common, false),
        item("bottom_overalls", Slot::Bottom, Rarity::Rare, false),
        item("bottom_overalls_light", Slot::Bottom, Rarity::Rare, false),
        item("bottom_overalls_black", Slot::Bottom, Rarity::Rare, false),
        item("bottom_overalls_olive", Slot::Bottom, Rarity::Rare, false),
        item("bottom_skirt", Slot::Bottom, Rarity::Common, false),
        item("bottom_skirt_red", Slot::Bottom, Rarity::Common, false),
        item("bottom_skirt_black", Slot::Bottom, Rarity::Common, false),
        item("bottom_skirt_green", Slot::Bottom, Rarity::Common, false),
        item("shoes_baby", Slot::Shoes, Rarity::Rare, false),
        item("shoes_baby_blue", Slot::Shoes, Rarity::Rare, false),
        item("shoes_baby_mint", Slot::Shoes, Rarity::Rare, false),
        item("shoes_baby_lilac", Slot::Shoes, Rarity::Rare, false),
        item("shoes_sneakers", Slot::Shoes, Rarity::Common, true),
        item("shoes_sneakers_red", Slot::Shoes, Rarity::Common, true),
        item("shoes_sneakers_navy", Slot::Shoes, Rarity::Common, true),
        item("shoes_sneakers_black", Slot::Shoes, Rarity::Common, true),
    ],
    boosts: &[
        boost("berry_snack", BoostKind::Food, Rarity::Common, 10, None),
        boost("hearty_stew", BoostKind::Food, Rarity::Rare, 30, None),
        boost("xp_potion", BoostKind::Potion, Rarity::Rare, 60, None),
        boost(
            "great_xp_potion",
            BoostKind::Potion,
            Rarity::Epic,
            150,
            None,
        ),
        boost(
            "grand_xp_elixir",
            BoostKind::Potion,
            Rarity::Legendary,
            400,
            None,
        ),
        boost(
            "health_tonic",
            BoostKind::Booster,
            Rarity::Rare,
            2,
            Some(StatKey::Health),
        ),
        boost(
            "attack_tonic",
            BoostKind::Booster,
            Rarity::Epic,
            1,
            Some(StatKey::Attack),
        ),
        boost(
            "defense_tonic",
            BoostKind::Booster,
            Rarity::Epic,
            1,
            Some(StatKey::Defense),
        ),
        boost(
            "speed_tonic",
            BoostKind::Booster,
            Rarity::Epic,
            1,
            Some(StatKey::Speed),
        ),
    ],
    looks: LookCatalog {
        skin: &[
            "#FBE0CE", "#F4C7A4", "#E0A878", "#C68E5E", "#9C6340", "#6B4230",
        ],
        hair_color: &[
            "#2B2220", "#4E3020", "#7A4E32", "#9A4528", "#C8682E", "#E3BC6E", "#A9A6A3", "#E58AA8",
            "#4F74B8",
        ],
        underwear_color: &[
            "#F2F2EE", "#2E2F34", "#F2A0B5", "#6FA8DC", "#D9574E", "#8FD3BC", "#F6CF57", "#A98BD0",
            "#A7ABB2", "#3C5584",
        ],
        default_skin: "#F4C7A4",
        default_hair_color: "#7A4E32",
        default_underwear_color: "#F2F2EE",
    },
    clothing_chest: Some("clothing"),
    boost_chest: Some("boost"),
    // Daily quests ask only for what people do anyway (#250): cooking,
    // routines, shopping, money, meals. Nothing here asks to create a task, a
    // note or a recipe, so nobody has to make one up to finish a quest. The
    // picker prefers the kinds a person did lately; `any_activity` is the
    // catch-all for a person with few habits.
    quests: &[
        quest("cook_1", QuestKind::MealCooked, 1, "wooden"),
        quest("routine_1", QuestKind::RoutineDone, 1, "wooden"),
        quest("basket_3", QuestKind::ShoppingTicked, 3, "wooden"),
        quest("expense_1", QuestKind::ExpenseLogged, 1, "wooden"),
        quest("meal_1", QuestKind::MealPlanned, 1, "wooden"),
        quest("task_1", QuestKind::TaskDone, 1, "wooden"),
        quest("any_2", QuestKind::AnyActivity, 2, "wooden"),
        quest("routine_3", QuestKind::RoutineDone, 3, "silver"),
        quest("basket_8", QuestKind::ShoppingTicked, 8, "silver"),
        quest("expense_3", QuestKind::ExpenseLogged, 3, "silver"),
        quest("meal_3", QuestKind::MealPlanned, 3, "silver"),
        quest("task_3", QuestKind::TaskDone, 3, "silver"),
        quest("bill_1", QuestKind::BillPaid, 1, "silver"),
        quest("saving_1", QuestKind::SavingDeposited, 1, "silver"),
        quest("any_5", QuestKind::AnyActivity, 5, "silver"),
        quest("cook_2", QuestKind::MealCooked, 2, "golden"),
        quest("routine_5", QuestKind::RoutineDone, 5, "golden"),
        quest("basket_15", QuestKind::ShoppingTicked, 15, "golden"),
        quest("expense_5", QuestKind::ExpenseLogged, 5, "golden"),
        quest("task_5", QuestKind::TaskDone, 5, "golden"),
        quest("any_8", QuestKind::AnyActivity, 8, "golden"),
    ],
    tiers: ["wooden", "silver", "golden"],
    // A week of the same habit (#251). The goals are what a household that
    // keeps the habit reaches in five or six days, not seven.
    weekly_quests: &[
        quest("week_cook_4", QuestKind::MealCooked, 4, "royal"),
        quest("week_routine_12", QuestKind::RoutineDone, 12, "royal"),
        quest("week_basket_25", QuestKind::ShoppingTicked, 25, "royal"),
        quest("week_expense_10", QuestKind::ExpenseLogged, 10, "royal"),
        quest("week_meal_7", QuestKind::MealPlanned, 7, "royal"),
        quest("week_task_10", QuestKind::TaskDone, 10, "royal"),
        quest("week_any_25", QuestKind::AnyActivity, 25, "royal"),
        quest("week_cleared_5", QuestKind::DailiesCleared, 5, "royal"),
    ],
};

/// How many days back the actions of a person count as their habits.
pub const HABIT_DAYS: i64 = 14;

/// The kinds a person without habits gets quests for: things most households
/// do anyway.
pub const STARTER_KINDS: [QuestKind; 4] = [
    QuestKind::MealCooked,
    QuestKind::RoutineDone,
    QuestKind::ShoppingTicked,
    QuestKind::ExpenseLogged,
];

/// The habit an action of `kind` shows, if any: the kind a daily quest may
/// ask for. Adding to a shopping list shows a person who shops; writing a note
/// or saving a recipe shows no daily habit.
pub fn habit_of(kind: QuestKind) -> Option<QuestKind> {
    match kind {
        QuestKind::ShoppingAdded => Some(QuestKind::ShoppingTicked),
        QuestKind::NoteWritten
        | QuestKind::RecipeSaved
        | QuestKind::AnyActivity
        | QuestKind::DailiesCleared => None,
        other => Some(other),
    }
}

/// Whether `quest` belongs to the pool of `stage` of [`Catalog::daily_quests`].
fn daily_stage(stage: u8, quest: &QuestDef, habits: &[QuestKind], picked: &[&QuestDef]) -> bool {
    let fresh = picked.iter().all(|p| p.kind != quest.kind);
    let any = quest.kind == QuestKind::AnyActivity;
    let habit = !any && habits.contains(&quest.kind);
    match stage {
        0 => habit && fresh,
        1 => any && fresh,
        2 => habit,
        _ => STARTER_KINDS.contains(&quest.kind) && fresh,
    }
}

/// The Monday of the week of `day`, and the Sunday it ends on, both written
/// `YYYY-MM-DD`. None for a day that is not one.
pub fn week_of(day: &str) -> Option<(String, String)> {
    let date: jiff::civil::Date = day.parse().ok()?;
    let back = i64::from(date.weekday().to_monday_zero_offset());
    let monday = date.checked_sub(jiff::Span::new().days(back)).ok()?;
    let sunday = monday.checked_add(jiff::Span::new().days(6)).ok()?;
    Some((monday.to_string(), sunday.to_string()))
}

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

/// Whether `user` has a swapped chest on `day`: one day in three, by a hash
/// that does not depend on which quest was picked. `salt` makes two uses of it
/// independent.
fn day_in_three(user: u64, day: &str, salt: u32) -> bool {
    let mixed = seed(user, day)
        .rotate_left(salt)
        .wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (mixed >> 33).is_multiple_of(3)
}

/// The rarity a roll falls on for a chest's odds, and what is left of the roll
/// to pick an entry of that rarity with.
fn roll_rarity(chest: &ChestDef, roll: u64) -> (Rarity, u64) {
    let mut left = (roll % u64::from(ODDS_TOTAL)) as u32;
    let mut rarity = Rarity::Legendary;
    for (r, odds) in Rarity::ALL.into_iter().zip(chest.odds) {
        if left < odds {
            rarity = r;
            break;
        }
        left -= odds;
    }
    (rarity, roll / u64::from(ODDS_TOTAL))
}

/// An entry of `rarity` from `pool`, picked by `pick`. A rarity with none falls
/// back to the next lower, then to any higher.
fn pick_by_rarity<'a, T>(
    rarity: Rarity,
    pick: u64,
    pool: impl Fn(Rarity) -> Vec<&'a T>,
) -> Option<&'a T> {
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

    /// The quests of `user` on `day`: one for each tier, easiest first.
    /// `habits` are the kinds the person did lately ([`habit_of`]). A tier
    /// takes, in this order: a habit whose kind is not picked yet; the
    /// catch-all `any_activity` quest, once; a habit again (one action then
    /// counts for two quests); one of the [`STARTER_KINDS`] not picked yet.
    /// So nobody gets a quest for something they never do while they have
    /// habits, and a new person gets quests anyone can finish. While a season
    /// is on and has quests, one of them takes the place of the easiest, so a
    /// person never has more than three.
    pub fn daily_quests(&self, user: u64, day: &str, habits: &[QuestKind]) -> Vec<&QuestDef> {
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
            let pool: Vec<&QuestDef> = if seasonal.is_empty() {
                (0..4)
                    .map(|stage| {
                        self.quests
                            .iter()
                            .filter(|q| q.season.is_none() && q.chest == *tier)
                            .filter(|q| daily_stage(stage, q, habits, &picked))
                            .collect::<Vec<_>>()
                    })
                    .find(|pool| !pool.is_empty())
                    .unwrap_or_default()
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

    /// The quests of `user` for the week starting on `monday`: a harder goal
    /// for one of the person's `habits` (the catch-all when there are none),
    /// and clearing every daily quest on some days.
    pub fn weekly_quests(&self, user: u64, monday: &str, habits: &[QuestKind]) -> Vec<&QuestDef> {
        let hash = seed(user, monday).rotate_left(7);
        let goal = |q: &&QuestDef| q.kind != QuestKind::DailiesCleared;
        let mine: Vec<&QuestDef> = self
            .weekly_quests
            .iter()
            .filter(goal)
            .filter(|q| habits.contains(&q.kind))
            .collect();
        let pool: Vec<&QuestDef> = if mine.is_empty() {
            self.weekly_quests
                .iter()
                .filter(|q| q.kind == QuestKind::AnyActivity)
                .collect()
        } else {
            mine
        };
        let mut picked: Vec<&QuestDef> = Vec::new();
        if !pool.is_empty() {
            picked.push(pool[(hash % pool.len() as u64) as usize]);
        }
        picked.extend(
            self.weekly_quests
                .iter()
                .filter(|q| q.kind == QuestKind::DailiesCleared)
                .take(1),
        );
        picked
    }

    /// What a chest gives for `roll`, a number that is uniform over `u64`.
    /// The rarity comes from the chest's odds. A rarity with no creature for
    /// this chest falls back to the next lower, then to any higher. A chest
    /// that drops clothing gives no creature.
    pub fn open(&self, chest: &str, roll: u64) -> Option<&CreatureDef> {
        let chest = self
            .chest(chest)
            .filter(|c| c.drops == DropKind::Creature)?;
        let (rarity, pick) = roll_rarity(chest, roll);
        let pool = |r: Rarity| -> Vec<&CreatureDef> {
            self.creatures
                .iter()
                .filter(|c| c.rarity == r && c.season == chest.season)
                .collect()
        };
        pick_by_rarity(rarity, pick, pool)
    }

    /// What a clothing chest gives for `roll`, the same way [`Self::open`]
    /// does for creatures, but only an item the person does not own: the
    /// default-unlocked items and the keys in `owned` are never rolled. None
    /// when everything is owned. A chest of another kind gives no clothing.
    pub fn open_clothing(&self, chest: &str, roll: u64, owned: &[String]) -> Option<&ItemDef> {
        let chest = self
            .chest(chest)
            .filter(|c| c.drops == DropKind::Clothing)?;
        let (rarity, pick) = roll_rarity(chest, roll);
        let pool = |r: Rarity| -> Vec<&ItemDef> {
            self.wardrobe
                .iter()
                .filter(|e| {
                    e.rarity == r
                        && e.season == chest.season
                        && !e.default_unlocked
                        && !owned.iter().any(|o| o == e.key)
                })
                .collect()
        };
        pick_by_rarity(rarity, pick, pool)
    }

    /// What a boost chest gives for `roll`, the same way [`Self::open`] does
    /// for creatures. Any other chest gives no boost item.
    pub fn open_boost(&self, chest: &str, roll: u64) -> Option<&BoostDef> {
        let chest = self.chest(chest).filter(|c| c.drops == DropKind::Boost)?;
        let (rarity, pick) = roll_rarity(chest, roll);
        let pool = |r: Rarity| -> Vec<&BoostDef> {
            self.boosts
                .iter()
                .filter(|b| b.rarity == r && b.season == chest.season)
                .collect()
        };
        pick_by_rarity(rarity, pick, pool)
    }

    pub fn boost(&self, key: &str) -> Option<&BoostDef> {
        self.boosts.iter().find(|b| b.key == key)
    }

    pub fn item(&self, key: &str) -> Option<&ItemDef> {
        self.wardrobe.iter().find(|e| e.key == key)
    }

    /// The chest a quest gives to `user` on `day`: its own, except that a quest
    /// of the top tier gives the clothing chest on one day in three, and a
    /// quest of the middle tier the boost chest on another one day in three.
    /// The day is a fixed function of the user and the date, so it is the same
    /// on every device and for every request. The easiest tier always gives
    /// its own.
    pub fn quest_chest(&self, quest: &QuestDef, user: u64, day: &str) -> &'static str {
        if quest.season.is_some() {
            return quest.chest;
        }
        let swap = |chest: Option<&'static str>, salt: u32| {
            chest.filter(|c| self.chest(c).is_some() && day_in_three(user, day, salt))
        };
        let tier = self.tiers.iter().position(|t| *t == quest.chest);
        let swapped = match tier {
            Some(2) => swap(self.clothing_chest, 31),
            Some(1) => swap(self.boost_chest, 19),
            _ => None,
        };
        swapped.unwrap_or(quest.chest)
    }

    /// The wardrobe a page lists on `day`: what is not seasonal, what is in
    /// season, and what is in `owned`.
    pub fn wardrobe_listing<'a>(
        &'a self,
        day: &'a str,
        owned: &'a [String],
    ) -> impl Iterator<Item = &'a ItemDef> + 'a {
        self.wardrobe
            .iter()
            .filter(move |e| self.is_active(e.season, day) || owned.iter().any(|o| o == e.key))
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
    use crate::protocol::boost::Blocked;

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
        for quest in CATALOG.quests.iter().chain(CATALOG.weekly_quests) {
            assert!(CATALOG.chest(quest.chest).is_some(), "{}", quest.key);
        }
        // No weekly key is a daily one: they share a table.
        for weekly in CATALOG.weekly_quests {
            assert!(CATALOG.quests.iter().all(|q| q.key != weekly.key));
        }
        for tier in CATALOG.tiers {
            assert!(CATALOG.chest(tier).is_some());
        }
        for rarity in Rarity::ALL {
            assert!(CATALOG.creatures.iter().any(|c| c.rarity == rarity));
        }
    }

    /// Every kind a daily quest may ask for.
    const EVERY_HABIT: [QuestKind; 8] = [
        QuestKind::MealCooked,
        QuestKind::RoutineDone,
        QuestKind::ShoppingTicked,
        QuestKind::ExpenseLogged,
        QuestKind::MealPlanned,
        QuestKind::TaskDone,
        QuestKind::BillPaid,
        QuestKind::SavingDeposited,
    ];

    #[test]
    fn no_daily_quest_asks_to_make_something_up() {
        for quest in CATALOG.quests {
            assert!(
                !matches!(
                    quest.kind,
                    QuestKind::NoteWritten | QuestKind::RecipeSaved | QuestKind::ShoppingAdded
                ),
                "{}",
                quest.key
            );
            assert!(habit_of(quest.kind).is_some() || quest.kind == QuestKind::AnyActivity);
        }
        // Every tier has a catch-all and every starter kind.
        for tier in CATALOG.tiers {
            let kinds: Vec<_> = CATALOG
                .quests
                .iter()
                .filter(|q| q.chest == tier)
                .map(|q| q.kind)
                .collect();
            assert!(kinds.contains(&QuestKind::AnyActivity), "{tier}");
        }
    }

    #[test]
    fn a_person_only_gets_quests_for_what_they_do() {
        let habits = [QuestKind::MealCooked, QuestKind::RoutineDone];
        for user in 1..60 {
            for d in 1..28 {
                let day = format!("2026-12-{d:02}");
                let quests = CATALOG.daily_quests(user, &day, &habits);
                assert_eq!(quests.len(), 3);
                for q in &quests {
                    assert!(
                        habits.contains(&q.kind) || q.kind == QuestKind::AnyActivity,
                        "{}",
                        q.key
                    );
                }
            }
        }
        // One habit: that habit, the catch-all, and the habit again.
        let one = CATALOG.daily_quests(7, "2026-12-07", &[QuestKind::ExpenseLogged]);
        let kinds: Vec<_> = one.iter().map(|q| q.kind).collect();
        assert_eq!(
            kinds,
            [
                QuestKind::ExpenseLogged,
                QuestKind::AnyActivity,
                QuestKind::ExpenseLogged
            ]
        );
    }

    #[test]
    fn a_new_person_gets_quests_anyone_can_finish() {
        for user in 1..60 {
            let quests = CATALOG.daily_quests(user, "2026-12-07", &[]);
            assert_eq!(quests.len(), 3);
            assert_eq!(quests[0].kind, QuestKind::AnyActivity);
            for (i, q) in quests.iter().enumerate() {
                assert!(STARTER_KINDS.contains(&q.kind) || q.kind == QuestKind::AnyActivity);
                assert!(quests[i + 1..].iter().all(|b| b.kind != q.kind));
            }
        }
    }

    #[test]
    fn a_week_has_a_habit_goal_and_cleared_days_and_runs_monday_to_sunday() {
        assert_eq!(
            week_of("2026-12-16"),
            Some(("2026-12-14".into(), "2026-12-20".into()))
        );
        assert_eq!(
            week_of("2026-12-14"),
            Some(("2026-12-14".into(), "2026-12-20".into()))
        );
        assert_eq!(
            week_of("2027-01-03"),
            Some(("2026-12-28".into(), "2027-01-03".into()))
        );
        assert_eq!(week_of("nope"), None);
        for user in 1..40 {
            let weekly = CATALOG.weekly_quests(user, "2026-12-14", &[QuestKind::MealCooked]);
            let kinds: Vec<_> = weekly.iter().map(|q| q.kind).collect();
            assert_eq!(kinds, [QuestKind::MealCooked, QuestKind::DailiesCleared]);
            let new = CATALOG.weekly_quests(user, "2026-12-14", &[]);
            assert_eq!(new[0].kind, QuestKind::AnyActivity);
            assert_eq!(new.len(), 2);
            // A weekly chest beats every daily one.
            let xp = |key: &str| CATALOG.chest(key).unwrap().companion_experience;
            assert!(
                weekly
                    .iter()
                    .all(|q| CATALOG.tiers.iter().all(|t| xp(q.chest) > xp(t)))
            );
        }
    }

    #[test]
    fn habits_come_from_actions_that_happen_anyway() {
        assert_eq!(
            habit_of(QuestKind::ShoppingAdded),
            Some(QuestKind::ShoppingTicked)
        );
        assert_eq!(habit_of(QuestKind::NoteWritten), None);
        assert_eq!(habit_of(QuestKind::RecipeSaved), None);
        assert_eq!(habit_of(QuestKind::AnyActivity), None);
        assert_eq!(habit_of(QuestKind::MealCooked), Some(QuestKind::MealCooked));
    }

    #[test]
    fn a_day_has_three_different_quests_that_stay_the_same() {
        for user in 1..40 {
            let first = CATALOG.daily_quests(user, "2026-12-07", &EVERY_HABIT);
            assert_eq!(first.len(), 3);
            assert_eq!(
                first.iter().map(|q| q.chest).collect::<Vec<_>>(),
                CATALOG.tiers
            );
            for (i, a) in first.iter().enumerate() {
                assert!(first[i + 1..].iter().all(|b| a.kind != b.kind));
            }
            let again = CATALOG.daily_quests(user, "2026-12-07", &EVERY_HABIT);
            assert_eq!(
                first.iter().map(|q| q.key).collect::<Vec<_>>(),
                again.iter().map(|q| q.key).collect::<Vec<_>>()
            );
        }
        let days: std::collections::HashSet<Vec<&str>> = (1..28)
            .map(|d| {
                CATALOG
                    .daily_quests(1, &format!("2026-12-{d:02}"), &EVERY_HABIT)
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
                companion_experience: 0,
                drops: DropKind::Creature,
                season: None,
            },
            ChestDef {
                key: "winter",
                odds: [0, 0, 0, 10_000],
                companion_experience: 0,
                drops: DropKind::Creature,
                season: Some("winter"),
            },
        ],
        wardrobe: &[],
        boosts: &[],
        looks: CATALOG.looks,
        clothing_chest: None,
        boost_chest: None,
        creatures: &[
            creature("plain_one", Rarity::Common, Element::Fire, [1; 4], [1; 4]),
            CreatureDef {
                season: Some("winter"),
                ..creature("snow_one", Rarity::Common, Element::Water, [1; 4], [1; 4])
            },
            CreatureDef {
                season: Some("winter"),
                ..creature("snow_two", Rarity::Rare, Element::Water, [1; 4], [1; 4])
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
        weekly_quests: &[],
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
        let out = WINTER.daily_quests(1, "2026-07-01", &[QuestKind::TaskDone]);
        assert!(out.iter().all(|q| q.season.is_none()));
        let on = WINTER.daily_quests(1, "2026-12-25", &[QuestKind::TaskDone]);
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

    #[test]
    fn every_species_has_one_element_and_all_elements_are_used() {
        for element in Element::ALL {
            assert!(
                CATALOG.creatures.iter().any(|c| c.element == element),
                "{element:?} is not used"
            );
        }
        let count = |e: Element| CATALOG.creatures.iter().filter(|c| c.element == e).count();
        assert_eq!(
            (
                count(Element::Fire),
                count(Element::Water),
                count(Element::Plant)
            ),
            (7, 6, 8)
        );
        let mut keys: Vec<_> = CATALOG.creatures.iter().map(|c| c.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CATALOG.creatures.len(), "a species twice");
    }

    #[test]
    fn a_species_without_stats_or_growth_fails() {
        for c in CATALOG.creatures {
            assert!(c.base.total() > 0 && c.growth.total() > 0, "{}", c.key);
            for part in [c.base.health, c.base.attack, c.base.defense, c.base.speed] {
                assert!(part > 0, "{}", c.key);
            }
        }
    }

    #[test]
    fn higher_rarity_means_higher_stats_at_every_level() {
        for level in 1..=LEVEL_CAP {
            for (i, low) in Rarity::ALL.iter().enumerate() {
                for high in &Rarity::ALL[i + 1..] {
                    let best_low = CATALOG
                        .creatures
                        .iter()
                        .filter(|c| c.rarity == *low)
                        .map(|c| c.stats_at(level).total())
                        .max()
                        .unwrap();
                    let worst_high = CATALOG
                        .creatures
                        .iter()
                        .filter(|c| c.rarity == *high)
                        .map(|c| c.stats_at(level).total())
                        .min()
                        .unwrap();
                    assert!(best_low < worst_high, "{low:?} vs {high:?} at {level}");
                }
            }
        }
    }

    #[test]
    fn stats_grow_with_the_level_and_stop_at_the_cap() {
        let def = CATALOG.creature("kettlefox").unwrap();
        assert_eq!(def.stats_at(1), def.base);
        assert_eq!(def.stats_at(0), def.base);
        assert!(def.stats_at(2).total() > def.stats_at(1).total());
        assert_eq!(def.stats_at(LEVEL_CAP + 9), def.stats_at(LEVEL_CAP));
        assert_eq!(def.stats_at(2).attack, 18 + 2);
    }

    #[test]
    fn experience_rolls_over_levels_and_stops_at_the_cap() {
        assert_eq!(experience_to_next(1), Some(20));
        assert_eq!(experience_to_next(2), Some(25));
        assert_eq!(experience_to_next(LEVEL_CAP), None);
        let p = add_experience(1, 0, 10);
        assert_eq!((p.level, p.experience, p.gained), (1, 10, 10));
        let p = add_experience(1, 15, 10);
        assert_eq!((p.level, p.experience, p.gained), (2, 5, 10));
        // Enough for two levels at once.
        let p = add_experience(1, 0, 20 + 25 + 3);
        assert_eq!((p.level, p.experience), (3, 3));
        // Everything up to the cap, and then nothing counts.
        let all: u32 = (1..LEVEL_CAP).filter_map(experience_to_next).sum();
        assert_eq!(all, 2610);
        let p = add_experience(1, 0, all + 500);
        assert_eq!((p.level, p.experience, p.gained), (LEVEL_CAP, 0, all));
        let p = add_experience(LEVEL_CAP, 0, 80);
        assert_eq!((p.level, p.experience, p.gained), (LEVEL_CAP, 0, 0));
        // Nonsense from storage is brought into range.
        assert_eq!(add_experience(0, 0, 0).level, 1);
        assert_eq!(add_experience(99, 7, 5).level, LEVEL_CAP);
    }

    #[test]
    fn bigger_drops_give_more_experience() {
        let xp: Vec<u32> = Rarity::ALL.into_iter().map(duplicate_experience).collect();
        assert!(xp.windows(2).all(|w| w[0] < w[1]));
        let quest: Vec<u32> = CATALOG
            .tiers
            .iter()
            .map(|t| CATALOG.chest(t).unwrap().companion_experience)
            .collect();
        assert!(quest.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn the_wardrobe_has_four_slots_and_every_unlockable_slot_has_items() {
        for slot in Slot::ALL {
            assert!(
                CATALOG.wardrobe.iter().any(|e| e.slot == slot),
                "{slot:?} has no item"
            );
        }
        for rarity in [Rarity::Common, Rarity::Rare, Rarity::Epic] {
            assert!(
                CATALOG
                    .wardrobe
                    .iter()
                    .any(|e| e.rarity == rarity && !e.default_unlocked),
                "{rarity:?} has no item to find"
            );
        }
        let mut keys: Vec<_> = CATALOG.wardrobe.iter().map(|e| e.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CATALOG.wardrobe.len(), "an item twice");
    }

    #[test]
    fn exactly_the_plain_basics_and_the_hair_styles_are_unlocked_from_the_start() {
        let mut free: Vec<_> = CATALOG
            .wardrobe
            .iter()
            .filter(|e| e.default_unlocked)
            .map(|e| e.key)
            .collect();
        free.sort_unstable();
        let mut want = vec!["hair_braids", "hair_buns", "hair_short", "hair_spiky"];
        for piece in ["top_plain_tshirt", "bottom_jeans", "shoes_sneakers"] {
            want.extend(
                CATALOG
                    .wardrobe
                    .iter()
                    .map(|e| e.key)
                    .filter(|k| *k == piece || k.starts_with(&format!("{piece}_"))),
            );
        }
        want.sort_unstable();
        assert_eq!(free, want);
        assert_eq!(free.len(), 4 + 4 + 4 + 4);
        // Every other piece is locked, colour by colour.
        for key in [
            "top_hoodie",
            "top_hoodie_red",
            "top_tank",
            "bottom_briefs",
            "shoes_baby",
        ] {
            assert!(!CATALOG.item(key).unwrap().default_unlocked, "{key}");
        }
    }

    #[test]
    fn the_wardrobe_matches_the_manifest() {
        // The 3D avatar's manifest is the source of the ids, the slots and the
        // free colours; faces are in it but never part of the wardrobe.
        let manifest: serde_json::Value = serde_json::from_str(include_str!(
            "../../../apps/mobile/assets/avatar3d/export/manifest.json"
        ))
        .unwrap();
        let mut from_manifest: Vec<(String, String)> = manifest["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|i| i["slot"] != "face")
            .map(|i| {
                (
                    i["id"].as_str().unwrap().to_owned(),
                    i["slot"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        let mut ours: Vec<(String, String)> = CATALOG
            .wardrobe
            .iter()
            .map(|e| (e.key.to_owned(), e.slot.as_str().to_owned()))
            .collect();
        from_manifest.sort();
        ours.sort();
        assert_eq!(ours, from_manifest);
        let colors = |name: &str| -> Vec<String> {
            manifest["colors"][name]["options"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c.as_str().unwrap().to_owned())
                .collect()
        };
        assert_eq!(CATALOG.looks.skin, colors("skin"));
        assert_eq!(CATALOG.looks.hair_color, colors("hair"));
        assert_eq!(CATALOG.looks.underwear_color, colors("underwear"));
        assert!(CATALOG.looks.skin.contains(&CATALOG.looks.default_skin));
        assert!(
            CATALOG
                .looks
                .hair_color
                .contains(&CATALOG.looks.default_hair_color)
        );
    }

    #[test]
    fn the_clothing_chest_adds_up_and_every_rarity_with_items_can_drop() {
        let chest = CATALOG.chest("clothing").unwrap();
        assert_eq!(chest.drops, DropKind::Clothing);
        assert_eq!(chest.odds.iter().sum::<u32>(), ODDS_TOTAL);
        // Rolls 0..10000 meet every outcome of the odds exactly once. A rarity
        // with no item to find (none is legendary) falls back to a lower one.
        let mut seen = std::collections::BTreeSet::new();
        // (The roll's low part picks the rarity, the rest picks the item.)
        for roll in 0..u64::from(ODDS_TOTAL) * 64 {
            let item = CATALOG.open_clothing("clothing", roll, &[]).unwrap();
            assert!(!item.default_unlocked);
            seen.insert(item.key);
        }
        // Everything that is locked can eventually drop.
        let locked = CATALOG.wardrobe.iter().filter(|e| !e.default_unlocked);
        let locked: Vec<_> = locked.map(|e| e.key).collect();
        for key in &locked {
            assert!(seen.contains(key), "{key} never drops");
        }
        assert_eq!(seen.len(), locked.len());
    }

    #[test]
    fn the_clothing_chest_never_gives_an_owned_item_a_face_or_a_free_colour() {
        let mut owned: Vec<String> = Vec::new();
        let total = CATALOG
            .wardrobe
            .iter()
            .filter(|e| !e.default_unlocked)
            .count();
        for step in 0..total {
            let item = CATALOG
                .open_clothing("clothing", step as u64 * 7919, &owned)
                .unwrap();
            assert!(!owned.iter().any(|o| o == item.key), "{} twice", item.key);
            assert!(!item.default_unlocked);
            assert!(!item.key.starts_with("face_"));
            owned.push(item.key.to_owned());
        }
        // Everything is owned: nothing is left to give.
        assert!(CATALOG.open_clothing("clothing", 1, &owned).is_none());
    }

    #[test]
    fn hair_can_be_locked_and_then_drops_like_any_item() {
        const SET: Catalog = Catalog {
            wardrobe: &[
                item("hair_a", Slot::Hair, Rarity::Common, true),
                item("hair_b", Slot::Hair, Rarity::Common, false),
            ],
            chests: &[ChestDef {
                key: "clothing",
                odds: [10_000, 0, 0, 0],
                companion_experience: 0,
                drops: DropKind::Clothing,
                season: None,
            }],
            ..WINTER
        };
        assert_eq!(
            SET.open_clothing("clothing", 1, &[]).map(|i| i.key),
            Some("hair_b")
        );
        assert!(
            SET.open_clothing("clothing", 1, &["hair_b".to_owned()])
                .is_none()
        );
    }

    #[test]
    fn a_chest_drops_one_kind_and_never_another() {
        for chest in CATALOG.chests {
            for roll in 0..3000 {
                let creature = CATALOG.open(chest.key, roll).is_some();
                let clothing = CATALOG.open_clothing(chest.key, roll, &[]).is_some();
                let boost = CATALOG.open_boost(chest.key, roll).is_some();
                let want = match chest.drops {
                    DropKind::Creature => (true, false, false),
                    DropKind::Clothing => (false, true, false),
                    DropKind::Boost => (false, false, true),
                };
                assert_eq!((creature, clothing, boost), want, "{}", chest.key);
            }
        }
        for open in [
            CATALOG.open_clothing("missing", 1, &[]).is_some(),
            CATALOG.open_boost("missing", 1).is_some(),
        ] {
            assert!(!open);
        }
    }

    #[test]
    fn boost_items_cover_the_kinds_and_more_than_one_rarity() {
        assert!(CATALOG.boosts.len() >= 6);
        for kind in BoostKind::ALL {
            assert!(CATALOG.boosts.iter().any(|b| b.kind == kind), "{kind:?}");
        }
        for rarity in Rarity::ALL {
            assert!(
                CATALOG.boosts.iter().any(|b| b.rarity == rarity),
                "{rarity:?}"
            );
        }
        let mut keys: Vec<_> = CATALOG.boosts.iter().map(|b| b.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CATALOG.boosts.len(), "an item twice");
        for b in CATALOG.boosts {
            assert!(b.value > 0, "{}", b.key);
            // Only boosters name a stat, and every booster does.
            assert_eq!(b.stat.is_some(), b.kind == BoostKind::Booster, "{}", b.key);
            if b.kind == BoostKind::Booster {
                assert!(b.value <= STAT_BONUS_CAP);
            }
        }
        // The better the potion, the more experience.
        let potions: Vec<u32> = CATALOG
            .boosts
            .iter()
            .filter(|b| b.kind == BoostKind::Potion)
            .map(|b| b.value)
            .collect();
        assert!(potions.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn the_boost_chest_adds_up_and_every_rarity_can_drop() {
        let chest = CATALOG.chest("boost").unwrap();
        assert_eq!(chest.drops, DropKind::Boost);
        assert_eq!(chest.odds.iter().sum::<u32>(), ODDS_TOTAL);
        for (rarity, odds) in Rarity::ALL.into_iter().zip(chest.odds) {
            assert!(odds > 0, "{rarity:?} never drops");
            let count = (0..u64::from(ODDS_TOTAL))
                .filter_map(|roll| CATALOG.open_boost("boost", roll))
                .filter(|b| b.rarity == rarity)
                .count();
            assert_eq!(count as u32, odds, "{rarity:?}");
        }
    }

    #[test]
    fn food_and_potions_give_experience_and_stop_at_the_cap() {
        let stew = CATALOG.boost("hearty_stew").unwrap();
        let none = Stats::default();
        let e = apply_boost(stew, 1, 0, none);
        assert_eq!(
            (e.blocked, e.level, e.experience, e.experience_gained),
            (None, 2, 10, 30)
        );
        assert_eq!(e.bonus, none);
        // A potion can carry a creature over several levels.
        let elixir = CATALOG.boost("grand_xp_elixir").unwrap();
        let e = apply_boost(elixir, 1, 0, none);
        assert!(e.level > 4 && e.experience_gained == 400);
        // At the level cap nothing happens and nothing is changed.
        let e = apply_boost(elixir, LEVEL_CAP, 0, none);
        assert_eq!(e.blocked, Some(Blocked::MaxLevel));
        assert_eq!(
            (e.level, e.experience, e.experience_gained),
            (LEVEL_CAP, 0, 0)
        );
        // One level short of the cap: only what fits counts.
        let e = apply_boost(elixir, LEVEL_CAP - 1, 0, none);
        assert_eq!((e.blocked, e.level), (None, LEVEL_CAP));
        assert_eq!(
            e.experience_gained,
            experience_to_next(LEVEL_CAP - 1).unwrap()
        );
    }

    #[test]
    fn a_booster_adds_to_one_stat_up_to_the_cap() {
        let tonic = CATALOG.boost("attack_tonic").unwrap();
        let mut bonus = Stats::default();
        for n in 1..=STAT_BONUS_CAP {
            let e = apply_boost(tonic, 5, 3, bonus);
            assert_eq!((e.blocked, e.stat_gained), (None, 1));
            assert_eq!(e.bonus.attack, n);
            assert_eq!((e.bonus.health, e.bonus.defense, e.bonus.speed), (0, 0, 0));
            // The level and experience are not touched.
            assert_eq!((e.level, e.experience, e.experience_gained), (5, 3, 0));
            bonus = e.bonus;
        }
        let e = apply_boost(tonic, 5, 3, bonus);
        assert_eq!(e.blocked, Some(Blocked::StatCap));
        assert_eq!((e.bonus, e.stat_gained), (bonus, 0));
        // A gain bigger than the room left is cut to it.
        let health = CATALOG.boost("health_tonic").unwrap();
        let near = Stats::default().with(StatKey::Health, STAT_BONUS_CAP - 1);
        let e = apply_boost(health, 1, 0, near);
        assert_eq!(
            (e.blocked, e.stat_gained, e.bonus.health),
            (None, 1, STAT_BONUS_CAP)
        );
        // Another stat is not in the way.
        let speed = CATALOG.boost("speed_tonic").unwrap();
        assert_eq!(apply_boost(speed, 1, 0, near).stat_gained, 1);
    }

    #[test]
    fn the_middle_quest_gives_a_boost_chest_on_some_days_apart_from_clothing() {
        let tiers = CATALOG.tiers;
        let quest = |tier: &str| {
            CATALOG
                .quests
                .iter()
                .find(|q| q.chest == tier && q.season.is_none())
                .unwrap()
        };
        let (mut boost_days, mut both) = (0, 0);
        for user in 1..=3 {
            for d in 0..365 {
                let day = format!("2027-{:02}-{:02}", 1 + d / 28 % 12, 1 + d % 28);
                let middle = CATALOG.quest_chest(quest(tiers[1]), user, &day);
                let top = CATALOG.quest_chest(quest(tiers[2]), user, &day);
                assert!(middle == tiers[1] || middle == "boost");
                assert!(top == tiers[2] || top == "clothing");
                assert_eq!(CATALOG.quest_chest(quest(tiers[0]), user, &day), tiers[0]);
                boost_days += usize::from(middle == "boost");
                both += usize::from(middle == "boost" && top == "clothing");
            }
        }
        assert!((250..480).contains(&boost_days), "{boost_days}");
        // The two rules do not move together: some days have both, some only one.
        assert!(both > 0 && both < boost_days, "{both}");
    }

    #[test]
    fn the_top_quest_gives_clothing_on_some_days_by_a_fixed_rule() {
        let top = CATALOG.tiers[2];
        let quest = |tier: &str| {
            CATALOG
                .quests
                .iter()
                .find(|q| q.chest == tier && q.season.is_none())
                .unwrap()
        };
        let mut clothing_days = 0;
        for user in 1..=3 {
            for d in 0..365 {
                let day = format!("2027-{:02}-{:02}", 1 + d / 28 % 12, 1 + d % 28);
                let chest = CATALOG.quest_chest(quest(top), user, &day);
                assert_eq!(chest, CATALOG.quest_chest(quest(top), user, &day));
                clothing_days += usize::from(chest == "clothing");
                // The easiest tier always gives what it says; the middle one
                // gives its own or the boost chest.
                assert_eq!(
                    CATALOG.quest_chest(quest(CATALOG.tiers[0]), user, &day),
                    CATALOG.tiers[0]
                );
                let middle = CATALOG.quest_chest(quest(CATALOG.tiers[1]), user, &day);
                assert!(middle == CATALOG.tiers[1] || middle == "boost");
            }
        }
        // About a third of 1095 quest days.
        assert!((250..480).contains(&clothing_days), "{clothing_days}");
        // Without a clothing chest in the catalog nothing changes.
        assert_eq!(
            WINTER.quest_chest(&WINTER.quests[0], 1, "2026-07-01"),
            "plain"
        );
    }

    #[test]
    fn wardrobe_of_a_season_is_listed_while_on_or_when_owned() {
        const SET: Catalog = Catalog {
            wardrobe: &[
                item("plain", Slot::Top, Rarity::Common, false),
                ItemDef {
                    season: Some("winter"),
                    ..item("snow_hat", Slot::Hair, Rarity::Rare, false)
                },
            ],
            ..WINTER
        };
        let keys = |day: &str, owned: &[String]| -> Vec<&'static str> {
            SET.wardrobe_listing(day, owned).map(|e| e.key).collect()
        };
        assert_eq!(keys("2026-07-01", &[]), ["plain"]);
        assert_eq!(keys("2026-12-25", &[]), ["plain", "snow_hat"]);
        assert_eq!(
            keys("2026-07-01", &["snow_hat".to_owned()]),
            ["plain", "snow_hat"]
        );
    }
}
