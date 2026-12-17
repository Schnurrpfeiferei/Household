//! Async PvP from the instance's side (#283): the person picks species, the
//! server builds the snapshot from its own data and the Hub does the rest.

use crate::hub::pvp::experience_for;
use crate::protocol::UserId;
use crate::protocol::battle::TEAM_SIZE;
use crate::protocol::hub::{
    ARENA, Arena, Board, DUEL, DUEL_GET, Duel, DuelRef, LEADERBOARD, Leaderboard, LeaderboardQuery,
    PlayerRef, Scope, SnapshotCreature, TEAM, TeamSnapshot,
};
use crate::protocol::online::SetTeam;
use crate::quests::CATALOG;
use crate::repositories::OnlinePerson;

use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    /// The person behind a request, who must have opted in.
    pub(super) async fn online_person_of(&self, user: UserId) -> Result<OnlinePerson> {
        self.store
            .online_person(user)
            .await?
            .ok_or(ServiceError::NotOptedIn)
    }

    /// The snapshot of `species` as this server has them now.
    pub(super) async fn snapshot(&self, user: UserId, species: &[String]) -> Result<TeamSnapshot> {
        if species.is_empty() || species.len() > TEAM_SIZE {
            return Err(ServiceError::BadRequest);
        }
        let owned = self.store.owned_creatures(user).await?;
        let mut team = Vec::with_capacity(species.len());
        for key in species {
            let creature = owned
                .iter()
                .find(|c| &c.species == key)
                .ok_or(ServiceError::NotFound)?;
            let def = CATALOG
                .creature(&creature.species)
                .ok_or(ServiceError::NotFound)?;
            team.push(SnapshotCreature {
                species: creature.species.clone(),
                level: creature.level,
                bonus: creature.bonus,
                stats: def.stats_at(creature.level).plus(creature.bonus),
            });
        }
        let collection_experience = owned
            .iter()
            .map(|c| experience_for(c.level) + u64::from(c.experience))
            .sum();
        Ok(TeamSnapshot {
            player: user.0,
            team,
            collection_experience,
        })
    }

    /// Saves the team others fight.
    pub async fn set_online_team(&self, token: &str, request: SetTeam) -> Result<Arena> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let snapshot = self.snapshot(user.id, &request.species).await?;
        let arena: Arena = self.hub_send(TEAM, &snapshot).await?;
        self.store
            .set_online_team(user.id, &request.species)
            .await?;
        Ok(arena)
    }

    pub async fn online_arena(&self, token: &str) -> Result<Arena> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(ARENA, &PlayerRef { player: user.id.0 }).await
    }

    /// Fights someone. The saved team is sent again first, so the Hub fights
    /// with today's levels.
    pub async fn online_fight(&self, token: &str) -> Result<Duel> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let species = self.store.online_team(user.id).await?;
        if species.is_empty() {
            return Err(ServiceError::BadRequest);
        }
        let snapshot = self.snapshot(user.id, &species).await?;
        self.hub_send::<_, Arena>(TEAM, &snapshot).await?;
        self.hub_send(DUEL, &PlayerRef { player: user.id.0 }).await
    }

    pub async fn online_duel(&self, token: &str, duel: u64) -> Result<Duel> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            DUEL_GET,
            &DuelRef {
                player: user.id.0,
                duel,
            },
        )
        .await
    }

    pub async fn online_leaderboard(
        &self,
        token: &str,
        board: Board,
        scope: Scope,
    ) -> Result<Leaderboard> {
        let user = self.authenticate(token).await?;
        let person = self.online_person_of(user.id).await?;
        if !board.verified() {
            self.report_own(&person).await;
        }
        self.hub_send(
            LEADERBOARD,
            &LeaderboardQuery {
                player: user.id.0,
                board,
                scope,
            },
        )
        .await
    }
}
