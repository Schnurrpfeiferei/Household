//! Just enough HTML: the JSON-LD blocks of a page, and its text.

/// The text of every `<script type="application/ld+json">` of a page.
pub fn json_ld_blocks(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut blocks = Vec::new();
    let mut from = 0;
    while let Some(start) = lower[from..].find("<script") {
        let tag_start = from + start;
        let Some(tag_end) = lower[tag_start..].find('>').map(|i| tag_start + i) else {
            break;
        };
        let tag = &lower[tag_start..tag_end];
        let body_start = tag_end + 1;
        let end = lower[body_start..]
            .find("</script")
            .map_or(html.len(), |i| body_start + i);
        if tag.contains("ld+json") {
            let body = html[body_start..end].trim();
            let body = body
                .strip_prefix("<![CDATA[")
                .and_then(|b| b.strip_suffix("]]>"))
                .unwrap_or(body);
            blocks.push(decode_entities(body).trim().to_owned());
        }
        from = end;
    }
    blocks
}

/// Replaces the common entities, named and numeric.
pub fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let decoded = rest.find(';').filter(|end| *end <= 10).and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => name
                    .strip_prefix('#')
                    .and_then(|n| match n.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok(),
                        None => n.parse().ok(),
                    })
                    .and_then(char::from_u32),
            };
            c.map(|c| (c, end))
        });
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The visible text of a page or a snippet: tags removed, scripts and styles
/// dropped, entities decoded, white space collapsed. Lines stay apart.
pub fn to_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() / 2);
    let mut i = 0;
    let bytes = html.as_bytes();
    while i < bytes.len() {
        if bytes[i] != b'<' {
            let next = html[i..].find('<').map_or(html.len(), |n| i + n);
            out.push_str(&html[i..next]);
            i = next;
            continue;
        }
        // A tag, a comment or a stray `<`.
        if lower[i..].starts_with("<!--") {
            i = lower[i..].find("-->").map_or(html.len(), |n| i + n + 3);
            continue;
        }
        let Some(end) = lower[i..].find('>').map(|n| i + n) else {
            out.push_str(&html[i..]);
            break;
        };
        let name: String = lower[i + 1..end]
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let closing = lower[i + 1..].starts_with('/');
        if !closing && ["script", "style", "noscript", "svg", "template"].contains(&name.as_str()) {
            let close = format!("</{name}");
            i = lower[end..].find(&close).map_or(html.len(), |n| {
                let at = end + n;
                lower[at..].find('>').map_or(html.len(), |m| at + m + 1)
            });
            continue;
        }
        if [
            "p", "br", "div", "li", "ul", "ol", "tr", "h1", "h2", "h3", "h4", "h5", "h6",
            "section", "article", "header", "footer",
        ]
        .contains(&name.as_str())
        {
            out.push('\n');
        } else {
            out.push(' ');
        }
        i = end + 1;
    }
    let decoded = decode_entities(&out);
    decoded
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text cut to at most `max` characters, at a line where possible.
pub fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let cut: String = text.chars().take(max).collect();
    match cut.rfind('\n') {
        Some(i) if i > max / 2 => cut[..i].to_owned(),
        _ => cut,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ld_is_found_in_any_case() {
        let html = r#"<html><SCRIPT TYPE="application/ld+json">{"a": "x &amp; y"}</SCRIPT>
            <script>var x = 1;</script><script type='application/ld+json'>[1]</script>"#;
        assert_eq!(json_ld_blocks(html), vec![r#"{"a": "x & y"}"#, "[1]"]);
    }

    #[test]
    fn text_drops_markup_and_scripts() {
        let html = "<h1>Soup &amp; bread</h1><script>alert(1)</script><p>Boil <b>water</b>.</p><style>p{}</style><!-- c --><ul><li>a</li><li>b&#33;</li></ul>";
        assert_eq!(to_text(html), "Soup & bread\nBoil water .\na\nb!");
    }

    #[test]
    fn text_is_clipped_at_a_line() {
        let text = "aaaa\nbbbb\ncccc";
        assert_eq!(clip(text, 12), "aaaa\nbbbb");
        assert_eq!(clip(text, 100), text);
    }

    #[test]
    fn a_broken_page_does_not_panic() {
        for html in [
            "<",
            "<script",
            "<p",
            "&",
            "&#99999999999;",
            "<!--",
            "ä<ö",
            "<script>x",
        ] {
            let _ = to_text(html);
            let _ = json_ld_blocks(html);
        }
    }
}
