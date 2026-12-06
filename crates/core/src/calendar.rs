//! The shared calendar that works without a connection: what this device knows
//! of the entries, the changes made here that the server has not seen yet, and
//! the rules that turn both into a month view. No I/O happens here.
//!
//! It works like [`crate::tasks`]: the server assigns ids, an entry made
//! offline is known by its create key until the server answers, and the
//! screens show the server's entries with the queue applied on top. A day is
//! kept as the text `YYYY-MM-DD` and never converted, so an entry stays on the
//! same date in every time zone; only "today" depends on the device.

use std::collections::{BTreeMap, BTreeSet};

use i18n::{CalendarDate, DateLength, Texts, Value};
use jiff::ToSpan;
use jiff::civil::Date;
use protocol::calendar::{
    CalendarEntry, CalendarResponse, CreateEntry, ENTRY_COLORS, EntrySpace, MAX_ENTRY_TITLE_CHARS,
    UpdateEntry,
};
use protocol::{ErrorCode, UserId, Uuid};
use serde::{Deserialize, Serialize};

use crate::tasks::{Names, is_day};
use crate::view::{
    CalendarView, ColorChoice, DayCell, DayDetail, EntryRow, EntrySpaceChoice, SyncView,
};

/// Where this device keeps its copy.
pub(crate) const STORAGE_KEY: &str = "calendar";

/// Most markers a day shows; the rest are counted.
const MAX_MARKERS: usize = 3;

/// Which entry a change is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Server(u64),
    Local(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Change {
    Create(CreateEntry),
    Update { target: Target, to: UpdateEntry },
    Delete { target: Target },
}

/// What to send next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Request {
    Create(CreateEntry),
    Update { entry: u64, to: UpdateEntry },
    Delete { entry: u64 },
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Calendar {
    /// Whether changes that wait to be sent may be shown yet. Set by the
    /// actor, so a quick send never flashes "not sent yet".
    #[serde(skip)]
    pub show_waiting: bool,
    /// Whose entries these are. Another person signing in starts afresh.
    pub user: Option<UserId>,
    /// As the server last told us, deleted ones included.
    server: BTreeMap<u64, CalendarEntry>,
    queue: Vec<Change>,
    /// Everything visible with a version up to this is in `server`.
    pub since: u64,
    households: BTreeSet<u64>,
    aliases: BTreeMap<Uuid, u64>,
    #[serde(skip)]
    pub unreachable: bool,
    #[serde(skip)]
    pub sending: bool,
    #[serde(skip)]
    pub fetching: bool,
    #[serde(skip)]
    pub fetch_due: bool,
    /// The first day of the month on show; `None` shows the current one.
    #[serde(skip)]
    shown: Option<Date>,
    #[serde(skip)]
    selected: Option<Date>,
}

/// An entry as the screens see it: the server's with the queue applied.
struct Item {
    target: Target,
    space: EntrySpace,
    owner: Option<UserId>,
    title: String,
    color: String,
    day: String,
    waiting: bool,
    order: u64,
}

/// Why an entry cannot be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Title,
    Color,
    Day,
}

impl Refusal {
    pub fn code(self) -> ErrorCode {
        match self {
            Self::Title => ErrorCode::InvalidName,
            Self::Color => ErrorCode::InvalidColor,
            Self::Day => ErrorCode::InvalidDueDay,
        }
    }
}

/// What a person entered.
pub(crate) struct Entered {
    pub title: String,
    pub color: String,
    pub day: String,
}

impl Entered {
    fn check(self) -> Result<UpdateEntry, Refusal> {
        let title = self.title.trim().to_owned();
        if !(1..=MAX_ENTRY_TITLE_CHARS).contains(&title.chars().count())
            || title.chars().any(char::is_control)
        {
            return Err(Refusal::Title);
        }
        if !ENTRY_COLORS.contains(&self.color.as_str()) {
            return Err(Refusal::Color);
        }
        if !is_day(&self.day) {
            return Err(Refusal::Day);
        }
        Ok(UpdateEntry {
            title,
            color: self.color,
            day: self.day,
        })
    }
}

/// The text that names a colour, so that colour is never the only sign.
fn color_key(color: &str) -> &'static str {
    match color {
        "cooking" => "calendar-color-cooking",
        "money" => "calendar-color-money",
        "home" => "calendar-color-home",
        _ => "calendar-color-recipes",
    }
}

fn calendar_date(date: Date) -> Option<CalendarDate> {
    Some(CalendarDate {
        year: i32::from(date.year()),
        month: u8::try_from(date.month()).ok()?,
        day: u8::try_from(date.day()).ok()?,
    })
}

impl Calendar {
    /// How many changes wait to be sent, whether or not they show yet.
    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// How many waiting changes are to be shown.
    pub fn waiting(&self) -> usize {
        if self.show_waiting {
            self.queue.len()
        } else {
            0
        }
    }

    pub fn belong_to(&mut self, user: UserId) {
        if self.user != Some(user) {
            *self = Self {
                user: Some(user),
                ..Self::default()
            };
        }
    }

    /// Checks what was entered and queues a new entry.
    pub fn add(&mut self, space: EntrySpace, entered: Entered) -> Result<(), Refusal> {
        let UpdateEntry { title, color, day } = entered.check()?;
        self.queue.push(Change::Create(CreateEntry {
            key: Uuid::new_v4(),
            space,
            title,
            color,
            day,
        }));
        Ok(())
    }

    /// The entry a row stands for, if it is still there.
    pub fn target(&self, id: &str) -> Option<Target> {
        let target = self.resolve(parse_target(id)?);
        self.items()
            .iter()
            .any(|item| item.target == target)
            .then_some(target)
    }

    /// Queues a change of title, colour and day.
    pub fn edit(&mut self, target: Target, entered: Entered) -> Result<(), Refusal> {
        let to = entered.check()?;
        let target = self.resolve(target);
        if let Target::Local(key) = target
            && let Some(index) = self.unsent_create(key)
            && let Change::Create(create) = &mut self.queue[index]
        {
            // Not sent yet, so it is made as it is now meant to be.
            create.title = to.title;
            create.color = to.color;
            create.day = to.day;
            return Ok(());
        }
        self.queue.push(Change::Update { target, to });
        Ok(())
    }

    /// Queues deleting an entry. One that was never sent is just dropped.
    pub fn delete(&mut self, target: Target) {
        let target = self.resolve(target);
        if let Target::Local(key) = target
            && let Some(index) = self.unsent_create(key)
        {
            self.queue.remove(index);
            return;
        }
        self.queue.push(Change::Delete { target });
    }

    /// Where the create of a local entry waits in the queue, unless it is on
    /// its way, when changing it would not reach the server.
    fn unsent_create(&self, key: Uuid) -> Option<usize> {
        let index = self
            .queue
            .iter()
            .position(|c| matches!(c, Change::Create(create) if create.key == key))?;
        (!(index == 0 && self.sending)).then_some(index)
    }

    fn resolve(&self, target: Target) -> Target {
        match target {
            Target::Local(key) => self
                .aliases
                .get(&key)
                .map_or(target, |&id| Target::Server(id)),
            Target::Server(_) => target,
        }
    }

    /// The change to send next. A change to an entry that was never created,
    /// because the server refused it, is dropped.
    pub fn next_request(&mut self) -> Option<Request> {
        loop {
            let request = match self.queue.first()? {
                Change::Create(create) => Request::Create(create.clone()),
                Change::Update { target, to } => match self.resolve(*target) {
                    Target::Server(entry) => Request::Update {
                        entry,
                        to: to.clone(),
                    },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
                Change::Delete { target } => match self.resolve(*target) {
                    Target::Server(entry) => Request::Delete { entry },
                    Target::Local(_) => {
                        self.queue.remove(0);
                        continue;
                    }
                },
            };
            return Some(request);
        }
    }

    /// The server took the first change in the queue and answered with the entry.
    pub fn sent(&mut self, entry: CalendarEntry) {
        if let Some(Change::Create(create)) = self.queue.first() {
            self.aliases.insert(create.key, entry.id);
        }
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
        self.merge(entry);
    }

    /// The server refused the first change for good.
    pub fn refused(&mut self) {
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
    }

    pub fn merge(&mut self, entry: CalendarEntry) {
        if self
            .server
            .get(&entry.id)
            .is_none_or(|known| known.version < entry.version)
        {
            self.server.insert(entry.id, entry);
        }
    }

    pub fn fetched(&mut self, response: CalendarResponse) {
        for entry in response.entries {
            self.merge(entry);
        }
        self.since = self.since.max(response.head);
    }

    /// Forgets what belongs to households this person is no longer in, and
    /// asks for everything again after joining one.
    pub fn households_are(&mut self, ids: &[u64]) {
        let now: BTreeSet<u64> = ids.iter().copied().collect();
        if now == self.households {
            return;
        }
        let gone =
            |space: &EntrySpace| matches!(space, EntrySpace::Household(h) if !now.contains(h));
        self.server.retain(|_, e| !gone(&e.space));
        self.queue.retain(|change| match change {
            Change::Create(create) => !gone(&create.space),
            _ => true,
        });
        if now.iter().any(|h| !self.households.contains(h)) {
            self.since = 0;
            self.fetch_due = true;
        }
        self.households = now;
    }

    /// Shows the month `delta` months from the one on show.
    pub fn move_month(&mut self, today: Option<Date>, delta: i32) {
        let Some(shown) = self.shown.or_else(|| today.map(|t| t.first_of_month())) else {
            return;
        };
        self.shown = shown.checked_add(i64::from(delta).months()).ok();
    }

    /// Shows the month of today and selects today.
    pub fn go_to_today(&mut self, today: Option<Date>) {
        self.shown = today.map(|t| t.first_of_month());
        self.selected = today;
    }

    /// Selects a day, showing its month. Selecting the selected day again
    /// puts the selection away.
    pub fn select(&mut self, day: &str) {
        let Some(day) = is_day(day).then(|| day.parse::<Date>().ok()).flatten() else {
            return;
        };
        if self.selected == Some(day) {
            self.selected = None;
        } else {
            self.shown = Some(day.first_of_month());
            self.selected = Some(day);
        }
    }

    fn items(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .server
            .values()
            .filter(|e| !e.deleted)
            .map(|e| Item {
                target: Target::Server(e.id),
                space: e.space,
                owner: Some(e.owner),
                title: e.title.clone(),
                color: e.color.clone(),
                day: e.day.clone(),
                waiting: false,
                order: e.id,
            })
            .collect();
        let mut local = u64::MAX / 2;
        for change in &self.queue {
            match change {
                Change::Create(create) => {
                    local += 1;
                    items.push(Item {
                        target: Target::Local(create.key),
                        space: create.space,
                        owner: self.user,
                        title: create.title.clone(),
                        color: create.color.clone(),
                        day: create.day.clone(),
                        waiting: true,
                        order: local,
                    });
                }
                Change::Update { target, to } => {
                    let target = self.resolve(*target);
                    if let Some(item) = items.iter_mut().find(|i| i.target == target) {
                        item.title.clone_from(&to.title);
                        item.color.clone_from(&to.color);
                        item.day.clone_from(&to.day);
                        item.waiting = true;
                    }
                }
                Change::Delete { target } => {
                    let target = self.resolve(*target);
                    items.retain(|i| i.target != target);
                }
            }
        }
        if !self.show_waiting {
            items.iter_mut().for_each(|i| i.waiting = false);
        }
        items
    }

    /// What the screens show. `current` is the space new entries start in.
    pub fn view(
        &self,
        today: Option<Date>,
        current: EntrySpace,
        texts: &Texts,
        names: &Names,
        sync: SyncView,
        spaces: Vec<EntrySpaceChoice>,
    ) -> CalendarView {
        let items = self.items();
        let row = |item: &Item| row(item, texts, names);
        let on = |day: Date| -> Vec<&Item> {
            let mut found: Vec<&Item> = items.iter().filter(|i| i.day == day.to_string()).collect();
            found.sort_by_key(|i| (i.order, i.title.clone()));
            found
        };

        let anchor = today.unwrap_or(Date::constant(1970, 1, 1));
        let first = self.shown.unwrap_or_else(|| anchor.first_of_month());
        // Monday on or before the first, through the Sunday on or after the last.
        let lead = i64::from(first.weekday().to_monday_zero_offset());
        let start = first.checked_add((-lead).days()).unwrap_or(first);
        let rows = (lead + i64::from(first.days_in_month()) + 6) / 7;
        let weekdays = calendar_date(start)
            .map(|d| texts.week(d))
            .unwrap_or_default()
            .into_iter()
            .map(|d| d.weekday)
            .collect();
        let cells = (0..rows * 7)
            .filter_map(|offset| start.checked_add(offset.days()).ok())
            .map(|date| {
                let entries = on(date);
                let label_date = calendar_date(date)
                    .map(|d| texts.date(d, DateLength::Long))
                    .unwrap_or_default();
                let count = u32::try_from(entries.len()).unwrap_or(u32::MAX);
                DayCell {
                    day: date.to_string(),
                    number: date.day().to_string(),
                    in_month: date.month() == first.month(),
                    today: today == Some(date),
                    selected: self.selected == Some(date),
                    markers: entries
                        .iter()
                        .take(MAX_MARKERS)
                        .map(|i| i.color.clone())
                        .collect(),
                    more: count.saturating_sub(MAX_MARKERS as u32),
                    label: texts.format(
                        "calendar-day-label",
                        &[("date", Value::Text(label_date)), ("count", count.into())],
                    ),
                }
            })
            .collect();
        let selected = self.selected.map(|day| DayDetail {
            day: day.to_string(),
            title: calendar_date(day)
                .map(|d| texts.date(d, DateLength::Long))
                .unwrap_or_default(),
            entries: on(day).into_iter().map(row).collect(),
        });
        let today_rows = today
            .map(|t| on(t).into_iter().map(row).collect())
            .unwrap_or_default();
        let tomorrow_rows = today
            .and_then(|t| t.tomorrow().ok())
            .map(|t| on(t).into_iter().map(row).collect())
            .unwrap_or_default();
        CalendarView {
            month: first.strftime("%Y-%m").to_string(),
            month_title: calendar_date(first)
                .map(|d| texts.month(d))
                .unwrap_or_default(),
            weekdays,
            cells,
            on_today: today.is_some_and(|t| t.first_of_month() == first),
            selected,
            today: today_rows,
            tomorrow: tomorrow_rows,
            colors: ENTRY_COLORS
                .iter()
                .map(|c| ColorChoice {
                    id: (*c).to_owned(),
                    name: texts.get(color_key(c)),
                })
                .collect(),
            spaces,
            default_space: match current {
                EntrySpace::Personal => None,
                EntrySpace::Household(id) => Some(id),
            },
            sync,
        }
    }
}

fn row(item: &Item, texts: &Texts, names: &Names) -> EntryRow {
    let day = item.day.parse::<Date>().ok();
    let day_text = day
        .and_then(calendar_date)
        .map(|d| texts.date(d, DateLength::Medium));
    let owner = item
        .owner
        .map(|o| (names.people)(o).unwrap_or_else(|| texts.get("tasks-someone")))
        .unwrap_or_default();
    let space = match item.space {
        EntrySpace::Personal => names.personal.clone(),
        EntrySpace::Household(id) => (names.households)(id).unwrap_or_default(),
    };
    let color = texts.get(color_key(&item.color));
    EntryRow {
        id: target_id(item.target),
        title: item.title.clone(),
        color: item.color.clone(),
        color_name: color,
        day: item.day.clone(),
        day_text,
        owner,
        space,
        waiting: item.waiting,
    }
}

fn target_id(target: Target) -> String {
    match target {
        Target::Server(id) => format!("s{id}"),
        Target::Local(key) => format!("l{}", key.simple()),
    }
}

fn parse_target(id: &str) -> Option<Target> {
    if let Some(rest) = id.strip_prefix('s') {
        rest.parse().ok().map(Target::Server)
    } else {
        let rest = id.strip_prefix('l')?;
        Uuid::parse_str(rest).ok().map(Target::Local)
    }
}
