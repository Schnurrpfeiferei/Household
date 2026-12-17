//! What the dashboard's pages read and do (#300). The pages check that the
//! admin is signed in.

use crate::repositories::{Overview, PlayerPage};

use super::{HubService, Result, ServiceError};

impl HubService {
    /// The overview of the last `days` (7, 30 or 90).
    pub async fn hub_overview(&self, days: u32) -> Result<Overview> {
        let days = if [7, 30, 90].contains(&days) {
            days
        } else {
            30
        };
        Ok(self.store.hub_overview(days).await?)
    }

    pub async fn hub_players(&self, search: &str, page: u32) -> Result<PlayerPage> {
        let search: String = search.chars().take(100).collect();
        Ok(self.store.hub_player_page(&search, page).await?)
    }

    /// Opens ranked play now for a server the admin trusts, such as one of
    /// friends, instead of after the probation.
    pub async fn hub_end_probation(&self, id: u64) -> Result<()> {
        if self.store.hub_end_probation(id).await? {
            Ok(())
        } else {
            Err(ServiceError::NotFound)
        }
    }
}
