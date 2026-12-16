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
    after.char_indices().find(|&(at, c)| matches!(c, '|' | '#') || after[at..].starts_with("]]")).map(|(at, _)| at)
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
}
