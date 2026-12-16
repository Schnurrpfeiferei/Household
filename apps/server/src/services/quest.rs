//! Daily quests, chests and creatures. The server decides everything here:
//! which quests a person has, what counts towards them, and what a chest
//! gives. A request names a chest to open and nothing else.

use crate::protocol::UserId;
use crate::protocol::Uuid;
use crate::protocol::quest::{
    ChestsResponse, Creature, CreaturesResponse, DropKind, OpenedChest, QuestKind, QuestsResponse,
    SetCompanionRequest,
};
use crate::quests::{CATALOG, Catalog, HABIT_DAYS, experience_to_next, habit_of, week_of};
use crate::repositories::NewQuest;

use super::{HouseholdService, Result, ServiceError};

/// The quest day of now: the UTC calendar day, as `YYYY-MM-DD`.
pub fn today() -> String {
    jiff::Timestamp::now()
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date()
        .to_string()
}

impl HouseholdService {
    /// Stores today's quests for `user` if that has not happened yet.
    /// The picks depend on habits, which change during the day, so a day
    /// that has quests keeps them. Two first requests that race pick the
    /// same, and storage keeps one of each.
    async fn ensure_quests(&self, user: UserId, day: &str) -> Result<()> {
        let stored = self.store.quests_on(user, day).await?;
        if !stored.quests.is_empty() && !stored.weekly.is_empty() {
            return Ok(());
        }
        let habits = self.habits(user, day).await?;
        if stored.weekly.is_empty()
            && let Some((monday, _)) = week_of(day)
        {
            let weekly: Vec<NewQuest> = CATALOG
                .weekly_quests(user.0, &monday, &habits)
                .into_iter()
                .map(|q| NewQuest {
                    key: q.key,
                    kind: q.kind,
                    goal: q.goal,
                    chest: q.chest,
                })
                .collect();
            self.store
                .ensure_week_quests(user, &monday, &weekly)
                .await?;
        }
        if !stored.quests.is_empty() {
            return Ok(());
        }
        let picked: Vec<NewQuest> = CATALOG
            .daily_quests(user.0, day, &habits)
            .into_iter()
            .map(|q| NewQuest {
                key: q.key,
                kind: q.kind,
                goal: q.goal,
                chest: CATALOG.quest_chest(q, user.0, day),
            })
            .collect();
        Ok(self.store.ensure_quests(user, day, &picked).await?)
    }

    /// The kinds of quest `user` showed a habit for in the [`HABIT_DAYS`]
    /// before `day`.
    async fn habits(&self, user: UserId, day: &str) -> Result<Vec<QuestKind>> {
        let Ok(date) = day.parse::<jiff::civil::Date>() else {
            return Ok(Vec::new());
        };
        let since = date
            .checked_sub(jiff::Span::new().days(HABIT_DAYS))
            .unwrap_or(date)
            .to_string();
        let mut habits: Vec<QuestKind> = Vec::new();
        for kind in self.store.quest_kinds_since(user, &since).await? {
            if let Some(habit) = QuestKind::parse(&kind).and_then(habit_of)
                && !habits.contains(&habit)
            {
                habits.push(habit);
            }
        }
        Ok(habits)
    }

    /// Counts a change the person just made towards today's quests. `reference`
    /// is the id of what changed, so that the same thing counts once a day. A
    /// failure is logged and never fails the change itself.
    pub(super) async fn quest_event(&self, user: UserId, kind: QuestKind, reference: u64) {
        let day = today();
        let result = async {
            self.ensure_quests(user, &day).await?;
            self.store
                .record_quest_event(user, &day, kind, reference)
                .await
                .map_err(ServiceError::from)
        }
        .await;
        if let Err(error) = result {
            tracing::error!(%error, "could not count a quest event");
        }
    }

    /// Today's quests and how far each one is.
    pub async fn quests(&self, token: &str) -> Result<QuestsResponse> {
        let user = self.authenticate(token).await?;
        let day = today();
        self.ensure_quests(user.id, &day).await?;
        Ok(self.store.quests_on(user.id, &day).await?)
    }

    /// The chests the person has not opened yet.
    pub async fn chests(&self, token: &str) -> Result<ChestsResponse> {
        let user = self.authenticate(token).await?;
        let mut chests = self.store.waiting_chests(user.id).await?;
        for chest in &mut chests {
            chest.season = CATALOG
                .chest(&chest.key)
                .and_then(|c| c.season)
                .map(str::to_owned);
            chest.drops = drop_kind(&chest.key).as_str().to_owned();
        }
        Ok(ChestsResponse { chests })
    }

    /// Opens a chest. The roll is made here; a chest that was opened gives the
    /// same creature again.
    pub async fn open_chest(&self, token: &str, chest: u64) -> Result<OpenedChest> {
        let user = self.authenticate(token).await?;
        let key = self.store.chest_key(user.id, chest).await?;
        match drop_kind(&key) {
            DropKind::Clothing => return self.open_clothing(user.id, chest).await,
            DropKind::Boost => return self.open_boost(user.id, chest, &key).await,
            DropKind::Creature => {}
        }
        self.open_creature(user.id, chest, &key).await
    }

    /// Opens a clothing chest: it unlocks one item the person does not own.
    /// The roll is made here; a chest that was opened gives the same item
    /// again. A person who owns everything gets a creature instead, from the
    /// top tier's chest, so that the chest is never empty.
    async fn open_clothing(&self, user: UserId, chest: u64) -> Result<OpenedChest> {
        let roll = Uuid::new_v4().as_u128() as u64;
        let Some(opened) = self.store.open_clothing_chest(user, chest, roll).await? else {
            return self.open_creature(user, chest, CATALOG.tiers[2]).await;
        };
        let def = CATALOG.item(&opened.item);
        Ok(OpenedChest {
            chest: opened.chest,
            chest_key: opened.chest_key,
            kind: DropKind::Clothing.as_str().to_owned(),
            species: String::new(),
            rarity: opened.rarity,
            element: String::new(),
            season: def.and_then(|d| d.season).map(str::to_owned),
            is_new: opened.is_new,
            count: opened.count,
            experience_gained: 0,
            level: 1,
            leveled_up: false,
            experience: 0,
            next_level_experience: experience_to_next(1),
            slot: def.map(|d| d.slot.as_str().to_owned()),
            item: Some(opened.item),
        })
    }

    /// Opens a chest as a creature chest of kind `key`.
    async fn open_creature(&self, user: UserId, chest: u64, key: &str) -> Result<OpenedChest> {
        // A chest of a kind the catalog dropped still opens, from the first.
        let roll = Uuid::new_v4().as_u128() as u64;
        let drop = CATALOG
            .open(key, roll)
            .or_else(|| {
                CATALOG
                    .chests
                    .first()
                    .and_then(|c| CATALOG.open(c.key, roll))
            })
            .ok_or(ServiceError::Internal)?;
        let mut opened = self
            .store
            .open_chest(user, chest, drop.key, drop.rarity)
            .await?;
        opened.next_level_experience = experience_to_next(opened.level);
        let def = CATALOG.creature(&opened.species);
        opened.season = def.and_then(|c| c.season).map(str::to_owned);
        opened.element = def.map_or("unknown", |c| c.element.as_str()).to_owned();
        opened.kind = DropKind::Creature.as_str().to_owned();
        Ok(opened)
    }

    /// Opens a chest of boost items. The roll is made here; a chest that was
    /// opened gives the same item again.
    async fn open_boost(&self, user: UserId, chest: u64, key: &str) -> Result<OpenedChest> {
        let roll = Uuid::new_v4().as_u128() as u64;
        let drop = CATALOG
            .open_boost(key, roll)
            .ok_or(ServiceError::Internal)?;
        let opened = self
            .store
            .open_boost_chest(user, chest, drop.key, drop.rarity)
            .await?;
        let def = CATALOG.boost(&opened.item);
        Ok(OpenedChest {
            chest: opened.chest,
            chest_key: opened.chest_key,
            kind: DropKind::Boost.as_str().to_owned(),
            species: String::new(),
            rarity: opened.rarity,
            element: String::new(),
            season: def.and_then(|d| d.season).map(str::to_owned),
            is_new: opened.is_new,
            count: opened.count,
            experience_gained: 0,
            level: 1,
            leveled_up: false,
            experience: 0,
            next_level_experience: experience_to_next(1),
            slot: None,
            item: Some(opened.item),
        })
    }

    /// The collection: every creature that can be found now, with how many the
    /// person has (0 when none), and the owned ones that cannot be found now.
    pub async fn creatures(&self, token: &str) -> Result<CreaturesResponse> {
        let user = self.authenticate(token).await?;
        Ok(CreaturesResponse {
            creatures: self.creatures_of(user.id).await?,
        })
    }

    /// The collection of `user`.
    pub(super) async fn creatures_of(&self, user: UserId) -> Result<Vec<Creature>> {
        let owned = self.store.owned_creatures(user).await?;
        Ok(collection(&CATALOG, &today(), owned))
    }

    /// Picks the creature that gets the experience of daily play. Only the
    /// species the person owns can be picked; `None` picks none. Returns the
    /// collection as it is now.
    pub async fn set_companion(
        &self,
        token: &str,
        request: SetCompanionRequest,
    ) -> Result<CreaturesResponse> {
        let user = self.authenticate(token).await?;
        self.store
            .set_companion(user.id, request.species.as_deref())
            .await?;
        self.creatures(token).await
    }
}

/// What a chest of `key` drops. A kind the catalog dropped still opens, and gives
/// a creature.
fn drop_kind(key: &str) -> DropKind {
    CATALOG.chest(key).map_or(DropKind::Creature, |c| c.drops)
}

fn collection(catalog: &Catalog, day: &str, owned: Vec<Creature>) -> Vec<Creature> {
    let keys: Vec<String> = owned.iter().map(|c| c.species.clone()).collect();
    let mut out: Vec<Creature> = catalog
        .collection(day, &keys)
        .map(|def| {
            let mine = owned.iter().find(|c| c.species == def.key);
            let level = mine.map_or(1, |c| c.level);
            let bonus = mine.map(|c| c.bonus).unwrap_or_default();
            Creature {
                species: def.key.to_owned(),
                rarity: def.rarity,
                element: def.element.as_str().to_owned(),
                count: mine.map_or(0, |c| c.count),
                season: def.season.map(str::to_owned),
                first_at_ms: mine.and_then(|c| c.first_at_ms),
                level,
                experience: mine.map_or(0, |c| c.experience),
                next_level_experience: experience_to_next(level),
                stats: def.stats_at(level).plus(bonus),
                bonus,
                companion: mine.is_some_and(|c| c.companion),
            }
        })
        .collect();
    // Something owned that the catalog no longer has still belongs to the person.
    for creature in owned {
        if catalog.creature(&creature.species).is_none() {
            out.push(Creature {
                element: "unknown".to_owned(),
                next_level_experience: experience_to_next(creature.level),
                ..creature
            });
        }
    }
    out
}
