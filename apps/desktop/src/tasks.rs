//! The task screens: Home lists the current space's tasks and adds one, Today
//! lists what is due. The core decides what each shows, and works the same
//! without a connection.

use std::time::Duration;

use app_core::{
    AssigneeChoice, Event, HomeSection, RepeatKind, RoutineRow, TaskRow, TasksView, Value,
};
use gpui::{
    Animation, AnimationExt, AnyElement, ClickEvent, Context, Entity, Window, div, prelude::*, px,
    rgb,
};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, radius, space};
use crate::ui::{self, Kind, text};
use crate::view::{HouseholdView, Modal};

/// The fields of the form that adds a task, and who it is for.
pub(crate) struct TaskForms {
    pub title: Entity<TextInput>,
    pub note: Entity<TextInput>,
    pub due: Entity<TextInput>,
    /// A member of the current household; `None` is nobody.
    assignee: Option<u64>,
    /// The fields of the form for recurring tasks.
    pub routine_title: Entity<TextInput>,
    pub routine_note: Entity<TextInput>,
    pub routine_every: Entity<TextInput>,
    kind: RepeatKind,
    /// The id of the recurring task being edited; `None` adds a new one.
    editing: Option<String>,
}

/// How long the circle takes to become a checkmark, and the card to leave.
/// The size of the round control.
const ROUND: f32 = 48.;
const CHECK_MS: u64 = 400;
const LEAVE_MS: u64 = 240;

const KINDS: [(RepeatKind, &str, &str); 4] = [
    (RepeatKind::Chore, "chore", "routine-filter-chore"),
    (
        RepeatKind::Maintenance,
        "maintenance",
        "routine-filter-maintenance",
    ),
    (RepeatKind::Plant, "plant", "routine-filter-plant"),
    (RepeatKind::Pet, "pet", "routine-filter-pet"),
];

impl TaskForms {
    pub fn new(
        title: Entity<TextInput>,
        note: Entity<TextInput>,
        due: Entity<TextInput>,
        routine: [Entity<TextInput>; 3],
    ) -> Self {
        let [routine_title, routine_note, routine_every] = routine;
        Self {
            title,
            note,
            due,
            assignee: None,
            routine_title,
            routine_note,
            routine_every,
            kind: RepeatKind::Chore,
            editing: None,
        }
    }

    pub fn fields(&self) -> [&Entity<TextInput>; 3] {
        [&self.title, &self.note, &self.due]
    }

    pub fn routine_fields(&self) -> [&Entity<TextInput>; 3] {
        [&self.routine_title, &self.routine_note, &self.routine_every]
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
            self.close_modal(window, cx);
        }
    }

    /// Sends the recurring-task form: a new task, or the changes to the one
    /// being edited. What is wrong with it is reported by the core, and what was
    /// entered stays to be fixed.
    pub(crate) fn submit_routine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = |field: &Entity<TextInput>| field.read(cx).text().to_owned();
        let title = read(&self.task_forms.routine_title);
        let note = read(&self.task_forms.routine_note);
        let note = (!note.trim().is_empty()).then_some(note);
        // Not a number is not guessed at: 0 is refused by the core.
        let every_days = read(&self.task_forms.routine_every)
            .trim()
            .parse()
            .unwrap_or(0);
        let kind = self.task_forms.kind;
        let fine = !title.trim().is_empty() && (1..=365).contains(&every_days);
        match self.task_forms.editing.clone() {
            Some(id) => self.core.dispatch(Event::UpdateRoutine {
                id,
                title,
                note,
                kind,
                every_days,
            }),
            None => self.core.dispatch(Event::AddRoutine {
                title,
                note,
                kind,
                every_days,
            }),
        }
        if fine {
            self.close_modal(window, cx);
        }
    }

    pub(crate) fn stop_editing_task(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.task_forms.editing = None;
        for field in self.task_forms.routine_fields() {
            field.update(cx, |input, cx| input.set_text("", window, cx));
        }
        cx.notify();
    }

    /// Empties the task form.
    pub(crate) fn clear_task_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for field in self.task_forms.fields() {
            field.update(cx, |input, cx| input.set_text("", window, cx));
        }
    }

    /// Opens the form of recurring tasks to fill in the values of a task.
    fn edit_routine(&mut self, row: &RoutineRow, window: &mut Window, cx: &mut Context<Self>) {
        self.task_forms.editing = Some(row.id.clone());
        self.task_forms.kind = row.kind;
        let values = [
            row.title.clone(),
            row.note.clone().unwrap_or_default(),
            row.every_days.to_string(),
        ];
        for (field, value) in self.task_forms.routine_fields().into_iter().zip(values) {
            field.update(cx, |input, cx| input.set_text(&value, window, cx));
        }
        self.open_modal(Modal::Routine, window, cx);
    }

    /// Starts checking a task: the circle turns into a checkmark, the card
    /// fades out, and only then is the check sent.
    fn check_routine(&mut self, id: String, cx: &mut Context<Self>) {
        if cx.reduce_motion() {
            self.core.dispatch(Event::CheckRoutine { id });
            return;
        }
        if self.checking.is_some() {
            return;
        }
        self.checking = Some(id.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(CHECK_MS + LEAVE_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.checking = None;
                this.core.dispatch(Event::CheckRoutine { id });
                cx.notify();
            });
        })
        .detach();
    }

    /// The colours of a kind, from the same set as the calendar's.
    fn kind_colors(&self, kind: RepeatKind) -> (u32, u32) {
        let palette = self.theme.palette;
        match kind {
            RepeatKind::Chore => (palette.cooking, palette.cooking_wash),
            RepeatKind::Maintenance => (palette.home, palette.home_wash),
            RepeatKind::Plant => (palette.money, palette.money_wash),
            RepeatKind::Pet => (palette.recipes, palette.recipes_wash),
        }
    }

    fn routine_row(
        &self,
        row: &RoutineRow,
        show_space: bool,
        actions: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = self.theme.palette;
        let (area, wash) = self.kind_colors(row.kind);
        let mut details = Vec::new();
        if show_space {
            details.push(row.space.clone());
        }
        details.extend([row.status_text.clone(), row.every_text.clone()]);
        let mut last = vec![row.checked_text.clone()];
        if row.waiting {
            last.push(self.texts.get("tasks-waiting"));
        }
        let id = row.id.clone();
        let checking = self.checking.as_deref() == Some(row.id.as_str());

        // The large round control: an empty circle that turns into a
        // checkmark, or a checkmark that takes the check back.
        let round = if row.due_now || row.can_undo {
            let checked = checking || !row.due_now;
            let (label, to_do) = if row.due_now {
                (row.check_label.clone(), true)
            } else {
                (row.undo_label.clone(), false)
            };
            let id = id.clone();
            let circle = ui::pressable(palette, format!("routine-round-{}", row.id), label)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(ROUND))
                .rounded(px(radius::PILL))
                .border_2()
                .border_color(rgb(area))
                .when(checked, |this| this.bg(rgb(area)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if to_do {
                        this.check_routine(id.clone(), cx);
                    } else {
                        this.core.dispatch(Event::UncheckRoutine { id: id.clone() });
                    }
                }));
            if checked {
                circle.child(ui::icon("tick", palette.paper).size(px(ROUND / 2.)))
            } else {
                circle
            }
            .into_any_element()
        } else {
            div().flex_none().size(px(ROUND)).into_any_element()
        };

        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .items_start()
            .gap(px(space::S1))
            .child(
                div()
                    .px(px(space::S3))
                    .py(px(space::S1))
                    .rounded(px(radius::PILL))
                    .bg(rgb(wash))
                    .text_color(rgb(area))
                    .child(text(tokens::LABEL).child(row.kind_label.clone())),
            )
            .child(text(tokens::BODY).child(row.title.clone()))
            .child(ui::meta(palette, details.join(" · ")))
            .child(ui::meta(palette, last.join(" · ")))
            .when_some(row.note.clone(), |this, note| {
                this.child(ui::note(palette, note))
            });

        let mut card = div()
            .id(format!("routine-card-{}", row.id))
            .flex()
            .gap(px(space::S3))
            .items_start()
            .py(px(space::S3))
            .child(round)
            .child(body);
        if actions {
            let edited = row.clone();
            let id = id.clone();
            let title = row.title.clone();
            card = card.child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(space::S1))
                    .child(
                        ui::icon_action(
                            palette,
                            format!("routine-edit-{}", row.id),
                            "edit",
                            row.edit_label.clone(),
                            palette.ink,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                this.edit_routine(&edited, window, cx);
                            },
                        )),
                    )
                    .child(
                        ui::icon_action(
                            palette,
                            format!("routine-delete-{}", row.id),
                            "trash",
                            row.delete_label.clone(),
                            palette.danger,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                let modal = Modal::DeleteRoutine {
                                    id: id.clone(),
                                    title: title.clone(),
                                };
                                this.open_modal(modal, window, cx);
                            },
                        )),
                    ),
            );
        }
        if checking {
            // Fades out after the circle has turned into a checkmark.
            let start = CHECK_MS as f32 / (CHECK_MS + LEAVE_MS) as f32;
            return card
                .with_animation(
                    format!("routine-leave-{}", row.id),
                    Animation::new(Duration::from_millis(CHECK_MS + LEAVE_MS)),
                    move |this, delta| {
                        this.opacity(1. - ((delta - start) / (1. - start)).clamp(0., 1.))
                    },
                )
                .into_any_element();
        }
        card.into_any_element()
    }

    /// A card of recurring tasks, or its empty notice.
    fn routine_list(
        &self,
        rows: &[&RoutineRow],
        empty: (&str, &str),
        show_space: bool,
        actions: bool,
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
            .children(
                rows.iter()
                    .map(|row| self.routine_row(row, show_space, actions, cx)),
            )
            .into_any_element()
    }

    /// The form that adds or changes a recurring task, for a dialog.
    pub(crate) fn routine_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let editing = self.task_forms.editing.is_some();
        let kind_choice = |kind: RepeatKind, name: &str, key: &str| {
            ui::segment(
                palette,
                format!("routine-kind-{name}"),
                self.texts.get(key),
                self.task_forms.kind == kind,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.task_forms.kind = kind;
                cx.notify();
            }))
        };
        ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(self.t(if editing {
                "routine-edit-heading"
            } else {
                "routine-add-heading"
            })))
            .child(ui::field(
                palette,
                self.t("tasks-field-title"),
                self.task_forms.routine_title.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("tasks-field-note"),
                self.task_forms.routine_note.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("routine-field-kind"),
                ui::track(palette).flex_wrap().children(
                    KINDS
                        .iter()
                        .map(|(kind, name, key)| kind_choice(*kind, name, key)),
                ),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("routine-field-every"),
                self.task_forms.routine_every.clone(),
                None,
            ))
            .child(ui::meta(palette, self.t("routine-every-hint")))
            .children(self.error_line())
            .child(
                div()
                    .flex()
                    .gap(px(space::S2))
                    .child(
                        ui::button(
                            palette,
                            "routine-submit",
                            self.t(if editing {
                                "routine-save"
                            } else {
                                "routine-add"
                            }),
                            Kind::Solid,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| {
                                this.submit_routine(window, cx);
                            },
                        )),
                    )
                    .child(
                        ui::button(
                            palette,
                            "routine-cancel",
                            self.t("routine-cancel"),
                            Kind::Outline,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| {
                                this.close_modal(window, cx);
                            },
                        )),
                    ),
            )
            .into_any_element()
    }

    /// Asks before a recurring task is deleted.
    pub(crate) fn delete_routine_dialog(
        &self,
        id: &str,
        title: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = self.theme.palette;
        let id = id.to_owned();
        ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(self.texts.format(
                "routine-delete-title",
                &[("title", Value::Text(title.to_owned()))],
            )))
            .child(ui::note(palette, self.t("routine-delete-note")))
            .child(
                div()
                    .flex()
                    .gap(px(space::S2))
                    .child(
                        ui::button(
                            palette,
                            "routine-delete-confirm",
                            self.t("routine-delete-button"),
                            Kind::Danger,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                this.core.dispatch(Event::DeleteTask { id: id.clone() });
                                this.close_modal(window, cx);
                            },
                        )),
                    )
                    .child(
                        ui::button(
                            palette,
                            "routine-delete-cancel",
                            self.t("routine-cancel"),
                            Kind::Outline,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| {
                                this.close_modal(window, cx);
                            },
                        )),
                    ),
            )
            .into_any_element()
    }

    /// The kinds, as the filter of the recurring tasks.
    /// The filter choices, one per kind and one for all.
    pub(crate) fn routine_filter_choices(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let current = self.vm.tasks.as_ref().and_then(|t| t.routine_filter);
        let filter = |kind: Option<RepeatKind>, name: &str, key: &str| {
            ui::segment(
                palette,
                format!("routine-filter-{name}"),
                self.texts.get(key),
                current == kind,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                this.core.dispatch(Event::SetRoutineFilter { kind });
            }))
            .into_any_element()
        };
        let mut choices = vec![filter(None, "all", "routine-filter-all")];
        choices.extend(
            KINDS
                .iter()
                .map(|(kind, name, key)| filter(Some(*kind), name, key)),
        );
        choices
    }

    /// The "To do" and "Later" lists.
    fn routine_section(&self, tasks: &TasksView, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (todo, later): (Vec<&RoutineRow>, Vec<&RoutineRow>) =
            tasks.routines.iter().partition(|r| r.due_now);
        vec![
            text(tokens::LABEL)
                .child(self.t("routine-section-todo"))
                .into_any_element(),
            self.routine_list(
                &todo,
                ("routine-empty-todo-title", "routine-empty-todo-note"),
                false,
                true,
                cx,
            ),
            text(tokens::LABEL)
                .child(self.t("routine-section-later"))
                .into_any_element(),
            self.routine_list(
                &later,
                ("routine-empty-later-title", "routine-empty-later-note"),
                false,
                true,
                cx,
            ),
        ]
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
        if !tasks.routines_today.is_empty() {
            let due: Vec<&RoutineRow> = tasks.routines_today.iter().collect();
            screen.push(self.routine_list(&due, ("", ""), true, false, cx));
        }
        if tasks.today.is_empty() && !tasks.routines_today.is_empty() {
            return screen;
        }
        screen.push(self.task_list(
            &tasks.today,
            true,
            ("tasks-empty-today-title", "tasks-empty-today-note"),
            cx,
        ));
        screen.extend(self.calendar_today_card(cx));
        screen
    }

    /// The Home area: its overview, or the one page that is open.
    pub(crate) fn home_screen(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match self.vm.home_section {
            None => self.home_overview(),
            Some(HomeSection::Tasks) => self.task_section(cx),
            Some(HomeSection::Contacts) => self.contacts_section(cx),
            Some(HomeSection::Inventory) => self.inventory_section(cx),
            Some(HomeSection::Notes) => self.notes_section(cx),
            Some(HomeSection::Routines) => {
                let tasks = self.vm.tasks.clone().unwrap_or_default();
                self.routine_section(&tasks, cx)
            }
            Some(HomeSection::Calendar) => self.calendar_screen(cx),
        }
    }

    /// One button per page of the Home area, with a count where there is one.
    fn home_overview(&self) -> Vec<AnyElement> {
        self.vm
            .home_overview
            .iter()
            .map(|entry| {
                let name = self.t(home_section_key(entry.section));
                let label = match entry.count {
                    Some(count) => {
                        format!("{name} · {}", self.texts.number(f64::from(count), None))
                    }
                    None => name.to_string(),
                };
                self.event_button(
                    format!("home-{}", home_section_key(entry.section)),
                    label,
                    Kind::Outline,
                    Event::OpenHomeSection {
                        section: Some(entry.section),
                    },
                )
                .into_any_element()
            })
            .collect()
    }

    /// The form that adds a task, for a dialog.
    pub(crate) fn task_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let tasks = self.vm.tasks.clone().unwrap_or_default();
        let mut form = ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(self.t("tasks-add-heading")))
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
        form.children(self.error_line())
            .child(
                div()
                    .flex()
                    .gap(px(space::S2))
                    .child(
                        ui::button(palette, "add-task", self.t("tasks-add"), Kind::Solid).on_click(
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.add_task(window, cx);
                            }),
                        ),
                    )
                    .child(
                        ui::button(
                            palette,
                            "cancel-task",
                            self.t("tasks-cancel"),
                            Kind::Outline,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| {
                                this.close_modal(window, cx);
                            },
                        )),
                    ),
            )
            .into_any_element()
    }

    fn task_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tasks = self.vm.tasks.clone().unwrap_or_default();
        let mut screen: Vec<AnyElement> = self.sync_notice(&tasks).into_iter().collect();

        screen.push(self.task_list(
            &tasks.home,
            false,
            ("tasks-empty-home-title", "tasks-empty-home-note"),
            cx,
        ));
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

/// The catalog key of a Home page's title.
pub(crate) fn home_section_key(section: HomeSection) -> &'static str {
    match section {
        HomeSection::Tasks => "home-section-tasks",
        HomeSection::Contacts => "home-section-contacts",
        HomeSection::Inventory => "home-section-inventory",
        HomeSection::Notes => "home-section-notes",
        HomeSection::Routines => "home-section-routines",
        HomeSection::Calendar => "home-section-calendar",
    }
}
