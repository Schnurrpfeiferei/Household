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
    /// What the chest drops: creatures or equipment, never both.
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

/// A piece of avatar equipment. Like a creature it is data: a holiday set is
/// more entries with a season.
#[derive(Debug, Clone, Copy)]
pub struct EquipmentDef {
    pub key: &'static str,
    pub slot: Slot,
    pub rarity: Rarity,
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

/// The values of the base look of an avatar, by key. The app draws them. The
/// first of each is the default of a new person.
#[derive(Debug, Clone, Copy)]
pub struct LookCatalog {
    pub skin: &'static [&'static str],
    pub hair_style: &'static [&'static str],
    pub hair_color: &'static [&'static str],
    pub face: &'static [&'static str],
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
    pub equipment: &'static [EquipmentDef],
    pub boosts: &'static [BoostDef],
    pub looks: LookCatalog,
    /// The chest a top-tier quest gives on some days, instead of its own.
    pub equipment_chest: Option<&'static str>,
    /// The chest a middle-tier quest gives on some days, instead of its own.
    pub boost_chest: Option<&'static str>,
    pub quests: &'static [QuestDef],
    /// The chests of the three daily quests, easiest first.
    pub tiers: [&'static str; 3],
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

const fn item(key: &'static str, slot: Slot, rarity: Rarity) -> EquipmentDef {
    EquipmentDef {
        key,
        slot,
        rarity,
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
        // Avatar equipment only. A top-tier quest gives it on one day in three.
        ChestDef {
            key: "equipment",
            odds: [5500, 3000, 1300, 200],
            companion_experience: 40,
            drops: DropKind::Equipment,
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
    equipment: &[
        item("cap", Slot::Head, Rarity::Common),
        item("chef_hat", Slot::Head, Rarity::Rare),
        item("crown", Slot::Head, Rarity::Legendary),
        item("round_glasses", Slot::Face, Rarity::Common),
        item("sunglasses", Slot::Face, Rarity::Rare),
        item("star_shades", Slot::Face, Rarity::Epic),
        item("tshirt", Slot::Outfit, Rarity::Common),
        item("apron", Slot::Outfit, Rarity::Rare),
        item("cape", Slot::Outfit, Rarity::Epic),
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
        skin: &["light", "fair", "tan", "brown", "deep"],
        hair_style: &["short", "long", "curly", "bun", "bald"],
        hair_color: &["black", "brown", "blonde", "red", "gray"],
        face: &["smile", "grin", "calm"],
    },
    equipment_chest: Some("equipment"),
    boost_chest: Some("boost"),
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
    /// this chest falls back to the next lower, then to any higher. A chest
    /// that drops equipment gives no creature.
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

    /// What an equipment chest gives for `roll`, the same way [`Self::open`]
    /// does for creatures. A chest that drops creatures gives no equipment.
    pub fn open_equipment(&self, chest: &str, roll: u64) -> Option<&EquipmentDef> {
        let chest = self
            .chest(chest)
            .filter(|c| c.drops == DropKind::Equipment)?;
        let (rarity, pick) = roll_rarity(chest, roll);
        let pool = |r: Rarity| -> Vec<&EquipmentDef> {
            self.equipment
                .iter()
                .filter(|e| e.rarity == r && e.season == chest.season)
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

    pub fn item(&self, key: &str) -> Option<&EquipmentDef> {
        self.equipment.iter().find(|e| e.key == key)
    }

    /// The chest a quest gives to `user` on `day`: its own, except that a quest
    /// of the top tier gives the equipment chest on one day in three, and a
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
            Some(2) => swap(self.equipment_chest, 31),
            Some(1) => swap(self.boost_chest, 19),
            _ => None,
        };
        swapped.unwrap_or(quest.chest)
    }

    /// The equipment a collection page lists on `day`: what is not seasonal,
    /// what is in season, and what is in `owned`.
    pub fn equipment_collection<'a>(
        &'a self,
        day: &'a str,
        owned: &'a [String],
    ) -> impl Iterator<Item = &'a EquipmentDef> + 'a {
        self.equipment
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
        equipment: &[],
        boosts: &[],
        looks: CATALOG.looks,
        equipment_chest: None,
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
    fn equipment_has_three_slots_and_every_rarity() {
        for slot in Slot::ALL {
            assert!(
                CATALOG.equipment.iter().any(|e| e.slot == slot),
                "{slot:?} has no item"
            );
        }
        for rarity in Rarity::ALL {
            assert!(
                CATALOG.equipment.iter().any(|e| e.rarity == rarity),
                "{rarity:?} has no item"
            );
        }
        assert!(CATALOG.equipment.len() >= 6);
        let mut keys: Vec<_> = CATALOG.equipment.iter().map(|e| e.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CATALOG.equipment.len(), "an item twice");
    }

    #[test]
    fn the_look_options_are_there_and_unique() {
        let looks = CATALOG.looks;
        for options in [looks.skin, looks.hair_style, looks.hair_color, looks.face] {
            assert!(options.len() >= 3);
            let mut sorted = options.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), options.len());
        }
    }

    #[test]
    fn the_equipment_chest_adds_up_and_every_rarity_can_drop() {
        let chest = CATALOG.chest("equipment").unwrap();
        assert_eq!(chest.drops, DropKind::Equipment);
        assert_eq!(chest.odds.iter().sum::<u32>(), ODDS_TOTAL);
        // Rolls 0..10000 meet every outcome of the odds exactly once, so every
        // rarity with odds drops, in the share of its odds.
        for (rarity, odds) in Rarity::ALL.into_iter().zip(chest.odds) {
            assert!(odds > 0, "{rarity:?} never drops");
            let count = (0..u64::from(ODDS_TOTAL))
                .filter_map(|roll| CATALOG.open_equipment("equipment", roll))
                .filter(|e| e.rarity == rarity)
                .count();
            assert_eq!(count as u32, odds, "{rarity:?}");
        }
    }

    #[test]
    fn a_chest_drops_one_kind_and_never_another() {
        for chest in CATALOG.chests {
            for roll in 0..3000 {
                let creature = CATALOG.open(chest.key, roll).is_some();
                let equipment = CATALOG.open_equipment(chest.key, roll).is_some();
                let boost = CATALOG.open_boost(chest.key, roll).is_some();
                let want = match chest.drops {
                    DropKind::Creature => (true, false, false),
                    DropKind::Equipment => (false, true, false),
                    DropKind::Boost => (false, false, true),
                };
                assert_eq!((creature, equipment, boost), want, "{}", chest.key);
            }
        }
        for open in [
            CATALOG.open_equipment("missing", 1).is_some(),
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
    fn the_middle_quest_gives_a_boost_chest_on_some_days_apart_from_equipment() {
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
                assert!(top == tiers[2] || top == "equipment");
                assert_eq!(CATALOG.quest_chest(quest(tiers[0]), user, &day), tiers[0]);
                boost_days += usize::from(middle == "boost");
                both += usize::from(middle == "boost" && top == "equipment");
            }
        }
        assert!((250..480).contains(&boost_days), "{boost_days}");
        // The two rules do not move together: some days have both, some only one.
        assert!(both > 0 && both < boost_days, "{both}");
    }

    #[test]
    fn the_top_quest_gives_equipment_on_some_days_by_a_fixed_rule() {
        let top = CATALOG.tiers[2];
        let quest = |tier: &str| {
            CATALOG
                .quests
                .iter()
                .find(|q| q.chest == tier && q.season.is_none())
                .unwrap()
        };
        let mut equipment_days = 0;
        for user in 1..=3 {
            for d in 0..365 {
                let day = format!("2027-{:02}-{:02}", 1 + d / 28 % 12, 1 + d % 28);
                let chest = CATALOG.quest_chest(quest(top), user, &day);
                assert_eq!(chest, CATALOG.quest_chest(quest(top), user, &day));
                equipment_days += usize::from(chest == "equipment");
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
        assert!((250..480).contains(&equipment_days), "{equipment_days}");
        // Without an equipment chest in the catalog nothing changes.
        assert_eq!(
            WINTER.quest_chest(&WINTER.quests[0], 1, "2026-07-01"),
            "plain"
        );
    }

    #[test]
    fn equipment_of_a_season_is_listed_while_on_or_when_owned() {
        const SET: Catalog = Catalog {
            equipment: &[
                EquipmentDef {
                    key: "plain",
                    slot: Slot::Head,
                    rarity: Rarity::Common,
                    season: None,
                },
                EquipmentDef {
                    key: "snow_hat",
                    slot: Slot::Head,
                    rarity: Rarity::Rare,
                    season: Some("winter"),
                },
            ],
            ..WINTER
        };
        let keys = |day: &str, owned: &[String]| -> Vec<&'static str> {
            SET.equipment_collection(day, owned)
                .map(|e| e.key)
                .collect()
        };
        assert_eq!(keys("2026-07-01", &[]), ["plain"]);
        assert_eq!(keys("2026-12-25", &[]), ["plain", "snow_hat"]);
        assert_eq!(
            keys("2026-07-01", &["snow_hat".to_owned()]),
            ["plain", "snow_hat"]
        );
    }
}
