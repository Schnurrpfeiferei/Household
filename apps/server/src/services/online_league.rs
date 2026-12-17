//! Stats, leagues and seasons from the instance's side (#284). The server
//! counts the week itself from its records and reports it only for people
//! who share their numbers; season rewards are given here once the Hub
//! confirms the claim.

use crate::protocol::UserId;
use crate::protocol::hub::{
    ClaimTier, LEAGUE, League, PlayerRef, Reward, RewardKind, SEASON, SEASON_CLAIM, STATS, Season,
    StatsReport, WeekStats,
};
use crate::quests::week_of;
use crate::repositories::OnlinePerson;

use super::house::{starter_layout, starter_owned};
use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    async fn week_stats(&self, person: &OnlinePerson) -> Result<WeekStats> {
        let (monday, sunday) = week_of(&today()).unwrap_or_default();
        let counts = self
            .store
            .week_counts(person.user, &monday, &sunday)
            .await?;
        let household = self
            .store
            .households(person.user)
            .await?
            .iter()
            .map(|h| h.id)
            .min();
        Ok(WeekStats {
            player: person.user.0,
            week: monday,
            tasks_done: counts.tasks_done,
            meals_cooked: counts.meals_cooked,
            daily_quests: counts.daily_quests,
            weekly_quests: counts.weekly_quests,
            household,
        })
    }

    /// Reports this week of `people` who share their numbers.
    async fn report(&self, people: &[OnlinePerson]) -> Result<()> {
        let mut stats = Vec::new();
        for person in people.iter().filter(|p| p.share_stats) {
            stats.push(self.week_stats(person).await?);
        }
        if stats.is_empty() {
            return Ok(());
        }
        self.hub_send::<_, serde_json::Value>(STATS, &StatsReport { stats })
            .await?;
        Ok(())
    }

    /// Reports everyone who shares, for the hourly tick. Without a connection
    /// it does nothing.
    pub async fn report_online_stats(&self) -> Result<()> {
        if self.store.online_connection().await?.is_none() {
            return Ok(());
        }
        let people = self.store.online_sharing_people().await?;
        self.report(&people).await
    }

    /// Reports the person's own numbers first, so what they see is current.
    /// A failure here is no reason to refuse the read.
    pub(super) async fn report_own(&self, person: &OnlinePerson) {
        if let Err(error) = self.report(std::slice::from_ref(person)).await {
            tracing::info!(%error, "could not report a person's week to the Hub");
        }
    }

    pub async fn online_league(&self, token: &str) -> Result<League> {
        let user = self.authenticate(token).await?;
        let person = self.online_person_of(user.id).await?;
        self.report_own(&person).await;
        self.hub_send(LEAGUE, &PlayerRef { player: user.id.0 })
            .await
    }

    pub async fn online_season(&self, token: &str) -> Result<Season> {
        let user = self.authenticate(token).await?;
        let person = self.online_person_of(user.id).await?;
        self.report_own(&person).await;
        self.hub_send(SEASON, &PlayerRef { player: user.id.0 })
            .await
    }

    /// Claims a tier of the reward track and gives the reward here.
    pub async fn claim_season_tier(&self, token: &str, tier: u32) -> Result<Reward> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let reward: Reward = self
            .hub_send(
                SEASON_CLAIM,
                &ClaimTier {
                    player: user.id.0,
                    tier,
                },
            )
            .await?;
        self.give_reward(user.id, &reward).await?;
        Ok(reward)
    }

    /// Gives what the Hub granted: a chest or a furniture piece the catalog
    /// knows. Anything else is refused rather than stored.
    pub(super) async fn give_reward(&self, user: UserId, reward: &Reward) -> Result<()> {
        match reward.kind {
            RewardKind::Chest => {
                crate::quests::CATALOG
                    .chest(&reward.key)
                    .ok_or(ServiceError::Internal)?;
                self.store.give_chest(user, &reward.key).await?;
            }
            RewardKind::Piece => {
                crate::house::piece_def(&reward.key).ok_or(ServiceError::Internal)?;
                // The house is made first, so its starter furniture is not
                // stored on top of the reward.
                self.store
                    .house(user, &starter_layout(), &starter_owned())
                    .await?;
                self.store.give_piece(user, &reward.key).await?;
            }
        }
        Ok(())
    }
}
