//! Pure bracket/quote pairing helpers shared with the editor widget.

pub fn pair_close(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        '\u{00ab}' => Some('\u{00bb}'),
        _ => None,
    }
}

pub fn is_closing(c: char) -> bool {
    matches!(c, ')' | ']' | '}' | '"' | '\'' | '`' | '\u{00bb}')
}

pub fn is_matching_pair(open: char, close: char) -> bool {
    pair_close(open) == Some(close)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brackets_quotes_and_angles_pair_and_close() {
        for (open, close) in [('(', ')'), ('[', ']'), ('{', '}'), ('"', '"'), ('\'', '\''), ('`', '`'), ('\u{00ab}', '\u{00bb}')] {
            assert_eq!(pair_close(open), Some(close));
            assert!(is_closing(close));
            assert!(is_matching_pair(open, close));
            if open != close {
                assert!(!is_matching_pair(close, open));
            }
        }
        assert_eq!(pair_close('x'), None);
        assert!(!is_closing('('));
    }
}
