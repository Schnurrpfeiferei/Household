use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;

use crate::{HEADER, Shadow, Tokens, camel, copy, rgb, write};

fn shadow(shadow: &Shadow) -> String {
    let color = rgb(&shadow.color).unwrap_or_default();
    let [_, r, g, b] = color.to_be_bytes();
    shadow
        .layers
        .iter()
        .map(|l| format!("0 {}px {}px rgb({r} {g} {b} / {})", l.y, l.blur, l.alpha))
        .collect::<Vec<_>>()
        .join(", ")
}

impl Tokens {
    /// Custom properties for both themes, the fonts and the type classes.
    pub fn css(&self) -> String {
        let mut out = format!("/* {HEADER} */\n");
        for font in self.fonts.values() {
            for face in &font.faces {
                let style = if face.italic { "italic" } else { "normal" };
                let _ = writeln!(
                    out,
                    "@font-face {{ font-family: \"{}\"; src: url(\"./fonts/{}\") format(\"truetype\"); \
                     font-weight: {}; font-style: {style}; font-display: swap; }}",
                    font.family,
                    crate::file_name(&face.file),
                    face.weight,
                );
            }
        }

        let theme = |dark: bool| {
            let mut block = format!("  color-scheme: {};\n", if dark { "dark" } else { "light" });
            for (name, color) in &self.colors {
                let value = if dark { &color.dark } else { &color.light };
                let _ = writeln!(block, "  --{name}: {value};");
            }
            let layers = if dark {
                &self.shadow.dark
            } else {
                &self.shadow.light
            };
            let _ = writeln!(block, "  --shadow: {};", shadow(layers));
            block
        };
        // Light unless chosen otherwise; the device decides while no choice is made.
        let _ = writeln!(out, ":root {{\n{}}}", theme(false));
        let _ = writeln!(
            out,
            "@media (prefers-color-scheme: dark) {{\n:root:not([data-theme=\"light\"]) {{\n{}}}\n}}",
            theme(true)
        );
        let _ = writeln!(out, ":root[data-theme=\"dark\"] {{\n{}}}", theme(true));

        out.push_str(":root {\n");
        for (name, font) in &self.fonts {
            let _ = writeln!(
                out,
                "  --font-{name}: \"{}\", {};",
                font.family, font.fallback
            );
        }
        for (name, value) in &self.space {
            let _ = writeln!(out, "  --{name}: {value}px;");
        }
        for (name, value) in &self.radius {
            let _ = writeln!(out, "  --radius-{name}: {value}px;");
        }
        let [a, b, c, d] = self.pebble;
        let _ = writeln!(out, "  --radius-pebble: {a}px {b}px {c}px {d}px;");
        for (name, value) in &self.size {
            let _ = writeln!(out, "  --size-{name}: {value}px;");
        }
        let [a, b, c, d] = self.motion.easing;
        let _ = writeln!(out, "  --ease: cubic-bezier({a}, {b}, {c}, {d});");
        let _ = writeln!(out, "  --press: {}ms;", self.motion.press_ms);
        let _ = writeln!(out, "  --sheet: {}ms;", self.motion.sheet_ms);
        out.push_str("}\n");

        for (name, style) in &self.text {
            let italic = if style.italic { "italic " } else { "" };
            // Rem, so that text follows the browser's text size setting.
            let _ = writeln!(
                out,
                ".text-{name} {{ font: {italic}{} {}rem/{} var(--font-{}); }}",
                style.weight,
                style.size / 16.0,
                style.line / style.size,
                style.font,
            );
        }
        out
    }

    /// Icons and sizes the web shell needs in code.
    pub fn typescript(&self) -> String {
        let mut out = format!("// {HEADER}\n\nexport const icons = {{\n");
        for (name, path) in &self.icons {
            let _ = writeln!(out, "  {}: \"{path}\",", camel(name));
        }
        out.push_str("} as const;\n\nexport const size = {\n");
        for (name, value) in &self.size {
            let _ = writeln!(out, "  {}: {value},", camel(name));
        }
        out.push_str("} as const;\n");
        out
    }

    /// Writes into `apps/web/src/generated`.
    pub fn write_web(&self, root: &Path) -> Result<()> {
        let out = root.join("apps/web/src/generated");
        write(&out.join("tokens.css"), self.css().as_bytes())?;
        write(&out.join("tokens.ts"), self.typescript().as_bytes())?;
        // Fonts are bundled with the styles; the licences are served as pages.
        let licences = root.join("apps/web/public/licences");
        for (from, name) in self.font_files() {
            let directory = if name.ends_with(".ttf") {
                out.join("fonts")
            } else {
                licences.clone()
            };
            copy(&from, &directory.join(name))?;
        }
        Ok(())
    }
}
