use super::indent::Indent;

pub const INDENT_LIMIT: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fence {
    pub symbol: u8,
    pub length: usize,
    info: usize,
}

impl Fence {
    pub fn open(line: &str, max_columns: usize) -> Option<Fence> {
        let indent = Indent::of(line);
        if indent.columns > max_columns {
            return None;
        }
        let rest = &line[indent.bytes..];
        let symbol = *rest.as_bytes().first().filter(|b| matches!(b, b'`' | b'~'))?;
        let length = rest.bytes().take_while(|b| *b == symbol).count();
        if length < 3 || symbol == b'`' && rest[length..].contains('`') {
            return None;
        }
        Some(Fence { symbol, length, info: indent.bytes + length })
    }

    pub fn info<'a>(&self, line: &'a str) -> &'a str {
        line[self.info..].trim()
    }

    pub fn step(open: Option<Fence>, line: &str, max_columns: usize) -> Option<Fence> {
        match open {
            Some(fence) if fence.closes(line) => None,
            Some(fence) => Some(fence),
            None => Fence::open(line, max_columns),
        }
    }

    pub fn closes(&self, line: &str) -> bool {
        let rest = line.trim_start_matches([' ', '\t']);
        let run = rest.bytes().take_while(|b| *b == self.symbol).count();
        run >= self.length && rest[run..].trim().is_empty()
    }
}

/// Lowercase language token from a fence info string.
pub fn info_language(info: &str) -> String {
    info.split_whitespace().next().unwrap_or_default().to_ascii_lowercase()
}

/// Language token from a fence opening line, ignoring indent, marker and attributes.
pub fn language(line: &str) -> String {
    info_language(line.trim_start().trim_start_matches(['`', '~']))
}

/// Body lines between the opening and optional closing fence lines.
pub fn body(lines: &[&str], closed: bool) -> String {
    let end = lines.len().saturating_sub(usize::from(closed));
    if end <= 1 {
        return String::new();
    }
    lines[1..end].join("\n")
}

pub fn outside(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut inside: Option<Fence> = None;
    text.lines().enumerate().filter(move |(_, line)| {
        let was = inside.is_some();
        inside = Fence::step(inside, line, usize::MAX);
        !was && inside.is_none()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_hides_its_lines_until_the_same_marker_closes_it() {
        let text = "до\n````md\n```\nвнутри\n````\nпосле\n~~~\nтильды\n~~~";
        assert_eq!(outside(text).collect::<Vec<_>>(), vec![(0, "до"), (5, "после")]);
    }

    #[test]
    fn the_opening_line_decides_the_info_string_and_the_limit() {
        let fence = Fence::open("   ```rust title=x", INDENT_LIMIT).unwrap();
        assert_eq!((fence.symbol, fence.length, fence.info("   ```rust title=x")), (b'`', 3, "rust title=x"));
        assert!(Fence::open("    ```", INDENT_LIMIT).is_none());
        assert!(Fence::open("\t```", INDENT_LIMIT).is_none());
        assert!(Fence::open("\t```", usize::MAX).is_some());
        assert!(Fence::open("```a`b", INDENT_LIMIT).is_none());
        assert!(Fence::open("~~~a`b", INDENT_LIMIT).is_some());
        assert!(Fence::open("``", INDENT_LIMIT).is_none());
    }

    #[test]
    fn fence_language_ignores_markers_attributes_and_case() {
        assert_eq!(language("```hello title"), "hello");
        assert_eq!(language("  ~~~Rust title"), "rust");
        assert_eq!(language("```"), "");
        assert_eq!(info_language("  SQL  extra "), "sql");
    }

    #[test]
    fn code_body_drops_opening_and_closing_fence_lines() {
        assert_eq!(body(&["```rust", "fn main() {}", "```"], true), "fn main() {}");
        assert_eq!(body(&["```rust", "let x = 1;"], false), "let x = 1;");
        assert_eq!(body(&["```rust", "```"], true), "");
        assert_eq!(body(&["```rust"], false), "");
    }

    #[test]
    fn only_a_bare_run_of_the_same_symbol_closes() {
        let fence = Fence::open("````", INDENT_LIMIT).unwrap();
        assert!(fence.closes("````"));
        assert!(fence.closes("  ``````  "));
        assert!(!fence.closes("```"));
        assert!(!fence.closes("````js"));
        assert!(!fence.closes("~~~~"));
    }
}
