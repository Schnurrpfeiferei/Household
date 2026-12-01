//! The compiled-in catalogs and message lookup with the English fallback.

use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use intl_memoizer::concurrent::IntlLangMemoizer;
use unic_langid::LanguageIdentifier;

use crate::{Language, format};

/// A value for a placeholder.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Shown as it is: a name, or something already formatted.
    Text(String),
    /// Written for the language, and used to choose plural forms.
    Number(f64),
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<f64> for Value {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<u32> for Value {
    fn from(number: u32) -> Self {
        Self::Number(number.into())
    }
}

impl From<i32> for Value {
    fn from(number: i32) -> Self {
        Self::Number(number.into())
    }
}

impl From<u16> for Value {
    fn from(number: u16) -> Self {
        Self::Number(number.into())
    }
}

impl From<usize> for Value {
    fn from(number: usize) -> Self {
        // Counts shown to people are far below the point where this rounds.
        Self::Number(number as f64)
    }
}

type Bundle = FluentBundle<FluentResource>;

/// One bundle per language, in the order of [`Language::ALL`].
pub(crate) struct Catalog {
    bundles: Vec<Bundle>,
}

impl Catalog {
    pub fn built_in() -> &'static Self {
        static BUILT_IN: OnceLock<Catalog> = OnceLock::new();
        BUILT_IN.get_or_init(|| {
            Self::new(
                Language::ALL
                    .into_iter()
                    .map(|language| (language, language.source())),
            )
        })
    }

    /// Catalogs from other sources, for tests. A language without a source
    /// has no texts of its own.
    pub fn new<'a>(sources: impl IntoIterator<Item = (Language, &'a str)>) -> Self {
        let mut bundles: Vec<Bundle> = Language::ALL.into_iter().map(bundle).collect();
        for (language, source) in sources {
            // Syntax errors leave out only the broken entry; the check reports it.
            let resource =
                FluentResource::try_new(source.to_owned()).unwrap_or_else(|(partial, _)| partial);
            // Duplicate keys keep the first; the check reports them too.
            let _ = bundles[language.index()].add_resource(resource);
        }
        Self { bundles }
    }

    pub fn format(&self, language: Language, key: &str, args: &[(&str, Value)]) -> String {
        let args = (!args.is_empty()).then(|| {
            let mut fluent = FluentArgs::with_capacity(args.len());
            for (name, value) in args {
                match value {
                    Value::Text(text) => fluent.set(*name, text.as_str()),
                    Value::Number(number) => fluent.set(*name, *number),
                }
            }
            fluent
        });
        let mut tried = vec![language];
        if language != Language::En {
            tried.push(Language::En);
        }
        for candidate in tried {
            if let Some(text) = self.lookup(candidate, key, args.as_ref()) {
                if candidate != language {
                    tracing::debug!(key, ?language, "text missing, shown in English");
                }
                return text;
            }
        }
        tracing::warn!(key, "no catalog has this text");
        String::new()
    }

    /// The text in one language, or `None` if it is missing or broken there.
    fn lookup(&self, language: Language, key: &str, args: Option<&FluentArgs>) -> Option<String> {
        let bundle = &self.bundles[language.index()];
        let pattern = bundle.get_message(key)?.value()?;
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, args, &mut errors);
        if errors.is_empty() {
            Some(text.into_owned())
        } else {
            tracing::warn!(key, ?language, ?errors, "a text could not be formatted");
            None
        }
    }
}

fn bundle(language: Language) -> Bundle {
    let id: LanguageIdentifier = language.code().parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Isolation marks only matter for right-to-left text, which is out of scope.
    bundle.set_use_isolating(false);
    bundle.set_formatter(Some(number_formatter(language)));
    bundle
}

type Formatter = fn(&FluentValue, &IntlLangMemoizer) -> Option<String>;

/// Fluent wants a plain function, so there is one per language.
fn number_formatter(language: Language) -> Formatter {
    match language {
        Language::En => write_number::<0>,
        Language::De => write_number::<1>,
        Language::Es => write_number::<2>,
        Language::Fr => write_number::<3>,
        Language::It => write_number::<4>,
    }
}

fn write_number<const LANGUAGE: usize>(
    value: &FluentValue,
    _: &IntlLangMemoizer,
) -> Option<String> {
    let FluentValue::Number(number) = value else {
        return None;
    };
    let language = Language::ALL[LANGUAGE];
    let options = &number.options;
    Some(format::number(
        format::Formats::of_language(language),
        number.value,
        options.minimum_fraction_digits,
        options.maximum_fraction_digits,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_translation_falls_back_to_english() {
        let catalog = Catalog::new([
            (Language::En, "hello = Hello\nbye = Bye { $name }\n"),
            (Language::De, "hello = Hallo\n"),
        ]);
        assert_eq!(catalog.format(Language::De, "hello", &[]), "Hallo");
        let bye = catalog.format(Language::De, "bye", &[("name", "Ada".into())]);
        assert_eq!(bye, "Bye Ada");
        // A language with no catalog at all.
        assert_eq!(catalog.format(Language::It, "hello", &[]), "Hello");
    }

    #[test]
    fn a_broken_translation_falls_back_to_english() {
        let catalog = Catalog::new([
            (Language::En, "bye = Bye { $name }\n"),
            (Language::De, "bye = Tschüss { $nmae }\n"),
        ]);
        let bye = catalog.format(Language::De, "bye", &[("name", "Ada".into())]);
        assert_eq!(bye, "Bye Ada");
    }

    #[test]
    fn an_unknown_key_never_shows_as_text() {
        let catalog = Catalog::new([(Language::En, "hello = Hello\n")]);
        assert_eq!(catalog.format(Language::Fr, "no-such-key", &[]), "");
    }
}
