//! Pure multi-cursor selection range normalization.

use std::ops::Range;

/// Sort and drop duplicate or overlapping ranges; ranges that only touch at
/// their boundaries remain separate.
pub fn normalize(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_unstable_by_key(|range| (range.start, range.end));
    ranges.dedup_by(|next, previous| next.start < previous.end || next == previous);
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_sorts_and_dedups_overlapping_or_equal_ranges() {
        assert_eq!(normalize(vec![5..6, 0..2, 1..3, 0..2, 2..4]), vec![0..2, 2..4, 5..6]);
        assert_eq!(normalize(vec![0..0, 0..0, 1..1]), vec![0..0, 1..1]);
        assert_eq!(normalize(Vec::new()), Vec::<Range<usize>>::new());
    }
}
