//! The calendar screens: a month starting on Monday on Home, with the entries
//! of the tapped day and a form to add or change one, and today's and
//! tomorrow's entries on Today. The core decides what each shows and works
//! the same without a connection. Colour is never the only sign: entries are
//! listed with their title and the colour's name.

use app_core::{CalendarView, DayCell, EntryRow, Event};
use gpui::{AnyElement, ClickEvent, Context, Entity, Window, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::{HouseholdView, Modal};

/// The fields of the form that adds or changes an entry.
pub(crate) struct EntryForms {
    pub title: Entity<TextInput>,
    pub day: Entity<TextInput>,
    /// A colour's id; empty takes the first offered.
    color: String,
    /// The household of a new entry; `None` is personal.
    space: Option<u64>,
    /// The row being changed.
    editing: Option<String>,
}

impl EntryForms {
    pub fn new(title: Entity<TextInput>, day: Entity<TextInput>) -> Self {
        Self {
            title,
            day,
            color: String::new(),
            space: None,
            editing: None,
        }
    }

    pub fn fields(&self) -> [&Entity<TextInput>; 2] {
        [&self.title, &self.day]
    }
}

impl HouseholdView {
    /// The colour of a design token, for markers.
    fn marker_color(&self, name: &str) -> u32 {
        let palette = self.theme.palette;
        match name {
            "cooking" => palette.cooking,
            "money" => palette.money,
            "home" => palette.home,
            _ => palette.recipes,
        }
    }

    /// Sends the form. An entry that cannot be saved is reported by the core;
    /// one that can shows at once, so the form is emptied.
    pub(crate) fn save_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(calendar) = self.vm.calendar.clone() else {
            return;
        };
        let title = self.entry_forms.title.read(cx).text().to_owned();
        let day = self.entry_forms.day.read(cx).text().to_owned();
        let color = Some(self.entry_forms.color.clone())
            .filter(|c| calendar.colors.iter().any(|choice| &choice.id == c))
            .or_else(|| calendar.colors.first().map(|c| c.id.clone()))
            .unwrap_or_default();
        let sendable = !title.trim().is_empty() && !day.trim().is_empty();
        match self.entry_forms.editing.clone() {
            Some(id) => self.core.dispatch(Event::EditEntry {
                id,
                title,
                color,
                day,
            }),
            None => {
                let household = self
                    .entry_forms
                    .space
                    .filter(|id| calendar.spaces.iter().any(|s| s.household == Some(*id)));
                self.core.dispatch(Event::AddEntry {
                    household,
                    title,
                    color,
                    day,
                });
            }
        }
        if sendable {
            self.close_modal(window, cx);
        }
    }

    pub(crate) fn stop_editing_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.entry_forms.editing = None;
        for field in self.entry_forms.fields() {
            field.update(cx, |input, cx| input.set_text("", window, cx));
        }
    }

    fn entry_row(&self, row: &EntryRow, with_actions: bool, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let mut details = vec![row.color_name.clone(), row.space.clone()];
        details.push(self.texts.format(
            "calendar-by",
            &[("name", app_core::Value::Text(row.owner.clone()))],
        ));
        if row.waiting {
            details.push(self.texts.get("tasks-waiting"));
        }
        let (edit_id, delete_id) = (row.id.clone(), row.id.clone());
        let (title, day) = (row.title.clone(), row.day.clone());
        let color = row.color.clone();
        div()
            .flex()
            .flex_col()
            .gap(px(space::S1))
            .py(px(space::S2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::S2))
                    .child(
                        div()
                            .flex_none()
                            .size(px(12.0))
                            .rounded_full()
                            .bg(rgb(self.marker_color(&row.color))),
                    )
                    .child(text(tokens::ITEM).child(row.title.clone())),
            )
            .child(ui::meta(palette, details.join(" · ")))
            .when(with_actions, |this| {
                let name = |key: &str| {
                    self.texts
                        .format(key, &[("title", app_core::Value::Text(row.title.clone()))])
                };
                let _ = name;
                this.child(
                    div()
                        .flex()
                        .gap(px(space::S2))
                        .child(
                            ui::small_button(
                                palette,
                                format!("edit-{}", row.id),
                                self.texts.format(
                                    "calendar-edit-label",
                                    &[("title", app_core::Value::Text(row.title.clone()))],
                                ),
                                Kind::Quiet,
                            )
                            .on_click(cx.listener(
                                move |this, _: &ClickEvent, window, cx| {
                                    this.entry_forms.editing = Some(edit_id.clone());
                                    this.entry_forms.color = color.clone();
                                    let (title, day) = (title.clone(), day.clone());
                                    this.entry_forms.title.update(cx, |input, cx| {
                                        input.set_text(&title, window, cx);
                                    });
                                    this.entry_forms.day.update(cx, |input, cx| {
                                        input.set_text(&day, window, cx);
                                    });
                                    this.open_modal(Modal::Entry, window, cx);
                                },
                            )),
                        )
                        .child(
                            ui::small_button(
                                palette,
                                format!("delete-{}", row.id),
                                self.texts.format(
                                    "calendar-delete-label",
                                    &[("title", app_core::Value::Text(row.title.clone()))],
                                ),
                                Kind::Outline,
                            )
                            .on_click(cx.listener(
                                move |this, _: &ClickEvent, _, _| {
                                    this.core.dispatch(Event::DeleteEntry {
                                        id: delete_id.clone(),
                                    });
                                },
                            )),
                        ),
                )
            })
            .into_any_element()
    }

    fn day_cell(&self, cell: &DayCell, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let day = cell.day.clone();
        let mut marks = div().flex().gap(px(2.0)).h(px(8.0)).justify_center();
        for color in &cell.markers {
            marks = marks.child(
                div()
                    .size(px(8.0))
                    .rounded_full()
                    .bg(rgb(self.marker_color(color))),
            );
        }
        if cell.more > 0 {
            marks = marks.child(ui::meta(palette, format!("+{}", cell.more)));
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .child(
                ui::day(
                    palette,
                    format!("day-{}", cell.day),
                    "",
                    cell.number.clone(),
                    format!("{}. {}", cell.number, cell.label),
                    cell.selected,
                )
                .opacity(if cell.in_month { 1.0 } else { 0.55 })
                .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                    this.core.dispatch(Event::SelectDay { day: day.clone() });
                })),
            )
            .child(marks)
            .into_any_element()
    }

    fn month_card(&self, calendar: &CalendarView, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let mut card = ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::LABEL).child(self.t("calendar-heading")))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(space::S2))
                    .child(
                        ui::small_button(
                            palette,
                            "calendar-previous",
                            self.texts.get("calendar-previous"),
                            Kind::Outline,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, _| {
                                this.core.dispatch(Event::CalendarMonth { delta: -1 });
                            },
                        )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(text(tokens::ITEM).child(calendar.month_title.clone())),
                    )
                    .child(
                        ui::small_button(
                            palette,
                            "calendar-next",
                            self.texts.get("calendar-next"),
                            Kind::Outline,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, _| {
                                this.core.dispatch(Event::CalendarMonth { delta: 1 });
                            },
                        )),
                    )
                    .child(
                        ui::small_button(
                            palette,
                            "calendar-go-today",
                            self.texts.get("calendar-go-today"),
                            Kind::Quiet,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, _| {
                                this.core.dispatch(Event::CalendarToday);
                            },
                        )),
                    ),
            )
            .child(
                div().flex().children(
                    calendar
                        .weekdays
                        .iter()
                        .map(|name| div().flex_1().child(ui::meta(palette, name.clone()))),
                ),
            );
        for week in calendar.cells.chunks(7) {
            card = card.child(
                div()
                    .flex()
                    .gap(px(space::S1))
                    .children(week.iter().map(|cell| self.day_cell(cell, cx))),
            );
        }
        match &calendar.selected {
            Some(detail) => {
                card = card.child(text(tokens::LABEL).child(detail.title.clone()));
                if detail.entries.is_empty() {
                    card = card.child(ui::note(palette, self.t("calendar-empty-day")));
                }
                card = card.children(
                    detail
                        .entries
                        .iter()
                        .map(|row| self.entry_row(row, true, cx)),
                );
            }
            None => card = card.child(ui::note(palette, self.t("calendar-pick-day"))),
        }
        card.into_any_element()
    }

    /// The form that adds or changes an entry, for a dialog.
    pub(crate) fn entry_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let calendar = self.vm.calendar.clone().unwrap_or_default();
        let calendar = &calendar;
        let palette = self.theme.palette;
        let editing = self.entry_forms.editing.is_some();
        let chosen_color = Some(self.entry_forms.color.as_str())
            .filter(|c| calendar.colors.iter().any(|choice| choice.id == *c))
            .or_else(|| calendar.colors.first().map(|c| c.id.as_str()))
            .unwrap_or_default()
            .to_owned();
        let chosen_space = self
            .entry_forms
            .space
            .filter(|id| calendar.spaces.iter().any(|s| s.household == Some(*id)));
        let colors = calendar.colors.iter().map(|choice| {
            let id = choice.id.clone();
            ui::segment(
                palette,
                format!("entry-color-{}", choice.id),
                choice.name.clone(),
                chosen_color == choice.id,
            )
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.entry_forms.color.clone_from(&id);
                cx.notify();
            }))
        });
        let mut form = ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(self.t(if editing {
                "calendar-edit-heading"
            } else {
                "calendar-add-heading"
            })))
            .child(ui::field(
                palette,
                self.t("calendar-field-title"),
                self.entry_forms.title.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("calendar-field-day"),
                self.entry_forms.day.clone(),
                None,
            ))
            .child(ui::meta(palette, self.t("tasks-due-hint")))
            .child(ui::field(
                palette,
                self.t("calendar-field-color"),
                ui::track(palette).flex_wrap().children(colors),
                None,
            ));
        // Where an entry lives cannot be changed once it is made.
        if !editing && calendar.spaces.len() > 1 {
            let spaces = calendar.spaces.iter().map(|choice| {
                let household = choice.household;
                ui::segment(
                    palette,
                    format!("entry-space-{}", household.unwrap_or(0)),
                    choice.name.clone(),
                    chosen_space == household,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.entry_forms.space = household;
                    cx.notify();
                }))
            });
            form = form
                .child(ui::field(
                    palette,
                    self.t("calendar-field-space"),
                    ui::track(palette).flex_wrap().children(spaces),
                    None,
                ))
                .child(ui::meta(palette, self.t("calendar-space-fixed")));
        }
        let mut buttons = div().flex().gap(px(space::S3)).child(
            ui::button(
                palette,
                "save-entry",
                self.t(if editing {
                    "calendar-save"
                } else {
                    "calendar-add"
                }),
                Kind::Solid,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.save_entry(window, cx);
            })),
        );
        buttons = buttons.child(
            ui::button(
                palette,
                "cancel-entry",
                self.t("calendar-cancel"),
                Kind::Outline,
            )
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.close_modal(window, cx);
            })),
        );
        form.children(self.error_line())
            .child(buttons)
            .into_any_element()
    }

    /// Today's and tomorrow's entries, for the Today screen.
    pub(crate) fn calendar_today_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let palette = self.theme.palette;
        let calendar = self.vm.calendar.as_ref()?;
        let section = |heading: &str, empty: &str, rows: &[EntryRow], cx: &mut Context<Self>| {
            div()
                .flex()
                .flex_col()
                .gap(px(space::S1))
                .child(text(tokens::LABEL).child(self.t(heading)))
                .when(rows.is_empty(), |this| {
                    this.child(ui::note(palette, self.t(empty)))
                })
                .children(rows.iter().map(|row| self.entry_row(row, false, cx)))
        };
        Some(
            ui::card(palette)
                .gap(px(space::S3))
                .child(section(
                    "calendar-today",
                    "calendar-empty-today",
                    &calendar.today,
                    cx,
                ))
                .child(section(
                    "calendar-tomorrow",
                    "calendar-empty-tomorrow",
                    &calendar.tomorrow,
                    cx,
                ))
                .into_any_element(),
        )
    }

    /// The month, the day's entries and the form, for the Home screen.
    pub(crate) fn calendar_screen(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(calendar) = self.vm.calendar.clone() else {
            return Vec::new();
        };
        vec![self.month_card(&calendar, cx)]
    }
}
