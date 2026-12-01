//! The task screens: Home lists the current space's tasks and adds one, Today
//! lists what is due. The core decides what each shows, and works the same
//! without a connection.

use app_core::{AssigneeChoice, Event, TaskRow, TasksView};
use gpui::{AnyElement, ClickEvent, Context, Entity, Window, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::HouseholdView;

/// The fields of the form that adds a task, and who it is for.
pub(crate) struct TaskForms {
    pub title: Entity<TextInput>,
    pub note: Entity<TextInput>,
    pub due: Entity<TextInput>,
    /// A member of the current household; `None` is nobody.
    assignee: Option<u64>,
}

impl TaskForms {
    pub fn new(title: Entity<TextInput>, note: Entity<TextInput>, due: Entity<TextInput>) -> Self {
        Self {
            title,
            note,
            due,
            assignee: None,
        }
    }

    pub fn fields(&self) -> [&Entity<TextInput>; 3] {
        [&self.title, &self.note, &self.due]
    }
}

impl HouseholdView {
    /// Sends the form. A task that cannot be made is reported by the core; one
    /// that can shows in the list at once, so the form is emptied.
    pub(crate) fn add_task(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = |field: &Entity<TextInput>| field.read(cx).text().to_owned();
        let title = read(&self.task_forms.title);
        let optional = |text: String| (!text.trim().is_empty()).then_some(text);
        let note = optional(read(&self.task_forms.note));
        let due = optional(read(&self.task_forms.due));
        let valid = self
            .vm
            .tasks
            .as_ref()
            .zip(self.task_forms.assignee)
            .is_none_or(|(tasks, id)| tasks.assignees.iter().any(|a| a.id.0 == id));
        let assignee = self
            .task_forms
            .assignee
            .filter(|_| valid)
            .map(app_core::UserId);
        let sendable = !title.trim().is_empty();
        self.core.dispatch(Event::AddTask {
            title,
            note,
            due,
            assignee,
        });
        if sendable {
            for field in self.task_forms.fields() {
                field.update(cx, |input, cx| input.set_text("", window, cx));
            }
        }
    }

    fn task_row(&self, row: &TaskRow, show_space: bool, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let mut details = Vec::new();
        if show_space {
            details.push(row.space.clone());
        }
        if row.overdue {
            details.push(self.texts.get("tasks-overdue"));
        }
        if let Some(due) = &row.due_text {
            let args = [("date", app_core::Value::Text(due.clone()))];
            details.push(self.texts.format("tasks-due", &args));
        }
        if let Some(assignee) = &row.assignee {
            let args = [("name", app_core::Value::Text(assignee.clone()))];
            details.push(self.texts.format("tasks-for", &args));
        }
        if row.waiting {
            details.push(self.texts.get("tasks-waiting"));
        }
        let id = row.id.clone();
        let done = row.done;
        div()
            .flex()
            .flex_col()
            .child(
                // The accessible name says what ticking does and starts with
                // the title; the amount slot holds the details.
                ui::check_row(
                    palette,
                    format!("task-{}", row.id),
                    row.title.clone(),
                    details.join(" · "),
                    row.done,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                    this.core.dispatch(Event::SetTaskDone {
                        id: id.clone(),
                        done: !done,
                    });
                })),
            )
            .when_some(row.note.clone(), |this, note| {
                this.child(ui::note(palette, note))
            })
            .into_any_element()
    }

    fn task_list(
        &self,
        rows: &[TaskRow],
        show_space: bool,
        empty: (&str, &str),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = self.theme.palette;
        if rows.is_empty() {
            return ui::card(palette)
                .border_1()
                .border_color(rgb(palette.line))
                .child(text(tokens::ITEM).child(self.t(empty.0)))
                .child(ui::note(palette, self.t(empty.1)))
                .into_any_element();
        }
        ui::card(palette)
            .children(rows.iter().map(|row| self.task_row(row, show_space, cx)))
            .into_any_element()
    }

    /// The offline and waiting notice, if there is one.
    fn sync_notice(&self, tasks: &TasksView) -> Option<AnyElement> {
        let palette = self.theme.palette;
        (!tasks.sync.text.is_empty()).then(|| {
            div()
                .flex_none()
                .p(px(space::S3))
                .rounded(px(tokens::radius::SMALL))
                .bg(rgb(palette.sunken))
                .child(text(tokens::LABEL).child(tasks.sync.text.clone()))
                .into_any_element()
        })
    }

    pub(crate) fn today_screen(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tasks = self.vm.tasks.clone().unwrap_or_default();
        let mut screen: Vec<AnyElement> = self.sync_notice(&tasks).into_iter().collect();
        screen.push(self.task_list(
            &tasks.today,
            true,
            ("tasks-empty-today-title", "tasks-empty-today-note"),
            cx,
        ));
        screen.extend(self.calendar_today_card(cx));
        screen
    }

    pub(crate) fn home_screen(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let tasks = self.vm.tasks.clone().unwrap_or_default();
        let mut screen: Vec<AnyElement> = self.sync_notice(&tasks).into_iter().collect();

        let mut form = ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::LABEL).child(self.t("tasks-add-heading")))
            .child(ui::field(
                palette,
                self.t("tasks-field-title"),
                self.task_forms.title.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("tasks-field-note"),
                self.task_forms.note.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("tasks-field-due"),
                self.task_forms.due.clone(),
                None,
            ))
            .child(ui::meta(palette, self.t("tasks-due-hint")));
        if !tasks.assignees.is_empty() {
            form = form.child(self.assignee_choice(&tasks.assignees, cx));
        }
        screen.push(
            form.child(
                ui::button(palette, "add-task", self.t("tasks-add"), Kind::Solid).on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.add_task(window, cx)),
                ),
            )
            .into_any_element(),
        );
        screen.push(self.task_list(
            &tasks.home,
            false,
            ("tasks-empty-home-title", "tasks-empty-home-note"),
            cx,
        ));
        screen.extend(self.calendar_screen(cx));
        screen
    }

    /// Who a new task goes to: nobody, or a member of the household.
    fn assignee_choice(&self, people: &[AssigneeChoice], cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let chosen = self.task_forms.assignee;
        let choice = |id: Option<u64>, label: String| {
            ui::segment(
                palette,
                format!("assignee-{}", id.unwrap_or(0)),
                label,
                chosen == id,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.task_forms.assignee = id;
                cx.notify();
            }))
        };
        ui::field(
            palette,
            self.t("tasks-field-assignee"),
            ui::track(palette)
                .flex_wrap()
                .child(choice(None, self.texts.get("tasks-assignee-nobody")))
                .children(people.iter().map(|p| choice(Some(p.id.0), p.name.clone()))),
            None,
        )
        .into_any_element()
    }
}
