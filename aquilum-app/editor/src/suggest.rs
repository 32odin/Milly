//! Pure suggestion-context helpers shared with the editor widget.

pub fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

pub fn key_char(c: char) -> bool {
    word_char(c) || c == ' '
}

/// Offset where a wiki-link query must stop in text after the caret (`|`/`#`
/// or the closing `]]`).
pub fn link_stop(after: &str) -> Option<usize> {
    after
        .char_indices()
        .find(|&(at, c)| matches!(c, '|' | '#') || after[at..].starts_with("]]"))
        .map(|(at, _)| at)
}

/// Slash-command offset in the text before the caret, or `None` when the slash
/// is inside a word, wiki link, inline code or code context.
pub fn slash_offset(before: &str, in_code: bool) -> Option<usize> {
    if in_code {
        return None;
    }
    let slash = before.strip_suffix('/')?.len();
    let opened = before
        .rfind("[[")
        .is_some_and(|open| !before[open..].contains("]]"));
    if opened
        || before.matches('`').count() % 2 == 1
        || before[..slash]
            .chars()
            .next_back()
            .is_some_and(|c| !c.is_whitespace())
    {
        return None;
    }
    Some(slash)
}

/// Parsed wiki-link suggestion context: query start relative to the line and
/// how far the trailing terminator sits after the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkContext {
    pub start: usize,
    pub end_shift: usize,
    pub query: String,
    pub needs_close: bool,
}

/// Find an open `[[` query before the caret and its terminator after it.
pub fn link_context(before: &str, after: &str) -> Option<LinkContext> {
    if before.matches('`').count() % 2 == 1 {
        return None;
    }
    let open = before.rfind("[[")?;
    let query = &before[open + 2..];
    if query.contains("]]") || query.contains(['|', '#']) {
        return None;
    }
    let stop = link_stop(after);
    Some(LinkContext {
        start: open + 2,
        end_shift: stop.unwrap_or(0),
        query: query.to_owned(),
        needs_close: stop.is_none(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_query_characters_and_wiki_terminators_match_the_widget() {
        assert!(word_char('a') && word_char('я') && word_char('_') && word_char('-'));
        assert!(!word_char(' ') && !word_char('|'));
        assert!(key_char(' ') && key_char('a') && !key_char('|'));
        assert_eq!(link_stop("note|alias"), Some(4));
        assert_eq!(link_stop("note#heading"), Some(4));
        assert_eq!(link_stop("note]] rest"), Some(4));
        assert_eq!(link_stop("note"), None);
    }

    #[test]
    fn slash_offset_requires_a_leading_boundary_and_prose_context() {
        assert_eq!(slash_offset("/", false), Some(0));
        assert_eq!(slash_offset("hello /", false), Some(6));
        assert_eq!(slash_offset("hello/", false), None);
        assert_eq!(slash_offset("hello", false), None);
        assert_eq!(slash_offset("hello /", true), None);
        assert_eq!(slash_offset("`hello /", false), None);
        assert_eq!(slash_offset("[[note /", false), None);
        assert_eq!(slash_offset("[[note]] /", false), Some(9));
    }

    #[test]
    fn link_context_reports_query_start_terminators_and_closed_links() {
        assert_eq!(
            link_context("See [[pla", ""),
            Some(LinkContext {
                start: 6,
                end_shift: 0,
                query: "pla".into(),
                needs_close: true
            })
        );
        assert_eq!(
            link_context("[[note", "|alias]]"),
            Some(LinkContext {
                start: 2,
                end_shift: 0,
                query: "note".into(),
                needs_close: false
            })
        );
        assert_eq!(
            link_context("[[note", "]] rest"),
            Some(LinkContext {
                start: 2,
                end_shift: 0,
                query: "note".into(),
                needs_close: false
            })
        );
        assert_eq!(link_context("[[note]] ", ""), None);
        assert_eq!(link_context("[[note|alias", ""), None);
        assert_eq!(link_context("`[[note", ""), None);
        assert_eq!(link_context("plain", ""), None);
    }
}
