//! Calendar entries. Who may see or change one is decided in the store, in the
//! same step as the change.

use crate::protocol::calendar::{
    CalendarEntry, CalendarResponse, CreateEntry, ENTRY_COLORS, MAX_ENTRY_TITLE_CHARS, UpdateEntry,
};
use jiff::civil::Date;

use super::{HouseholdService, Result, ServiceError};

/// Checks the text of an entry: the title is trimmed, the colour is one
/// offered, and the day is a plain `YYYY-MM-DD`.
fn check(title: &str, color: &str, day: &str) -> Result<String> {
    let title = title.trim().to_owned();
    let title_ok = (1..=MAX_ENTRY_TITLE_CHARS).contains(&title.chars().count())
        && !title.chars().any(char::is_control);
    if !title_ok {
        return Err(ServiceError::InvalidName);
    }
    if !ENTRY_COLORS.contains(&color) {
        return Err(ServiceError::InvalidColor);
    }
    // `Date` also reads forms like `+2026-01-02`; only the plain one is a day here.
    let plain = day.len() == 10 && day.bytes().filter(|b| *b == b'-').count() == 2;
    if !plain || day.parse::<Date>().is_err() {
        return Err(ServiceError::InvalidDueDay);
    }
    Ok(title)
}

impl HouseholdService {
    /// Creates an entry, or returns the one this key made before.
    pub async fn create_entry(&self, token: &str, mut new: CreateEntry) -> Result<CalendarEntry> {
        let user = self.authenticate(token).await?;
        new.title = check(&new.title, &new.color, &new.day)?;
        let change = self.store.create_entry(user.id, &new).await?;
        Ok(change.entry)
    }

    /// Changes an entry's title, colour and day.
    pub async fn update_entry(
        &self,
        token: &str,
        entry: u64,
        mut to: UpdateEntry,
    ) -> Result<CalendarEntry> {
        let user = self.authenticate(token).await?;
        to.title = check(&to.title, &to.color, &to.day)?;
        let change = self.store.update_entry(user.id, entry, &to).await?;
        Ok(change.entry)
    }

    pub async fn delete_entry(&self, token: &str, entry: u64) -> Result<CalendarEntry> {
        let user = self.authenticate(token).await?;
        let change = self.store.delete_entry(user.id, entry).await?;
        Ok(change.entry)
    }

    /// The entries the caller can see that changed after `since`.
    pub async fn calendar(&self, token: &str, since: u64) -> Result<CalendarResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.store.entries_since(user.id, since).await?)
    }
}
