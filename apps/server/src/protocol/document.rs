//! Documents kept on the server's own disk: contracts, warranties, scans. A
//! document or folder is personal (only its uploader sees it) or belongs to a
//! household (every member sees it; the uploader and the household's owners
//! change it). Something the caller may not see is answered like something that
//! does not exist. Documents need a connection; nothing is kept on the device.
//!
//! A file's name is only text shown to people. The server stores the bytes
//! under a name of its own making, so no name can reach another path.

use serde::{Deserialize, Serialize};

use crate::protocol::task::TaskSpace;

/// Lists everything visible, and uploads a document (the file is the body).
pub const DOCUMENTS_PATH: &str = "/api/documents";

/// Creates a folder.
pub const FOLDERS_PATH: &str = "/api/document-folders";

/// Longest document or folder name, in Unicode scalar values.
pub const MAX_DOCUMENT_NAME_CHARS: usize = 200;

/// Largest upload unless the operator sets another, in megabytes.
pub const DEFAULT_MAX_MEGABYTES: u32 = 25;

/// The types accepted unless the operator lists others. An entry ending in
/// `/*` allows every type below it.
pub const DEFAULT_TYPES: &[&str] = &[
    "application/pdf",
    "image/*",
    "text/plain",
    "text/csv",
    "application/msword",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.ms-excel",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.oasis.opendocument.text",
    "application/vnd.oasis.opendocument.spreadsheet",
];

/// The colours of a folder; the same as those of calendar entries.
pub use crate::protocol::calendar::ENTRY_COLORS as FOLDER_COLORS;

pub fn document_path(id: u64) -> String {
    format!("{DOCUMENTS_PATH}/{id}")
}

pub fn file_path(id: u64) -> String {
    format!("{DOCUMENTS_PATH}/{id}/file")
}

pub fn folder_path(id: u64) -> String {
    format!("{FOLDERS_PATH}/{id}")
}

/// Whether `content_type` (without parameters) is one of `allowed`.
pub fn type_allowed(content_type: &str, allowed: &[String]) -> bool {
    let kind = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    !kind.is_empty()
        && allowed.iter().any(|rule| {
            let rule = rule.trim().to_ascii_lowercase();
            match rule.strip_suffix("/*") {
                Some(group) => kind
                    .strip_prefix(group)
                    .is_some_and(|rest| rest.starts_with('/') && rest.len() > 1),
                None => rule == kind,
            }
        })
}

/// Trims a document or folder name and checks it. `None` when it is empty,
/// too long or has a control character.
pub fn tidy_name(name: &str) -> Option<String> {
    let name = name.trim();
    (!name.is_empty()
        && name.chars().count() <= MAX_DOCUMENT_NAME_CHARS
        && !name.chars().any(char::is_control))
    .then(|| name.to_owned())
}

/// A name that is safe in a download header: no path separators or quotes.
pub fn download_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | '"' | ':') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: u64,
    pub space: TaskSpace,
    pub name: String,
    /// One of [`FOLDER_COLORS`].
    pub color: String,
    /// The caller may rename or delete it.
    pub can_change: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Document {
    pub id: u64,
    pub space: TaskSpace,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<u64>,
    pub name: String,
    pub content_type: String,
    pub size: u64,
    /// Milliseconds since the Unix epoch.
    pub created_ms: u64,
    /// The caller may rename, move or delete it.
    pub can_change: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateFolder {
    pub space: TaskSpace,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateFolder {
    pub name: String,
    pub color: String,
}

/// Renames a document and puts it in a folder of its space, or in none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDocument {
    pub name: String,
    #[serde(default)]
    pub folder: Option<u64>,
}

/// What an upload says about the file; the bytes are the request body and
/// their type is the `Content-Type` header.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadQuery {
    pub name: String,
    /// The household to keep it for; absent for a personal document.
    #[serde(default)]
    pub household: Option<u64>,
    #[serde(default)]
    pub folder: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentsResponse {
    pub folders: Vec<Folder>,
    pub documents: Vec<Document>,
    /// Largest upload the server takes, in bytes.
    pub max_bytes: u64,
    /// The types it takes, as the operator listed them.
    pub types: Vec<String>,
}

/// What deleting a folder removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderDeleted {
    pub documents: u64,
}
