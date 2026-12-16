//! Pure text search range primitives shared with the editor widget.

use std::ops::Range;

use regex::Regex;

/// Collect regex matches up to `limit`, polling `cancelled` periodically.
pub fn regex_ranges(text: &str, regex: &Regex, limit: usize, cancelled: impl Fn() -> bool) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    for (index, matched) in regex.find_iter(text).enumerate() {
        if found.len() >= limit {
            break;
        }
        if index % 512 == 0 && cancelled() {
            break;
        }
        found.push(matched.start()..matched.end());
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_ranges_respect_limit_and_cancellation() {
        let regex = Regex::new("a+").unwrap();
        assert_eq!(regex_ranges("aa b a", &regex, 10, || false), vec![0..2, 5..6]);
        assert_eq!(regex_ranges("aa b a", &regex, 1, || false), vec![0..2]);
        assert!(regex_ranges("a", &regex, 10, || true).is_empty());
    }
}
