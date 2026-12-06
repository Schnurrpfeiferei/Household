//! What a profile may hold. The core checks the same rules first, to answer at
//! once; these are the ones that count.

use crate::protocol::profile::{
    MAX_NAME_CHARS, MAX_PICTURE_BYTES, MIN_BIRTH_YEAR, Picture, ProfileUpdate, UNIT_SYSTEMS,
    WEEKDAYS, normalize_handle, picture_type,
};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::Offset;

use super::ServiceError;

/// Widest or tallest picture accepted.
const MAX_PICTURE_SIDE: u32 = 8000;
/// Most memory decoding a picture may take.
const MAX_DECODE_BYTES: u64 = 256 * 1024 * 1024;

type Result<T> = std::result::Result<T, ServiceError>;

/// Normalises a change, or says what is wrong with it. An empty string, which
/// removes a field, is refused for the handle and the first name.
pub(crate) fn check(mut change: ProfileUpdate, now_ms: u64) -> Result<ProfileUpdate> {
    if let Some(handle) = &mut change.handle {
        *handle = normalize_handle(handle).ok_or(ServiceError::InvalidHandle)?;
    }
    for name in [
        &mut change.first_name,
        &mut change.middle_name,
        &mut change.surname,
    ]
    .into_iter()
    .flatten()
    {
        *name = name.trim().to_owned();
        if name.chars().count() > MAX_NAME_CHARS || name.chars().any(char::is_control) {
            return Err(ServiceError::InvalidName);
        }
    }
    if change.first_name.as_deref() == Some("") {
        return Err(ServiceError::InvalidName);
    }
    if let Some(birthday) = change.birthday.as_deref().filter(|b| !b.is_empty()) {
        check_birthday(birthday, now_ms)?;
    }
    let setting = |value: &Option<String>, valid: fn(&str) -> bool| match value.as_deref() {
        Some(value) if !value.is_empty() && !valid(value) => Err(ServiceError::InvalidSetting),
        _ => Ok(()),
    };
    // Shapes only: a newer client may know a language or locale that this
    // server does not.
    setting(&change.language, |v| {
        (2..=3).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_lowercase())
    })?;
    setting(&change.format_locale, |v| {
        (2..=35).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })?;
    setting(&change.currency, |v| {
        v.len() == 3 && v.bytes().all(|b| b.is_ascii_uppercase())
    })?;
    setting(&change.first_weekday, |v| WEEKDAYS.contains(&v))?;
    setting(&change.unit_system, |v| UNIT_SYSTEMS.contains(&v))?;
    Ok(change)
}

fn check_birthday(text: &str, now_ms: u64) -> Result<()> {
    let date: Date = text.parse().map_err(|_| ServiceError::InvalidBirthday)?;
    // Only the plain form, so that both stores hold the same text.
    if date.to_string() != text || date.year() < MIN_BIRTH_YEAR {
        return Err(ServiceError::InvalidBirthday);
    }
    if date > latest_today(now_ms)? {
        return Err(ServiceError::BirthdayInFuture);
    }
    Ok(())
}

/// The date where the day starts first, UTC+14: a date after it has not begun
/// anywhere.
fn latest_today(now_ms: u64) -> Result<Date> {
    let now = i64::try_from(now_ms).map_err(|_| ServiceError::Internal)?;
    let now = Timestamp::from_millisecond(now).map_err(|_| ServiceError::Internal)?;
    let offset = Offset::from_hours(14).map_err(|_| ServiceError::Internal)?;
    Ok(offset.to_datetime(now).date())
}

/// The bytes of an uploaded picture that really is one.
pub(crate) async fn check_picture(picture: Picture) -> Result<Vec<u8>> {
    // Decoding takes a while, so it runs off the async threads.
    tokio::task::spawn_blocking(move || {
        let data = BASE64
            .decode(picture.data)
            .map_err(|_| ServiceError::NotAnImage)?;
        if data.len() > MAX_PICTURE_BYTES {
            return Err(ServiceError::PictureTooLarge);
        }
        decode(&data)?;
        Ok(data)
    })
    .await
    .map_err(|_| ServiceError::Internal)?
}

fn decode(data: &[u8]) -> Result<()> {
    let format = picture_type(data)
        .and_then(image::ImageFormat::from_mime_type)
        .ok_or(ServiceError::NotAnImage)?;
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(data), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_PICTURE_SIDE);
    limits.max_image_height = Some(MAX_PICTURE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    match reader.decode() {
        Ok(_) => Ok(()),
        Err(image::ImageError::Limits(_)) => Err(ServiceError::PictureTooLarge),
        Err(_) => Err(ServiceError::NotAnImage),
    }
}
