//! Calendar entries. Who may see or change one is decided in the store, in the
//! same step as the change.

use std::sync::Arc;

use jiff::civil::Date;
use protocol::calendar::{
    CalendarEntry, CalendarResponse, CreateEntry, ENTRY_COLORS, MAX_ENTRY_TITLE_CHARS, UpdateEntry,
};

use super::{EntryEvent, HouseholdService, Result, ServiceError};
use crate::EntryChange;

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
        let change = self.inner.store.create_entry(user.id, &new).await?;
        Ok(self.announce_entry(change))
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
        let change = self.inner.store.update_entry(user.id, entry, &to).await?;
        Ok(self.announce_entry(change))
    }

    pub async fn delete_entry(&self, token: &str, entry: u64) -> Result<CalendarEntry> {
        let user = self.authenticate(token).await?;
        let change = self.inner.store.delete_entry(user.id, entry).await?;
        Ok(self.announce_entry(change))
    }

    /// The entries the caller can see that changed after `since`.
    pub async fn calendar(&self, token: &str, since: u64) -> Result<CalendarResponse> {
        let user = self.authenticate(token).await?;
        Ok(self.inner.store.entries_since(user.id, since).await?)
    }

    fn announce_entry(&self, change: EntryChange) -> CalendarEntry {
        if change.changed {
            // Fails only when nobody is connected.
            let _ = self.inner.entry_events.send(Arc::new(EntryEvent {
                entry: change.entry.clone(),
                audience: change.audience,
            }));
        }
        change.entry
    }
}
