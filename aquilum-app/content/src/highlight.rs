//! Colored highlight syntax shared by the editor and exporters.
//!
//! A highlight is `==text==` (default) or carries a color marker right after
//! the opening `==`:
//!
//! - Obsidian-style emoji prefixes: `==🔴text==`, `==🟠text==`, ...
//! - Brace aliases: `=={red}text==`, `=={red}текст==`, `=={#rrggbb}text==`.
//!
//! The marker is metadata, never visible text: the editor hides it outside the
//! active highlight and reveals it together with the `==` delimiters when the
//! caret enters the span.

use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HighlightColor {
    #[default]
    Default,
    Red,
    Orange,
    Yellow,
    Blue,
    Green,
    Purple,
    Custom([u8; 3]),
}

impl HighlightColor {
    pub const NAMED: [HighlightColor; 6] = [
        HighlightColor::Red,
        HighlightColor::Orange,
        HighlightColor::Yellow,
        HighlightColor::Blue,
        HighlightColor::Green,
        HighlightColor::Purple,
    ];

    /// Stable identifier used by exporters and UI metadata.
    pub fn key(self) -> &'static str {
        match self {
            HighlightColor::Default => "default",
            HighlightColor::Red => "red",
            HighlightColor::Orange => "orange",
            HighlightColor::Yellow => "yellow",
            HighlightColor::Blue => "blue",
            HighlightColor::Green => "green",
            HighlightColor::Purple => "purple",
            HighlightColor::Custom(_) => "custom",
        }
    }

    pub fn emoji(self) -> Option<&'static str> {
        match self {
            HighlightColor::Red => Some("🔴"),
            HighlightColor::Orange => Some("🟠"),
            HighlightColor::Yellow => Some("🟡"),
            HighlightColor::Blue => Some("🔵"),
            HighlightColor::Green => Some("🟢"),
            HighlightColor::Purple => Some("🟣"),
            HighlightColor::Default | HighlightColor::Custom(_) => None,
        }
    }

    /// Canonical English brace alias.
    pub fn alias(self) -> Option<&'static str> {
        match self {
            HighlightColor::Default => Some("default"),
            HighlightColor::Red => Some("red"),
            HighlightColor::Orange => Some("orange"),
            HighlightColor::Yellow => Some("yellow"),
            HighlightColor::Blue => Some("blue"),
            HighlightColor::Green => Some("green"),
            HighlightColor::Purple => Some("purple"),
            HighlightColor::Custom(_) => None,
        }
    }

    /// Brace aliases accepted by the parser, for completion matching.
    pub fn aliases(self) -> &'static [&'static str] {
        match self {
            HighlightColor::Default => &["default", "по умолчанию"],
            HighlightColor::Red => &["red", "красный"],
            HighlightColor::Orange => &["orange", "оранжевый"],
            HighlightColor::Yellow => &["yellow", "желтый", "жёлтый"],
            HighlightColor::Blue => &["blue", "синий"],
            HighlightColor::Green => &["green", "зеленый", "зелёный"],
            HighlightColor::Purple => &["purple", "фиолетовый"],
            HighlightColor::Custom(_) => &[],
        }
    }

    /// The marker inserted by the interactive menu.
    pub fn marker(self, braces: bool) -> Option<String> {
        if let HighlightColor::Custom([r, g, b]) = self {
            return Some(format!("{{#{r:02x}{g:02x}{b:02x}}}"));
        }
        if braces {
            self.alias().map(|alias| format!("{{{alias}}}"))
        } else {
            self.emoji().map(str::to_owned)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marker {
    pub color: HighlightColor,
    pub len: usize,
}

/// Parse a color marker at the very start of a highlight's inner text.
///
/// Returns `None` for plain text and for unknown or unclosed markers; callers
/// then keep the default `==...==` highlight with the marker text visible.
pub fn marker(inner: &str) -> Option<Marker> {
    for (emoji, color) in [
        ("🔴", HighlightColor::Red),
        ("🟠", HighlightColor::Orange),
        ("🟡", HighlightColor::Yellow),
        ("🔵", HighlightColor::Blue),
        ("🟢", HighlightColor::Green),
        ("🟣", HighlightColor::Purple),
    ] {
        if inner.starts_with(emoji) {
            return Some(Marker {
                color,
                len: emoji.len(),
            });
        }
    }
    let rest = inner.strip_prefix('{')?;
    let close = rest.find('}')?;
    let color = alias(&rest[..close])?;
    Some(Marker {
        color,
        len: 1 + close + 1,
    })
}

/// Parse an explicit `#rrggbb` custom highlight color. Named aliases and
/// malformed values return `None`; the result is shared by the parser and the
/// editor's brace completion.
pub fn custom_hex(raw: &str) -> Option<HighlightColor> {
    let digits = raw.trim().strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(HighlightColor::Custom([byte(0)?, byte(2)?, byte(4)?]))
}

fn alias(raw: &str) -> Option<HighlightColor> {
    let name = raw.trim().to_lowercase();
    Some(match name.as_str() {
        "default" | "по умолчанию" => HighlightColor::Default,
        "red" | "красный" => HighlightColor::Red,
        "orange" | "оранжевый" => HighlightColor::Orange,
        "yellow" | "желтый" | "жёлтый" => HighlightColor::Yellow,
        "blue" | "синий" => HighlightColor::Blue,
        "green" | "зеленый" | "зелёный" => HighlightColor::Green,
        "purple" | "фиолетовый" => HighlightColor::Purple,
        hex => custom_hex(hex)?,
    })
}

/// Highlight colors offered by the live-preview color picker, in display order.
pub const CHOICES: [HighlightColor; 7] = [
    HighlightColor::Default,
    HighlightColor::Red,
    HighlightColor::Orange,
    HighlightColor::Yellow,
    HighlightColor::Blue,
    HighlightColor::Green,
    HighlightColor::Purple,
];

/// Filter picker choices by alias or localized label prefix.
pub fn matching(query: &str, label: impl Fn(HighlightColor) -> String) -> Vec<HighlightColor> {
    let query = query.trim().to_lowercase();
    CHOICES
        .into_iter()
        .filter(|color| {
            if query.is_empty() {
                return true;
            }
            color.aliases().iter().any(|alias| alias.to_lowercase().starts_with(&query)) || label(*color).to_lowercase().starts_with(&query)
        })
        .collect()
}

/// One highlight found in a single line of Markdown source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    /// Full source range including `==` and the color marker.
    pub whole: Range<usize>,
    /// Visible text range (without `==` or the color marker).
    pub text: Range<usize>,
    pub color: HighlightColor,
}

/// Find highlights in one line, skipping inline code, math and links.
///
/// This scanner is intentionally small and shared by exporters, which work on
/// raw Markdown strings instead of the editor's event parser. It follows the
/// same syntax and protection rules as the editor: `==` must flank
/// non-whitespace on both sides, and code spans, `$...$` math, Markdown links
/// and wiki links are left untouched.
pub fn spans(line: &str) -> Vec<Span> {
    let protected = protected_ranges(line);
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(open) = line[from..].find("==").map(|at| from + at) {
        let after = open + 2;
        let opens = double(line, open)
            && line[after..]
                .chars()
                .next()
                .is_some_and(|c| !c.is_whitespace());
        let close = opens.then(|| find_close(line, after, &protected));
        let Some(Some(close)) = close else {
            from = after;
            continue;
        };
        let inner = after..close;
        let (color, marker_len) = match marker(&line[inner.clone()]) {
            Some(marker) if marker.len < inner.len() => (marker.color, marker.len),
            _ => (HighlightColor::Default, 0),
        };
        found.push(Span {
            whole: open..close + 2,
            text: inner.start + marker_len..inner.end,
            color,
        });
        from = close + 2;
    }
    found
}

fn double(text: &str, at: usize) -> bool {
    !text[..at].ends_with('=') && !text[at + 2..].starts_with('=')
}

fn find_close(line: &str, after: usize, protected: &[Range<usize>]) -> Option<usize> {
    let mut search = after;
    while let Some(at) = line[search..].find("==").map(|at| search + at) {
        if double(line, at)
            && line[..at]
                .chars()
                .next_back()
                .is_some_and(|c| !c.is_whitespace())
            && !protected
                .iter()
                .any(|range| range.start < at + 2 && at < range.end)
        {
            return Some(at);
        }
        search = at + 2;
    }
    None
}

fn protected_ranges(line: &str) -> Vec<Range<usize>> {
    let bytes = line.as_bytes();
    let mut ranges = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &line[at..];
        let byte = bytes[at];
        if byte == b'`' || byte == b'$' {
            let run = rest.bytes().take_while(|b| *b == byte).count();
            let delimiter = &line[at..at + run];
            if let Some(close) = line[at + run..]
                .find(delimiter)
                .map(|offset| at + run + offset + run)
            {
                ranges.push(at..close);
                at = close;
            } else {
                at += run;
            }
            continue;
        }
        if byte == b'[' || (byte == b'!' && bytes.get(at + 1) == Some(&b'[')) {
            let open = if byte == b'!' { at + 1 } else { at };
            if let Some(close) = link_end(line, open) {
                ranges.push(at..close);
                at = close;
                continue;
            }
        }
        at += rest.chars().next().map_or(1, char::len_utf8);
    }
    ranges
}

fn link_end(line: &str, open: usize) -> Option<usize> {
    let rest = line.get(open + 1..)?;
    if let Some(close) = rest.find("]]") {
        return Some(open + 1 + close + 2);
    }
    let close_label = rest.find(']')? + open + 1;
    let after = line.get(close_label + 1..)?;
    let after = after.strip_prefix('(')?;
    let close = after.find(')')?;
    Some(close_label + 1 + 1 + close + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors(line: &str) -> Vec<(HighlightColor, &str)> {
        spans(line)
            .into_iter()
            .map(|span| (span.color, &line[span.text]))
            .collect()
    }

    #[test]
    fn emoji_and_brace_markers_are_recognized() {
        for (marker_text, color) in [
            ("🔴", HighlightColor::Red),
            ("🟠", HighlightColor::Orange),
            ("🟡", HighlightColor::Yellow),
            ("🔵", HighlightColor::Blue),
            ("🟢", HighlightColor::Green),
            ("🟣", HighlightColor::Purple),
        ] {
            assert_eq!(colors(&format!("=={marker_text}text==")), [(color, "text")]);
        }
        assert_eq!(
            colors("=={default}text=="),
            [(HighlightColor::Default, "text")]
        );
        assert_eq!(colors("=={red}text=="), [(HighlightColor::Red, "text")]);
        assert_eq!(
            colors("=={orange}text=="),
            [(HighlightColor::Orange, "text")]
        );
        assert_eq!(
            colors("=={yellow}text=="),
            [(HighlightColor::Yellow, "text")]
        );
        assert_eq!(colors("=={blue}text=="), [(HighlightColor::Blue, "text")]);
        assert_eq!(colors("=={green}text=="), [(HighlightColor::Green, "text")]);
        assert_eq!(
            colors("=={purple}text=="),
            [(HighlightColor::Purple, "text")]
        );
        assert_eq!(
            colors("=={красный}текст=="),
            [(HighlightColor::Red, "текст")]
        );
        assert_eq!(
            colors("=={жёлтый}текст=="),
            [(HighlightColor::Yellow, "текст")]
        );
        assert_eq!(
            colors("=={зелёный}текст=="),
            [(HighlightColor::Green, "текст")]
        );
        assert_eq!(
            colors("=={#12AB34}text=="),
            [(HighlightColor::Custom([0x12, 0xab, 0x34]), "text")]
        );
    }

    #[test]
    fn ordinary_text_unknown_and_unclosed_markers_fall_back_to_default() {
        assert_eq!(colors("==plain=="), [(HighlightColor::Default, "plain")]);
        assert_eq!(
            colors("=={unknown}text=="),
            [(HighlightColor::Default, "{unknown}text")]
        );
        assert_eq!(colors("=={red}== "), [(HighlightColor::Default, "{red}")]);
        assert_eq!(
            colors("=={red text=="),
            [(HighlightColor::Default, "{red text")]
        );
        assert_eq!(colors("=={red text"), []);
        assert_eq!(colors("a == b == c"), []);
        assert_eq!(colors("===x==="), []);
    }

    #[test]
    fn protected_inline_regions_do_not_get_highlights() {
        assert_eq!(colors("`==🔴code==` text"), []);
        assert_eq!(colors("$==🔴math==$ text"), []);
        assert_eq!(colors("[==🔴label==](https://example.com)"), []);
        assert_eq!(colors("[[==🔴wiki==]]"), []);
        assert_eq!(
            colors("`code` ==🔴ok== and `==🔴still code==`"),
            [(HighlightColor::Red, "ok")]
        );
    }

    #[test]
    fn markers_round_trip_through_menu_text() {
        assert_eq!(HighlightColor::Red.marker(false).as_deref(), Some("🔴"));
        assert_eq!(HighlightColor::Red.marker(true).as_deref(), Some("{red}"));
        assert_eq!(
            HighlightColor::Default.marker(true).as_deref(),
            Some("{default}")
        );
        assert_eq!(HighlightColor::Default.marker(false), None);
        assert_eq!(
            HighlightColor::Custom([0x12, 0xab, 0x34]).marker(false).as_deref(),
            Some("{#12ab34}")
        );
        assert_eq!(
            HighlightColor::Custom([0x12, 0xab, 0x34]).marker(true).as_deref(),
            Some("{#12ab34}")
        );
    }
}

#[cfg(test)]
mod matching_tests {
    use super::*;

    fn label(color: HighlightColor) -> String {
        color.key().to_owned()
    }

    #[test]
    fn picker_choices_filter_by_alias_or_label_prefix() {
        assert_eq!(matching("", label), CHOICES);
        assert_eq!(matching("  RED ", label), vec![HighlightColor::Red]);
        let aliases = matching("\u{043a}\u{0440}", label);
        assert_eq!(aliases, vec![HighlightColor::Red]);
        assert_eq!(matching("y", label), vec![HighlightColor::Yellow]);
        assert!(matching("missing", label).is_empty());
    }
}
