//! Self-reported stats, household leagues and seasons at the Hub (#284).
//! The numbers come from instances and cannot be checked beyond what is
//! possible in a week, so every board of them says it is unverified.

use crate::hub::season::{POINTS_LEAGUE, check_week, close_group, groups, reward, season_of};
use crate::protocol::hub::{
    ClaimTier, DIVISIONS, League, LeagueRow, PlayerRef, Reward, Season, SeasonTier, StatsReport,
};
use crate::quests::week_of;
use crate::repositories::{ClosedHousehold, LeagueEntry};

use super::hub::{HubCaller, answer, parse};
use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

/// The Monday of this week, `YYYY-MM-DD`.
pub(super) fn this_week() -> String {
    week_of(&today())
        .map(|(monday, _)| monday)
        .unwrap_or_default()
}

/// The season of today.
pub(super) fn this_season() -> (String, String) {
    season_of(&today()).unwrap_or_default()
}

/// The Monday a week before `monday`.
fn week_before(monday: &str) -> String {
    monday
        .parse::<jiff::civil::Date>()
        .ok()
        .and_then(|d| d.checked_sub(jiff::Span::new().days(7)).ok())
        .map(|d| d.to_string())
        .unwrap_or_default()
}

impl HouseholdService {
    pub(super) async fn hub_league_call(
        &self,
        caller: &HubCaller,
        method: &str,
        body: &[u8],
    ) -> Result<Option<serde_json::Value>> {
        use crate::protocol::hub::{LEAGUE, SEASON, SEASON_CLAIM, STATS};
        Ok(Some(match method {
            STATS => {
                let report: StatsReport = parse(body)?;
                self.hub_save_stats(caller, report).await?;
                answer(&serde_json::json!({}))?
            }
            LEAGUE => {
                let request: PlayerRef = parse(body)?;
                let player = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_league(player.id, &player.name).await?)?
            }
            SEASON => {
                let request: PlayerRef = parse(body)?;
                let player = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_season(player.id).await?)?
            }
            SEASON_CLAIM => {
                let request: ClaimTier = parse(body)?;
                let player = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_claim(player.id, request.tier).await?)?
            }
            _ => return Ok(None),
        }))
    }

    /// Saves the weeks of people who share their numbers. Only this week and
    /// the one before are taken; anything else in the report is skipped. A
    /// week that cannot be true refuses the whole report.
    async fn hub_save_stats(&self, caller: &HubCaller, report: StatsReport) -> Result<()> {
        let current = this_week();
        let previous = week_before(&current);
        for stats in &report.stats {
            if let Err(reason) = check_week(stats) {
                return Err(self.implausible(caller, reason).await);
            }
        }
        for stats in report.stats {
            if stats.week != current && stats.week != previous {
                continue;
            }
            let Some(player) = self
                .store
                .hub_player_of(caller.instance.id, stats.player)
                .await?
            else {
                continue;
            };
            let household = match stats.household {
                Some(local) => Some(self.store.hub_household(caller.instance.id, local).await?),
                None => None,
            };
            self.store
                .hub_save_week(player.id, &stats, household)
                .await?;
        }
        Ok(())
    }

    /// Closes every past week whose league is still open: ranks each group,
    /// moves households up and down and gives season points. Runs on the
    /// Hub's tick and before a league is read, so a week closes once either
    /// way.
    pub async fn hub_close_weeks(&self) -> Result<u32> {
        if !self.config.hub.enabled {
            return Ok(0);
        }
        let mut closed_weeks = 0;
        for week in self.store.hub_open_weeks(&this_week()).await? {
            let sunday = week_of(&week).map(|(_, sunday)| sunday).unwrap_or_default();
            let (season, _) = season_of(&sunday).unwrap_or_default();
            let mut closed = Vec::new();
            for division in 1..=DIVISIONS {
                let entries = self.store.hub_league_entries(&week, division).await?;
                let ids: Vec<u64> = entries.iter().map(|e| e.household).collect();
                for group in groups(&ids) {
                    let points: Vec<(u64, u32)> = group
                        .iter()
                        .filter_map(|id| entries.iter().find(|e| e.household == *id))
                        .map(|e| (e.household, e.points))
                        .collect();
                    for (household, rank, moved) in close_group(&points) {
                        let points = points.iter().find(|p| p.0 == household).map_or(0, |p| p.1);
                        closed.push(ClosedHousehold {
                            household,
                            division,
                            rank,
                            points,
                            // Nobody goes above the top or below the bottom.
                            moved: match (division, moved) {
                                (1, 1) => 0,
                                (d, -1) if d == DIVISIONS => 0,
                                (_, m) => m,
                            },
                            season_points: usize::try_from(rank - 1)
                                .ok()
                                .and_then(|i| POINTS_LEAGUE.get(i).copied())
                                .filter(|_| points > 0)
                                .unwrap_or(0),
                        });
                    }
                }
            }
            self.store.hub_close_week(&week, &season, &closed).await?;
            closed_weeks += 1;
        }
        Ok(closed_weeks)
    }

    async fn hub_league(&self, player: u64, name: &str) -> Result<League> {
        self.hub_close_weeks().await?;
        let week = this_week();
        let Some(household) = self.store.hub_household_of(player).await? else {
            return Ok(League {
                week,
                division: None,
                divisions: DIVISIONS,
                group: Vec::new(),
                last: None,
            });
        };
        let division = self.store.hub_household_division(household).await?;
        let mut entries = self.store.hub_league_entries(&week, division).await?;
        if !entries.iter().any(|e| e.household == household) {
            entries.push(LeagueEntry {
                household,
                division,
                name: name.to_owned(),
                points: 0,
            });
            entries.sort_by_key(|e| e.household);
        }
        let ids: Vec<u64> = entries.iter().map(|e| e.household).collect();
        let group = groups(&ids)
            .into_iter()
            .find(|g| g.contains(&household))
            .unwrap_or_default();
        let mut rows: Vec<&LeagueEntry> = entries
            .iter()
            .filter(|e| group.contains(&e.household))
            .collect();
        rows.sort_by(|a, b| b.points.cmp(&a.points).then(a.household.cmp(&b.household)));
        Ok(League {
            week,
            division: Some(division),
            divisions: DIVISIONS,
            group: rows
                .iter()
                .enumerate()
                .map(|(i, e)| LeagueRow {
                    rank: u32::try_from(i).unwrap_or(u32::MAX) + 1,
                    name: e.name.clone(),
                    points: e.points,
                    you: e.household == household,
                })
                .collect(),
            last: self.store.hub_last_result(household).await?,
        })
    }

    async fn hub_season(&self, player: u64) -> Result<Season> {
        self.hub_close_weeks().await?;
        let (key, ends_on) = this_season();
        let points = self.store.hub_season_points(player, &key).await?;
        let claims = self.store.hub_season_claims(player, &key).await?;
        let tiers = (1..)
            .map_while(|tier| reward(tier).map(|(needed, reward)| (tier, needed, reward)))
            .map(|(tier, needed, reward)| SeasonTier {
                tier,
                points: needed,
                reward,
                claimed: claims.contains(&tier),
            })
            .collect();
        Ok(Season {
            key,
            ends_on,
            points,
            tiers,
        })
    }

    async fn hub_claim(&self, player: u64, tier: u32) -> Result<Reward> {
        let (needed, reward) = reward(tier).ok_or(ServiceError::NotFound)?;
        let (season, _) = this_season();
        if self.store.hub_season_points(player, &season).await? < needed {
            return Err(ServiceError::AlreadyClaimed);
        }
        if !self.store.hub_claim_tier(player, &season, tier).await? {
            return Err(ServiceError::AlreadyClaimed);
        }
        Ok(reward)
    }

    /// Season points for something the Hub saw. A failure is logged, never
    /// fails what earned them.
    pub(super) async fn hub_award(&self, player: u64, source: &str, reference: &str, points: u32) {
        let (season, _) = this_season();
        if let Err(error) = self
            .store
            .hub_add_season_points(player, &season, source, reference, points)
            .await
        {
            tracing::error!(%error, "could not add season points");
        }
    }
}
