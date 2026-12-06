//! A person's own profile. Everything here is personal: the server only ever
//! gives a profile to the account it belongs to. Other people learn the handle
//! alone, as [`User::name`](crate::protocol::User).

use serde::{Deserialize, Serialize};

/// Read and change your own profile.
pub const PROFILE_PATH: &str = "/api/profile";
/// Read, replace and remove your own profile picture.
pub const PICTURE_PATH: &str = "/api/profile/picture";

/// Fewest characters in a handle.
pub const MIN_HANDLE_CHARS: usize = 3;
/// Most characters in a handle.
pub const MAX_HANDLE_CHARS: usize = 30;
/// Most characters in each part of a name.
pub const MAX_NAME_CHARS: usize = 100;
/// Largest profile picture file.
pub const MAX_PICTURE_BYTES: usize = 5 * 1024 * 1024;
/// The earliest year a birthday can be in.
pub const MIN_BIRTH_YEAR: i16 = 1900;
/// The values of [`Profile::unit_system`].
pub const UNIT_SYSTEMS: &[&str] = &["metric", "imperial"];
/// The values of [`Profile::first_weekday`].
pub const WEEKDAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// A handle as it is stored: lower case, or `None` if it breaks the rules.
pub fn normalize_handle(handle: &str) -> Option<String> {
    let handle = handle.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '_';
    ((MIN_HANDLE_CHARS..=MAX_HANDLE_CHARS).contains(&handle.len()) && handle.chars().all(allowed))
        .then(|| handle.to_ascii_lowercase())
}

/// The kind of picture a file claims to be by its first bytes, as a media
/// type. `None` for anything but JPEG, PNG and WebP.
pub fn picture_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

/// Absent fields were never filled in or were removed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub handle: Option<String>,
    pub first_name: Option<String>,
    pub middle_name: Option<String>,
    pub surname: Option<String>,
    /// `YYYY-MM-DD`.
    pub birthday: Option<String>,
    /// A language code such as `de`. Absent follows each device, as do the
    /// three settings below.
    pub language: Option<String>,
    /// The locale dates and numbers are written for, such as `de-AT`.
    pub format_locale: Option<String>,
    /// An ISO 4217 code such as `EUR`.
    pub currency: Option<String>,
    /// One of [`WEEKDAYS`].
    pub first_weekday: Option<String>,
    /// One of [`UNIT_SYSTEMS`]. Absent follows the region of the device.
    pub unit_system: Option<String>,
    /// Changes with every new picture; absent without one.
    pub picture: Option<u64>,
}

impl Profile {
    /// Whether the required details are there.
    pub fn is_complete(&self) -> bool {
        self.handle.is_some() && self.first_name.is_some()
    }
}

/// A change to a profile. An absent field stays as it is and an empty string
/// removes it. The handle and the first name cannot be removed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub middle_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub birthday: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format_locale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_weekday: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_system: Option<String>,
}

/// A profile picture, both to upload and as the answer to reading it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    /// The file in standard base64.
    pub data: String,
}
