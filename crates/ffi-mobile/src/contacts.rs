//! Mirrors of the core's view models for contacts.

use app_core as core;

use crate::SyncView;

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ContactRow {
    /// What `EditContact` and `DeleteContact` take.
    pub id: String,
    pub name: String,
    pub role: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub note: Option<String>,
    /// A `tel:` address to open; only with a phone number.
    pub call_link: Option<String>,
    /// A `mailto:` address to open; only with an email address.
    pub email_link: Option<String>,
    /// A change to it has not reached the server yet.
    pub waiting: bool,
    pub call_label: String,
    pub email_label: String,
    pub edit_label: String,
    pub delete_label: String,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ContactsView {
    /// The current space's contacts that match the search, by name.
    pub rows: Vec<ContactRow>,
    /// How many contacts the current space has, whatever the search.
    pub total: u32,
    /// Counts accepted adds and edits, so a form knows it can be emptied.
    pub saved: u32,
    pub sync: SyncView,
}

impl From<core::ContactRow> for ContactRow {
    fn from(value: core::ContactRow) -> Self {
        let core::ContactRow {
            id,
            name,
            role,
            phone,
            email,
            note,
            call_link,
            email_link,
            waiting,
            call_label,
            email_label,
            edit_label,
            delete_label,
        } = value;
        Self {
            id,
            name,
            role,
            phone,
            email,
            note,
            call_link,
            email_link,
            waiting,
            call_label,
            email_label,
            edit_label,
            delete_label,
        }
    }
}

impl From<core::ContactsView> for ContactsView {
    fn from(value: core::ContactsView) -> Self {
        let core::ContactsView {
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
