//! Pure prose-paste helpers shared with the native editor widget.

use std::borrow::Cow;
use std::ops::Range;

use super::inline::bare_urls;

/// Whether the whole text is a single bare URL.
pub fn is_bare_url(text: &str) -> bool {
    bare_urls(text).first().is_some_and(|url| *url == (0..text.len()))
}

/// Insert a blank line after a pasted frontmatter block when it is followed by
/// body text or ends the pasted fragment.
pub fn separate_pasted_frontmatter(text: &str, end: Option<usize>) -> Cow<'_, str> {
    use std::borrow::Cow::{Borrowed, Owned};
    let Some(end) = end else { return Borrowed(text) };
    match text[end..].strip_prefix('\n') {
        None if end == text.len() => Owned(format!("{text}\n\n")),
        Some(rest) if !rest.starts_with('\n') => Owned(format!("{}\n\n{rest}", &text[..end])),
        _ => Borrowed(text),
    }
}

/// Whether `range` overlaps one of line-local `spans` (caret inside a span
/// when empty).
pub fn overlaps(range: &Range<usize>, spans: impl Iterator<Item = Range<usize>>) -> bool {
    spans.into_iter().any(|span| {
        if range.is_empty() {
            span.start < range.start && range.start < span.end
        } else {
            span.start < range.end && range.start < span.end
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_frontmatter_gets_a_blank_line_after_the_closing_fence() {
        assert_eq!(separate_pasted_frontmatter("---\na: 1\n---\nтекст", Some(12)), "---\na: 1\n---\n\nтекст");
        assert_eq!(separate_pasted_frontmatter("---\na: 1\n---", Some(12)), "---\na: 1\n---\n\n");
        assert_eq!(separate_pasted_frontmatter("---\na: 1\n---  \nтекст", Some(14)), "---\na: 1\n---  \n\nтекст");
    }

    #[test]
    fn already_separated_or_missing_frontmatter_stays_borrowed() {
        assert!(matches!(separate_pasted_frontmatter("---\na: 1\n---\n\nтекст", Some(12)), Cow::Borrowed(_)));
        assert!(matches!(separate_pasted_frontmatter("---\na: 1\n---\nтекст", None), Cow::Borrowed(_)));
    }

    #[test]
    fn only_a_whole_bare_url_counts() {
        assert!(is_bare_url("https://example.com/path"));
        assert!(!is_bare_url("see https://example.com"));
        assert!(!is_bare_url("https://example.com."));
        assert!(!is_bare_url("plain text"));
    }

    #[test]
    fn spans_overlap_only_where_selection_reaches() {
        let spans = || [2..5, 8..10].into_iter();
        assert!(!overlaps(&(0..2), spans()));
        assert!(overlaps(&(1..3), spans()));
        assert!(!overlaps(&(2..2), spans()));
        assert!(overlaps(&(3..3), spans()));
        assert!(!overlaps(&(5..5), spans()));
        assert!(!overlaps(&(5..8), spans()));
        assert!(overlaps(&(9..12), spans()));
    }
}
