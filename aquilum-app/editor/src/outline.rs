//! Pure list/outline editing primitives shared with the editor widget.
//!
//! Parsing helpers and ordered-list renumbering live here; document/UI
//! mutation and text ranges stay in native.

use std::ops::Range;

use milly_content::markdown::indent::TAB;
use milly_content::markdown::list as grammar;
use milly_content::markdown::quote;

pub struct Item<'a> {
    pub indent: &'a str,
    offset: usize,
    found: grammar::Item,
}

impl Item<'_> {
    pub fn parse(line: &str) -> Option<Item<'_>> {
        let (offset, _) = quote::markers(line, usize::MAX);
        let found = grammar::item(&line[offset..])?;
        Some(Item { indent: &line[..offset + found.indent.bytes], offset, found })
    }

    pub fn content(&self) -> usize {
        self.offset + self.found.content
    }

    pub fn content_column(&self) -> usize {
        self.found.content_column()
    }

    fn quote_prefix(&self) -> &str {
        &self.indent[..self.offset]
    }

    pub fn number(&self) -> Option<(Range<usize>, u64)> {
        let marker = &self.found.marker;
        self.found.number.map(|n| (self.offset + marker.start..self.offset + marker.end - 2, n))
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

fn unmarked_after<'a>(line: &'a str, quote: &str) -> &'a str {
    let line = if quote.is_empty() { line } else { line.strip_prefix(quote).unwrap_or(line) };
    unmarked(line)
}

/// Reflow pasted multi-line text as continuation items of `item`.
pub fn paste_items(text: &str, item: &Item<'_>) -> Option<String> {
    let marker = format!("\n{}{}", item.indent, item.next());
    let quote = item.quote_prefix();
    let mut lines = text.lines().map(|line| unmarked_after(line, quote));
    let first = lines.next()?.to_owned();
    Some(lines.map(str::trim_start).filter(|line| !line.is_empty()).fold(first, |out, line| out + &marker + line))
}

/// Compute line-wise indent/outdent edits for a selected block of lines.
pub fn indent_edits(start: usize, lines: &str, more: bool, deepest: impl Fn(usize) -> bool) -> Vec<(Range<usize>, String)> {
    let several = lines.contains('\n');
    let mut edits = Vec::new();
    let mut at = start;
    for line in lines.split('\n') {
        let (marker, _) = quote::markers(line, usize::MAX);
        let content = &line[marker..];
        if !more {
            edits.push((at + marker..at + marker + outdent_width(content), String::new()));
        } else if !(several && line.trim().is_empty() || deepest(at)) {
            edits.push((at + marker..at + marker, "\t".to_owned()));
        }
        at += line.len() + 1;
    }
    edits.retain(|(range, text)| !range.is_empty() || !text.is_empty());
    edits
}

/// Action produced by pressing Enter inside a document line.
#[derive(Debug, PartialEq, Eq)]
pub enum Newline {
    None,
    Insert(String),
    Replace(String),
    Outdent,
}

/// Compute the line-local newline action without touching the document.
pub fn newline(line: &str, local: usize, hard: bool, code_lead: Option<usize>, item: Option<&Item<'_>>, continued: Option<&Item<'_>>, quote_marker: Option<usize>) -> Newline {
    if let Some(lead) = code_lead {
        return if lead == 0 || local < lead { Newline::None } else { Newline::Insert(format!("\n{}", &line[..lead])) };
    }
    if item.is_some_and(|item| local < item.content()) {
        return Newline::None;
    }
    if hard {
        let Some(open) = item.or(continued) else { return Newline::None };
        return Newline::Insert(format!("\n{}", open.hanging()));
    }
    if let Some(item) = item {
        if line[item.content()..].trim().is_empty() {
            return if item.indent.len() > item.offset {
                Newline::Outdent
            } else {
                Newline::Replace(item.quote_prefix().to_owned())
            };
        }
        return Newline::Insert(format!("\n{}{}", item.indent, item.next()));
    }
    if let Some(open) = continued {
        return Newline::Insert(format!("\n{}{}", open.indent, open.next()));
    }
    let Some(marker) = quote_marker else { return Newline::None };
    match quote_break(line, marker) {
        QuoteBreak::Remove => Newline::Replace("\n".to_owned()),
        QuoteBreak::Insert(text) => Newline::Insert(text),
    }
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
    fn newline_actions_cover_code_lists_continuations_and_quotes() {
        assert_eq!(newline("    code", 6, false, Some(4), None, None, None), Newline::Insert("\n    ".into()));
        assert_eq!(newline("    code", 2, false, Some(4), None, None, None), Newline::None);
        let item = Item::parse("  - a").unwrap();
        assert_eq!(newline("  - a", 4, false, None, Some(&item), None, None), Newline::Insert("\n  - ".into()));
        let empty = Item::parse("  - ").unwrap();
        assert_eq!(newline("  - ", 4, false, None, Some(&empty), None, None), Newline::Outdent);
        let top = Item::parse("- ").unwrap();
        assert_eq!(newline("- ", 2, false, None, Some(&top), None, None), Newline::Replace(String::new()));
        assert_eq!(newline("  - a", 2, true, None, Some(&item), None, None), Newline::None);
        assert_eq!(newline("  - a", 4, true, None, Some(&item), None, None), Newline::Insert("\n    ".into()));
        let cont = Item::parse("1. [ ] a").unwrap();
        assert_eq!(newline("  text", 6, false, None, None, Some(&cont), None), Newline::Insert("\n2. [ ] ".into()));
        assert_eq!(newline("> a", 3, false, None, None, None, Some(2)), Newline::Insert("\n> ".into()));
        assert_eq!(newline(">", 1, false, None, None, None, Some(1)), Newline::Replace("\n".into()));
        assert_eq!(newline("plain", 2, false, None, None, None, None), Newline::None);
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
        let quoted = Item::parse("> - first").unwrap();
        assert_eq!(paste_items("> - one\n> - two", &quoted).unwrap(), "one\n> - two");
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
