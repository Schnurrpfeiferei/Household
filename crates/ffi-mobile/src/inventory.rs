//! Mirrors of the core's view models for the home inventory.

use app_core as core;

use crate::SyncView;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct InventoryRow {
    /// What `EditItem` and `DeleteItem` take.
    pub id: String,
    pub name: String,
    pub place: Option<String>,
    /// 1 or more.
    pub quantity: u32,
    pub note: Option<String>,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    pub edit_label: String,
    pub delete_label: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct InventoryView {
    /// The current space's items that match the search, by name.
    pub rows: Vec<InventoryRow>,
    /// How many items the current space has, whatever the search.
    pub total: u32,
    /// Counts accepted adds and edits, so a form knows it can be emptied.
    pub saved: u32,
    pub sync: SyncView,
}

impl From<core::InventoryRow> for InventoryRow {
    fn from(value: core::InventoryRow) -> Self {
        let core::InventoryRow {
            id,
            name,
            place,
            quantity,
            note,
            waiting,
            edit_label,
            delete_label,
        } = value;
        Self {
            id,
            name,
            place,
            quantity,
            note,
            waiting,
            edit_label,
            delete_label,
        }
    }
}

impl From<core::InventoryView> for InventoryView {
    fn from(value: core::InventoryView) -> Self {
        let core::InventoryView {
            rows,
            total,
            saved,
            sync:
                core::SyncView {
                    offline,
                    waiting,
                    text,
                },
        } = value;
        Self {
            rows: rows.into_iter().map(Into::into).collect(),
            total,
            saved,
            sync: SyncView {
                offline,
                waiting,
                text,
            },
        }
    }
}
