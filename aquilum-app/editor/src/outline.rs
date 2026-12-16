//! Pure list/outline editing primitives shared with the editor widget.
//!
//! Parsing helpers and ordered-list renumbering live here; document/UI
//! mutation and text ranges stay in native.

use std::ops::Range;

use milly_content::markdown::indent::TAB;
use milly_content::markdown::list as grammar;

pub struct Item<'a> {
    pub indent: &'a str,
    found: grammar::Item,
}

impl Item<'_> {
    pub fn parse(line: &str) -> Option<Item<'_>> {
        let found = grammar::item(line)?;
        Some(Item { indent: &line[..found.indent.bytes], found })
    }

    pub fn content(&self) -> usize {
        self.found.content
    }

    pub fn content_column(&self) -> usize {
        self.found.content_column()
    }

    pub fn number(&self) -> Option<(Range<usize>, u64)> {
        let marker = &self.found.marker;
        self.found.number.map(|n| (marker.start..marker.end - 2, n))
    }

    pub fn next(&self) -> String {
        let task = if self.found.task.is_some() { "[ ] " } else { "" };
        match self.found.number {
            Some(n) => format!("{}{} {task}", n + 1, self.found.bullet),
            None => format!("{} {task}", self.found.bullet),
        }
    }

    pub fn hanging(&self) -> String {
        format!("{}{}", self.indent, " ".repeat(self.found.marker.len()))
    }
}

/// Number of leading characters one outdent step removes.
pub fn outdent_width(line: &str) -> usize {
    if line.starts_with('\t') {
        return 1;
    }
    line.bytes().take(TAB).take_while(|b| *b == b' ').count()
}

/// Strip an existing list marker (including pasted bot-created bullets).
pub fn unmarked(line: &str) -> &str {
    let bare = line.trim_start();
    let content = bare.strip_prefix('•').map(str::trim_start).or_else(|| grammar::item(bare).map(|item| &bare[item.content..]));
    content.unwrap_or(line).trim_end()
}

/// Reflow pasted multi-line text as continuation items of `item`.
pub fn paste_items(text: &str, item: &Item<'_>) -> Option<String> {
    let marker = format!("\n{}{}", item.indent, item.next());
    let mut lines = text.lines().map(unmarked);
    let first = lines.next()?.to_owned();
    Some(lines.map(str::trim_start).filter(|line| !line.is_empty()).fold(first, |out, line| out + &marker + line))
}

/// Compute line-wise indent/outdent edits for a selected block of lines.
pub fn indent_edits(start: usize, lines: &str, more: bool, deepest: impl Fn(usize) -> bool) -> Vec<(Range<usize>, String)> {
    let several = lines.contains('\n');
    let mut edits = Vec::new();
    let mut at = start;
    for line in lines.split('\n') {
        if !more {
            edits.push((at..at + outdent_width(line), String::new()));
        } else if !(several && line.trim().is_empty() || deepest(at)) {
            edits.push((at..at, "\t".to_owned()));
        }
        at += line.len() + 1;
    }
    edits.retain(|(range, text)| !range.is_empty() || !text.is_empty());
    edits
}

/// Result of pressing Enter inside a quoted line.
pub enum QuoteBreak {
    Remove,
    Insert(String),
}

/// Compute the quote continuation for a non-list line inside a quote.
pub fn quote_break(line: &str, marker: usize) -> QuoteBreak {
    if line.trim() == ">" {
        return QuoteBreak::Remove;
    }
    let quote = &line[..marker];
    let quote = if quote.ends_with(' ') { quote.to_owned() } else { format!("{quote} ") };
    QuoteBreak::Insert(format!("\n{quote}"))
}

/// Ordered-list renumbering state machine.
#[derive(Default)]
pub struct Numbering {
    counters: Vec<Option<u64>>,
}

impl Numbering {
    pub fn item(&mut self, level: usize, ordered: bool, line: &str, start: usize) -> Option<(Range<usize>, String)> {
        let previous = self.counters.get(level).copied().flatten();
        self.counters.resize(level, None);
        let number = ordered.then(|| Item::parse(line).and_then(|found| found.number())).flatten();
        let Some((digits, number)) = number else {
            self.counters.push(None);
            return None;
        };
        let expected = previous.map_or(if level == 0 { number } else { 1 }, |previous| previous + 1);
        self.counters.push(Some(expected));
        (number != expected).then(|| (start + digits.start..start + digits.end, expected.to_string()))
    }

    pub fn nest(&mut self, level: usize) {
        self.counters.truncate(level + 1);
    }

    pub fn clear(&mut self) {
        self.counters.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_items_expose_continuation_markers_and_numbers() {
        let ordered = Item::parse("  12) [ ] task").unwrap();
        assert_eq!(ordered.indent, "  ");
        assert_eq!(ordered.content(), 10);
        assert_eq!(ordered.content_column(), 6);
        assert_eq!(ordered.number(), Some((2..4, 12)));
        assert_eq!(ordered.next(), "13) [ ] ");
        assert_eq!(ordered.hanging(), "      ");
        let bullet = Item::parse("- item").unwrap();
        assert_eq!(bullet.next(), "- ");
        assert_eq!(bullet.hanging(), "  ");
        assert!(Item::parse("not a list").is_none());
        assert_eq!(outdent_width("\tfoo"), 1);
        assert_eq!(outdent_width("   foo"), 3);
        assert_eq!(outdent_width("    foo"), 4);
        assert_eq!(unmarked("  • pasted"), "pasted");
        assert_eq!(unmarked("12. item"), "item");
        assert_eq!(unmarked("  plain  "), "  plain");
    }

    #[test]
    fn indent_edits_indent_lines_and_skip_blank_or_deepest_ones() {
        let edits = indent_edits(10, "a\n\nb", true, |_| false);
        assert_eq!(edits, vec![(10..10, "\t".to_owned()), (13..13, "\t".to_owned())]);
        let edits = indent_edits(10, "a\nb", true, |at| at == 12);
        assert_eq!(edits, vec![(10..10, "\t".to_owned())]);
        let edits = indent_edits(10, "\t a\n  b", false, |_| false);
        assert_eq!(edits, vec![(10..11, String::new()), (14..16, String::new())]);
        assert!(indent_edits(0, "", false, |_| false).is_empty());
    }

    #[test]
    fn pasted_lines_become_continuation_items_without_duplicate_markers() {
        let item = Item::parse("  - first").unwrap();
        assert_eq!(paste_items("one\ntwo\n\n  - three", &item).unwrap(), "one\n  - two\n  - three");
        let ordered = Item::parse("3. [ ] a").unwrap();
        assert_eq!(paste_items("x\n4. y", &ordered).unwrap(), "x\n4. [ ] y");
        assert_eq!(paste_items("single", &item).unwrap(), "single");
    }

    #[test]
    fn quote_break_removes_empty_marker_and_preserves_quote_prefix() {
        assert!(matches!(quote_break(">", 1), QuoteBreak::Remove));
        assert!(matches!(quote_break("  >", 3), QuoteBreak::Remove));
        match quote_break("> text", 1) {
            QuoteBreak::Insert(text) => assert_eq!(text, "\n> "),
            QuoteBreak::Remove => panic!("expected insert"),
        }
        match quote_break("> > text", 4) {
            QuoteBreak::Insert(text) => assert_eq!(text, "\n> > "),
            QuoteBreak::Remove => panic!("expected insert"),
        }
    }

    #[test]
    fn ordered_lists_renumber_per_level_and_reset_after_clear() {
        let mut numbering = Numbering::default();
        assert_eq!(numbering.item(0, true, "1. a", 0), None);
        assert_eq!(numbering.item(0, true, "4. b", 10), Some((10..11, "2".to_owned())));
        assert_eq!(numbering.item(1, true, "1) c", 20), None);
        assert_eq!(numbering.item(1, true, "3) d", 30), Some((30..31, "2".to_owned())));
        numbering.nest(0);
        assert_eq!(numbering.item(0, true, "9. e", 40), Some((40..41, "3".to_owned())));
        numbering.clear();
        assert_eq!(numbering.item(0, true, "5. f", 50), None);
    }
}
