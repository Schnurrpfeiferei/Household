//! Dungeons and battles (#259). The server owns everything: who fights, what
//! each turn does and what a win gives. A request names a dungeon, a floor, a
//! team and, each turn, one action.

use std::collections::HashSet;

use crate::battle::{BattleState, allowed, choose_action, resolve_turn};
use crate::dungeons::{DUNGEONS, DungeonDef, dungeon};
use crate::protocol::battle::{
    Battle, BattleEvent, BattleReward, Dungeon, DungeonsResponse, Fighter, Floor, Foe,
    KIND_DUNGEON, LOCKED_LEVEL, LOCKED_PREVIOUS, Outcome, StartBattle, TEAM_SIZE, TurnRequest,
};
use crate::protocol::quest::Creature;
use crate::protocol::{UserId, Uuid};
use crate::quests::CATALOG;
use crate::repositories::{PlayedTurn, StoreError, StoredBattle};

use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    /// Every dungeon, how far the person got and whether they can enter it.
    pub async fn dungeons(&self, token: &str) -> Result<DungeonsResponse> {
        let user = self.authenticate(token).await?;
        let progress = self.store.dungeon_progress(user.id).await?;
        let best = self
            .owned(user.id)
            .await?
            .iter()
            .map(|c| c.level)
            .max()
            .unwrap_or(0);
        let cleared = |key: &str| {
            progress
                .iter()
                .find(|(k, _)| k == key)
                .map_or(0, |(_, n)| *n)
        };
        let dungeons = DUNGEONS
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let done = cleared(d.key);
                Dungeon {
                    key: d.key.to_owned(),
                    element: d.element,
                    min_level: d.min_level,
                    floors: floors(d, done),
                    cleared: done,
                    locked: locked(i, &cleared, best).map(str::to_owned),
                }
            })
            .collect();
        Ok(DungeonsResponse {
            dungeons,
            team_size: TEAM_SIZE as u32,
            battle: self.store.open_battle(user.id).await?,
        })
    }

    /// Starts a battle on a floor of a dungeon.
    pub async fn start_battle(&self, token: &str, request: StartBattle) -> Result<Battle> {
        let user = self.authenticate(token).await?;
        let (index, def) = dungeon(&request.dungeon).ok_or(ServiceError::NotFound)?;
        let unique: HashSet<&str> = request.team.iter().map(String::as_str).collect();
        if request.team.is_empty()
            || request.team.len() > TEAM_SIZE
            || unique.len() != request.team.len()
            || request.floor == 0
        {
            return Err(ServiceError::BadRequest);
        }
        let floor = def
            .floors
            .get(request.floor as usize - 1)
            .ok_or(ServiceError::NotFound)?;
        let progress = self.store.dungeon_progress(user.id).await?;
        let cleared = |key: &str| {
            progress
                .iter()
                .find(|(k, _)| k == key)
                .map_or(0, |(_, n)| *n)
        };
        if locked(index, &cleared, u32::MAX).is_some() || request.floor > cleared(def.key) + 1 {
            return Err(ServiceError::DungeonLocked);
        }
        let owned = self.owned(user.id).await?;
        let mut mine = Vec::new();
        for species in &request.team {
            let creature = owned
                .iter()
                .find(|c| &c.species == species)
                .ok_or(StoreError::NoSuchCreature)?;
            if creature.level < def.min_level {
                return Err(ServiceError::DungeonLocked);
            }
            let element = CATALOG
                .creature(species)
                .ok_or(StoreError::NoSuchCreature)?
                .element;
            mine.push(Fighter::new(
                species,
                element,
                creature.level,
                creature.stats,
                false,
            ));
        }
        let theirs = floor
            .foes
            .iter()
            .filter_map(|f| {
                let c = CATALOG.creature(f.species)?;
                Some(Fighter::new(
                    c.key,
                    c.element,
                    f.level,
                    c.stats_at(f.level),
                    f.boss,
                ))
            })
            .collect();
        let seed = Uuid::new_v4().as_u128() as u64;
        let state = BattleState::new(mine, theirs, seed);
        let json = serde_json::to_string(&state).map_err(|_| ServiceError::Internal)?;
        let id = self
            .store
            .start_battle(user.id, KIND_DUNGEON, def.key, request.floor, &json)
            .await?;
        self.battle_of(user.id, id).await
    }

    /// A battle of the person, as it is now.
    pub async fn battle(&self, token: &str, id: u64) -> Result<Battle> {
        let user = self.authenticate(token).await?;
        self.battle_of(user.id, id).await
    }

    /// Plays a turn: the person's action and the dungeon's answer.
    pub async fn battle_turn(&self, token: &str, id: u64, request: TurnRequest) -> Result<Battle> {
        let user = self.authenticate(token).await?;
        let stored = self.store.battle(user.id, id).await?;
        // The turn that was just played, asked again: the same answer.
        if request.turn + 1 == stored.turn {
            return view(stored);
        }
        if request.turn != stored.turn || stored.outcome.is_some() {
            return Err(ServiceError::StaleTurn);
        }
        let mut state: BattleState =
            serde_json::from_str(&stored.state).map_err(|_| ServiceError::Internal)?;
        if !allowed(&state, 0, request.action) {
            return Err(ServiceError::BadRequest);
        }
        let answer = choose_action(&state, 1);
        let events = resolve_turn(&mut state, [request.action, answer]);
        let reward = (state.outcome == Some(Outcome::Won))
            .then(|| dungeon(&stored.dungeon))
            .flatten()
            .and_then(|(_, d)| d.floors.get(stored.floor as usize - 1))
            .map(|f| f.reward);
        let state_json = serde_json::to_string(&state).map_err(|_| ServiceError::Internal)?;
        let events_json = serde_json::to_string(&events).map_err(|_| ServiceError::Internal)?;
        // When another request played the turn first, its answer stands.
        self.store
            .save_turn(
                user.id,
                id,
                PlayedTurn {
                    turn: stored.turn,
                    state: &state_json,
                    events: &events_json,
                    outcome: state.outcome,
                    reward,
                },
            )
            .await?;
        self.battle_of(user.id, id).await
    }

    /// Leaves an unfinished battle. A finished one stays as it ended.
    pub async fn flee_battle(&self, token: &str, id: u64) -> Result<Battle> {
        let user = self.authenticate(token).await?;
        self.store.battle(user.id, id).await?;
        self.store.flee_battle(user.id, id).await?;
        self.battle_of(user.id, id).await
    }

    async fn battle_of(&self, user: UserId, id: u64) -> Result<Battle> {
        view(self.store.battle(user, id).await?)
    }

    /// The creatures the person owns.
    async fn owned(&self, user: UserId) -> Result<Vec<Creature>> {
        Ok(self
            .creatures_of(user)
            .await?
            .into_iter()
            .filter(|c| c.count > 0)
            .collect())
    }
}

/// Why dungeon `index` cannot be entered, if it cannot: the boss before it is
/// not beaten, or the best creature (`best`) is below its level.
fn locked(index: usize, cleared: &dyn Fn(&str) -> u32, best: u32) -> Option<&'static str> {
    if let Some(before) = index.checked_sub(1).map(|i| &DUNGEONS[i])
        && (cleared(before.key) as usize) < before.floors.len()
    {
        return Some(LOCKED_PREVIOUS);
    }
    (best < DUNGEONS[index].min_level).then_some(LOCKED_LEVEL)
}

fn floors(def: &DungeonDef, cleared: u32) -> Vec<Floor> {
    def.floors
        .iter()
        .enumerate()
        .map(|(i, f)| Floor {
            number: i as u32 + 1,
            foes: f
                .foes
                .iter()
                .filter_map(|foe| {
                    Some(Foe {
                        species: foe.species.to_owned(),
                        element: CATALOG.creature(foe.species)?.element,
                        level: foe.level,
                        boss: foe.boss,
                    })
                })
                .collect(),
            reward: f.reward.to_owned(),
            cleared: (i as u32) < cleared,
        })
        .collect()
}

fn view(stored: StoredBattle) -> Result<Battle> {
    let state: BattleState =
        serde_json::from_str(&stored.state).map_err(|_| ServiceError::Internal)?;
    let events: Vec<BattleEvent> = serde_json::from_str(&stored.events).unwrap_or_default();
    let [you, foe] = state.sides;
    Ok(Battle {
        id: stored.id,
        kind: stored.kind,
        dungeon: stored.dungeon,
        floor: stored.floor,
        turn: stored.turn,
        you,
        foe,
        outcome: stored.outcome,
        events,
        reward: stored
            .reward
            .map(|(chest, key)| BattleReward { chest, key }),
    })
}
