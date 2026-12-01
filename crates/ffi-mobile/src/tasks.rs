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
