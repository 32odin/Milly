use std::ops::Range;

use milly_content::highlight::HighlightColor;

use super::inline::{Kind, Span, inline};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
    Strike,
    Code,
}

impl Mark {
    pub fn marker(self) -> &'static str {
        match self {
            Mark::Bold => "**",
            Mark::Italic => "*",
            Mark::Strike => "~~",
            Mark::Code => "`",
        }
    }

    fn kind(self) -> Kind {
        match self {
            Mark::Bold => Kind::Strong,
            Mark::Italic => Kind::Emphasis,
            Mark::Strike => Kind::Strike,
            Mark::Code => Kind::Code,
        }
    }
}

fn select<'a>(spans: &'a [Span], kind: Kind, selection: &Range<usize>) -> Option<&'a Span> {
    fn around(span: &Span, selection: &Range<usize>) -> bool {
        if selection.is_empty() {
            span.whole.start < selection.start && selection.start < span.whole.end
        } else {
            span.whole.start <= selection.start && selection.end <= span.whole.end
        }
    }
    fn covered(span: &Span, selection: &Range<usize>) -> bool {
        !selection.is_empty() && selection.start <= span.whole.start && span.whole.end <= selection.end
    }
    spans
        .iter()
        .filter(|span| span.kind == kind && around(span, selection))
        .min_by_key(|span| span.whole.len())
        .or_else(|| {
            spans
                .iter()
                .filter(|span| span.kind == kind && covered(span, selection))
                .max_by_key(|span| span.whole.len())
        })
}

pub fn enclosing(line: &str, mark: Mark, selection: Range<usize>) -> Option<(Range<usize>, Range<usize>)> {
    let spans = inline(line);
    select(&spans, mark.kind(), &selection).map(|s| (s.whole.clone(), s.inner.clone()))
}

pub fn highlight_at(line: &str, selection: Range<usize>) -> Option<(Range<usize>, Range<usize>, HighlightColor)> {
    let spans = inline(line);
    select(&spans, Kind::Highlight, &selection).map(|s| (s.whole.clone(), s.inner.clone(), s.color))
}

pub enum Toggle {
    Remove { whole: Range<usize>, inside: Range<usize> },
    Wrap { target: Range<usize>, marker: &'static str },
}

/// Decide how toggling `mark` affects the current line-local selection.
pub fn toggle(line: &str, selection: &Range<usize>, mark: Mark) -> Option<Toggle> {
    if let Some((whole, inside)) = enclosing(line, mark, selection.clone()) {
        return Some(Toggle::Remove { whole, inside });
    }
    let target = if selection.is_empty() { word_at(line, selection.start)? } else { selection.clone() };
    Some(Toggle::Wrap { target, marker: mark.marker() })
}

pub fn word_at(line: &str, at: usize) -> Option<Range<usize>> {
    use unicode_segmentation::UnicodeSegmentation;
    line.split_word_bound_indices().map(|(start, word)| start..start + word.len()).find(|r| r.start <= at && at <= r.end && line[r.clone()].chars().any(char::is_alphanumeric))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_found_whatever_characters_made_it() {
        assert_eq!(enclosing("a **b** c", Mark::Bold, 4..5), Some((2..7, 4..5)));
        assert_eq!(enclosing("a __b__ c", Mark::Bold, 4..5), Some((2..7, 4..5)));
        assert_eq!(enclosing("a _b_ c", Mark::Italic, 3..4), Some((2..5, 3..4)));
        assert_eq!(enclosing("a ~~b~~ c", Mark::Strike, 4..5), Some((2..7, 4..5)));
        assert_eq!(enclosing("a `b` c", Mark::Code, 3..4), Some((2..5, 3..4)));
    }

    #[test]
    fn a_caret_must_be_strictly_inside_but_a_selection_may_touch_the_edges() {
        assert_eq!(enclosing("**b**", Mark::Bold, 0..0), None);
        assert_eq!(enclosing("**b**", Mark::Bold, 5..5), None);
        assert_eq!(enclosing("**b**", Mark::Bold, 3..3), Some((0..5, 2..3)));
        assert_eq!(enclosing("**b**", Mark::Bold, 0..5), Some((0..5, 2..3)));
        assert_eq!(enclosing("x **b** y", Mark::Bold, 0..9), Some((2..7, 4..5)));
    }

    #[test]
    fn only_the_asked_kind_counts_and_the_innermost_wins() {
        assert_eq!(enclosing("*b*", Mark::Bold, 1..2), None);
        assert_eq!(enclosing("**a **b** c**", Mark::Bold, 6..7), Some((4..9, 6..7)));
    }

    #[test]
    fn a_highlight_is_found_with_its_color_inside_or_covering_a_selection() {
        let text = "a ==🔴text== b";
        let (whole, inner, color) = highlight_at(text, 5..5).unwrap();
        assert_eq!((&text[whole], &text[inner], color), ("==🔴text==", "text", HighlightColor::Red));
        let plain = "a ==plain== b";
        let (whole, inner, color) = highlight_at(plain, 0..plain.len()).unwrap();
        assert_eq!((&plain[whole], &plain[inner], color), ("==plain==", "plain", HighlightColor::Default));
        assert_eq!(highlight_at(plain, 0..0), None);
    }

    #[test]
    fn toggle_removes_enclosing_mark_or_wraps_selection_and_word() {
        assert!(matches!(toggle("a **b** c", &(4..5), Mark::Bold), Some(Toggle::Remove { whole, inside }) if whole == (2..7) && inside == (4..5)));
        assert!(matches!(toggle("abc", &(0..0), Mark::Bold), Some(Toggle::Wrap { target, marker }) if target == (0..3) && marker == "**"));
        assert!(matches!(toggle("abc", &(0..2), Mark::Italic), Some(Toggle::Wrap { target, marker }) if target == (0..2) && marker == "*"));
        assert!(toggle("**", &(1..1), Mark::Bold).is_none());
    }

    #[test]
    fn the_word_under_the_caret_is_whole_and_prefers_the_left_one() {
        assert_eq!(word_at("ab слово cd", 5), Some(3..13));
        assert_eq!(word_at("ab слово cd", 13), Some(3..13));
        assert_eq!(word_at("ab, cd", 2), Some(0..2));
        assert_eq!(word_at("**", 1), None);
    }
}
