//! The pantry of a person or a household.

use crate::protocol::pantry::{AddStaple, PantryResponse, ResetPantry, Staple, tidy_staple};
use crate::protocol::task::TaskSpace;

use super::{HouseholdService, Result, ServiceError};

impl HouseholdService {
    /// The staples of a space; the first call makes the pantry.
    pub async fn pantry(
        &self,
        token: &str,
        space: TaskSpace,
        language: Option<String>,
    ) -> Result<PantryResponse> {
        let user = self.authenticate(token).await?;
        Ok(self
            .store
            .pantry(user.id, space, language.as_deref())
            .await?)
    }

    pub async fn add_staple(&self, token: &str, new: AddStaple) -> Result<Staple> {
        let user = self.authenticate(token).await?;
        let name = tidy_staple(&new.name).map_err(|_| ServiceError::InvalidStapleName)?;
        Ok(self
            .store
            .add_staple(user.id, new.space, &name, new.language.as_deref())
            .await?)
    }

    pub async fn remove_staple(&self, token: &str, staple: u64) -> Result<()> {
        let user = self.authenticate(token).await?;
        Ok(self.store.remove_staple(user.id, staple).await?)
    }

    /// Puts the pantry back to the default staples.
    pub async fn reset_pantry(&self, token: &str, reset: ResetPantry) -> Result<PantryResponse> {
        let user = self.authenticate(token).await?;
        Ok(self
            .store
            .reset_pantry(user.id, reset.space, reset.language.as_deref())
            .await?)
    }
}
