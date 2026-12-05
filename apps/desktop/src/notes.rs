//! The notes on Home: they list the current space's notes, search, add, edit
//! and delete. The core decides what each shows, and works the same without a
//! connection. A text field here has one line, so a note's text is written on
//! one line; lines that came from another device are shown as they are.

use app_core::{Event, NoteRow, NotesView};
use gpui::{AnyElement, ClickEvent, Context, Entity, Window, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::{HouseholdView, Modal};

/// The fields of the note screens.
pub(crate) struct NoteForms {
    pub title: Entity<TextInput>,
    pub text: Entity<TextInput>,
    pub search: Entity<TextInput>,
    pub edit_title: Entity<TextInput>,
    pub edit_text: Entity<TextInput>,
    /// The row being edited, which is a matter of this screen only.
    pub(crate) editing: Option<String>,
}

impl NoteForms {
    pub fn new([title, text, search, edit_title, edit_text]: [Entity<TextInput>; 5]) -> Self {
        Self {
            title,
            text,
            search,
            edit_title,
            edit_text,
            editing: None,
        }
    }

    /// The field to start typing in.
    pub fn first_field(&self) -> Entity<TextInput> {
        if self.editing.is_some() {
            self.edit_title.clone()
        } else {
            self.title.clone()
        }
    }

    pub fn fields(&self) -> [&Entity<TextInput>; 5] {
        [
            &self.title,
            &self.text,
            &self.search,
            &self.edit_title,
            &self.edit_text,
        ]
    }
}

/// A field's text, or `None` when there is none.
fn optional(field: &Entity<TextInput>, cx: &Context<HouseholdView>) -> Option<String> {
    let text = field.read(cx).text().to_owned();
    (!text.trim().is_empty()).then_some(text)
}

impl HouseholdView {
    /// Sends the add form. A note that cannot be saved is reported by the
    /// core; one that can shows in the list at once, so the form is emptied.
    pub(crate) fn add_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = optional(&self.note_forms.title, cx);
        let body = optional(&self.note_forms.text, cx);
        let sendable = title.is_some() || body.is_some();
        self.core.dispatch(Event::AddNote { title, text: body });
        if sendable {
            self.close_modal(window, cx);
        }
    }

    /// Empties the note form and forgets which note was being changed.
    pub(crate) fn clear_note_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.note_forms.editing = None;
        for field in [
            &self.note_forms.title,
            &self.note_forms.text,
            &self.note_forms.edit_title,
            &self.note_forms.edit_text,
        ] {
            field.update(cx, |input, cx| input.set_text("", window, cx));
        }
    }

    /// Sends the edit form; it stays open when there is nothing to save.
    pub(crate) fn save_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.note_forms.editing.clone() else {
            return;
        };
        let title = optional(&self.note_forms.edit_title, cx);
        let body = optional(&self.note_forms.edit_text, cx);
        let sendable = title.is_some() || body.is_some();
        self.core.dispatch(Event::EditNote {
            id,
            title,
            text: body,
        });
        if sendable {
            self.close_modal(window, cx);
        }
    }

    pub(crate) fn search_notes(&mut self, cx: &mut Context<Self>) {
        let query = self.note_forms.search.read(cx).text().to_owned();
        self.core.dispatch(Event::SetNoteSearch { query });
    }

    fn start_editing_note(&mut self, row: &NoteRow, window: &mut Window, cx: &mut Context<Self>) {
        self.note_forms.editing = Some(row.id.clone());
        let (title, body) = (row.title.clone(), row.text.clone());
        self.note_forms.edit_title.update(cx, |input, cx| {
            input.set_text(&title.unwrap_or_default(), window, cx)
        });
        self.note_forms.edit_text.update(cx, |input, cx| {
            input.set_text(&body.unwrap_or_default(), window, cx)
        });
        self.open_modal(Modal::Note, window, cx);
    }

    fn note_row(&self, row: &NoteRow, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let mut details = vec![row.created_text.clone()];
        if row.waiting {
            details.push(self.texts.get("notes-waiting"));
        }
        let (edit, delete) = (row.clone(), row.id.clone());
        div()
            .flex()
            .flex_col()
            .gap(px(space::S1))
            .child(text(tokens::ITEM).child(row.heading.clone()))
            .when_some(row.snippet.clone(), |this, snippet| {
                this.child(ui::note(palette, snippet))
            })
            .child(ui::meta(palette, details.join(" · ")))
            .child(
                div()
                    .flex()
                    .gap(px(space::S2))
                    .child(
                        ui::small_button(
                            palette,
                            format!("edit-note-{}", row.id),
                            self.t("notes-edit"),
                            Kind::Quiet,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                this.start_editing_note(&edit, window, cx);
                            },
                        )),
                    )
                    .child(
                        ui::small_button(
                            palette,
                            format!("delete-note-{}", row.id),
                            self.t("notes-delete"),
                            Kind::Quiet,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, _| {
                                this.core.dispatch(Event::DeleteNote { id: delete.clone() });
                            },
                        )),
                    ),
            )
            .into_any_element()
    }

    /// The form that adds or changes a note, for a dialog.
    pub(crate) fn note_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let editing = self.note_forms.editing.is_some();
        let (title, body) = if editing {
            (&self.note_forms.edit_title, &self.note_forms.edit_text)
        } else {
            (&self.note_forms.title, &self.note_forms.text)
        };
        ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(self.t(if editing {
                "notes-edit-heading"
            } else {
                "notes-add-heading"
            })))
            .child(ui::field(
                palette,
                self.t("notes-field-title"),
                title.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("notes-field-text"),
                body.clone(),
                None,
            ))
            .children(self.error_line())
            .child(
                div()
                    .flex()
                    .gap(px(space::S2))
                    .child(
                        ui::button(
                            palette,
                            "save-note",
                            self.t(if editing { "notes-save" } else { "notes-add" }),
                            Kind::Solid,
                        )
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, window, cx| {
                                if this.note_forms.editing.is_some() {
                                    this.save_note(window, cx);
                                } else {
                                    this.add_note(window, cx);
                                }
                            },
                        )),
                    )
                    .child(
                        ui::button(
                            palette,
                            "cancel-note",
                            self.t("notes-cancel"),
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

    /// The notes part of Home.
    pub(crate) fn notes_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let notes: NotesView = self.vm.notes.clone().unwrap_or_default();
        let mut section: Vec<AnyElement> = vec![
            text(tokens::LABEL)
                .child(self.t("notes-heading"))
                .into_any_element(),
        ];
        if notes.rows.is_empty() {
            let (title, note) = if notes.searching {
                ("notes-no-match-title", "notes-no-match-note")
            } else {
                ("notes-empty-title", "notes-empty-note")
            };
            section.push(
                ui::card(palette)
                    .border_1()
                    .border_color(rgb(palette.line))
                    .child(text(tokens::ITEM).child(self.t(title)))
                    .child(ui::note(palette, self.t(note)))
                    .into_any_element(),
            );
        } else {
            section.push(
                ui::card(palette)
                    .gap(px(space::S4))
                    .children(notes.rows.iter().map(|row| self.note_row(row, cx)))
                    .into_any_element(),
            );
        }
        section
    }
}
