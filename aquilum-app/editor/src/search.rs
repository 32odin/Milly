//! Pure text search range primitives shared with the editor widget.

use std::ops::Range;

use regex::Regex;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub current: usize,
    pub total: usize,
    pub more: bool,
    pub invalid: bool,
}

pub fn status(total: usize, active: usize, limit: usize, invalid: bool) -> Status {
    Status {
        current: if total == 0 { 0 } else { active + 1 },
        total,
        more: total == limit,
        invalid,
    }
}

pub fn clamp_active(active: usize, total: usize) -> usize {
    active.min(total.saturating_sub(1))
}

/// Matches shown for painting/embedding: the active match only, or all matches
/// overlapping the visible byte range.
pub fn visible(matches: &[Range<usize>], active: usize, only_active: bool, shown: Range<usize>) -> &[Range<usize>] {
    if let Some(active) = matches.get(active).filter(|_| only_active) {
        return std::slice::from_ref(active);
    }
    let start = matches.partition_point(|m| m.end < shown.start);
    let end = matches.partition_point(|m| m.start <= shown.end);
    &matches[start..end]
}

/// Index of the active match within `block`, relative to matches inside it.
pub fn inside_block(matches: &[Range<usize>], index: usize, block: Range<usize>) -> Option<usize> {
    let active = matches.get(index)?;
    let before = matches.partition_point(|m| m.start < block.start);
    (block.start <= active.start && active.end <= block.end).then(|| index - before)
}

pub fn step(active: usize, total: usize, delta: isize) -> usize {
    if total == 0 {
        0
    } else if delta > 0 {
        (active + 1) % total
    } else {
        (active + total - 1) % total
    }
}

/// Keep only the match with global index `only`, given `first` matches before
/// the current text block.
pub fn select_only(found: Vec<Range<usize>>, first: usize, only: Option<usize>) -> Vec<Range<usize>> {
    match only {
        None => found,
        Some(k) => found
            .into_iter()
            .enumerate()
            .filter(|(i, _)| first + i == k)
            .map(|(_, r)| r)
            .collect(),
    }
}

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

    #[test]
    fn status_tracks_position_limit_and_invalid_pattern() {
        assert_eq!(status(0, 2, 10, true), Status { current: 0, total: 0, more: false, invalid: true });
        assert_eq!(status(10, 3, 10, false), Status { current: 4, total: 10, more: true, invalid: false });
        assert_eq!(clamp_active(5, 3), 2);
        assert_eq!(clamp_active(0, 0), 0);
    }

    #[test]
    fn visible_matches_honor_active_only_and_visible_range() {
        let matches = vec![0..2, 5..7, 10..12, 20..22];
        assert_eq!(visible(&matches, 1, true, 0..101), &[5..7]);
        assert_eq!(visible(&matches, 1, false, 6..12), &[5..7, 10..12]);
        assert_eq!(visible(&matches, 9, true, 0..101), &matches[..]);
    }

    #[test]
    fn only_keeps_the_requested_global_match() {
        let found = vec![10..11, 20..21];
        assert_eq!(select_only(found.clone(), 3, None), found);
        assert_eq!(select_only(found.clone(), 3, Some(4)), vec![20..21]);
        assert!(select_only(found, 3, Some(1)).is_empty());
    }

    #[test]
    fn active_match_maps_to_a_block_relative_index_and_steps_cyclically() {
        let matches = vec![0..2, 5..7, 10..12, 20..22];
        assert_eq!(inside_block(&matches, 2, 4..15), Some(1));
        assert_eq!(inside_block(&matches, 1, 6..15), None);
        assert_eq!(inside_block(&matches, 9, 0..100), None);
        assert_eq!(step(2, 4, 1), 3);
        assert_eq!(step(0, 4, -1), 3);
        assert_eq!(step(1, 0, 1), 0);
    }
}
