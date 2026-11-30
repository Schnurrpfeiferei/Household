//! Finds what would show wrong text: syntax errors, keys that one language
//! lacks or adds, placeholders lost or invented in translation, and
//! references to texts that do not exist.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fluent_syntax::ast::{
    CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement,
};
use fluent_syntax::parser;

use crate::Language;

/// One thing wrong with a catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub language: Language,
    /// The text concerned, when there is one.
    pub key: Option<String>,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "locales/{}.ftl", self.language.code())?;
        if let Some(key) = &self.key {
            write!(f, ", {key}")?;
        }
        write!(f, ": {}", self.message)
    }
}

/// Checks the compiled-in catalogs.
pub fn check_catalogs() -> Vec<Problem> {
    check(Language::ALL.map(|language| (language, language.source())))
}

/// What one text uses.
#[derive(Debug, Default)]
struct Uses {
    variables: BTreeSet<String>,
    /// Other messages (`key`) and terms (`-key`).
    references: BTreeSet<String>,
}

/// Checks catalogs against the English one, which must be among them.
pub fn check<'a>(sources: impl IntoIterator<Item = (Language, &'a str)>) -> Vec<Problem> {
    let mut problems = Vec::new();
    let catalogs: BTreeMap<_, _> = sources
        .into_iter()
        .map(|(language, source)| {
            (
                language.index(),
                (language, texts(language, source, &mut problems)),
            )
        })
        .collect();
    let Some((_, english)) = catalogs.get(&Language::En.index()) else {
        problems.push(Problem {
            language: Language::En,
            key: None,
            message: "the English catalog is missing".into(),
        });
        return problems;
    };
    for (language, texts) in catalogs.values() {
        let problem = |key: &str, message: String| Problem {
            language: *language,
            key: Some(key.to_owned()),
            message,
        };
        for (key, uses) in texts {
            for reference in &uses.references {
                if !texts.contains_key(reference) {
                    problems.push(problem(
                        key,
                        format!("refers to {reference}, which does not exist"),
                    ));
                }
            }
        }
        if *language == Language::En {
            continue;
        }
        for (key, reference) in english {
            let Some(translation) = texts.get(key) else {
                problems.push(problem(key, "missing; English is shown instead".into()));
                continue;
            };
            for lost in reference.variables.difference(&translation.variables) {
                problems.push(problem(key, format!("lost the placeholder ${lost}")));
            }
            for unknown in translation.variables.difference(&reference.variables) {
                problems.push(problem(
                    key,
                    format!("uses ${unknown}, which English does not"),
                ));
            }
        }
        for key in texts.keys().filter(|key| !english.contains_key(*key)) {
            problems.push(problem(key, "not in the English catalog".into()));
        }
    }
    problems
}

/// Every message, attribute (`key.attribute`) and term (`-key`) of a catalog
/// with what it uses. Syntax errors and duplicates become problems.
fn texts(language: Language, source: &str, problems: &mut Vec<Problem>) -> BTreeMap<String, Uses> {
    let line = |offset: usize| source[..offset.min(source.len())].lines().count().max(1);
    let resource = match parser::parse(source) {
        Ok(resource) => resource,
        Err((resource, errors)) => {
            for error in errors {
                problems.push(Problem {
                    language,
                    key: None,
                    message: format!("line {}: {}", line(error.pos.start), error.kind),
                });
            }
            resource
        }
    };
    let mut texts = BTreeMap::new();
    let mut add = |key: String, pattern: Option<&Pattern<&str>>| {
        let mut uses = Uses::default();
        if let Some(pattern) = pattern {
            collect(pattern, &mut uses);
        }
        if texts.insert(key.clone(), uses).is_some() {
            problems.push(Problem {
                language,
                key: Some(key),
                message: "defined twice".into(),
            });
        }
    };
    for entry in &resource.body {
        match entry {
            Entry::Message(message) => {
                add(message.id.name.to_owned(), message.value.as_ref());
                for attribute in &message.attributes {
                    let key = format!("{}.{}", message.id.name, attribute.id.name);
                    add(key, Some(&attribute.value));
                }
            }
            Entry::Term(term) => {
                add(format!("-{}", term.id.name), Some(&term.value));
                for attribute in &term.attributes {
                    let key = format!("-{}.{}", term.id.name, attribute.id.name);
                    add(key, Some(&attribute.value));
                }
            }
            // Parse errors are reported above.
            Entry::Comment(_)
            | Entry::GroupComment(_)
            | Entry::ResourceComment(_)
            | Entry::Junk { .. } => {}
        }
    }
    texts
}

fn collect(pattern: &Pattern<&str>, uses: &mut Uses) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            expression_uses(expression, uses);
        }
    }
}

fn expression_uses(expression: &Expression<&str>, uses: &mut Uses) {
    match expression {
        Expression::Select { selector, variants } => {
            inline_uses(selector, uses);
            for variant in variants {
                collect(&variant.value, uses);
            }
        }
        Expression::Inline(inline) => inline_uses(inline, uses),
    }
}

fn inline_uses(inline: &InlineExpression<&str>, uses: &mut Uses) {
    match inline {
        InlineExpression::VariableReference { id } => {
            uses.variables.insert(id.name.to_owned());
        }
        InlineExpression::FunctionReference { arguments, .. } => arguments_uses(arguments, uses),
        InlineExpression::MessageReference { id, attribute } => {
            uses.references.insert(match attribute {
                Some(attribute) => format!("{}.{}", id.name, attribute.name),
                None => id.name.to_owned(),
            });
        }
        InlineExpression::TermReference {
            id,
            attribute,
            arguments,
        } => {
            uses.references.insert(match attribute {
                Some(attribute) => format!("-{}.{}", id.name, attribute.name),
                None => format!("-{}", id.name),
            });
            if let Some(arguments) = arguments {
                arguments_uses(arguments, uses);
            }
        }
        InlineExpression::Placeable { expression } => expression_uses(expression, uses),
        InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => {}
    }
}

fn arguments_uses(arguments: &CallArguments<&str>, uses: &mut Uses) {
    for positional in &arguments.positional {
        inline_uses(positional, uses);
    }
    for named in &arguments.named {
        inline_uses(&named.value, uses);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENGLISH: &str = "\
greeting = Hello { $name }
count = { $n ->
    [one] one thing
   *[other] { $n } things
}
";

    fn problems(german: &str) -> Vec<String> {
        check([(Language::En, ENGLISH), (Language::De, german)])
            .into_iter()
            .map(|problem| problem.to_string())
            .collect()
    }

    #[test]
    fn the_catalogs_agree() {
        let problems = check_catalogs();
        assert!(
            problems.is_empty(),
            "{}",
            problems
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn a_complete_translation_passes() {
        let german = "\
greeting = Hallo { $name }
count = { $n ->
    [one] ein Ding
   *[other] { $n } Dinge
}
";
        assert!(problems(german).is_empty());
    }

    #[test]
    fn a_language_that_lacks_a_key_fails() {
        let found = problems("greeting = Hallo { $name }\n");
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("count") && found[0].contains("missing"));
    }

    #[test]
    fn a_lost_or_invented_placeholder_fails() {
        let found = problems("greeting = Hallo { $nmae }\ncount = { $n } Dinge\n");
        assert!(
            found
                .iter()
                .any(|p| p.contains("lost the placeholder $name"))
        );
        assert!(found.iter().any(|p| p.contains("$nmae")));
        // A placeholder used only in one variant still counts.
        assert!(!found.iter().any(|p| p.contains("count")));
    }

    #[test]
    fn extra_keys_broken_syntax_and_bad_references_fail() {
        let found = problems(
            "greeting = Hallo { $name }\ncount = { $n } Dinge\nextra = { -brand }\nbroken = {\n",
        );
        assert!(
            found
                .iter()
                .any(|p| p.contains("extra") && p.contains("English"))
        );
        assert!(found.iter().any(|p| p.contains("-brand")));
        assert!(found.iter().any(|p| p.contains("line 4")));
    }
}
