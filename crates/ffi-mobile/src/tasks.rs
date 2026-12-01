//! Mirrors of the core's view models for to-do tasks.

use app_core as core;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TaskRow {
    /// What `SetTaskDone` takes.
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    /// `YYYY-MM-DD`.
    pub due: Option<String>,
    pub due_text: Option<String>,
    pub overdue: bool,
    pub done: bool,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    pub assignee: Option<String>,
    pub space: String,
    /// The name of the tick box.
    pub toggle_label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum RepeatKind {
    Chore,
    Maintenance,
    Plant,
    Pet,
}

impl From<core::RepeatKind> for RepeatKind {
    fn from(value: core::RepeatKind) -> Self {
        match value {
            core::RepeatKind::Chore => Self::Chore,
            core::RepeatKind::Maintenance => Self::Maintenance,
            core::RepeatKind::Plant => Self::Plant,
            core::RepeatKind::Pet => Self::Pet,
        }
    }
}

impl From<RepeatKind> for core::RepeatKind {
    fn from(value: RepeatKind) -> Self {
        match value {
            RepeatKind::Chore => Self::Chore,
            RepeatKind::Maintenance => Self::Maintenance,
            RepeatKind::Plant => Self::Plant,
            RepeatKind::Pet => Self::Pet,
        }
    }
}

/// One recurring task, for a list.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RoutineRow {
    pub id: String,
    pub title: String,
    pub note: Option<String>,
    pub kind: RepeatKind,
    pub kind_label: String,
    pub every_days: u16,
    pub every_text: String,
    /// `YYYY-MM-DD`.
    pub due: Option<String>,
    /// Due today or earlier: "To do" rather than "Later".
    pub due_now: bool,
    pub late_days: u32,
    pub status_text: String,
    pub checked_text: String,
    pub can_undo: bool,
    pub waiting: bool,
    pub space: String,
    pub check_label: String,
    pub undo_label: String,
    pub edit_label: String,
    pub delete_label: String,
}

impl From<core::RoutineRow> for RoutineRow {
    fn from(value: core::RoutineRow) -> Self {
        let core::RoutineRow {
            id,
            title,
            note,
            kind,
            kind_label,
            every_days,
            every_text,
            due,
            due_now,
            late_days,
            status_text,
            checked_text,
            can_undo,
            waiting,
            space,
            check_label,
            undo_label,
            edit_label,
            delete_label,
        } = value;
        Self {
            id,
            title,
            note,
            kind: kind.into(),
            kind_label,
            every_days,
            every_text,
            due,
            due_now,
            late_days,
            status_text,
            checked_text,
            can_undo,
            waiting,
            space,
            check_label,
            undo_label,
            edit_label,
            delete_label,
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct AssigneeChoice {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SyncView {
    pub offline: bool,
    pub waiting: u32,
    /// Empty when online with nothing waiting.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TasksView {
    /// The current space's tasks: open ones first by due day, then done ones.
    pub home: Vec<TaskRow>,
    /// Open tasks of every space due today or earlier.
    pub today: Vec<TaskRow>,
    /// Recurring tasks of the current space and kind: due ones first.
    pub routines: Vec<RoutineRow>,
    /// Due recurring tasks of every space, overdue first.
    pub routines_today: Vec<RoutineRow>,
    /// The kind `routines` is limited to; `None` shows all.
    pub routine_filter: Option<RepeatKind>,
    /// Who a new task in the current space can be given to.
    pub assignees: Vec<AssigneeChoice>,
    pub sync: SyncView,
}

impl From<core::TaskRow> for TaskRow {
    fn from(value: core::TaskRow) -> Self {
        let core::TaskRow {
            id,
            title,
            note,
            due,
            due_text,
            overdue,
            done,
            waiting,
            assignee,
            space,
            toggle_label,
        } = value;
        Self {
            id,
            title,
            note,
            due,
            due_text,
            overdue,
            done,
            waiting,
            assignee,
            space,
            toggle_label,
        }
    }
}

impl From<core::TasksView> for TasksView {
    fn from(value: core::TasksView) -> Self {
        let core::TasksView {
            home,
            today,
            routines,
            routines_today,
            routine_filter,
            assignees,
            sync:
                core::SyncView {
                    offline,
                    waiting,
                    text,
                },
        } = value;
        Self {
            home: home.into_iter().map(Into::into).collect(),
            today: today.into_iter().map(Into::into).collect(),
            routines: routines.into_iter().map(Into::into).collect(),
            routines_today: routines_today.into_iter().map(Into::into).collect(),
            routine_filter: routine_filter.map(Into::into),
            assignees: assignees
                .into_iter()
                .map(|core::AssigneeChoice { id, name }| AssigneeChoice { id: id.0, name })
                .collect(),
            sync: SyncView {
                offline,
                waiting,
                text,
            },
        }
    }
}
