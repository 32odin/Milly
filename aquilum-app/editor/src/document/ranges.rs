//! Pure line-range and fold-run queries shared with the document layout layer.

use std::ops::Range;

use super::Fold;

/// Sort and coalesce overlapping or touching line ranges.
pub fn merge(spans: impl IntoIterator<Item = Range<usize>>) -> Vec<Range<usize>> {
    let mut sorted: Vec<Range<usize>> = spans.into_iter().collect();
    sorted.sort_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for span in sorted {
        match merged.last_mut() {
            Some(last) if span.start <= last.end => last.end = last.end.max(span.end),
            _ => merged.push(span),
        }
    }
    merged
}

/// Find the contiguous run around `line` using predicate `same` and run-start
/// predicate `starts`; edges are bounded by `len`.
pub fn around(len: usize, line: usize, same: impl Fn(usize) -> bool, starts: impl Fn(usize) -> bool) -> (usize, usize) {
    let first = (0..=line.min(len.saturating_sub(1))).rev().find(|&j| starts(j) || j == 0 || !same(j - 1)).unwrap_or(line);
    let last = (line..len).find(|&j| j + 1 == len || !same(j + 1) || starts(j + 1)).unwrap_or(line);
    (first, last)
}

/// Resolve the first/last line of a multi-line block (code/table/image) using
/// `edges`: `None` means a single/simple line, `Some((first, last))` marks a
/// block edge, with `true` meaning the block starts/ends at that edge.
pub fn extent(len: usize, line: usize, edges: impl Fn(usize) -> Option<(bool, bool)>) -> Option<(usize, usize)> {
    edges(line)?;
    let first = (0..=line).rev().find(|&j| edges(j).is_none_or(|edge| edge.0)).unwrap_or(line);
    let last = (line..len).find(|&j| edges(j).is_none_or(|edge| edge.1)).unwrap_or(line);
    Some((first, last))
}

/// Fold head for a line, when it belongs to a folded run.
pub fn fold_head(line: usize, fold: impl Fn(usize) -> Fold) -> Option<usize> {
    matches!(fold(line), Fold::Head | Fold::Member).then(|| (0..=line).rev().find(|&j| fold(j) == Fold::Head).unwrap_or(line))
}

/// Last member line of the fold starting at `head`, or `head` when no members
/// follow.
pub fn folded_end(len: usize, head: usize, fold: impl Fn(usize) -> Fold) -> usize {
    (head + 1..len).take_while(|&i| fold(i) == Fold::Member).last().unwrap_or(head)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn around_finds_bounded_runs_with_start_overrides() {
        let flags = [true, true, false, true, true, true];
        let same = |j: usize| flags[j];
        let starts = |j: usize| j == 3;
        assert_eq!(around(flags.len(), 1, same, starts), (0, 1));
        assert_eq!(around(flags.len(), 4, same, starts), (3, 5));
        assert_eq!(around(0, 0, same, starts), (0, 0));
    }

    #[test]
    fn merge_sorts_and_coalesces_overlapping_or_touching_ranges() {
        assert_eq!(merge(Vec::<Range<usize>>::new()), Vec::<Range<usize>>::new());
        assert_eq!(merge([4..6, 0..2, 2..3, 5..8, 10..11]), [0..3, 4..8, 10..11]);
        assert_eq!(merge([3..7, 4..5]), vec![3..7]);
        assert_eq!(merge([0..0, 0..0]), vec![0..0]);
    }

    #[test]
    fn extent_resolves_block_edges_and_folds() {
        let edges = |j: usize| match j {
            1 => Some((true, false)),
            2 | 3 => Some((false, false)),
            4 => Some((false, true)),
            _ => None,
        };
        assert_eq!(extent(6, 2, edges), Some((1, 4)));
        assert_eq!(extent(6, 4, edges), Some((1, 4)));
        assert_eq!(extent(6, 0, edges), None);

        let folds = [Fold::Head, Fold::Member, Fold::Member, Fold::None, Fold::Head, Fold::Member];
        let fold = |j: usize| folds[j];
        assert_eq!(fold_head(2, fold), Some(0));
        assert_eq!(fold_head(3, fold), None);
        assert_eq!(folded_end(folds.len(), 0, fold), 2);
        assert_eq!(folded_end(folds.len(), 3, fold), 3);
        assert_eq!(folded_end(folds.len(), 4, fold), 5);
    }
}
