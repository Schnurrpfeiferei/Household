//! Every text the apps show, in every language, and the way numbers, amounts,
//! durations and dates are written in each.
//!
//! The texts live once, in `locales/<code>.ftl` ([Fluent] syntax), and are
//! compiled in. The core uses them for the text it produces, and every shell
//! uses them for its labels, so no app carries its own copy. English is the
//! reference: a text missing from another language shows in English, never as
//! its key. [`check_catalogs`] finds missing keys and lost placeholders.
//!
//! [Fluent]: https://projectfluent.org

mod catalog;
mod check;
mod format;
pub mod region;

use serde::{Deserialize, Serialize};

pub use catalog::Value;
pub use check::{Problem, check, check_catalogs};
pub use format::{CalendarDate, DateLength, WeekDay};

use catalog::Catalog;

/// A language the apps are translated into.
///
/// Adding one: see `docs/TRANSLATIONS.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// The reference language and the fallback for everything else.
    #[default]
    En,
    De,
    Es,
    Fr,
    It,
}

impl Language {
    pub const ALL: [Self; 5] = [Self::En, Self::De, Self::Es, Self::Fr, Self::It];

    /// The ISO 639-1 code, which is also the name of its catalog.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::De => "de",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::It => "it",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
    }

    /// The catalog: every text in this language, in Fluent syntax.
    pub fn source(self) -> &'static str {
        match self {
            Self::En => include_str!("../locales/en.ftl"),
            Self::De => include_str!("../locales/de.ftl"),
            Self::Es => include_str!("../locales/es.ftl"),
            Self::Fr => include_str!("../locales/fr.ftl"),
            Self::It => include_str!("../locales/it.ftl"),
        }
    }

    /// The first supported language among the device's preferred ones, given
    /// as BCP 47 tags such as `de-AT` or `fr_CA`. English if there is none.
    pub fn negotiate<S: AsRef<str>>(preferred: impl IntoIterator<Item = S>) -> Self {
        preferred
            .into_iter()
            .find_map(|tag| {
                let primary = tag.as_ref().trim().split(['-', '_']).next()?;
                Self::from_code(&primary.to_ascii_lowercase())
            })
            .unwrap_or_default()
    }

    /// The language's own name for itself, such as "Deutsch", for language
    /// pickers: people find their language even in one they cannot read.
    pub fn name(self) -> String {
        Texts::new(self).get("language-name")
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// The texts and formats of one language. Cheap to create and copy.
#[derive(Clone, Copy)]
pub struct Texts {
    language: Language,
    catalog: &'static Catalog,
    formats: &'static format::Formats,
}

impl std::fmt::Debug for Texts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Texts")
            .field("language", &self.language)
            .finish_non_exhaustive()
    }
}

impl Texts {
    pub fn new(language: Language) -> Self {
        Self {
            language,
            catalog: Catalog::built_in(),
            formats: format::Formats::of_language(language),
        }
    }

    /// Texts in `language`, with numbers and dates written for the locale
    /// `format_locale`, such as `de-AT`. A tag that cannot be read leaves
    /// them as the language writes them. Numbers inside a text's placeholders
    /// follow the language.
    pub fn with_formats(language: Language, format_locale: &str) -> Self {
        Self {
            formats: format::Formats::of_locale(format_locale)
                .unwrap_or_else(|| format::Formats::of_language(language)),
            ..Self::new(language)
        }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    /// The text for `key`. Falls back to English, and to an empty string for
    /// a key that no catalog has (the check reports those).
    pub fn get(&self, key: &str) -> String {
        self.format(key, &[])
    }

    /// The text for `key` with its placeholders filled in. Numbers are
    /// written for this language, and also choose plural forms.
    pub fn format(&self, key: &str, args: &[(&str, Value)]) -> String {
        self.catalog.format(self.language, key, args)
    }

    /// A number, with exactly `fraction_digits` after the decimal separator
    /// if given, otherwise as many as it has.
    pub fn number(&self, value: f64, fraction_digits: Option<u8>) -> String {
        let digits = fraction_digits.map(usize::from);
        format::number(self.formats, value, digits, digits)
    }

    /// An amount of money, given in the currency's smallest unit (cents for
    /// euros) and its ISO 4217 code, such as `EUR`.
    pub fn amount(&self, minor_units: i64, currency: &str) -> String {
        let code = currency.trim().to_ascii_uppercase();
        let (sign, number) = format::amount(self.formats, minor_units, &code);
        self.format(
            "amount",
            &[
                ("code", Value::Text(code)),
                ("sign", Value::Text(sign)),
                ("number", Value::Text(number)),
            ],
        )
    }

    /// A length of time in hours and minutes, such as "1 h 30 min".
    pub fn duration(&self, minutes: u32) -> String {
        self.format(
            "duration",
            &[
                ("hours", Value::from(minutes / 60)),
                ("minutes", Value::from(minutes % 60)),
            ],
        )
    }

    /// A calendar date with its year.
    pub fn date(&self, date: CalendarDate, length: DateLength) -> String {
        format::date(self.formats, date, length)
    }

    /// A date with its year and a time of day, such as 1 Dec 2026, 14:05.
    pub fn date_time(&self, date: CalendarDate, hour: u8, minute: u8) -> String {
        format::date_time(self.formats, date, hour, minute)
    }

    /// The month and year of a date, such as "December 2026".
    pub fn month(&self, date: CalendarDate) -> String {
        format::month(self.formats, date)
    }

    /// Seven consecutive days from `first`, labelled for a week strip.
    pub fn week(&self, first: CalendarDate) -> Vec<WeekDay> {
        format::week(self.formats, first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_supported_device_language_wins() {
        assert_eq!(Language::negotiate(["pt-BR", "fr_CA", "de"]), Language::Fr);
        assert_eq!(Language::negotiate(["DE-at"]), Language::De);
        assert_eq!(Language::negotiate(["pt", "zh-Hant"]), Language::En);
        assert_eq!(Language::negotiate(Vec::<String>::new()), Language::En);
    }

    #[test]
    fn every_language_names_itself_differently() {
        let names: std::collections::HashSet<_> =
            Language::ALL.into_iter().map(Language::name).collect();
        assert_eq!(names.len(), Language::ALL.len());
        assert!(!names.contains(""));
    }

    #[test]
    fn plural_forms_follow_the_count() {
        for language in Language::ALL {
            let texts = Texts::new(language);
            let one = texts.format("admin-invite-days", &[("count", 1.into())]);
            let six = texts.format("admin-invite-days", &[("count", 6.into())]);
            assert_ne!(one, six, "{language:?}");
        }
    }

    #[test]
    fn placeholders_are_filled_and_numbers_localised() {
        let en = Texts::new(Language::En);
        let de = Texts::new(Language::De);
        let attempt = en.format("status-reconnecting", &[("attempt", 1234.into())]);
        assert!(
            !attempt.contains('$') && !attempt.contains('{'),
            "{attempt}"
        );
        let german = de.format("status-reconnecting", &[("attempt", 1234.into())]);
        // The same number, grouped the German way.
        assert!(attempt.contains(&en.number(1234.0, None)));
        assert!(german.contains(&de.number(1234.0, None)));
        assert_ne!(en.number(1234.0, None), de.number(1234.0, None));
    }

    #[test]
    fn amounts_keep_their_sign_digits_and_currency() {
        for language in Language::ALL {
            let texts = Texts::new(language);
            let positive = texts.amount(-1050, "eur").replace(['-', '\u{2212}'], "");
            assert_eq!(positive, texts.amount(1050, "EUR"));
            assert_ne!(texts.amount(-1050, "EUR"), texts.amount(1050, "EUR"));
            // Two fraction digits for euros, none for yen.
            assert!(
                texts
                    .amount(1050, "EUR")
                    .contains(&texts.number(10.5, Some(2)))
            );
            assert!(
                texts
                    .amount(1050, "JPY")
                    .contains(&texts.number(1050.0, None))
            );
            assert!(texts.amount(1050, "SEK").contains("SEK"));
        }
    }

    #[test]
    fn durations_drop_the_part_that_is_zero() {
        for language in Language::ALL {
            let texts = Texts::new(language);
            let both = texts.duration(90);
            assert!(both.contains('1') && both.contains("30"), "{both}");
            assert!(!texts.duration(120).contains('0'));
            assert!(!texts.duration(45).contains('0'));
        }
    }

    #[test]
    fn dates_and_week_days_differ_between_languages() {
        let date = CalendarDate {
            year: 2026,
            month: 12,
            day: 1,
        };
        let long: std::collections::HashSet<_> = Language::ALL
            .into_iter()
            .map(|language| Texts::new(language).date(date, DateLength::Long))
            .collect();
        assert_eq!(long.len(), Language::ALL.len());

        // Across the end of the month.
        let first = CalendarDate {
            year: 2026,
            month: 11,
            day: 28,
        };
        let week = Texts::new(Language::De).week(first);
        let days: Vec<_> = week.iter().map(|day| day.number.as_str()).collect();
        assert_eq!(days, ["28", "29", "30", "1", "2", "3", "4"]);
        let english = Texts::new(Language::En).week(first);
        assert_ne!(week[0].weekday, english[0].weekday);
        assert!(week[0].name.len() > week[0].weekday.len());
    }

    #[test]
    fn an_impossible_date_is_still_written() {
        let date = CalendarDate {
            year: 2026,
            month: 2,
            day: 30,
        };
        assert!(
            !Texts::new(Language::Fr)
                .date(date, DateLength::Medium)
                .is_empty()
        );
    }
}
