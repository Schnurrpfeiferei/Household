//! What a device's locale says about money and weeks, and the choices the apps
//! offer instead.

use icu_calendar::types::Weekday;
use icu_calendar::week::WeekInformation;
use icu_locale_core::Locale;

/// The locales a person can choose to have dates and numbers written for, each
/// named in its own language.
pub const FORMAT_LOCALES: [(&str, &str); 15] = [
    ("de-DE", "Deutsch (Deutschland)"),
    ("de-AT", "Deutsch (Österreich)"),
    ("de-CH", "Deutsch (Schweiz)"),
    ("en-GB", "English (United Kingdom)"),
    ("en-IE", "English (Ireland)"),
    ("en-US", "English (United States)"),
    ("es-ES", "Español (España)"),
    ("es-MX", "Español (México)"),
    ("es-US", "Español (Estados Unidos)"),
    ("fr-BE", "Français (Belgique)"),
    ("fr-CA", "Français (Canada)"),
    ("fr-CH", "Français (Suisse)"),
    ("fr-FR", "Français (France)"),
    ("it-CH", "Italiano (Svizzera)"),
    ("it-IT", "Italiano (Italia)"),
];

/// The currencies a person can choose from, besides their device's own, each
/// with the catalog key of its name.
pub const CURRENCIES: [(&str, &str); 20] = [
    ("EUR", "currency-eur"),
    ("USD", "currency-usd"),
    ("GBP", "currency-gbp"),
    ("CHF", "currency-chf"),
    ("AUD", "currency-aud"),
    ("BRL", "currency-brl"),
    ("CAD", "currency-cad"),
    ("CNY", "currency-cny"),
    ("CZK", "currency-czk"),
    ("DKK", "currency-dkk"),
    ("HUF", "currency-huf"),
    ("INR", "currency-inr"),
    ("JPY", "currency-jpy"),
    ("MXN", "currency-mxn"),
    ("NOK", "currency-nok"),
    ("NZD", "currency-nzd"),
    ("PLN", "currency-pln"),
    ("SEK", "currency-sek"),
    ("TRY", "currency-try"),
    ("ZAR", "currency-zar"),
];

/// A locale's region, such as `AT`; for one without, the region its language
/// most likely means.
fn region(locale: &Locale) -> String {
    match locale.id.region {
        Some(region) => region.as_str().to_owned(),
        None => match locale.id.language.as_str() {
            "de" => "DE",
            "es" => "ES",
            "fr" => "FR",
            "it" => "IT",
            _ => "US",
        }
        .to_owned(),
    }
}

fn parse(tag: &str) -> Option<Locale> {
    // Some systems write `de_AT`.
    tag.trim().replace('_', "-").parse().ok()
}

/// A device's locale tag in its usual spelling, without extensions, or `None`
/// if it names no language.
pub fn locale_tag(tag: &str) -> Option<String> {
    let mut locale = parse(tag)?;
    if locale.id.language.is_unknown() {
        return None;
    }
    if locale.id.region.is_none() {
        locale.id.region = region(&locale).parse().ok();
    }
    Some(locale.id.to_string())
}

/// The ISO 4217 code of the currency used where a locale says it is; US
/// dollars for a region this table does not know.
pub fn currency_for(tag: &str) -> &'static str {
    let region = parse(tag).map(|locale| region(&locale)).unwrap_or_default();
    match region.as_str() {
        "AD" | "AT" | "BE" | "BG" | "CY" | "DE" | "EE" | "ES" | "FI" | "FR" | "GR" | "HR"
        | "IE" | "IT" | "LT" | "LU" | "LV" | "MC" | "ME" | "MT" | "NL" | "PT" | "SI" | "SK"
        | "SM" | "VA" | "XK" => "EUR",
        "AE" => "AED",
        "AR" => "ARS",
        "AU" => "AUD",
        "BO" => "BOB",
        "BR" => "BRL",
        "CA" => "CAD",
        "CH" | "LI" => "CHF",
        "CL" => "CLP",
        "CN" => "CNY",
        "CO" => "COP",
        "CR" => "CRC",
        "CU" => "CUP",
        "CZ" => "CZK",
        "DK" => "DKK",
        "DO" => "DOP",
        "EG" => "EGP",
        "GB" => "GBP",
        "GT" => "GTQ",
        "HK" => "HKD",
        "HN" => "HNL",
        "HU" => "HUF",
        "ID" => "IDR",
        "IL" => "ILS",
        "IN" => "INR",
        "IS" => "ISK",
        "JP" => "JPY",
        "KE" => "KES",
        "KR" => "KRW",
        "MA" => "MAD",
        "MX" => "MXN",
        "MY" => "MYR",
        "NG" => "NGN",
        "NI" => "NIO",
        "NO" => "NOK",
        "NZ" => "NZD",
        "PE" => "PEN",
        "PH" => "PHP",
        "PL" => "PLN",
        "PY" => "PYG",
        "RO" => "RON",
        "RS" => "RSD",
        "SA" => "SAR",
        "SE" => "SEK",
        "SG" => "SGD",
        "TH" => "THB",
        "TR" => "TRY",
        "UA" => "UAH",
        "UY" => "UYU",
        "VE" => "VES",
        "ZA" => "ZAR",
        _ => "USD",
    }
}

/// The day weeks start on where a locale says it is, as an English weekday name
/// in lower case, from Unicode's locale data.
pub fn first_weekday_for(tag: &str) -> &'static str {
    let first = locale_tag(tag)
        .and_then(|tag| tag.parse::<Locale>().ok())
        .and_then(|locale| WeekInformation::try_new((&locale).into()).ok())
        .map_or(Weekday::Monday, |week| week.first_weekday);
    match first {
        Weekday::Monday => "monday",
        Weekday::Tuesday => "tuesday",
        Weekday::Wednesday => "wednesday",
        Weekday::Thursday => "thursday",
        Weekday::Friday => "friday",
        Weekday::Saturday => "saturday",
        Weekday::Sunday => "sunday",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_region_decides_the_currency_and_the_week() {
        assert_eq!(currency_for("de-AT"), "EUR");
        assert_eq!(first_weekday_for("de-AT"), "monday");
        // The same language elsewhere.
        assert_eq!(currency_for("de_CH"), "CHF");
        assert_eq!(first_weekday_for("en-US"), "sunday");
        // No region: the language's most likely one.
        assert_eq!(currency_for("de"), "EUR");
    }
}
