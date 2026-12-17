//! Async PvP at the Hub (#283): saved teams, duels the Hub fights with the
//! shared battle engine, ratings and the PvP board.

use crate::battle;
use crate::hub::pvp::{check_growth, check_team, fighters, flip, rating_change};
use crate::hub::season::{POINTS_DUEL_DRAW, POINTS_DUEL_LOSS, POINTS_DUEL_WIN};
use crate::protocol::battle::{BattleEvent, Outcome};
use crate::protocol::hub::{
    Arena, Board, DUELS_PER_DAY, Duel, DuelRef, DuelSummary, LEADERBOARD_SIZE, Leaderboard,
    LeaderboardEntry, LeaderboardQuery, PlayerRef, Scope, TeamSnapshot,
};
use crate::repositories::{BoardRow, HubPlayer, NewDuel, StoredDuel};

use super::hub::{HubCaller, answer, parse};
use super::{HouseholdService, Result, ServiceError};

/// How many duels the arena lists.
const RECENT_DUELS: u32 = 20;

/// A random seed for a duel. The instance never sees or picks it.
pub(super) fn seed() -> u64 {
    let mut bytes = [0_u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        return crate::protocol::Uuid::new_v4().as_u64_pair().0;
    }
    u64::from_le_bytes(bytes)
}

/// A duel as `player` sees it: side 0 is always theirs.
fn duel_view(duel: StoredDuel, player: u64, rating: i32) -> Duel {
    let attacked = duel.attacker == player;
    let summary = DuelSummary {
        id: duel.id,
        at_ms: duel.at_ms,
        attacked,
        opponent: if attacked {
            duel.defender_name.clone()
        } else {
            duel.attacker_name.clone()
        },
        opponent_instance: if attacked {
            duel.defender_instance.clone()
        } else {
            duel.attacker_instance.clone()
        },
        outcome: if attacked {
            duel.outcome
        } else {
            flip(duel.outcome)
        },
        ranked: duel.ranked,
        rating_change: if attacked {
            duel.attacker_change
        } else {
            duel.defender_change
        },
    };
    let (you, foe, events) = if attacked {
        (duel.you, duel.foe, duel.events)
    } else {
        let events = duel
            .events
            .into_iter()
            .map(|e| BattleEvent {
                side: 1 - e.side.min(1),
                ..e
            })
            .collect();
        (duel.foe, duel.you, events)
    };
    Duel {
        summary,
        you,
        foe,
        events,
        rating,
    }
}

/// Ranks `rows` (best first) into a board for `player`.
pub(super) fn ranked_board(
    board: Board,
    scope: Scope,
    rows: Vec<BoardRow>,
    player: u64,
) -> Leaderboard {
    let mut top = Vec::new();
    let mut you = None;
    let mut rank = 0;
    let mut last = None;
    for (index, row) in rows.into_iter().enumerate() {
        // Equal values share a place.
        if last != Some(row.value) {
            rank = u32::try_from(index).unwrap_or(u32::MAX) + 1;
            last = Some(row.value);
        }
        let entry = LeaderboardEntry {
            rank,
            name: row.name,
            instance: row.instance,
            value: row.value,
            you: row.player == player,
        };
        if entry.you {
            you = Some(entry.clone());
        }
        if top.len() < LEADERBOARD_SIZE as usize {
            top.push(entry);
        }
    }
    Leaderboard {
        board,
        scope,
        verified: board.verified(),
        top,
        you,
    }
}

impl HouseholdService {
    /// The person of the calling instance at the Hub; they must have opted in.
    pub(super) async fn hub_player_for(&self, caller: &HubCaller, local: u64) -> Result<HubPlayer> {
        self.store
            .hub_player_of(caller.instance.id, local)
            .await?
            .ok_or(ServiceError::NotOptedIn)
    }

    /// Refuses data that cannot be true, and notes it against the instance.
    pub(super) async fn implausible(
        &self,
        caller: &HubCaller,
        reason: &'static str,
    ) -> ServiceError {
        if let Err(error) = self.store.hub_flag(caller.instance.id, reason).await {
            tracing::error!(%error, "could not note a failed plausibility check");
        }
        tracing::info!(
            instance = caller.instance.id,
            reason,
            "implausible data from an instance"
        );
        ServiceError::Implausible(reason)
    }

    pub(super) async fn hub_pvp_call(
        &self,
        caller: &HubCaller,
        method: &str,
        body: &[u8],
    ) -> Result<Option<serde_json::Value>> {
        use crate::protocol::hub::{ARENA, DUEL, DUEL_GET, LEADERBOARD, TEAM};
        Ok(Some(match method {
            TEAM => {
                let snapshot: TeamSnapshot = parse(body)?;
                answer(&self.hub_save_team(caller, snapshot).await?)?
            }
            ARENA => {
                let request: PlayerRef = parse(body)?;
                let player = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_arena(caller, player.id).await?)?
            }
            DUEL => {
                let request: PlayerRef = parse(body)?;
                let player = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_duel(caller, player.id).await?)?
            }
            DUEL_GET => {
                let request: DuelRef = parse(body)?;
                let player = self.hub_player_for(caller, request.player).await?;
                let duel = self
                    .store
                    .hub_duel(request.duel)
                    .await?
                    .filter(|d| d.attacker == player.id || d.defender == player.id)
                    .ok_or(ServiceError::NotFound)?;
                let rating = self.store.hub_rating(player.id).await?.rating;
                answer(&duel_view(duel, player.id, rating))?
            }
            LEADERBOARD => {
                let query: LeaderboardQuery = parse(body)?;
                let player = self.hub_player_for(caller, query.player).await?;
                answer(&self.hub_leaderboard(caller, player.id, query).await?)?
            }
            _ => return Ok(None),
        }))
    }

    async fn hub_save_team(&self, caller: &HubCaller, snapshot: TeamSnapshot) -> Result<Arena> {
        let player = self.hub_player_for(caller, snapshot.player).await?;
        if let Err(reason) = check_team(&snapshot.team, snapshot.collection_experience) {
            return Err(self.implausible(caller, reason).await);
        }
        if let Some(before) = self.store.hub_team(player.id).await?
            && let Err(reason) = check_growth(
                before.collection_experience,
                before.updated_at_ms,
                snapshot.collection_experience,
                caller.now_ms,
            )
        {
            return Err(self.implausible(caller, reason).await);
        }
        self.store
            .hub_save_team(player.id, &snapshot.team, snapshot.collection_experience)
            .await?;
        self.hub_arena(caller, player.id).await
    }

    async fn hub_arena(&self, caller: &HubCaller, player: u64) -> Result<Arena> {
        let rating = self.store.hub_rating(player).await?;
        let team = self
            .store
            .hub_team(player)
            .await?
            .map(|t| t.team)
            .unwrap_or_default();
        let recent = self
            .store
            .hub_recent_duels(player, RECENT_DUELS)
            .await?
            .into_iter()
            .map(|d| duel_view(d, player, rating.rating).summary)
            .collect();
        Ok(Arena {
            team,
            rating: rating.rating,
            wins: rating.wins,
            losses: rating.losses,
            draws: rating.draws,
            duels_today: self.store.hub_duels_today(player).await?,
            duels_per_day: DUELS_PER_DAY,
            ranked: caller.instance.ranked(caller.now_ms),
            recent,
        })
    }

    /// Fights the saved team of someone near the person's rating. The Hub
    /// picks the opponent and the seed, and fights with its own numbers.
    async fn hub_duel(&self, caller: &HubCaller, player: u64) -> Result<Duel> {
        let mine = self
            .store
            .hub_team(player)
            .await?
            .ok_or(ServiceError::BadRequest)?;
        if self.store.hub_duels_today(player).await? >= DUELS_PER_DAY {
            return Err(ServiceError::DailyLimit);
        }
        let rating = self.store.hub_rating(player).await?;
        let opponents = self.store.hub_opponents(player, rating.rating).await?;
        if opponents.is_empty() {
            return Err(ServiceError::NotFound);
        }
        let roll = seed();
        let defender = opponents[usize::try_from(roll % opponents.len() as u64).unwrap_or(0)];
        let theirs = self
            .store
            .hub_team(defender)
            .await?
            .ok_or(ServiceError::NotFound)?;
        let defender_player = self
            .store
            .hub_player(defender)
            .await?
            .ok_or(ServiceError::NotFound)?;
        let defender_ranked = self
            .store
            .hub_instance(defender_player.instance_id)
            .await?
            .is_some_and(|i| i.ranked(caller.now_ms));
        let ranked = caller.instance.ranked(caller.now_ms) && defender_ranked;
        let you = fighters(&mine.team);
        let foe = fighters(&theirs.team);
        let (state, events) = battle::simulate(you.clone(), foe.clone(), seed());
        let outcome = state.outcome.unwrap_or(Outcome::Draw);
        let (attacker_change, defender_change) = if ranked {
            let theirs = self.store.hub_rating(defender).await?.rating;
            (
                rating_change(rating.rating, theirs, outcome),
                rating_change(theirs, rating.rating, flip(outcome)),
            )
        } else {
            (0, 0)
        };
        let id = self
            .store
            .hub_record_duel(NewDuel {
                attacker: player,
                defender,
                outcome,
                ranked,
                attacker_change,
                defender_change,
                you: &you,
                foe: &foe,
                events: &events,
            })
            .await?;
        let points = match outcome {
            Outcome::Won => POINTS_DUEL_WIN,
            Outcome::Draw => POINTS_DUEL_DRAW,
            Outcome::Lost | Outcome::Fled => POINTS_DUEL_LOSS,
        };
        self.hub_award(player, "duel", &id.to_string(), points)
            .await;
        let duel = self
            .store
            .hub_duel(id)
            .await?
            .ok_or(ServiceError::Internal)?;
        Ok(duel_view(duel, player, rating.rating + attacker_change))
    }

    async fn hub_leaderboard(
        &self,
        caller: &HubCaller,
        player: u64,
        query: LeaderboardQuery,
    ) -> Result<Leaderboard> {
        let instance = (query.scope == Scope::Instance).then_some(caller.instance.id);
        let rows = match query.board {
            Board::Pvp => self.store.hub_pvp_board(instance).await?,
            Board::TasksDone | Board::MealsCooked | Board::QuestsDone => {
                self.store
                    .hub_stat_board(query.board, &super::hub_league::this_week(), instance)
                    .await?
            }
            Board::Season => {
                let (season, _) = super::hub_league::this_season();
                self.store.hub_season_board(&season, instance).await?
            }
            Board::Raid => self.hub_raid_rows(instance).await?,
        };
        Ok(ranked_board(query.board, query.scope, rows, player))
    }
}
