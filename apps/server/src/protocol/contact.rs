//! Contacts: the numbers of doctors, schools and craftspeople. A contact is
//! personal (only its owner sees it) or belongs to a household (every member
//! sees and changes it). Something the caller may not see is answered like
//! something that does not exist.
//!
//! Like tasks, the server assigns every id and a create carries a random
//! [`CreateContact::key`] that only makes a retry safe. A deleted contact stays
//! on the server as an empty record marked [`Contact::deleted`], so that a device
//! that was offline learns of the deletion; its text is gone.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::MAX_EMAIL_CHARS;
use crate::protocol::task::TaskSpace;

/// Lists the contacts changed since a version, and creates one.
pub const CONTACTS_PATH: &str = "/api/contacts";

/// Longest name, role or phone number, in Unicode scalar values.
pub const MAX_CONTACT_FIELD_CHARS: usize = 200;

/// Longest note, in Unicode scalar values.
pub const MAX_CONTACT_NOTE_CHARS: usize = 2000;

/// Path of one contact, to change or delete it.
pub fn contact_path(contact: u64) -> String {
    format!("{CONTACTS_PATH}/{contact}")
}

/// Path of the contact list from a version on, including the query string.
pub fn contacts_since_path(since: u64) -> String {
    format!("{CONTACTS_PATH}?since={since}")
}

/// What a person can write about a contact. Empty text is no value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactFields {
    /// From 1 to [`MAX_CONTACT_FIELD_CHARS`] characters.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Why a contact is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactProblem {
    Name,
    /// A role, phone number or note that is too long.
    TooLong,
    Phone,
    Email,
}

fn tidy(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
}

impl ContactFields {
    /// Trims every field, turns white space into no value, and checks the
    /// result. Both the client and the server run this, so they agree.
    pub fn tidy(&mut self) -> Result<(), ContactProblem> {
        self.name = self.name.trim().to_owned();
        tidy(&mut self.role);
        tidy(&mut self.phone);
        tidy(&mut self.email);
        tidy(&mut self.note);
        let line_ok = |text: &str, max: usize| {
            text.chars().count() <= max && !text.chars().any(char::is_control)
        };
        if self.name.is_empty() || !line_ok(&self.name, MAX_CONTACT_FIELD_CHARS) {
            return Err(ContactProblem::Name);
        }
        if let Some(role) = &self.role
            && !line_ok(role, MAX_CONTACT_FIELD_CHARS)
        {
            return Err(ContactProblem::TooLong);
        }
        if let Some(note) = &self.note
            && note.chars().count() > MAX_CONTACT_NOTE_CHARS
        {
            return Err(ContactProblem::TooLong);
        }
        if let Some(phone) = &self.phone {
            if !line_ok(phone, MAX_CONTACT_FIELD_CHARS) {
                return Err(ContactProblem::TooLong);
            }
            if !is_phone(phone) {
                return Err(ContactProblem::Phone);
            }
        }
        if let Some(email) = &self.email
            && !is_email(email)
        {
            return Err(ContactProblem::Email);
        }
        Ok(())
    }
}

/// A phone number as people write it: digits with a leading `+` and the usual
/// separators, at least one digit.
pub fn is_phone(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_digit())
        && text.chars().enumerate().all(|(i, c)| {
            c.is_ascii_digit()
                || matches!(c, ' ' | '-' | '.' | '/' | '(' | ')')
                || (i == 0 && c == '+')
        })
}

/// Whether `text` can be an email address. Real checking is the mail server's
/// job; this rejects what cannot be one.
pub fn is_email(text: &str) -> bool {
    text.chars().count() <= MAX_EMAIL_CHARS
        && !text.chars().any(|c| c.is_whitespace() || c.is_control())
        && text.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
}

/// A `tel:` address for a phone number, which the system opens in its phone
/// app.
pub fn call_link(phone: &str) -> String {
    let compact: String = phone
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect();
    format!("tel:{compact}")
}

/// A `mailto:` address for an email address.
pub fn email_link(email: &str) -> String {
    // The characters allowed here need no escaping except these.
    let escaped: String = email
        .chars()
        .flat_map(|c| match c {
            '%' | '?' | '#' | '&' => format!("%{:02X}", c as u32).chars().collect(),
            c => vec![c],
        })
        .collect();
    format!("mailto:{escaped}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    /// Assigned by the server.
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ContactFields,
    /// Removed. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    /// Position of the latest change to this contact in the server's order of
    /// changes. A higher version replaces a lower one: the last change to reach
    /// the server wins.
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateContact {
    /// Makes sending this request again safe.
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: ContactFields,
}

/// Replaces every field of a contact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateContact {
    #[serde(flatten)]
    pub fields: ContactFields,
}

/// What a client asking for changes gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactsResponse {
    /// Every visible contact, deleted ones included, whose version is above
    /// `since`, lowest version first.
    pub contacts: Vec<Contact>,
    /// The highest version the server has assigned at the time of the answer.
    pub head: u64,
}

/// Query parameters of a contact list request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContactsQuery {
    /// Only contacts with a higher version. Zero, or absent, asks for all.
    #[serde(default)]
    pub since: u64,
}
