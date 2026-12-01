//! What the actor does for the calendar: keeps it on the device, sends the
//! queued changes one at a time in order, fetches what changed elsewhere, and
//! takes live changes in. It mirrors `tasks.rs`.

use i18n::Texts;
use protocol::calendar::{self, CalendarEntry, CalendarResponse, EntrySpace};
use protocol::{ErrorCode, UserId};

use super::{Actor, Failure, Msg};
use crate::calendar::{Calendar, Entered, Request, STORAGE_KEY};
use crate::notice::{Notice, Reason};
use crate::tasks::{Names, sync_view};
use crate::view::{CalendarView, ConnectionState, EntrySpaceChoice};

/// Whether sending the same thing again later can work.
fn worth_retrying(reason: Reason) -> bool {
    match reason {
        Reason::Unreachable | Reason::Unreadable => true,
        Reason::Status(status) => status >= 500 || status == 408 || status == 429,
        Reason::Code(code) => matches!(code, ErrorCode::RateLimited | ErrorCode::Internal),
    }
}

impl Actor {
    pub(super) async fn load_calendar(&mut self) {
        if let Ok(Some(saved)) = self.deps.storage.get(STORAGE_KEY).await {
            self.calendar = serde_json::from_str(&saved).unwrap_or_default();
        }
    }

    pub(super) async fn save_calendar(&self) {
        let saved = match serde_json::to_string(&self.calendar) {
            Ok(saved) => saved,
            Err(e) => return tracing::error!(error = %e, "could not encode the calendar"),
        };
        if let Err(e) = self.deps.storage.set(STORAGE_KEY, &saved).await {
            tracing::warn!(error = %e, "could not save the calendar");
        }
    }

    pub(super) async fn forget_calendar(&mut self) {
        self.calendar = Calendar::default();
        if let Err(e) = self.deps.storage.remove(STORAGE_KEY).await {
            tracing::warn!(error = %e, "could not forget the calendar");
        }
    }

    pub(super) fn calendar_for(&mut self, user: UserId) {
        self.calendar.belong_to(user);
    }

    pub(super) fn calendar_view(&self, texts: &Texts) -> CalendarView {
        let handle = |name: &str| {
            if name.is_empty() {
                texts.get("household-member-unnamed")
            } else {
                format!("@{name}")
            }
        };
        let members: Vec<&protocol::household::Member> = self
            .households
            .list
            .iter()
            .flatten()
            .flat_map(|h| &h.members)
            .collect();
        let me = self.chat.me.as_ref();
        let name_of = |id: UserId| match me {
            Some(me) if me.id == id => Some(handle(&me.name)),
            _ => members.iter().find(|m| m.id == id).map(|m| handle(&m.name)),
        };
        let household_name = |id: u64| {
            self.households
                .list
                .iter()
                .flatten()
                .find(|h| h.id == id)
                .map(|h| h.name.clone())
        };
        let personal = texts.get("space-personal");
        let names = Names {
            people: &name_of,
            households: &household_name,
            personal: personal.clone(),
        };
        let spaces = std::iter::once(EntrySpaceChoice {
            household: None,
            name: personal,
        })
        .chain(
            self.households
                .list
                .iter()
                .flatten()
                .map(|h| EntrySpaceChoice {
                    household: Some(h.id),
                    name: h.name.clone(),
                }),
        )
        .collect();
        let offline = self.calendar.unreachable
            || matches!(
                self.status,
                ConnectionState::Reconnecting { .. }
                    | ConnectionState::Offline
                    | ConnectionState::UpdateRequired
            );
        let today = self.device.today(self.deps.clock.now_ms());
        self.calendar.view(
            today,
            self.entry_space(),
            texts,
            &names,
            sync_view(
                offline,
                self.tasks.waiting() + self.calendar.waiting(),
                texts,
            ),
            spaces,
        )
    }

    /// The space new entries start in.
    fn entry_space(&self) -> EntrySpace {
        self.households
            .current()
            .map_or(EntrySpace::Personal, |h| EntrySpace::Household(h.id))
    }

    /// The space a person chose, if they belong to it.
    fn chosen_space(&self, household: Option<u64>) -> Option<EntrySpace> {
        match household {
            None => Some(EntrySpace::Personal),
            Some(id) => self
                .households
                .list
                .iter()
                .flatten()
                .any(|h| h.id == id)
                .then_some(EntrySpace::Household(id)),
        }
    }

    pub(super) async fn add_entry(&mut self, household: Option<u64>, entered: Entered) {
        if self.token.is_none() {
            return;
        }
        let Some(space) = self.chosen_space(household) else {
            self.error = Some(Notice::EntryNotMade(ErrorCode::InvalidName));
            return;
        };
        match self.calendar.add(space, entered) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::EntryNotMade(refusal.code()));
                return;
            }
        }
        self.save_calendar().await;
        self.sync_calendar();
    }

    pub(super) async fn edit_entry(&mut self, id: &str, entered: Entered) {
        let Some(target) = self.calendar.target(id) else {
            return;
        };
        match self.calendar.edit(target, entered) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::EntryNotMade(refusal.code()));
                return;
            }
        }
        self.save_calendar().await;
        self.sync_calendar();
    }

    pub(super) async fn delete_entry(&mut self, id: &str) {
        let Some(target) = self.calendar.target(id) else {
            return;
        };
        self.calendar.delete(target);
        self.save_calendar().await;
        self.sync_calendar();
    }

    pub(super) fn move_calendar_month(&mut self, delta: i32) {
        let today = self.device.today(self.deps.clock.now_ms());
        self.calendar.move_month(today, delta);
    }

    pub(super) fn calendar_today(&mut self) {
        let today = self.device.today(self.deps.clock.now_ms());
        self.calendar.go_to_today(today);
    }

    pub(super) fn select_day(&mut self, day: &str) {
        self.calendar.select(day);
    }

    pub(super) fn sync_calendar(&mut self) {
        if self.token.is_none() || self.background {
            return;
        }
        let session = self.session;
        if self.calendar.fetch_due && !self.calendar.fetching {
            self.calendar.fetch_due = false;
            self.calendar.fetching = true;
            let request = self.get(&calendar::entries_since_path(self.calendar.since));
            self.call(request, move |result| Msg::CalendarFetched {
                session,
                result,
            });
        }
        if self.calendar.sending {
            return;
        }
        let Some(next) = self.calendar.next_request() else {
            return;
        };
        self.calendar.sending = true;
        let request = match next {
            Request::Create(create) => self.post(
                calendar::CALENDAR_PATH,
                serde_json::to_string(&create),
                true,
            ),
            Request::Update { entry, to } => {
                self.put(&calendar::entry_path(entry), serde_json::to_string(&to))
            }
            Request::Delete { entry } => self.delete(&calendar::entry_path(entry)),
        };
        self.call(request, move |result| Msg::EntrySent { session, result });
    }

    pub(super) async fn entry_sent(&mut self, result: Result<CalendarEntry, Failure>) {
        self.calendar.sending = false;
        self.calendar.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(entry) => {
                self.calendar.sent(entry);
                self.save_calendar().await;
                self.sync_calendar();
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(reason)) if worth_retrying(reason) => {}
            Err(Failure::Other(reason)) => {
                self.calendar.refused();
                self.error = Some(Notice::EntryRefused(reason));
                self.save_calendar().await;
                self.sync_calendar();
            }
        }
    }

    pub(super) async fn calendar_fetched(&mut self, result: Result<CalendarResponse, Failure>) {
        self.calendar.fetching = false;
        self.calendar.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(response) => {
                self.calendar.fetched(response);
                self.save_calendar().await;
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            Err(Failure::Other(_)) => self.calendar.fetch_due = true,
        }
    }

    pub(super) async fn entry_changed(&mut self, entry: CalendarEntry) {
        self.calendar.merge(entry);
        self.save_calendar().await;
    }

    pub(super) async fn calendar_households(&mut self) {
        let ids: Vec<u64> = self
            .households
            .list
            .iter()
            .flatten()
            .map(|h| h.id)
            .collect();
        self.calendar.households_are(&ids);
        self.save_calendar().await;
        self.sync_calendar();
    }
}
