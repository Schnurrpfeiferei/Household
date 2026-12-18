//! Towns (#314). A new person starts with the starter decorations; every
//! change replaces the whole town after it is checked against the catalog,
//! the island's bounds and the limit of pieces.

use crate::protocol::town::{TownCatalogPiece, TownLayout, TownResponse};
use crate::town::{MAX_TOWN_PIECES, TOWN_PIECES, starter_town, valid_town};

use super::{HouseholdService, Result, ServiceError};

fn response(layout: TownLayout) -> TownResponse {
    TownResponse {
        layout,
        catalog: TOWN_PIECES
            .iter()
            .map(|d| TownCatalogPiece {
                key: d.key.to_owned(),
                group: d.group.to_owned(),
            })
            .collect(),
        max: u32::try_from(MAX_TOWN_PIECES).unwrap_or(u32::MAX),
    }
}

impl HouseholdService {
    /// The person's town; a new person gets the starter decorations.
    pub async fn town(&self, token: &str) -> Result<TownResponse> {
        let user = self.authenticate(token).await?;
        let layout = self.store.town(user.id).await?.unwrap_or_else(starter_town);
        Ok(response(layout))
    }

    /// Replaces the town's decorations.
    pub async fn set_town(&self, token: &str, layout: TownLayout) -> Result<TownResponse> {
        let user = self.authenticate(token).await?;
        if !valid_town(&layout) {
            return Err(ServiceError::BadRequest);
        }
        self.store.set_town(user.id, &layout).await?;
        Ok(response(layout))
    }
}
