//! The world's pocket (#255): a person gathers on the island, each spot once
//! a day and at most [`DAILY_GATHERS`] things a day.

use crate::protocol::UserId;
use crate::protocol::world::{GatherRequest, GatherResponse, PocketItem, PocketResponse};
use crate::world::{DAILY_GATHERS, gives};

use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    pub(super) async fn pocket_of(&self, user: UserId, day: &str) -> Result<PocketResponse> {
        let (items, gathered) = self.store.pocket(user, day).await?;
        Ok(PocketResponse {
            day: day.to_owned(),
            items: items
                .into_iter()
                .map(|(item, count)| PocketItem { item, count })
                .collect(),
            gathered,
        })
    }

    /// What the person holds and which spots they used today.
    pub async fn pocket(&self, token: &str) -> Result<PocketResponse> {
        let user = self.authenticate(token).await?;
        self.pocket_of(user.id, &today()).await
    }

    /// Takes one `item` from `spot`. A spot used today adds nothing; an item the
    /// spot cannot give is refused, and so is gathering past the daily limit.
    pub async fn gather(&self, token: &str, request: GatherRequest) -> Result<GatherResponse> {
        let user = self.authenticate(token).await?;
        if !gives(&request.spot, &request.item) {
            return Err(ServiceError::BadRequest);
        }
        let day = today();
        let added = self
            .store
            .gather(user.id, &request.spot, &request.item, &day, DAILY_GATHERS)
            .await?;
        let Some(added) = added else {
            return Err(ServiceError::RateLimited);
        };
        Ok(GatherResponse {
            added,
            pocket: self.pocket_of(user.id, &day).await?,
        })
    }
}
