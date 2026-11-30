use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;

use crate::{HEADER, Tokens, camel, copy, rgb, snake, write};

const PACKAGE: &str = "com.schnurrpfeiferei.household";

/// Android resource names allow only `a-z`, `0-9` and `_`.
fn resource(file: &str) -> String {
    let stem = crate::file_name(file);
    let stem = stem.strip_suffix(".ttf").unwrap_or(&stem);
    snake(&stem.to_lowercase())
}

impl Tokens {
    pub fn kotlin(&self) -> String {
        let mut out = format!(
            "// {HEADER}\n\npackage {PACKAGE}.design\n\n\
             import androidx.compose.ui.graphics.Color\n\
             import androidx.compose.ui.text.TextStyle\n\
             import androidx.compose.ui.text.font.Font\n\
             import androidx.compose.ui.text.font.FontFamily\n\
             import androidx.compose.ui.text.font.FontStyle\n\
             import androidx.compose.ui.text.font.FontWeight\n\
             import androidx.compose.ui.unit.dp\n\
             import androidx.compose.ui.unit.sp\n\
             import {PACKAGE}.R\n\n"
        );
        out.push_str("data class Palette(\n    val isDark: Boolean,\n");
        for name in self.colors.keys() {
            let _ = writeln!(out, "    val {}: Color,", camel(name));
        }
        out.push_str("    val shadow: Color,\n)\n\n");
        for (constant, dark) in [("LightPalette", false), ("DarkPalette", true)] {
            let _ = writeln!(out, "val {constant} = Palette(\n    isDark = {dark},");
            for (name, color) in &self.colors {
                let value = rgb(if dark { &color.dark } else { &color.light }).unwrap_or_default();
                let _ = writeln!(out, "    {} = Color(0xff{value:06x}),", camel(name));
            }
            let layers = if dark {
                &self.shadow.dark
            } else {
                &self.shadow.light
            };
            let color = rgb(&layers.color).unwrap_or_default();
            let _ = writeln!(out, "    shadow = Color(0xff{color:06x}),\n)\n");
        }

        for (name, font) in &self.fonts {
            let _ = writeln!(out, "val {}Family = FontFamily(", camel(name));
            for face in &font.faces {
                let style = if face.italic { "Italic" } else { "Normal" };
                let _ = writeln!(
                    out,
                    "    Font(R.font.{}, FontWeight({}), FontStyle.{style}),",
                    resource(&face.file),
                    face.weight,
                );
            }
            out.push_str(")\n\n");
        }

        out.push_str("object Type {\n");
        for (name, style) in &self.text {
            let slant = if style.italic { "Italic" } else { "Normal" };
            let _ = writeln!(
                out,
                "    val {} = TextStyle(fontFamily = {}Family, fontSize = {}.sp, lineHeight = {}.sp, \
                 fontWeight = FontWeight({}), fontStyle = FontStyle.{slant})",
                camel(name),
                camel(&style.font),
                style.size,
                style.line,
                style.weight,
            );
        }
        out.push_str("}\n");

        for (object, values) in [
            ("Space", &self.space),
            ("Radius", &self.radius),
            ("Size", &self.size),
        ] {
            let _ = writeln!(out, "\nobject {object} {{");
            for (name, value) in values {
                let _ = writeln!(out, "    val {} = {value}.dp", camel(name));
            }
            out.push_str("}\n");
        }
        let [a, b, c, d] = self.pebble;
        let _ = writeln!(
            out,
            "\nobject Pebble {{\n    val topStart = {a}.dp\n    val topEnd = {b}.dp\n    \
             val bottomEnd = {c}.dp\n    val bottomStart = {d}.dp\n}}"
        );
        let _ = writeln!(
            out,
            "\nobject Motion {{\n    const val PRESS_MS = {}\n    const val SHEET_MS = {}\n}}",
            self.motion.press_ms, self.motion.sheet_ms
        );

        out.push_str("\n/** SVG path data on a 24 by 24 grid. */\nobject IconPath {\n");
        for (name, path) in &self.icons {
            let _ = writeln!(out, "    const val {} = \"{path}\"", camel(name));
        }
        out.push_str("}\n");
        out
    }

    /// Writes the Kotlin source, font resources and licence assets into the app.
    pub fn write_android(&self, root: &Path) -> Result<()> {
        let main = root.join("apps/android/app/src/main");
        write(
            &main.join("java/design/Kiesel.kt"),
            self.kotlin().as_bytes(),
        )?;
        for (from, name) in self.font_files() {
            let to = if name.ends_with(".ttf") {
                main.join("res/font")
                    .join(format!("{}.ttf", resource(&name)))
            } else {
                main.join("assets/licences").join(name)
            };
            copy(&from, &to)?;
        }
        Ok(())
    }
}
