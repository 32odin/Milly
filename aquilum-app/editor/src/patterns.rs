//! Shared regex compilation and replacement helpers.

use std::ops::Range;

use regex::{Regex, RegexBuilder};

pub fn compile(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .multi_line(true)
        .build()
        .map_err(|error| error.to_string())
}

/// Expand every regex match with `replacement`, keeping matches whose text
/// stays identical.
pub fn edits(text: &str, regex: &Regex, replacement: &str) -> Vec<(Range<usize>, String)> {
    regex
        .captures_iter(text)
        .map(|captures| {
            let found = captures.get(0).expect("captures always contain match 0");
            let mut replaced = String::new();
            captures.expand(replacement, &mut replaced);
            (found.range(), replaced)
        })
        .collect()
}

/// Like [`edits`], but drops matches whose expanded replacement equals the
/// matched text.
pub fn changed_edits(text: &str, regex: &Regex, replacement: &str) -> Vec<(Range<usize>, String)> {
    edits(text, regex, replacement)
        .into_iter()
        .filter(|(range, replaced)| replaced != &text[range.clone()])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{changed_edits, compile, edits};

    #[test]
    fn capture_groups_expand_in_replacements() {
        let regex = compile("User: ([A-Za-z]+)").unwrap();
        assert_eq!(
            edits("User: Alice\nUser: Bob", &regex, "Name: $1"),
            vec![
                (0..11, "Name: Alice".to_owned()),
                (12..21, "Name: Bob".to_owned()),
            ]
        );
    }

    #[test]
    fn changed_edits_skip_identical_replacements() {
        let regex = compile("[a-z]+").unwrap();
        assert!(changed_edits("abc", &regex, "$0").is_empty());
        assert_eq!(
            changed_edits("abc", &regex, "x"),
            vec![(0..3, "x".to_owned())]
        );
    }

    #[test]
    fn invalid_patterns_are_errors() {
        assert!(compile("[").is_err());
    }
}
