//! Pure ATX heading helpers.

use std::ops::Range;

/// Byte range of optional closing `#` sequence (and trailing whitespace) in a
/// heading line, or an empty range at line end when there are no closing hashes.
pub fn closing_hashes(text: &str, marker: usize) -> Range<usize> {
    let body = text.trim_end();
    let hashes = body.trim_end_matches('#');
    let spaced = hashes.trim_end_matches([' ', '\t']);
    if hashes.len() == body.len() || spaced.len() == hashes.len() || spaced.len() < marker {
        return text.len()..text.len();
    }
    spaced.len()..text.len()
}

#[cfg(test)]
mod tests {
    use super::closing_hashes;

    #[test]
    fn heading_closing_hashes_are_syntax() {
        fn closing(text: &str) -> &str {
            &text[closing_hashes(text, 2)]
        }
        assert_eq!(closing("# title #"), " #");
        assert_eq!(closing("# title ###  "), " ###  ");
        assert_eq!(closing("# C#"), "");
        assert_eq!(closing("# title"), "");
        assert_eq!(closing("# #"), "");
    }
}
