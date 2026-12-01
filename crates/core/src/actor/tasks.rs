//! What the actor does for tasks: keeps them on the device, sends the queued
//! changes one at a time in order, fetches what changed elsewhere, and takes
//! live changes in.

use protocol::task::{self, CheckTask, NewRepeat, SetTaskDone, Task, TaskSpace, TasksResponse};
use protocol::{ErrorCode, UserId};

use super::{Actor, Failure, Msg};
use crate::notice::{Notice, Reason};
use crate::tasks::{Entered, Names, Request, STORAGE_KEY, Tasks, sync_view};
use crate::view::{AssigneeChoice, ConnectionState, TasksView};
use i18n::Texts;

/// Whether sending the same thing again later can work.
fn worth_retrying(reason: Reason) -> bool {
    match reason {
        Reason::Unreachable | Reason::Unreadable => true,
        Reason::Status(status) => status >= 500 || status == 408 || status == 429,
        Reason::Code(code) => matches!(code, ErrorCode::RateLimited | ErrorCode::Internal),
    }
}

impl Actor {
    /// Takes up the tasks kept on this device, which need no connection.
    pub(super) async fn load_tasks(&mut self) {
        if let Ok(Some(saved)) = self.deps.storage.get(STORAGE_KEY).await {
            // Unreadable, perhaps from a newer build, starts afresh.
            self.tasks = serde_json::from_str(&saved).unwrap_or_default();
        }
    }

    pub(super) async fn save_tasks(&self) {
        let saved = match serde_json::to_string(&self.tasks) {
            Ok(saved) => saved,
            Err(e) => return tracing::error!(error = %e, "could not encode the tasks"),
        };
        // The change stays in memory, so only a restart would lose it.
        if let Err(e) = self.deps.storage.set(STORAGE_KEY, &saved).await {
            tracing::warn!(error = %e, "could not save the tasks");
        }
    }

    pub(super) async fn forget_tasks(&mut self) {
        self.tasks = Tasks::default();
        if let Err(e) = self.deps.storage.remove(STORAGE_KEY).await {
            tracing::warn!(error = %e, "could not forget the tasks");
        }
    }

    /// The signed-in person's tasks are the ones kept here, or else none.
    pub(super) fn tasks_for(&mut self, user: UserId) {
        self.tasks.belong_to(user);
    }

    /// The space new tasks go into.
    fn task_space(&self) -> TaskSpace {
        self.households
            .current()
            .map_or(TaskSpace::Personal, |h| TaskSpace::Household(h.id))
    }

    /// What the task screens show.
    pub(super) fn tasks_view(&self, texts: &Texts) -> TasksView {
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
        let name_of = |id: UserId| members.iter().find(|m| m.id == id).map(|m| handle(&m.name));
        let household_name = |id: u64| {
            self.households
                .list
                .iter()
                .flatten()
                .find(|h| h.id == id)
                .map(|h| h.name.clone())
        };
        let names = Names {
            people: &name_of,
            households: &household_name,
            personal: texts.get("space-personal"),
        };
        let assignees = self
            .households
            .current()
            .map(|h| {
                h.members
                    .iter()
                    .map(|m| AssigneeChoice {
                        id: m.id,
                        name: handle(&m.name),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // Without the socket, or with a request that did not get through.
        let offline = self.tasks.unreachable
            || self.notes.unreachable
            || matches!(
                self.status,
                ConnectionState::Reconnecting { .. }
                    | ConnectionState::Offline
                    | ConnectionState::UpdateRequired
            );
        let today = self.device.today(self.deps.clock.now_ms());
        self.tasks.view(
            self.task_space(),
            today,
            texts,
            &names,
            sync_view(
                offline,
                self.tasks.waiting() + self.notes.waiting() + self.calendar.waiting(),
                texts,
            ),
            assignees,
        )
    }

    pub(super) async fn add_task(&mut self, entered: Entered) {
        if self.token.is_none() {
            return;
        }
        let members: Vec<UserId> = self
            .households
            .current()
            .map(|h| h.members.iter().map(|m| m.id).collect())
            .unwrap_or_default();
        let space = self.task_space();
        match self.tasks.add(space, entered, &members) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::TaskNotMade(refusal.code()));
                return;
            }
        }
        self.save_tasks().await;
        self.sync_tasks();
    }

    pub(super) async fn set_task_done(&mut self, id: &str, done: bool) {
        let Some(target) = self.tasks.target(id) else {
            return;
        };
        self.tasks.set_done(target, done);
        self.save_tasks().await;
        self.sync_tasks();
    }

    /// Checks a recurring task off for today, or takes the last check back.
    pub(super) async fn check_routine(&mut self, id: &str, checked: bool) {
        let Some(target) = self.tasks.target(id) else {
            return;
        };
        if !self.tasks.recurs(target) {
            return;
        }
        if checked {
            // The day on this device; without a usable clock nothing is guessed.
            let Some(today) = self.device.today(self.deps.clock.now_ms()) else {
                return;
            };
            self.tasks.check(target, today.to_string());
        } else {
            self.tasks.uncheck(target);
        }
        self.save_tasks().await;
        self.sync_tasks();
    }

    pub(super) async fn update_routine(
        &mut self,
        id: &str,
        title: &str,
        note: Option<String>,
        repeat: NewRepeat,
    ) {
        let Some(target) = self.tasks.target(id) else {
            return;
        };
        if !self.tasks.recurs(target) {
            return;
        }
        match self.tasks.update(target, title, note, Some(repeat)) {
            Ok(()) => self.error = None,
            Err(refusal) => {
                self.error = Some(Notice::TaskNotMade(refusal.code()));
                return;
            }
        }
        self.save_tasks().await;
        self.sync_tasks();
    }

    pub(super) async fn delete_task(&mut self, id: &str) {
        let Some(target) = self.tasks.target(id) else {
            return;
        };
        self.tasks.delete(target);
        self.save_tasks().await;
        self.sync_tasks();
    }

    /// Starts whatever there is to do for the server: fetch what changed, and
    /// send the next queued change. Failures wait for the next tick.
    pub(super) fn sync_tasks(&mut self) {
        if self.token.is_none() || self.background {
            return;
        }
        let session = self.session;
        if self.tasks.fetch_due && !self.tasks.fetching {
            self.tasks.fetch_due = false;
            self.tasks.fetching = true;
            let request = self.get(&task::tasks_since_path(self.tasks.since));
            self.call(request, move |result| Msg::TasksFetched { session, result });
        }
        if self.tasks.sending {
            return;
        }
        let Some(next) = self.tasks.next_request() else {
            return;
        };
        self.tasks.sending = true;
        let request = match next {
            Request::Create(create) => {
                self.post(task::TASKS_PATH, serde_json::to_string(&create), true)
            }
            Request::SetDone { task, done } => self.put(
                &task::task_path(task),
                serde_json::to_string(&SetTaskDone { done }),
            ),
            Request::Check { task, day } => self.post(
                &task::check_path(task),
                serde_json::to_string(&CheckTask { day }),
                false,
            ),
            Request::Update { task, update } => {
                self.put(&task::edit_path(task), serde_json::to_string(&update))
            }
            Request::Delete { task } => self.delete(&task::task_path(task)),
        };
        self.call(request, move |result| Msg::TaskSent { session, result });
    }

    pub(super) async fn task_sent(&mut self, result: Result<Task, Failure>) {
        self.tasks.sending = false;
        self.tasks.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(task) => {
                self.tasks.sent(task);
                self.save_tasks().await;
                self.sync_tasks();
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            // Sent again at the next tick; the key makes that safe.
            Err(Failure::Other(reason)) if worth_retrying(reason) => {}
            Err(Failure::Other(reason)) => {
                self.tasks.refused();
                self.error = Some(Notice::TaskRefused(reason));
                self.save_tasks().await;
                self.sync_tasks();
            }
        }
    }

    pub(super) async fn tasks_fetched(&mut self, result: Result<TasksResponse, Failure>) {
        self.tasks.fetching = false;
        self.tasks.unreachable = matches!(result, Err(Failure::Other(Reason::Unreachable)));
        match result {
            Ok(response) => {
                self.tasks.fetched(response);
                self.save_tasks().await;
            }
            Err(Failure::Unauthorized) => self.session_expired().await,
            // Asked again at the next tick.
            Err(Failure::Other(_)) => self.tasks.fetch_due = true,
        }
    }

    /// A task changed elsewhere, or here on another device.
    pub(super) async fn task_changed(&mut self, task: Task) {
        self.tasks.merge(task);
        self.save_tasks().await;
    }

    /// The households were listed or changed: forget what belonged to those
    /// left, and fetch the tasks of those joined.
    pub(super) async fn tasks_households(&mut self) {
        let ids: Vec<u64> = self
            .households
            .list
            .iter()
            .flatten()
            .map(|h| h.id)
            .collect();
        self.tasks.households_are(&ids);
        self.save_tasks().await;
        self.sync_tasks();
    }
}
