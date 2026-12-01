//! The core's texts and formats for the shells' own labels. Every text the
//! shells show comes from here or from the snapshot.

use std::sync::Arc;

use app_core as core;

use crate::Language;

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum TextValue {
    /// Shown as it is.
    Text { text: String },
    /// Written for the language; also chooses plural forms.
    Number { number: f64 },
}

/// One placeholder of a text.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TextArg {
    pub name: String,
    pub value: TextValue,
}

/// A day without a time or time zone.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum DateLength {
    Short,
    Medium,
    Long,
}

/// One day of a week strip.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct WeekDay {
    pub weekday: String,
    pub number: String,
    /// In full, for screen readers.
    pub name: String,
}

impl From<CalendarDate> for core::CalendarDate {
    fn from(CalendarDate { year, month, day }: CalendarDate) -> Self {
        Self { year, month, day }
    }
}

/// The texts of one language. Make a new one when the snapshot's language
/// changes.
#[derive(uniffi::Object)]
pub struct Texts(core::Texts);

#[uniffi::export]
impl Texts {
    /// `format_locale` is a tag such as `de-AT`, as in the snapshot.
    #[uniffi::constructor]
    pub fn new(language: Language, format_locale: String) -> Arc<Self> {
        Arc::new(Self(core::Texts::with_formats(
            language.into(),
            &format_locale,
        )))
    }

    pub fn language(&self) -> Language {
        self.0.language().into()
    }

    /// Falls back to English, never to the key.
    pub fn get(&self, key: String) -> String {
        self.0.get(&key)
    }

    pub fn format(&self, key: String, args: Vec<TextArg>) -> String {
        let args: Vec<(String, core::Value)> = args
            .into_iter()
            .map(|TextArg { name, value }| {
                let value = match value {
                    TextValue::Text { text } => core::Value::Text(text),
                    TextValue::Number { number } => core::Value::Number(number),
                };
                (name, value)
            })
            .collect();
        let borrowed: Vec<(&str, core::Value)> = args
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect();
        self.0.format(&key, &borrowed)
    }

    pub fn number(&self, value: f64, fraction_digits: Option<u8>) -> String {
        self.0.number(value, fraction_digits)
    }

    /// `minor_units` in the currency's smallest unit, `currency` an ISO 4217
    /// code.
    pub fn amount(&self, minor_units: i64, currency: String) -> String {
        self.0.amount(minor_units, &currency)
    }

    pub fn duration(&self, minutes: u32) -> String {
        self.0.duration(minutes)
    }

    pub fn date(&self, date: CalendarDate, length: DateLength) -> String {
        let length = match length {
            DateLength::Short => core::DateLength::Short,
            DateLength::Medium => core::DateLength::Medium,
            DateLength::Long => core::DateLength::Long,
        };
        self.0.date(date.into(), length)
    }

    pub fn week(&self, first: CalendarDate) -> Vec<WeekDay> {
        self.0
            .week(first.into())
            .into_iter()
            .map(
                |core::WeekDay {
                     weekday,
                     number,
                     name,
                 }| WeekDay {
                    weekday,
                    number,
                    name,
                },
            )
            .collect()
    }
}

/// Every language, in the order a picker shows them.
#[uniffi::export]
pub fn all_languages() -> Vec<Language> {
    core::Language::ALL.into_iter().map(Into::into).collect()
}

/// A language's name for itself, such as "Deutsch".
#[uniffi::export]
pub fn language_name(language: Language) -> String {
    core::Language::from(language).name()
}
