//! `cargo xtask i18n`: the catalogs agree, the shells use only keys that
//! exist, every key is used, and no UI file carries text of its own.
//!
//! The last check reads source text, so it finds what looks like prose: a
//! string literal with a capitalised word or two words in a row, and text or
//! labels in the web page. It cannot see text built at run time. A line that
//! must keep a literal (because no texts exist yet, say) is preceded by a
//! comment containing `i18n-exempt` and the reason.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use i18n::Language;
use regex::Regex;

use crate::tools::root;

/// Every file that may look texts up, and so may use keys.
const SOURCES: [&str; 8] = [
    "crates/core/src",
    "crates/i18n/src",
    "apps/desktop/src",
    "apps/web/src",
    "apps/web/index.html",
    "apps/android/app/src/main/kotlin",
    "apps/ios/Household",
    "xtask/src",
];

/// Files that draw the UI, where any visible literal is a mistake.
const UI_FILES: [&str; 23] = [
    "apps/desktop/src/view.rs",
    "apps/desktop/src/profile.rs",
    "apps/desktop/src/mascot.rs",
    "apps/desktop/src/gallery.rs",
    "apps/desktop/src/ui.rs",
    "apps/web/index.html",
    "apps/web/src/main.ts",
    "apps/web/src/shell.ts",
    "apps/web/src/profile.ts",
    "apps/web/src/wizard.ts",
    "apps/web/src/mascot.ts",
    "apps/web/src/admin/index.ts",
    "apps/web/src/admin/registration.ts",
    "apps/android/app/src/main/kotlin/com/schnurrpfeiferei/household/HouseholdScreen.kt",
    "apps/android/app/src/main/kotlin/com/schnurrpfeiferei/household/Gallery.kt",
    "apps/android/app/src/main/kotlin/com/schnurrpfeiferei/household/Components.kt",
    "apps/android/app/src/main/kotlin/com/schnurrpfeiferei/household/Profile.kt",
    "apps/android/app/src/main/kotlin/com/schnurrpfeiferei/household/Mascot.kt",
    "apps/ios/Household/Views.swift",
    "apps/ios/Household/Gallery.swift",
    "apps/ios/Household/Components.swift",
    "apps/ios/Household/Profile.swift",
    "apps/ios/Household/Mascot.swift",
];

const EXTENSIONS: [&str; 5] = ["rs", "ts", "html", "kt", "swift"];

/// The key that `cargo xtask ios` puts into each `InfoPlist.strings`.
const LOCAL_NETWORK_KEY: &str = "ios-local-network-usage";

fn files(path: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    if path.is_dir() {
        for entry in fs::read_dir(path).with_context(|| format!("reading {}", path.display()))? {
            files(&entry?.path(), found)?;
        }
    } else if path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e))
    {
        found.push(path.to_owned());
    }
    Ok(())
}

/// The file's text, without Rust test modules, whose keys are made up.
fn source(path: &Path) -> Result<String> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(match text.find("#[cfg(test)]") {
        Some(tests) if path.extension().is_some_and(|e| e == "rs") => text[..tests].to_owned(),
        _ => text,
    })
}

fn english_keys() -> BTreeSet<String> {
    let english = Language::En.source();
    let key = Regex::new(r"(?m)^([a-z][a-z0-9-]*) =").expect("a valid pattern");
    key.captures_iter(english)
        .map(|c| c[1].to_owned())
        .collect()
}

pub fn check() -> Result<()> {
    let mut problems: Vec<String> = i18n::check_catalogs()
        .into_iter()
        .map(|problem| problem.to_string())
        .collect();

    let root = root();
    let keys = english_keys();
    // Explicit lookups, whose key must exist.
    let lookup = Regex::new(
        r#"(?:\bt\(|\.get\(|\.format\(|\btext\()\s*(?:key:\s*)?"([a-z][a-z0-9-]*)"|data-i18n(?:-label)?="([^"]*)"|dataset\.i18n\s*=\s*"([^"]*)""#,
    )
    .expect("a valid pattern");
    let literal = Regex::new(r#""([a-z][a-z0-9-]*)""#).expect("a valid pattern");

    let mut sources = Vec::new();
    for path in SOURCES {
        files(&root.join(path), &mut sources)?;
    }
    let mut used = BTreeSet::new();
    for path in &sources {
        let text = source(path)?;
        let name = path.strip_prefix(&root).unwrap_or(path).display();
        for (number, line) in text.lines().enumerate() {
            for found in lookup.captures_iter(line) {
                let key = found
                    .iter()
                    .skip(1)
                    .flatten()
                    .next()
                    .map_or("", |m| m.as_str());
                if !keys.contains(key) {
                    problems.push(format!(
                        "{name}:{}: the key {key} is not in locales/en.ftl",
                        number + 1
                    ));
                }
            }
        }
        // Keys also sit in tables, such as the areas and their names.
        used.extend(literal.captures_iter(&text).map(|c| c[1].to_owned()));
    }
    for key in keys.iter().filter(|key| !used.contains(*key)) {
        problems.push(format!(
            "locales/en.ftl: {key} is used by no app; remove it from every catalog"
        ));
    }

    for path in UI_FILES {
        let path = root.join(path);
        let text = source(&path)?;
        let name = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .display()
            .to_string();
        problems.extend(hard_coded(&name, &text));
    }

    if problems.is_empty() {
        eprintln!(
            "translations hold: {} keys in {} languages",
            keys.len(),
            Language::ALL.len()
        );
        return Ok(());
    }
    for problem in &problems {
        eprintln!("{problem}");
    }
    bail!(
        "{} translation problems; see docs/TRANSLATIONS.md",
        problems.len()
    )
}

/// Visible text written into a UI file instead of taken from the catalogs.
fn hard_coded(name: &str, text: &str) -> Vec<String> {
    let html = name.ends_with(".html");
    let prose = Regex::new(r"\b\p{Lu}\p{Ll}|\p{L}{2,} \p{L}{2,}").expect("a valid pattern");
    let quoted = Regex::new(r#""((?:[^"\\]|\\.)*)"|`([^`]*)`"#).expect("a valid pattern");
    let markup_text = Regex::new(r">([^<]*)<").expect("a valid pattern");
    let attribute =
        Regex::new(r#"\b(?:aria-label|aria-valuetext|title|placeholder|alt)="([^"]*)""#)
            .expect("a valid pattern");
    // Not shown to people: logs, errors for developers, and asset names.
    let ignored = Regex::new(
        r"tracing::|console\.|throw new Error|context\(|expect\(|bail!|#\[|^\s*(//|/\*|\*|#|<!--)",
    )
    .expect("a valid pattern");

    let mut problems = Vec::new();
    let mut exempt = false;
    for (number, line) in text.lines().enumerate() {
        let was_exempt = std::mem::replace(&mut exempt, line.contains("i18n-exempt"));
        if was_exempt || ignored.is_match(line) {
            continue;
        }
        let mut found: Vec<&str> = Vec::new();
        if html {
            found.extend(
                markup_text
                    .captures_iter(line)
                    .chain(attribute.captures_iter(line))
                    .filter_map(|c| c.get(1))
                    .map(|m| m.as_str())
                    .filter(|t| t.chars().any(char::is_alphabetic)),
            );
        } else {
            found.extend(
                quoted
                    .captures_iter(line)
                    .filter_map(|c| c.get(1).or_else(|| c.get(2)))
                    .map(|m| m.as_str())
                    .filter(|t| prose.is_match(t)),
            );
        }
        for text in found {
            problems.push(format!(
                "{name}:{}: \"{}\" looks like visible text; put it in locales/*.ftl",
                number + 1,
                text.trim()
            ));
        }
    }
    problems
}

/// Writes `InfoPlist.strings` for each language, so that iOS shows its
/// permission prompt in the language of the device.
pub fn write_ios_strings(root: &Path) -> Result<()> {
    for language in Language::ALL {
        let text = i18n::Texts::new(language).get(LOCAL_NETWORK_KEY);
        let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
        let directory = root
            .join("apps/ios/Generated/Localizations")
            .join(format!("{}.lproj", language.code()));
        fs::create_dir_all(&directory)
            .with_context(|| format!("creating {}", directory.display()))?;
        let file = directory.join("InfoPlist.strings");
        fs::write(
            &file,
            format!("\"NSLocalNetworkUsageDescription\" = \"{escaped}\";\n"),
        )
        .with_context(|| format!("writing {}", file.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(name: &str, text: &str) -> usize {
        hard_coded(name, text).len()
    }

    #[test]
    fn prose_in_a_ui_file_is_found() {
        assert_eq!(found("a.kt", r#"KText("Water the plants", Type.item)"#), 1);
        assert_eq!(found("a.swift", r#"Button("Done") {}"#), 1);
        assert_eq!(found("a.html", r#"<p class="x">Today</p>"#), 1);
        assert_eq!(found("a.html", r#"<button aria-label="Add"></button>"#), 1);
    }

    #[test]
    fn keys_ids_and_exempt_lines_pass() {
        assert_eq!(found("a.kt", r#"KText(t("area-today"), Type.item)"#), 0);
        assert_eq!(
            found(
                "a.rs",
                r#"ui::button(palette, "sign-in", label, Kind::Solid)"#
            ),
            0
        );
        assert_eq!(found("a.html", r#"<p data-i18n="area-today"></p>"#), 0);
        assert_eq!(
            found(
                "a.ts",
                "// i18n-exempt: no texts yet\nshow(\"Could not start\");"
            ),
            0
        );
        assert_eq!(
            found("a.rs", r#"tracing::warn!("could not save the language");"#),
            0
        );
    }
}
