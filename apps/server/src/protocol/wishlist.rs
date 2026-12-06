//! Wishlists: gift ideas, kept per person or without one. People and wishes
//! are personal (only their owner sees them) or belong to a household (every
//! member sees and changes them). Something the caller may not see is answered
//! like something that does not exist.
//!
//! The server assigns every id and a create carries a random key that only
//! makes a retry safe. A deleted person or wish stays on the server as an empty
//! record marked `deleted`, so that a device that was offline learns of it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::task::TaskSpace;

/// Lists the people changed since a version, and creates one.
pub const PEOPLE_PATH: &str = "/api/people";

/// Lists the wishes changed since a version, and creates one.
pub const WISHES_PATH: &str = "/api/wishes";

/// Longest name, title or link, in Unicode scalar values.
pub const MAX_WISH_FIELD_CHARS: usize = 200;

/// Longest link, in Unicode scalar values.
pub const MAX_WISH_LINK_CHARS: usize = 2000;

/// Longest note, in Unicode scalar values.
pub const MAX_WISH_NOTE_CHARS: usize = 2000;

pub fn person_path(person: u64) -> String {
    format!("{PEOPLE_PATH}/{person}")
}

pub fn wish_path(wish: u64) -> String {
    format!("{WISHES_PATH}/{wish}")
}

/// Why a person or a wish is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WishProblem {
    /// A missing or too long name or title.
    Name,
    /// A note that is too long.
    TooLong,
    /// A link that is not an `http` or `https` address.
    Link,
}

fn tidy_text(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty());
}

fn line_ok(text: &str, max: usize) -> bool {
    text.chars().count() <= max && !text.chars().any(char::is_control)
}

/// Trims a person's name and checks it.
pub fn tidy_person(name: &mut String) -> Result<(), WishProblem> {
    *name = name.trim().to_owned();
    if name.is_empty() || !line_ok(name, MAX_WISH_FIELD_CHARS) {
        return Err(WishProblem::Name);
    }
    Ok(())
}

/// Whether `link` is an `http` or `https` address with a host.
pub fn is_web_link(link: &str) -> bool {
    let lower = link.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    rest.is_some_and(|rest| {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        !host.is_empty()
            && !host.starts_with('@')
            && !link.chars().any(|c| c.is_control() || c.is_whitespace())
    })
}

/// What a person can write about a wish. Empty text is no value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WishFields {
    /// From 1 to [`MAX_WISH_FIELD_CHARS`] characters.
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// An `http` or `https` address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The wish has been fulfilled.
    #[serde(default)]
    pub got: bool,
    /// Whom the wish is for. A person of the same space, or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<u64>,
}

impl WishFields {
    /// Trims every field, turns white space into no value, and checks the
    /// result. Both the client and the server run this, so they agree.
    pub fn tidy(&mut self) -> Result<(), WishProblem> {
        self.title = self.title.trim().to_owned();
        tidy_text(&mut self.note);
        tidy_text(&mut self.link);
        if self.title.is_empty() || !line_ok(&self.title, MAX_WISH_FIELD_CHARS) {
            return Err(WishProblem::Name);
        }
        if self
            .note
            .as_deref()
            .is_some_and(|note| note.chars().count() > MAX_WISH_NOTE_CHARS)
        {
            return Err(WishProblem::TooLong);
        }
        if let Some(link) = self.link.as_deref()
            && (link.chars().count() > MAX_WISH_LINK_CHARS || !is_web_link(link))
        {
            return Err(WishProblem::Link);
        }
        Ok(())
    }
}

/// Whether every word of `query` is found in the title, note or link.
pub fn matches(fields: &WishFields, query: &str) -> bool {
    let haystack = [
        Some(fields.title.as_str()),
        fields.note.as_deref(),
        fields.link.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("\n")
    .to_lowercase();
    query
        .split_whitespace()
        .all(|word| haystack.contains(&word.to_lowercase()))
}

/// A person gifts are collected for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub id: u64,
    pub space: TaskSpace,
    /// Empty in a deleted person.
    pub name: String,
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePerson {
    /// Makes sending this request again safe.
    pub key: Uuid,
    pub space: TaskSpace,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePerson {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeopleResponse {
    pub people: Vec<Person>,
    pub head: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wish {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: WishFields,
    /// Removed. Every field is then empty.
    #[serde(default)]
    pub deleted: bool,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateWish {
    pub key: Uuid,
    pub space: TaskSpace,
    #[serde(flatten)]
    pub fields: WishFields,
}

/// Replaces every field of a wish.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateWish {
    #[serde(flatten)]
    pub fields: WishFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WishesResponse {
    pub wishes: Vec<Wish>,
    pub head: u64,
}

/// Query parameters of a list request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SinceQuery {
    #[serde(default)]
    pub since: u64,
}
