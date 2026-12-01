//! Numbers and dates with Unicode's locale data (CLDR, through ICU4X).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use fixed_decimal::{Decimal, FloatPrecision};
use icu_calendar::types::DateDuration;
use icu_calendar::{Date, Gregorian};
use icu_datetime::FixedCalendarDateTimeFormatter;
use icu_datetime::fieldsets::{D, E, MDE, YM, YMD, YMDT};
use icu_datetime::input::{DateTime, Time};
use icu_decimal::DecimalFormatter;
use icu_locale_core::Locale;

use crate::Language;

/// A day in the Gregorian calendar, without a time or a time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CalendarDate {
    pub year: i32,
    /// 1 to 12.
    pub month: u8,
    pub day: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateLength {
    /// Digits only, such as 01.12.26.
    Short,
    /// An abbreviated month, such as 1 Dec 2026.
    Medium,
    /// The month written out.
    Long,
}

/// One day of a week strip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekDay {
    /// Abbreviated, such as "Tue".
    pub weekday: String,
    /// The day of the month.
    pub number: String,
    /// Weekday, day and month in full, for screen readers.
    pub name: String,
}

type Formatter<F> = Option<FixedCalendarDateTimeFormatter<Gregorian, F>>;

/// Most locales kept at once, far more than a person's devices name.
const MAX_LOCALES: usize = 64;

/// The formatters of one locale. A missing one means ICU had no data,
/// which the tests would catch; the output then falls back to plain digits.
pub(crate) struct Formats {
    decimal: Option<DecimalFormatter>,
    /// What a negative number puts before its digits.
    minus: String,
    weekday: Formatter<E>,
    day: Formatter<D>,
    day_name: Formatter<MDE>,
    month: Formatter<YM>,
    dates: [Formatter<YMD>; 3],
    date_time: Formatter<YMDT>,
}

impl Formats {
    fn new(locale: Locale) -> Self {
        let decimal = DecimalFormatter::try_new(locale.clone().into(), Default::default()).ok();
        let minus = decimal.as_ref().map_or_else(
            || "-".to_owned(),
            |decimal| {
                let negative = decimal.format(&Decimal::from(-1)).to_string();
                negative.trim_end_matches('1').to_owned()
            },
        );
        let date = |fields: YMD| {
            FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), fields).ok()
        };
        Self {
            decimal,
            minus,
            weekday: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), E::short())
                .ok(),
            day: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), D::short()).ok(),
            day_name: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), MDE::long())
                .ok(),
            month: FixedCalendarDateTimeFormatter::try_new(locale.clone().into(), YM::long()).ok(),
            dates: [date(YMD::short()), date(YMD::medium()), date(YMD::long())],
            date_time: FixedCalendarDateTimeFormatter::try_new(
                locale.clone().into(),
                YMD::medium().with_time_hm(),
            )
            .ok(),
        }
    }

    pub(crate) fn of_language(language: Language) -> &'static Self {
        static FORMATS: OnceLock<Vec<Formats>> = OnceLock::new();
        let all = FORMATS.get_or_init(|| {
            Language::ALL
                .into_iter()
                .map(|language| Self::new(language.code().parse().unwrap_or(Locale::UNKNOWN)))
                .collect()
        });
        &all[language.index()]
    }

    /// Built once per locale and kept for as long as the app runs.
    pub(crate) fn of_locale(tag: &str) -> Option<&'static Self> {
        static LOCALES: OnceLock<Mutex<HashMap<String, &'static Formats>>> = OnceLock::new();
        let locale: Locale = tag.parse().ok()?;
        let mut known = LOCALES
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(formats) = known.get(tag) {
            return Some(formats);
        }
        if known.len() >= MAX_LOCALES {
            return None;
        }
        let formats: &'static Self = Box::leak(Box::new(Self::new(locale)));
        known.insert(tag.to_owned(), formats);
        Some(formats)
    }

    fn decimal(&self, value: &Decimal) -> String {
        match &self.decimal {
            Some(formatter) => formatter.format(value).to_string(),
            None => value.to_string(),
        }
    }
}

pub(crate) fn number(
    formats: &Formats,
    value: f64,
    min_fraction: Option<usize>,
    max_fraction: Option<usize>,
) -> String {
    let Ok(mut decimal) = Decimal::try_from_f64(value, FloatPrecision::RoundTrip) else {
        // Not finite.
        return value.to_string();
    };
    let position = |digits: usize| -i16::try_from(digits).unwrap_or(i16::MAX);
    if let Some(max) = max_fraction {
        decimal.round(position(max));
    }
    if let Some(min) = min_fraction {
        decimal.pad_end(position(min));
    }
    formats.decimal(&decimal)
}

/// Digits after the separator in ISO 4217; two for any currency not listed.
fn minor_digits(code: &str) -> i16 {
    const NONE: [&str; 17] = [
        "BIF", "CLP", "DJF", "GNF", "ISK", "JPY", "KMF", "KRW", "PYG", "RWF", "UGX", "UYI", "VND",
        "VUV", "XAF", "XOF", "XPF",
    ];
    const THREE: [&str; 7] = ["BHD", "IQD", "JOD", "KWD", "LYD", "OMR", "TND"];
    if NONE.contains(&code) {
        0
    } else if THREE.contains(&code) {
        3
    } else {
        2
    }
}

/// The sign and the digits of an amount, for the catalog's `amount` text to
/// arrange with the currency.
pub(crate) fn amount(formats: &Formats, minor_units: i64, code: &str) -> (String, String) {
    let digits = minor_digits(code);
    let mut decimal = Decimal::from(minor_units.unsigned_abs());
    decimal.multiply_pow10(-digits);
    decimal.pad_end(-digits);
    let sign = if minor_units < 0 {
        formats.minus.clone()
    } else {
        String::new()
    };
    (sign, formats.decimal(&decimal))
}

fn gregorian(date: CalendarDate) -> Option<Date<Gregorian>> {
    Date::try_new_gregorian(date.year, date.month, date.day).ok()
}

fn iso(date: CalendarDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

pub(crate) fn date(formats: &Formats, date: CalendarDate, length: DateLength) -> String {
    let formatter = &formats.dates[match length {
        DateLength::Short => 0,
        DateLength::Medium => 1,
        DateLength::Long => 2,
    }];
    match (formatter, gregorian(date)) {
        (Some(formatter), Some(value)) => formatter.format(&value).to_string(),
        _ => iso(date),
    }
}

pub(crate) fn date_time(formats: &Formats, date: CalendarDate, hour: u8, minute: u8) -> String {
    let time = Time::try_new(hour, minute, 0, 0).ok();
    match (&formats.date_time, gregorian(date), time) {
        (Some(formatter), Some(date), Some(time)) => {
            formatter.format(&DateTime { date, time }).to_string()
        }
        _ => format!("{} {hour:02}:{minute:02}", iso(date)),
    }
}

pub(crate) fn week(formats: &Formats, first: CalendarDate) -> Vec<WeekDay> {
    let Some(start) = gregorian(first) else {
        return Vec::new();
    };
    (0..7)
        .filter_map(|offset| {
            start
                .try_added_with_options(DateDuration::for_days(offset), Default::default())
                .ok()
        })
        .map(|day| WeekDay {
            weekday: formats
                .weekday
                .as_ref()
                .map(|f| f.format(&day).to_string())
                .unwrap_or_default(),
            number: formats
                .day
                .as_ref()
                .map(|f| f.format(&day).to_string())
                .unwrap_or_else(|| day.day_of_month().0.to_string()),
            name: formats
                .day_name
                .as_ref()
                .map(|f| f.format(&day).to_string())
                .unwrap_or_default(),
        })
        .collect()
}

/// The month and year of `date`, such as "December 2026".
pub(crate) fn month(formats: &Formats, date: CalendarDate) -> String {
    match (&formats.month, gregorian(date)) {
        (Some(formatter), Some(value)) => formatter.format(&value).to_string(),
        _ => format!("{:04}-{:02}", date.year, date.month),
    }
}
