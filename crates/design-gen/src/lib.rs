//! The design system's values live once, in `design/tokens.json`. This crate
//! turns them into code for each shell, and copies the fonts next to it.
//!
//! Nothing it writes is committed. `xtask` calls it for the web, Android and
//! iOS; the desktop app's build script calls [`Tokens::rust`].

mod android;
mod desktop;
mod ios;
mod web;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

/// One colour in both themes, as `#rrggbb`.
#[derive(Debug, Deserialize)]
pub struct Color {
    pub light: String,
    pub dark: String,
}

#[derive(Debug, Deserialize)]
pub struct Font {
    pub family: String,
    /// CSS fallbacks, for the web while the font loads.
    pub fallback: String,
    /// Path of the licence text below the fonts directory.
    pub licence: String,
    pub faces: Vec<Face>,
}

#[derive(Debug, Deserialize)]
pub struct Face {
    /// Path below the fonts directory. The file name is the PostScript name.
    pub file: String,
    pub weight: u16,
    pub italic: bool,
}

#[derive(Debug, Deserialize)]
pub struct TextStyle {
    pub font: String,
    pub size: f32,
    pub line: f32,
    pub weight: u16,
    pub italic: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Motion {
    pub press_ms: u32,
    pub sheet_ms: u32,
    pub easing: [f32; 4],
}

#[derive(Debug, Deserialize)]
pub struct ShadowLayer {
    pub y: f32,
    pub blur: f32,
    pub alpha: f32,
}

#[derive(Debug, Deserialize)]
pub struct Shadow {
    pub color: String,
    pub layers: Vec<ShadowLayer>,
}

#[derive(Debug, Deserialize)]
pub struct Shadows {
    pub light: Shadow,
    pub dark: Shadow,
}

#[derive(Debug, Deserialize)]
pub struct Tokens {
    pub colors: BTreeMap<String, Color>,
    pub fonts: BTreeMap<String, Font>,
    #[serde(rename = "type")]
    pub text: BTreeMap<String, TextStyle>,
    pub space: BTreeMap<String, f32>,
    pub radius: BTreeMap<String, f32>,
    /// Corner radii of a pebble: top left, then clockwise.
    pub pebble: [f32; 4],
    pub size: BTreeMap<String, f32>,
    pub motion: Motion,
    pub shadow: Shadows,
    /// SVG path data on a 24 by 24 grid, drawn as a stroke.
    pub icons: BTreeMap<String, String>,
    #[serde(skip)]
    fonts_dir: PathBuf,
}

/// First line of every generated file.
const HEADER: &str = "Generated from design/tokens.json. Do not edit.";

impl Tokens {
    /// Reads `design/tokens.json` below the workspace root.
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("design/tokens.json");
        let json =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let mut tokens: Self =
            serde_json::from_str(&json).with_context(|| format!("parsing {}", path.display()))?;
        tokens.fonts_dir = root.join("design/fonts");
        tokens.check()?;
        Ok(tokens)
    }

    fn check(&self) -> Result<()> {
        for (name, color) in &self.colors {
            for value in [&color.light, &color.dark] {
                ensure!(
                    rgb(value).is_some(),
                    "colour {name} must look like #rrggbb, not {value}"
                );
            }
        }
        for shadow in [&self.shadow.light, &self.shadow.dark] {
            ensure!(
                rgb(&shadow.color).is_some(),
                "shadow colour must look like #rrggbb"
            );
        }
        for (name, style) in &self.text {
            ensure!(
                self.fonts.contains_key(&style.font),
                "type style {name} names an unknown font"
            );
        }
        Ok(())
    }

    /// Every file that must reach an app: each face and each licence text,
    /// as source path and a file name that is unique across fonts.
    fn font_files(&self) -> Vec<(PathBuf, String)> {
        let mut files = Vec::new();
        for font in self.fonts.values() {
            for face in &font.faces {
                files.push((self.fonts_dir.join(&face.file), file_name(&face.file)));
            }
            files.push((
                self.fonts_dir.join(&font.licence),
                // `figtree/OFL.txt` as `figtree-OFL.txt`.
                font.licence.replace('/', "-"),
            ));
        }
        files
    }
}

fn file_name(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_owned()
}

/// `#rrggbb` as a number.
pub fn rgb(value: &str) -> Option<u32> {
    let hex = value.strip_prefix('#')?;
    (hex.len() == 6).then(|| u32::from_str_radix(hex, 16).ok())?
}

/// `ink-soft` as `ink_soft`.
fn snake(name: &str) -> String {
    name.replace('-', "_")
}

/// `ink-soft` as `inkSoft`.
fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in name.chars() {
        if c == '-' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// A complete SVG document for one icon.
fn svg(path: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" \
         fill=\"none\" stroke=\"#000000\" stroke-width=\"1.7\" stroke-linecap=\"round\" \
         stroke-linejoin=\"round\"><path d=\"{path}\"/></svg>"
    )
}

/// Writes only when the content differs, so that build tools do not rebuild.
fn write(path: &Path, content: &[u8]) -> Result<()> {
    if fs::read(path).is_ok_and(|old| old == content) {
        return Ok(());
    }
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)
            .with_context(|| format!("creating {}", directory.display()))?;
    }
    fs::write(path, content).with_context(|| format!("writing {}", path.display()))
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    let content = fs::read(from).with_context(|| format!("reading {}", from.display()))?;
    write(to, &content)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens() -> Tokens {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        Tokens::load(&root).expect("the tokens load")
    }

    fn luminance(color: u32) -> f64 {
        let channel = |shift: u32| {
            let v = f64::from((color >> shift) & 0xff) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
    }

    /// Every pairing the shells draw, with the contrast it must reach.
    #[test]
    fn colours_that_meet_are_readable_in_both_themes() {
        let tokens = tokens();
        let grounds = ["paper", "surface", "sunken"];
        let mut pairs = Vec::new();
        for ground in grounds {
            pairs.push(("ink", ground, 4.5));
            pairs.push(("ink-soft", ground, 4.5));
            pairs.push(("control", ground, 3.0));
            pairs.push(("focus", ground, 3.0));
        }
        for area in ["recipes", "cooking", "money", "home"] {
            let wash = format!("{area}-wash");
            for ground in [wash.as_str(), "surface", "paper"] {
                pairs.push((area, ground.to_owned().leak(), 4.5));
            }
            pairs.push(("ink", wash.leak(), 4.5));
        }
        pairs.push(("on-inverse", "inverse", 4.5));
        pairs.push(("danger", "surface", 4.5));
        pairs.push(("danger", "paper", 4.5));

        for (front, back, needed) in pairs {
            for dark in [false, true] {
                let value = |name: &str| {
                    let color = &tokens.colors[name];
                    luminance(rgb(if dark { &color.dark } else { &color.light }).unwrap())
                };
                let (a, b) = (value(front), value(back));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    ratio >= needed,
                    "{front} on {back} (dark: {dark}) is {ratio:.2}:1, needs {needed}:1"
                );
            }
        }
    }

    #[test]
    fn a_changed_token_changes_every_output() {
        let mut tokens = tokens();
        let outputs =
            |tokens: &Tokens| [tokens.css(), tokens.rust(), tokens.kotlin(), tokens.swift()];
        let before = outputs(&tokens);
        tokens.colors.get_mut("paper").unwrap().light = "#123456".into();
        for (old, new) in before.iter().zip(outputs(&tokens)) {
            assert_ne!(old, &new);
        }
    }
}
