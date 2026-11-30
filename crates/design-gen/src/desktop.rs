use std::fmt::Write as _;

use crate::{HEADER, Shadow, Tokens, rgb, snake, svg};

fn shadow(shadow: &Shadow) -> String {
    let color = rgb(&shadow.color).unwrap_or_default();
    let layers: Vec<String> = shadow
        .layers
        .iter()
        .map(|l| {
            // `0xrrggbbaa`; alpha is between 0 and 1.
            let alpha = (l.alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
            format!(
                "ShadowLayer {{ y: {:?}, blur: {:?}, rgba: 0x{color:06x}{alpha:02x} }}",
                l.y, l.blur
            )
        })
        .collect();
    format!("&[{}]", layers.join(", "))
}

impl Tokens {
    /// A Rust module for the desktop app. Font paths are absolute, because
    /// the file is compiled from the build directory.
    pub fn rust(&self) -> String {
        let mut out = format!("// {HEADER}\n\n");
        out.push_str("pub struct Palette {\n");
        for name in self.colors.keys() {
            let _ = writeln!(out, "    pub {}: u32,", snake(name));
        }
        out.push_str("    pub shadow: &'static [ShadowLayer],\n}\n\n");
        out.push_str("pub struct ShadowLayer {\n    pub y: f32,\n    pub blur: f32,\n    pub rgba: u32,\n}\n\n");
        for (constant, dark) in [("LIGHT", false), ("DARK", true)] {
            let _ = writeln!(out, "pub const {constant}: Palette = Palette {{");
            for (name, color) in &self.colors {
                let value = rgb(if dark { &color.dark } else { &color.light }).unwrap_or_default();
                let _ = writeln!(out, "    {}: 0x{value:06x},", snake(name));
            }
            let layers = if dark {
                &self.shadow.dark
            } else {
                &self.shadow.light
            };
            let _ = writeln!(out, "    shadow: {},\n}};\n", shadow(layers));
        }

        out.push_str(
            "#[derive(Clone, Copy)]\npub struct TextStyle {\n    pub family: &'static str,\n    \
             pub size: f32,\n    pub line: f32,\n    pub weight: f32,\n    pub italic: bool,\n}\n\n",
        );
        for (name, style) in &self.text {
            let family = &self.fonts[&style.font].family;
            let _ = writeln!(
                out,
                "pub const {}: TextStyle = TextStyle {{ family: {family:?}, size: {:?}, line: {:?}, \
                 weight: {:?}, italic: {} }};",
                snake(name).to_uppercase(),
                style.size,
                style.line,
                f32::from(style.weight),
                style.italic,
            );
        }

        for (module, values) in [
            ("space", &self.space),
            ("radius", &self.radius),
            ("size", &self.size),
        ] {
            let _ = writeln!(out, "\npub mod {module} {{");
            for (name, value) in values {
                let _ = writeln!(
                    out,
                    "    pub const {}: f32 = {value:?};",
                    snake(name).to_uppercase()
                );
            }
            out.push_str("}\n");
        }
        let _ = writeln!(out, "\npub const PEBBLE: [f32; 4] = {:?};", self.pebble);

        out.push_str(
            "\n/// Icon names and their SVG documents.\npub const ICONS: &[(&str, &str)] = &[\n",
        );
        for (name, path) in &self.icons {
            let _ = writeln!(out, "    ({name:?}, {:?}),", svg(path));
        }
        out.push_str("];\n\npub const FONTS: &[&[u8]] = &[\n");
        for font in self.fonts.values() {
            for face in &font.faces {
                let path = self.fonts_dir.join(&face.file);
                let _ = writeln!(out, "    include_bytes!({:?}),", path.display().to_string());
            }
        }
        out.push_str("];\n\n/// The licence texts that ship with the fonts.\npub const FONT_LICENCES: &[&str] = &[\n");
        for font in self.fonts.values() {
            let path = self.fonts_dir.join(&font.licence);
            let _ = writeln!(out, "    include_str!({:?}),", path.display().to_string());
        }
        out.push_str("];\n");
        out
    }

    /// Files whose change must regenerate the desktop module.
    pub fn sources(&self) -> Vec<std::path::PathBuf> {
        self.font_files()
            .into_iter()
            .map(|(from, _)| from)
            .collect()
    }
}
