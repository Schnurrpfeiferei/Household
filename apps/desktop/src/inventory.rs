//! The home inventory: what the household owns and where it is. Search, add,
//! edit and delete. The core decides what is shown and works the same without
//! a connection; this draws rows and forwards input.

use app_core::{Event, InventoryRow};
use gpui::{AnyElement, ClickEvent, Context, Entity, Window, div, prelude::*, px, rgb};

use crate::text_input::TextInput;
use crate::theme::tokens::{self, space};
use crate::ui::{self, Kind, text};
use crate::view::{HouseholdView, Modal};

/// The fields of the item form and the search, and what they are doing.
pub(crate) struct ItemForms {
    pub name: Entity<TextInput>,
    pub place: Entity<TextInput>,
    pub quantity: Entity<TextInput>,
    pub note: Entity<TextInput>,
    pub search: Entity<TextInput>,
    /// The item being edited, by row id.
    editing: Option<String>,
    /// The form was sent, and `saved` was this when it was.
    awaiting: Option<u32>,
    /// The search the core was last told.
    searched: String,
}

impl ItemForms {
    pub fn new(fields: [Entity<TextInput>; 4], search: Entity<TextInput>) -> Self {
        let [name, place, quantity, note] = fields;
        Self {
            name,
            place,
            quantity,
            note,
            search,
            editing: None,
            awaiting: None,
            searched: String::new(),
        }
    }

    /// The four fields of the form, in order.
    pub fn fields(&self) -> [&Entity<TextInput>; 4] {
        [&self.name, &self.place, &self.quantity, &self.note]
    }
}

impl HouseholdView {
    /// Sends the form. The core reports an item it cannot save; the form is
    /// emptied only once it says it saved one (see [`Self::items_applied`]).
    pub(crate) fn save_item(&mut self, cx: &mut Context<Self>) {
        let read = |field: &Entity<TextInput>| field.read(cx).text().to_owned();
        let optional = |text: String| (!text.trim().is_empty()).then_some(text);
        let forms = &self.item_forms;
        let name = read(&forms.name);
        let place = optional(read(&forms.place));
        // Anything that is not a whole number goes as 0, which the core refuses
        // with its message, instead of a guess being saved.
        let quantity = read(&forms.quantity).trim().parse::<u32>().unwrap_or(0);
        let note = optional(read(&forms.note));
        self.item_forms.awaiting = Some(self.items_saved());
        let event = match self.item_forms.editing.clone() {
            Some(id) => Event::EditItem {
                id,
                name,
                place,
                quantity,
                note,
            },
            None => Event::AddItem {
                name,
                place,
                quantity,
                note,
            },
        };
        self.core.dispatch(event);
    }

    fn items_saved(&self) -> u32 {
        self.vm.inventory.as_ref().map_or(0, |i| i.saved)
    }

    /// Called with every new snapshot: closes the form after an accepted save,
    /// and forgets an edit whose item is gone.
    pub(crate) fn items_applied(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(inventory) = self.vm.inventory.clone() else {
            return;
        };
        if self
            .item_forms
            .awaiting
            .is_some_and(|before| before != inventory.saved)
        {
            self.item_forms.awaiting = None;
            if self.modal == Some(Modal::Item) {
                self.close_modal(window, cx);
            }
        }
        if let Some(id) = &self.item_forms.editing
            && !inventory.rows.iter().any(|r| &r.id == id)
        {
            self.close_modal(window, cx);
        }
    }

    pub(crate) fn stop_editing_item(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.item_forms.editing = None;
        for field in self.item_forms.fields() {
            field.update(cx, |input, cx| input.set_text("", window, cx));
        }
        // A new item is one, unless said otherwise.
        self.item_forms
            .quantity
            .update(cx, |input, cx| input.set_text("1", window, cx));
        cx.notify();
    }

    fn start_editing_item(
        &mut self,
        row: &InventoryRow,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.item_forms.editing = Some(row.id.clone());
        let quantity = row.quantity.to_string();
        let values = [
            row.name.as_str(),
            row.place.as_deref().unwrap_or_default(),
            quantity.as_str(),
            row.note.as_deref().unwrap_or_default(),
        ];
        for (field, value) in self.item_forms.fields().into_iter().zip(values) {
            field.update(cx, |input, cx| input.set_text(value, window, cx));
        }
        self.open_modal(Modal::Item, window, cx);
    }

    /// Tells the core when the search text changed.
    pub(crate) fn item_search_changed(&mut self, cx: &mut Context<Self>) {
        let query = self.item_forms.search.read(cx).text().to_owned();
        if query != self.item_forms.searched {
            self.item_forms.searched.clone_from(&query);
            self.core.dispatch(Event::SetInventorySearch { query });
        }
    }

    fn item_row(&self, row: &InventoryRow, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let heading = if row.quantity > 1 {
            format!("{} · ×{}", row.name, row.quantity)
        } else {
            row.name.clone()
        };
        // The name of each control starts with its visible word and says which
        // item it is for.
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
        let edited = row.clone();
        let id = row.id.clone();
        let actions = div()
            .flex()
            .flex_wrap()
            .gap(px(space::S2))
            .child(
                action(
                    format!("edit-{}", row.id),
                    self.texts.get("inventory-edit"),
                    row.edit_label.clone(),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.start_editing_item(&edited, window, cx);
                })),
            )
            .child(
                action(
                    format!("delete-{}", row.id),
                    self.texts.get("inventory-delete"),
                    row.delete_label.clone(),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, _| {
                    this.core.dispatch(Event::DeleteItem { id: id.clone() });
                })),
            );
        let mut item = div()
            .flex()
            .flex_col()
            .gap(px(space::S1))
            .py(px(space::S3))
            .child(text(tokens::ITEM).child(heading));
        for line in [&row.place, &row.note].into_iter().flatten() {
            item = item.child(ui::note(palette, line.clone()));
        }
        if row.waiting {
            item = item.child(ui::meta(palette, self.t("tasks-waiting")));
        }
        item.child(actions).into_any_element()
    }

    /// The form that adds or changes an item, for a dialog.
    pub(crate) fn item_form(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = self.theme.palette;
        let editing = self.item_forms.editing.is_some();
        let forms = &self.item_forms;
        ui::card(palette)
            .gap(px(space::S3))
            .child(text(tokens::ITEM).child(self.t(if editing {
                "inventory-edit-heading"
            } else {
                "inventory-add-heading"
            })))
            .child(ui::field(
                palette,
                self.t("inventory-field-name"),
                forms.name.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("inventory-field-place"),
                forms.place.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("inventory-field-quantity"),
                forms.quantity.clone(),
                None,
            ))
            .child(ui::field(
                palette,
                self.t("inventory-field-note"),
                forms.note.clone(),
                None,
            ))
            .children(self.error_line())
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(space::S2))
                    .child(
                        ui::button(
                            palette,
                            "save-item",
                            self.t(if editing {
                                "inventory-save"
                            } else {
                                "inventory-add"
                            }),
                            Kind::Solid,
                        )
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.save_item(cx))),
                    )
                    .child(
                        ui::button(
                            palette,
                            "cancel-item",
                            self.t("inventory-cancel"),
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

    /// The inventory of the current space, a page of Home.
    pub(crate) fn inventory_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let palette = self.theme.palette;
        let inventory = self.vm.inventory.clone().unwrap_or_default();
        let list = if inventory.rows.is_empty() {
            let (title, note) = if inventory.total == 0 {
                ("inventory-empty-title", "inventory-empty-note")
            } else {
                ("inventory-no-match-title", "inventory-no-match-note")
            };
            ui::card(palette)
                .border_1()
                .border_color(rgb(palette.line))
                .child(text(tokens::ITEM).child(self.t(title)))
                .child(ui::note(palette, self.t(note)))
                .into_any_element()
        } else {
            ui::card(palette)
                .children(inventory.rows.iter().map(|row| self.item_row(row, cx)))
                .into_any_element()
        };
        vec![
            text(tokens::LABEL)
                .child(self.t("inventory-heading"))
                .into_any_element(),
            list,
        ]
    }
}
