//! The contact list on Home: search, add, edit and delete, and one click to
//! call or write. The core decides what is shown and works the same without a
//! connection; this draws rows and forwards input.

use app_core::{ContactRow, Event};
use gpui::{AnyElement, ClickEvent, Context, Entity, Focusable, Window, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::HouseholdView;

/// The fields of the contact form and the search, and what they are doing.
pub(crate) struct ContactForms {
    pub name: Entity<TextInput>,
    pub role: Entity<TextInput>,
    pub phone: Entity<TextInput>,
    pub email: Entity<TextInput>,
    pub note: Entity<TextInput>,
    pub search: Entity<TextInput>,
    /// The contact being edited, by row id.
    editing: Option<String>,
    /// The form was sent, and `saved` was this when it was.
    awaiting: Option<u32>,
    /// The search the core was last told.
    searched: String,
}

impl ContactForms {
    pub fn new(fields: [Entity<TextInput>; 5], search: Entity<TextInput>) -> Self {
        let [name, role, phone, email, note] = fields;
        Self {
            name,
            role,
            phone,
            email,
            note,
            search,
            editing: None,
            awaiting: None,
            searched: String::new(),
        }
    }

    /// The five fields of the form, in order.
    pub fn fields(&self) -> [&Entity<TextInput>; 5] {
        [&self.name, &self.role, &self.phone, &self.email, &self.note]
    }
}

impl HouseholdView {
    /// Sends the form. The core reports a contact it cannot save; the form is
    /// emptied only once it says it saved one (see [`Self::contacts_applied`]).
    pub(crate) fn save_contact(&mut self, cx: &mut Context<Self>) {
        let read = |field: &Entity<TextInput>| field.read(cx).text().to_owned();
        let optional = |text: String| (!text.trim().is_empty()).then_some(text);
        let forms = &self.contact_forms;
        let name = read(&forms.name);
        let role = optional(read(&forms.role));
        let phone = optional(read(&forms.phone));
        let email = optional(read(&forms.email));
        let note = optional(read(&forms.note));
        self.contact_forms.awaiting = Some(self.contacts_saved());
        let event = match self.contact_forms.editing.clone() {
            Some(id) => Event::EditContact {
                id,
                name,
                role,
                phone,
                email,
                note,
            },
            None => Event::AddContact {
                name,
                role,
                phone,
                email,
                note,
            },
        };
        self.core.dispatch(event);
    }

    fn contacts_saved(&self) -> u32 {
        self.vm.contacts.as_ref().map_or(0, |c| c.saved)
    }

    /// Called with every new snapshot: empties the form after an accepted
    /// save, and forgets an edit whose contact is gone.
    pub(crate) fn contacts_applied(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(contacts) = self.vm.contacts.clone() else {
            return;
        };
        if self
            .contact_forms
            .awaiting
            .is_some_and(|before| before != contacts.saved)
        {
            self.contact_forms.awaiting = None;
            self.stop_editing(window, cx);
        }
        if let Some(id) = &self.contact_forms.editing
            && !contacts.rows.iter().any(|r| &r.id == id)
        {
            self.stop_editing(window, cx);
        }
    }

    fn stop_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.contact_forms.editing = None;
        for field in self.contact_forms.fields() {
            field.update(cx, |input, cx| input.set_text("", window, cx));
        }
        cx.notify();
    }

    fn start_editing(&mut self, row: &ContactRow, window: &mut Window, cx: &mut Context<Self>) {
        self.contact_forms.editing = Some(row.id.clone());
        let values = [
            row.name.as_str(),
            row.role.as_deref().unwrap_or_default(),
            row.phone.as_deref().unwrap_or_default(),
            row.email.as_deref().unwrap_or_default(),
            row.note.as_deref().unwrap_or_default(),
        ];
        for (field, value) in self.contact_forms.fields().into_iter().zip(values) {
            field.update(cx, |input, cx| input.set_text(value, window, cx));
        }
        self.contact_forms.name.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    /// Tells the core when the search text changed.
    pub(crate) fn search_changed(&mut self, cx: &mut Context<Self>) {
        let query = self.contact_forms.search.read(cx).text().to_owned();
        if query != self.contact_forms.searched {
            self.contact_forms.searched.clone_from(&query);
            self.core.dispatch(Event::SetContactSearch { query });
        }
    }

    fn contact_row(&self, row: &ContactRow, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let heading = match &row.role {
            Some(role) => format!("{} · {}", row.name, role),
            None => row.name.clone(),
        };
        // The name of each control starts with its visible word and says whom
        // it is for.
        let action = |id: String, visible: String, name: String| {
            ui::pressable(palette, id, name)
                .flex()
                .items_center()
                .min_h(px(tokens::size::CONTROL_SMALL))
                .px(px(space::S4))
                .rounded(px(tokens::radius::PILL))
                .border_color(rgb(palette.control))
                .text_color(rgb(palette.ink))
                .child(text(tokens::LABEL).child(visible))
        };
        let mut actions = div().flex().flex_wrap().gap(px(space::S2));
        if let Some(link) = row.call_link.clone() {
            actions = actions.child(
                action(
                    format!("call-{}", row.id),
                    self.texts.get("contacts-call-short"),
                    row.call_label.clone(),
                )
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&link))),
            );
        }
        if let Some(link) = row.email_link.clone() {
            actions = actions.child(
                action(
                    format!("write-{}", row.id),
                    self.texts.get("contacts-write-short"),
                    row.email_label.clone(),
                )
                .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&link))),
            );
        }
        let edited = row.clone();
        let id = row.id.clone();
        actions = actions
            .child(
                action(
                    format!("edit-{}", row.id),
                    self.texts.get("contacts-edit"),
                    row.edit_label.clone(),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.start_editing(&edited, window, cx);
                })),
            )
            .child(
                action(
                    format!("delete-{}", row.id),
                    self.texts.get("contacts-delete"),
                    row.delete_label.clone(),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                    this.core.dispatch(Event::DeleteContact { id: id.clone() });
                })),
            );
        let mut item = div()
            .flex()
            .flex_col()
            .gap(px(space::S1))
            .py(px(space::S3))
            .child(text(tokens::ITEM).child(heading));
        for line in [&row.phone, &row.email, &row.note].into_iter().flatten() {
            item = item.child(ui::note(palette, line.clone()));
        }
        if row.waiting {
            item = item.child(ui::meta(palette, self.t("tasks-waiting")));
        }
        item.child(actions).into_any_element()
    }

    /// The contacts of the current space, below the tasks on Home.
    pub(crate) fn contacts_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let contacts = self.vm.contacts.clone().unwrap_or_default();
        let editing = self.contact_forms.editing.is_some();
        let forms = &self.contact_forms;
        let form = ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::LABEL).child(self.t(if editing {
                "contacts-edit-heading"
            } else {
                "contacts-add-heading"
            })))
            .child(ui::field(
                palette,
                self.t("contacts-field-name"),
                forms.name.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("contacts-field-role"),
                forms.role.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("contacts-field-phone"),
                forms.phone.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("contacts-field-email"),
                forms.email.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("contacts-field-note"),
                forms.note.clone(),
                None,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(space::S2))
                    .child(
                        ui::button(
                            palette,
                            "save-contact",
                            self.t(if editing {
                                "contacts-save"
                            } else {
                                "contacts-add"
                            }),
                            Kind::Solid,
                        )
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_contact(cx))),
                    )
                    .when(editing, |this| {
                        this.child(
                            ui::button(
                                palette,
                                "cancel-contact",
                                self.t("contacts-cancel"),
                                Kind::Outline,
                            )
                            .on_click(cx.listener(
                                |this, _: &ClickEvent, window, cx| {
                                    this.stop_editing(window, cx);
                                },
                            )),
                        )
                    }),
            );
        let list = if contacts.rows.is_empty() {
            let (title, note) = if contacts.total == 0 {
                ("contacts-empty-title", "contacts-empty-note")
            } else {
                ("contacts-no-match-title", "contacts-no-match-note")
            };
            ui::card(palette)
                .border_1()
                .border_color(rgb(palette.line))
                .child(text(tokens::ITEM).child(self.t(title)))
                .child(ui::note(palette, self.t(note)))
                .into_any_element()
        } else {
            ui::card(palette)
                .children(contacts.rows.iter().map(|row| self.contact_row(row, cx)))
                .into_any_element()
        };
        vec![
            text(tokens::LABEL)
                .child(self.t("contacts-heading"))
                .into_any_element(),
            ui::card(palette)
                .child(ui::field(
                    palette,
                    self.t("contacts-search"),
                    forms.search.clone(),
                    None,
                ))
                .into_any_element(),
            form.into_any_element(),
            list,
        ]
    }
}
