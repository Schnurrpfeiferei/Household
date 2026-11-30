use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;

use crate::{HEADER, Tokens, camel, copy, rgb, svg, write};

impl Tokens {
    pub fn swift(&self) -> String {
        let mut out = format!("// {HEADER}\n\nimport SwiftUI\n\nenum Kiesel {{\n");
        for (name, color) in &self.colors {
            let _ = writeln!(
                out,
                "    static let {} = Color(light: 0x{:06x}, dark: 0x{:06x})",
                camel(name),
                rgb(&color.light).unwrap_or_default(),
                rgb(&color.dark).unwrap_or_default(),
            );
        }
        let shadow = rgb(&self.shadow.light.color).unwrap_or_default();
        let _ = writeln!(
            out,
            "    static let shadow = Color(light: 0x{shadow:06x}, dark: 0x000000)"
        );

        out.push_str("\n    enum TextStyle {\n");
        for (name, style) in &self.text {
            // The face of this weight and slant. Its file name is its PostScript name.
            let font = &self.fonts[&style.font];
            let face = font
                .faces
                .iter()
                .find(|f| f.weight == style.weight && f.italic == style.italic)
                .unwrap_or(&font.faces[0]);
            let file = crate::file_name(&face.file);
            let postscript = file.strip_suffix(".ttf").unwrap_or(&file);
            // `relativeTo` makes the size follow the system's text size.
            let _ = writeln!(
                out,
                "        static let {} = Font.custom(\"{postscript}\", size: {}, relativeTo: .body)",
                camel(name),
                style.size,
            );
        }
        out.push_str("    }\n");

        for (group, values) in [
            ("Space", &self.space),
            ("Radius", &self.radius),
            ("Size", &self.size),
        ] {
            let _ = writeln!(out, "\n    enum {group} {{");
            for (name, value) in values {
                let _ = writeln!(out, "        static let {}: CGFloat = {value}", camel(name));
            }
            out.push_str("    }\n");
        }
        let [a, b, c, d] = self.pebble;
        let _ = writeln!(
            out,
            "\n    static let pebble = RectangleCornerRadii(\
             topLeading: {a}, bottomLeading: {d}, bottomTrailing: {c}, topTrailing: {b})"
        );
        let _ = writeln!(
            out,
            "    static let press = Double({}) / 1000",
            self.motion.press_ms
        );
        out.push_str("}\n");
        out
    }

    /// Writes into `apps/ios/Generated`: Swift source, an asset catalogue with
    /// the icons, and the fonts with their licences.
    pub fn write_ios(&self, root: &Path) -> Result<()> {
        let out = root.join("apps/ios/Generated");
        write(&out.join("swift/Kiesel.swift"), self.swift().as_bytes())?;
        let catalogue = out.join("Kiesel.xcassets");
        let info = "\"info\": { \"author\": \"xcode\", \"version\": 1 }";
        write(
            &catalogue.join("Contents.json"),
            format!("{{ {info} }}\n").as_bytes(),
        )?;
        for (name, path) in &self.icons {
            let set = catalogue.join(format!("icon-{name}.imageset"));
            write(&set.join("icon.svg"), svg(path).as_bytes())?;
            let contents = format!(
                "{{ \"images\": [{{ \"filename\": \"icon.svg\", \"idiom\": \"universal\" }}], {info}, \
                 \"properties\": {{ \"preserves-vector-representation\": true, \
                 \"template-rendering-intent\": \"template\" }} }}\n"
            );
            write(&set.join("Contents.json"), contents.as_bytes())?;
        }
        for (from, name) in self.font_files() {
            copy(&from, &out.join("fonts").join(name))?;
        }
        Ok(())
    }
}
