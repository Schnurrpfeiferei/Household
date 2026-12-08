//! The admin dashboard (#134): lists, counts, banning and deleting. Every
//! method starts with [`require_admin`](HouseholdService::require_admin), so
//! anyone else gets [`ServiceError::NotFound`], signed in or not.

use super::{HouseholdService, Result, ServiceError, now_ms};
use crate::protocol::rest::LoginResponse;
use crate::repositories::StoreError;
use crate::repositories::admin::{
    AdminHouseholdDetail, AdminHouseholds, AdminUsers, ListQuery, Overview,
};

/// The ranges the charts can show, in days.
pub const RANGES: [u32; 3] = [7, 30, 90];

/// The longest search text taken.
const MAX_SEARCH_CHARS: usize = 100;

fn clean(mut query: ListQuery) -> ListQuery {
    query.search = query.search.trim().chars().take(MAX_SEARCH_CHARS).collect();
    query
}

/// Banning or deleting the admin is refused like a request that makes no sense.
fn protect(error: StoreError) -> ServiceError {
    match error {
        StoreError::AdminProtected => ServiceError::BadRequest,
        other => other.into(),
    }
}

impl HouseholdService {
    /// Signs in for the dashboard. Whoever is not the admin gets the answer
    /// for a wrong password, and the session they just started is ended.
    pub async fn admin_login(&self, email: &str, password: &str) -> Result<LoginResponse> {
        let login = self.login(email, password).await?;
        if !login.is_admin {
            self.logout(&login.token).await?;
            return Err(ServiceError::InvalidCredentials);
        }
        Ok(login)
    }

    /// The figures and charts for the last `days` days; a number that is not
    /// one of [`RANGES`] counts as 30.
    pub async fn admin_overview(&self, token: &str, days: u32) -> Result<Overview> {
        self.require_admin(token).await?;
        let days = if RANGES.contains(&days) { days } else { 30 };
        Ok(self.store.admin_overview(days, now_ms()).await?)
    }

    pub async fn admin_users(&self, token: &str, query: ListQuery) -> Result<AdminUsers> {
        self.require_admin(token).await?;
        Ok(self.store.admin_users(&clean(query)).await?)
    }

    pub async fn admin_households(&self, token: &str, query: ListQuery) -> Result<AdminHouseholds> {
        self.require_admin(token).await?;
        Ok(self.store.admin_households(&clean(query)).await?)
    }

    pub async fn admin_household(&self, token: &str, id: u64) -> Result<AdminHouseholdDetail> {
        self.require_admin(token).await?;
        Ok(self.store.admin_household(id).await?)
    }

    /// Bans or unbans an account. The admin account cannot be banned.
    pub async fn admin_set_banned(&self, token: &str, id: u64, banned: bool) -> Result<()> {
        self.require_admin(token).await?;
        self.store.set_banned(id, banned).await.map_err(protect)
    }

    /// Deletes an account. The admin account cannot be deleted.
    pub async fn admin_delete_user(&self, token: &str, id: u64) -> Result<()> {
        self.require_admin(token).await?;
        self.store.delete_user(id).await.map_err(protect)
    }

    pub async fn admin_delete_household(&self, token: &str, id: u64) -> Result<()> {
        self.require_admin(token).await?;
        Ok(self.store.delete_household(id).await?)
    }
}
