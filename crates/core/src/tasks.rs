//! To-do tasks that work without a connection: what this device knows of them,
//! the changes made here that the server has not seen yet, and the rules that
//! turn both into rows. No I/O happens here.
//!
//! The server assigns every task's id. A task made offline has none yet, so it
//! is known here by the key its create request carries; once the server has
//! answered, the key maps to the id. Everything made here and not yet sent sits
//! in a queue that is sent in order, and the screens show the server's tasks
//! with the queue applied on top, so a change shows at once. A change reaches
//! the server after the ones before it, and the last to arrive wins.

use std::collections::{BTreeMap, BTreeSet};

use i18n::{CalendarDate, DateLength, Texts, Value};
use jiff::Span;
use jiff::civil::Date;
use protocol::task::{
    CreateTask, MAX_TASK_NOTE_CHARS, MAX_TASK_TITLE_CHARS, NewRepeat, Repeat, RepeatKind, Task,
    TaskSpace, TasksResponse, UpdateTask,
};
use protocol::{ErrorCode, UserId, Uuid};
use serde::{Deserialize, Serialize};

use crate::view::{AssigneeChoice, RoutineRow, SyncView, TaskRow, TasksView};

/// Where this device keeps its copy.
pub(crate) const STORAGE_KEY: &str = "tasks";

/// Which task a change is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Target {
    Server(u64),
    /// Made here; the server has not answered yet, or the answer is in
    /// `aliases`.
    Local(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Change {
    Create(CreateTask),
    SetDone {
        target: Target,
        done: bool,
    },
    /// Checks a recurring task on a day, or with `None` takes the check back.
    Check {
        target: Target,
        day: Option<String>,
    },
    Update {
        target: Target,
        update: UpdateTask,
    },
    Delete {
        target: Target,
    },
}

/// What to send next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Request {
    Create(CreateTask),
    SetDone { task: u64, done: bool },
    Check { task: u64, day: Option<String> },
    Update { task: u64, update: UpdateTask },
    Delete { task: u64 },
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Tasks {
    /// Whether changes that wait to be sent may be shown yet. Set by the
    /// actor, so a quick send never flashes "not sent yet".
    #[serde(skip)]
    pub show_waiting: bool,
    /// Whose tasks these are. Another person signing in starts afresh.
    pub user: Option<UserId>,
    /// As the server last told us.
    server: BTreeMap<u64, Task>,
    /// Changes made here, oldest first. The first may be on its way.
    queue: Vec<Change>,
    /// Everything visible with a version up to this is in `server`.
    pub since: u64,
    /// The households the tasks were fetched for.
    households: BTreeSet<u64>,
    /// The ids the server gave to tasks made here.
    aliases: BTreeMap<Uuid, u64>,
    /// The last request to the server did not get through.
    #[serde(skip)]
    pub unreachable: bool,
    #[serde(skip)]
    pub sending: bool,
    #[serde(skip)]
    pub fetching: bool,
    /// A fetch is wanted: after connecting, and after a household was joined.
    #[serde(skip)]
    pub fetch_due: bool,
    /// Which kind of recurring task the list shows; `None` shows all.
    #[serde(skip)]
    pub filter: Option<RepeatKind>,
}

/// A task as the screens see it: the server's with the queue applied.
struct Item {
    target: Target,
    space: TaskSpace,
    title: String,
    note: Option<String>,
    due: Option<String>,
    assignee: Option<UserId>,
    done: bool,
    repeat: Option<Repeat>,
    deleted: bool,
    /// A change to it has not reached the server.
    waiting: bool,
    /// Creation order, for ties.
    order: u64,
}

/// Why a task cannot be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    Title,
    Note,
    Due,
    Assignee,
    Interval,
}

impl Refusal {
    pub fn code(self) -> ErrorCode {
        match self {
            Self::Title => ErrorCode::InvalidName,
            Self::Note => ErrorCode::NoteTooLong,
            Self::Due => ErrorCode::InvalidDueDay,
            Self::Assignee => ErrorCode::InvalidAssignee,
            Self::Interval => ErrorCode::InvalidInterval,
        }
    }
}

/// What a person entered for a new task.
pub(crate) struct Entered {
    pub title: String,
    pub note: Option<String>,
    pub due: Option<String>,
    pub assignee: Option<UserId>,
    /// Makes it a recurring task.
    pub repeat: Option<NewRepeat>,
}

/// Checks and tidies a title and a note.
fn tidy(title: &str, note: Option<String>) -> Result<(String, Option<String>), Refusal> {
    let title = title.trim().to_owned();
    if !(1..=MAX_TASK_TITLE_CHARS).contains(&title.chars().count())
        || title.chars().any(char::is_control)
    {
        return Err(Refusal::Title);
    }
    let note = note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    if note
        .as_ref()
        .is_some_and(|n| n.chars().count() > MAX_TASK_NOTE_CHARS)
    {
        return Err(Refusal::Note);
    }
    Ok((title, note))
}

/// Whether `text` is a calendar day written `YYYY-MM-DD`.
pub(crate) fn is_day(text: &str) -> bool {
    text.len() == 10
        && text.bytes().filter(|b| *b == b'-').count() == 2
        && text.parse::<Date>().is_ok()
}

impl Tasks {
    /// How many changes wait to be sent.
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

    /// Starts afresh unless these are `user`'s tasks.
    pub fn belong_to(&mut self, user: UserId) {
        if self.user != Some(user) {
            *self = Self {
                user: Some(user),
                ..Self::default()
            };
        }
    }

    /// Checks what was entered and queues a new task. `members` are the people
    /// who can be assigned in a household space.
    pub fn add(
        &mut self,
        space: TaskSpace,
        entered: Entered,
        members: &[UserId],
    ) -> Result<(), Refusal> {
        let (title, note) = tidy(&entered.title, entered.note)?;
        let due = entered.due.filter(|d| !d.trim().is_empty());
        if due.as_ref().is_some_and(|d| !is_day(d)) {
            return Err(Refusal::Due);
        }
        // Only people of the household, and nobody on a personal task.
        let assignable = matches!(space, TaskSpace::Household(_));
        if entered
            .assignee
            .is_some_and(|a| !assignable || !members.contains(&a))
        {
            return Err(Refusal::Assignee);
        }
        // A recurring task is due by its interval and is nobody's in particular.
        if entered
            .repeat
            .is_some_and(|r| !r.is_valid() || due.is_some() || entered.assignee.is_some())
        {
            return Err(Refusal::Interval);
        }
        self.queue.push(Change::Create(CreateTask {
            key: Uuid::new_v4(),
            space,
            title,
            note,
            due,
            assignee: entered.assignee,
            repeat: entered.repeat,
        }));
        Ok(())
    }

    /// Queues checking a recurring task on `day`.
    pub fn check(&mut self, target: Target, day: String) {
        let target = self.resolve(target);
        self.queue.push(Change::Check {
            target,
            day: Some(day),
        });
    }

    /// Queues taking back the last check of a recurring task.
    pub fn uncheck(&mut self, target: Target) {
        let target = self.resolve(target);
        self.queue.push(Change::Check { target, day: None });
    }

    /// Checks and queues new text, and for a recurring task a new kind and
    /// interval.
    pub fn update(
        &mut self,
        target: Target,
        title: &str,
        note: Option<String>,
        repeat: Option<NewRepeat>,
    ) -> Result<(), Refusal> {
        let (title, note) = tidy(title, note)?;
        if repeat.is_some_and(|r| !r.is_valid()) {
            return Err(Refusal::Interval);
        }
        let target = self.resolve(target);
        self.queue.push(Change::Update {
            target,
            update: UpdateTask {
                title,
                note,
                repeat,
            },
        });
        Ok(())
    }

    /// Queues deleting a task.
    pub fn delete(&mut self, target: Target) {
        let target = self.resolve(target);
        self.queue.push(Change::Delete { target });
    }

    /// Whether the task a row stands for recurs.
    pub fn recurs(&self, target: Target) -> bool {
        self.items()
            .iter()
            .any(|i| i.target == target && i.repeat.is_some())
    }

    /// The task a row stands for, by the id its row carried, if it is still
    /// there.
    pub fn target(&self, id: &str) -> Option<Target> {
        let target = self.resolve(parse_target(id)?);
        self.items()
            .iter()
            .any(|item| item.target == target)
            .then_some(target)
    }

    /// Queues ticking a task off, or back to open.
    pub fn set_done(&mut self, target: Target, done: bool) {
        let target = self.resolve(target);
        self.queue.push(Change::SetDone { target, done });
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

    /// The change to send next, or `None` with an empty queue. A tick on a
    /// task that was never created, because the server refused it, is dropped.
    pub fn next_request(&mut self) -> Option<Request> {
        loop {
            let (target, request) = match self.queue.first()? {
                Change::Create(create) => return Some(Request::Create(create.clone())),
                Change::SetDone { target, done } => (
                    *target,
                    Request::SetDone {
                        task: 0,
                        done: *done,
                    },
                ),
                Change::Check { target, day } => (
                    *target,
                    Request::Check {
                        task: 0,
                        day: day.clone(),
                    },
                ),
                Change::Update { target, update } => (
                    *target,
                    Request::Update {
                        task: 0,
                        update: update.clone(),
                    },
                ),
                Change::Delete { target } => (*target, Request::Delete { task: 0 }),
            };
            let Target::Server(id) = self.resolve(target) else {
                self.queue.remove(0);
                continue;
            };
            return Some(match request {
                Request::SetDone { done, .. } => Request::SetDone { task: id, done },
                Request::Check { day, .. } => Request::Check { task: id, day },
                Request::Update { update, .. } => Request::Update { task: id, update },
                Request::Delete { .. } => Request::Delete { task: id },
                create @ Request::Create(_) => create,
            });
        }
    }

    /// The server took the first change in the queue and answered with the task.
    pub fn sent(&mut self, task: Task) {
        if let Some(Change::Create(create)) = self.queue.first() {
            self.aliases.insert(create.key, task.id);
        }
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
        self.merge(task);
    }

    /// The server refused the first change for good.
    pub fn refused(&mut self) {
        if !self.queue.is_empty() {
            self.queue.remove(0);
        }
    }

    /// Takes a task from the server if it is newer than ours.
    pub fn merge(&mut self, task: Task) {
        if self
            .server
            .get(&task.id)
            .is_none_or(|known| known.version < task.version)
        {
            self.server.insert(task.id, task);
        }
    }

    /// Takes a fetched list of changes.
    pub fn fetched(&mut self, response: TasksResponse) {
        for task in response.tasks {
            self.merge(task);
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
        let gone = |space: &TaskSpace| matches!(space, TaskSpace::Household(h) if !now.contains(h));
        self.server.retain(|_, t| !gone(&t.space));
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

    fn items(&self) -> Vec<Item> {
        let mut items: Vec<Item> = self
            .server
            .values()
            .map(|t| Item {
                target: Target::Server(t.id),
                space: t.space,
                title: t.title.clone(),
                note: t.note.clone(),
                due: t.due.clone(),
                assignee: t.assignee,
                done: t.done,
                repeat: t.repeat.clone(),
                deleted: t.deleted,
                waiting: false,
                order: t.id,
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
                        title: create.title.clone(),
                        note: create.note.clone(),
                        due: create.due.clone(),
                        assignee: create.assignee,
                        done: false,
                        repeat: create.repeat.map(|r| Repeat {
                            kind: r.kind,
                            every_days: r.every_days,
                            checked: None,
                            previous: None,
                        }),
                        deleted: false,
                        waiting: true,
                        order: local,
                    });
                }
                Change::Check { target, day } => {
                    let target = self.resolve(*target);
                    let found = items.iter_mut().find(|i| i.target == target);
                    if let Some((item, repeat)) =
                        found.and_then(|i| i.repeat.as_mut().map(|r| (&mut i.waiting, r)))
                    {
                        match day {
                            Some(day) if repeat.checked.as_deref() != Some(day) => {
                                repeat.previous = repeat.checked.take();
                                repeat.checked = Some(day.clone());
                            }
                            Some(_) => {}
                            None => repeat.checked = repeat.previous.take(),
                        }
                        *item = true;
                    }
                }
                Change::Update { target, update } => {
                    let target = self.resolve(*target);
                    if let Some(item) = items.iter_mut().find(|i| i.target == target) {
                        item.title.clone_from(&update.title);
                        item.note.clone_from(&update.note);
                        if let (Some(new), Some(repeat)) = (update.repeat, item.repeat.as_mut()) {
                            repeat.kind = new.kind;
                            repeat.every_days = new.every_days;
                        }
                        item.waiting = true;
                    }
                }
                Change::Delete { target } => {
                    let target = self.resolve(*target);
                    if let Some(item) = items.iter_mut().find(|i| i.target == target) {
                        item.deleted = true;
                    }
                }
                Change::SetDone { target, done } => {
                    let target = self.resolve(*target);
                    if let Some(item) = items.iter_mut().find(|i| i.target == target) {
                        item.done = *done;
                        item.waiting = true;
                    }
                }
            }
        }
        items.retain(|i| !i.deleted);
        if !self.show_waiting {
            items.iter_mut().for_each(|i| i.waiting = false);
        }
        items
    }

    /// What the screens draw. `space` is the current one and `today` the day
    /// on this device.
    pub fn view(
        &self,
        space: TaskSpace,
        today: Option<Date>,
        texts: &Texts,
        names: &Names,
        sync: SyncView,
        assignees: Vec<AssigneeChoice>,
    ) -> TasksView {
        let items = self.items();
        let row = |item: &Item| row(item, today, texts, names);
        let mut home: Vec<&Item> = items
            .iter()
            .filter(|i| i.space == space && i.repeat.is_none())
            .collect();
        // Open ones first, by due day with the undated last, then in the order
        // they were made.
        home.sort_by(|a, b| {
            (a.done, a.due.is_none(), &a.due, a.order).cmp(&(
                b.done,
                b.due.is_none(),
                &b.due,
                b.order,
            ))
        });
        let mut due_now: Vec<&Item> = items
            .iter()
            .filter(|i| {
                !i.done
                    && i.repeat.is_none()
                    && today.is_some_and(|today| {
                        i.due
                            .as_deref()
                            .and_then(|due| due.parse::<Date>().ok())
                            .is_some_and(|due| due <= today)
                    })
            })
            .collect();
        due_now.sort_by(|a, b| (&a.due, a.order).cmp(&(&b.due, b.order)));
        let routine = |item: &Item| routine_row(item, today, texts, names);
        let mut routines: Vec<(&Item, Routine)> = items
            .iter()
            .filter_map(|i| Some((i, Routine::of(i, today)?)))
            .collect();
        // Overdue first, then what is due soonest.
        routines.sort_by(|(a, x), (b, y)| {
            (!x.due_now, x.due, a.order).cmp(&(!y.due_now, y.due, b.order))
        });
        let current = routines
            .iter()
            .filter(|(i, r)| i.space == space && self.filter.is_none_or(|f| f == r.kind));
        let everywhere = routines.iter().filter(|(_, r)| r.due_now);
        TasksView {
            home: home.into_iter().map(row).collect(),
            today: due_now.into_iter().map(row).collect(),
            routines: current.map(|(i, _)| routine(i)).collect(),
            routines_today: everywhere.map(|(i, _)| routine(i)).collect(),
            routine_filter: self.filter,
            assignees,
            sync,
        }
    }
}

/// When a recurring task is due.
struct Routine {
    kind: RepeatKind,
    /// The day it is due from: the day it was last checked plus its interval,
    /// or today if it never was.
    due: Option<Date>,
    due_now: bool,
    /// Days past the due day.
    late_days: u32,
}

impl Routine {
    /// `None` for a task that does not recur.
    fn of(item: &Item, today: Option<Date>) -> Option<Self> {
        let repeat = item.repeat.as_ref()?;
        let due = match repeat.checked.as_deref() {
            Some(checked) => checked.parse::<Date>().ok().and_then(|d| {
                d.checked_add(Span::new().days(i64::from(repeat.every_days)))
                    .ok()
            }),
            // Never checked: due at once.
            None => today,
        };
        let late_days = due
            .zip(today)
            .map(|(due, today)| u32::try_from((today - due).get_days()).unwrap_or(0))
            .unwrap_or(0);
        // A day nobody can read counts as due, so that nothing is hidden.
        let due_now = due.zip(today).is_none_or(|(due, today)| due <= today);
        Some(Self {
            kind: repeat.kind,
            due,
            due_now,
            late_days,
        })
    }
}

fn calendar_date(d: Date) -> Option<CalendarDate> {
    Some(CalendarDate {
        year: i32::from(d.year()),
        month: u8::try_from(d.month()).ok()?,
        day: u8::try_from(d.day()).ok()?,
    })
}

fn routine_row(item: &Item, today: Option<Date>, texts: &Texts, names: &Names) -> RoutineRow {
    let (Some(repeat), Some(routine)) = (item.repeat.as_ref(), Routine::of(item, today)) else {
        unreachable!("only recurring tasks are drawn as such");
    };
    let count = |n: u32| [("count", Value::from(n))];
    let status = if routine.late_days > 0 {
        texts.format("routine-late", &count(routine.late_days))
    } else if routine.due_now {
        texts.get("routine-due-today")
    } else {
        let days = routine
            .due
            .zip(today)
            .map_or(0, |(due, today)| (due - today).get_days());
        texts.format("routine-in", &count(u32::try_from(days).unwrap_or(0)))
    };
    let checked = repeat
        .checked
        .as_deref()
        .and_then(|c| c.parse::<Date>().ok());
    let checked_text = match checked.and_then(calendar_date) {
        Some(date) => texts.format(
            "routine-checked",
            &[("date", Value::Text(texts.date(date, DateLength::Medium)))],
        ),
        None => texts.get("routine-never"),
    };
    let title = Value::Text(item.title.clone());
    let named = |key: &str| texts.format(key, &[("title", title.clone())]);
    RoutineRow {
        id: target_id(item.target),
        title: item.title.clone(),
        note: item.note.clone(),
        kind: repeat.kind,
        kind_label: texts.get(kind_key(repeat.kind)),
        every_days: repeat.every_days,
        every_text: texts.format("routine-every", &count(u32::from(repeat.every_days))),
        due: routine.due.map(|d| d.to_string()),
        due_now: routine.due_now,
        late_days: routine.late_days,
        status_text: status,
        checked_text,
        can_undo: repeat.checked.is_some(),
        waiting: item.waiting,
        space: match item.space {
            TaskSpace::Personal => names.personal.clone(),
            TaskSpace::Household(id) => (names.households)(id).unwrap_or_default(),
        },
        check_label: named("routine-check"),
        undo_label: named("routine-undo"),
        edit_label: named("routine-edit"),
        delete_label: named("routine-delete"),
    }
}

fn kind_key(kind: RepeatKind) -> &'static str {
    match kind {
        RepeatKind::Chore => "routine-kind-chore",
        RepeatKind::Maintenance => "routine-kind-maintenance",
        RepeatKind::Plant => "routine-kind-plant",
        RepeatKind::Pet => "routine-kind-pet",
    }
}

/// Names for the rows.
pub(crate) struct Names<'a> {
    /// The handle of a person who shares a household with this one.
    pub people: &'a dyn Fn(UserId) -> Option<String>,
    pub households: &'a dyn Fn(u64) -> Option<String>,
    pub personal: String,
}

fn row(item: &Item, today: Option<Date>, texts: &Texts, names: &Names) -> TaskRow {
    let due = item.due.as_deref().and_then(|d| d.parse::<Date>().ok());
    let overdue = !item.done && due.zip(today).is_some_and(|(due, today)| due < today);
    let due_text = due.and_then(|d| {
        Some(texts.date(
            CalendarDate {
                year: i32::from(d.year()),
                month: u8::try_from(d.month()).ok()?,
                day: u8::try_from(d.day()).ok()?,
            },
            DateLength::Medium,
        ))
    });
    let assignee = item
        .assignee
        .map(|a| (names.people)(a).unwrap_or_else(|| texts.get("tasks-someone")));
    let space = match item.space {
        TaskSpace::Personal => names.personal.clone(),
        TaskSpace::Household(id) => (names.households)(id).unwrap_or_default(),
    };
    let title = Value::Text(item.title.clone());
    TaskRow {
        id: target_id(item.target),
        title: item.title.clone(),
        note: item.note.clone(),
        due: item.due.clone(),
        due_text,
        overdue,
        done: item.done,
        waiting: item.waiting,
        assignee,
        space,
        toggle_label: texts.format(
            if item.done {
                "tasks-reopen"
            } else {
                "tasks-complete"
            },
            &[("title", title)],
        ),
    }
}

/// The id a row carries.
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

/// Words for what is waiting to be sent and for being offline.
pub(crate) fn sync_view(offline: bool, waiting: usize, texts: &Texts) -> SyncView {
    let count = u32::try_from(waiting).unwrap_or(u32::MAX);
    let key = match (offline, waiting) {
        (true, 0) => "tasks-sync-offline",
        (true, _) => "tasks-sync-offline-waiting",
        (false, 0) => "",
        (false, _) => "tasks-sync-waiting",
    };
    SyncView {
        offline,
        waiting: count,
        text: if key.is_empty() {
            String::new()
        } else {
            texts.format(key, &[("count", count.into())])
        },
    }
}
