//! Who did what: the household's recent chores and how many each person did.

use crate::protocol::activity::{ActivityResponse, MAX_ACTIVITY_DAYS};

use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    /// The chores of the caller's households over the last `days` days (7 when absent).
    pub async fn activity(&self, token: &str, days: Option<u32>) -> Result<ActivityResponse> {
        let user = self.authenticate(token).await?;
        let days = days.unwrap_or(7);
        if days == 0 || days > MAX_ACTIVITY_DAYS {
            return Err(ServiceError::BadRequest);
        }
        Ok(self.store.activity(user.id, days).await?)
    }
}
