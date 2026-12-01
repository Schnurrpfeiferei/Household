//! Households and the invite links into them. Who may do what is decided in
//! the store, in the same step as the change.

use protocol::UserId;
use protocol::household::{
    Household, HouseholdDetails, HouseholdsResponse, InvitePreview, MAX_HOUSEHOLD_NAME_CHARS,
};
use protocol::rest::{CreatedInvite, RegistrationMode};

use super::{HouseholdService, Result, ServiceError, expiry, hash, new_token, now_ms};

/// Trims a household's name and checks it.
fn check_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let usable = (1..=MAX_HOUSEHOLD_NAME_CHARS).contains(&name.chars().count())
        && !name.chars().any(char::is_control);
    if usable {
        Ok(name)
    } else {
        Err(ServiceError::InvalidName)
    }
}

impl HouseholdService {
    /// The caller's households.
    pub async fn households(&self, token: &str) -> Result<HouseholdsResponse> {
        let user = self.authenticate(token).await?;
        let households = self.inner.store.households(user.id).await?;
        Ok(HouseholdsResponse { households })
    }

    /// Creates a household that the caller owns.
    pub async fn create_household(&self, token: &str, name: &str) -> Result<Household> {
        let user = self.authenticate(token).await?;
        let name = check_name(name)?;
        let store = &self.inner.store;
        Ok(store.create_household(user.id, name, now_ms()).await?)
    }

    /// A household's members and, for an owner, its open invites. Not found
    /// for anyone who is not a member.
    pub async fn household(&self, token: &str, id: u64) -> Result<HouseholdDetails> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.household(user.id, id, now_ms()).await?)
    }

    /// Leaves a household, or as an owner removes someone from it.
    pub async fn remove_member(&self, token: &str, id: u64, member: UserId) -> Result<()> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.remove_member(user.id, id, member).await?)
    }

    /// Creates a link that admits one person into the household, for
    /// `valid_days` days. Owners only.
    pub async fn create_household_invite(
        &self,
        token: &str,
        id: u64,
        valid_days: Option<u32>,
    ) -> Result<CreatedInvite> {
        let user = self.authenticate(token).await?;
        let now = now_ms();
        let expires = expiry(valid_days, now)?;
        let invite_token = new_token();
        let invite = self
            .inner
            .store
            .create_household_invite(user.id, id, &hash(&invite_token), now, expires)
            .await?;
        Ok(CreatedInvite {
            token: invite_token,
            invite,
        })
    }

    /// Stops a household invite from working. Owners only.
    pub async fn cancel_household_invite(&self, token: &str, id: u64, invite: u64) -> Result<()> {
        let user = self.authenticate(token).await?;
        let store = &self.inner.store;
        Ok(store
            .cancel_household_invite(user.id, id, invite, now_ms())
            .await?)
    }

    /// What a household invite offers, for anyone who has its link.
    pub async fn preview_household_invite(&self, invite: &str) -> Result<InvitePreview> {
        let offer = self
            .inner
            .store
            .household_offer(&hash(invite), now_ms())
            .await?;
        let registration = self.inner.store.registration_mode().await?;
        Ok(InvitePreview {
            household: offer.household,
            invited_by: offer.invited_by,
            registration_open: registration == RegistrationMode::Open,
        })
    }

    /// Joins the household of an invite. It never creates an account: only a
    /// signed-in one can accept.
    pub async fn accept_household_invite(&self, token: &str, invite: &str) -> Result<Household> {
        let user = self.authenticate(token).await?;
        Ok(self
            .inner
            .store
            .accept_household_invite(user.id, &hash(invite), now_ms())
            .await?)
    }
}
