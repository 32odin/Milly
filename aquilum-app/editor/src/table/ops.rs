//! Pure table-widget navigation, selection text and reorder-gap helpers.

use super::{Range2, Table};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    None,
    Target(usize, usize),
    Append(usize),
}

/// Next/previous editable cell anchor, or append a row when moving past the end.
pub fn next(model: &Table, active: Option<(usize, usize)>, back: bool) -> Move {
    let Some((r, c)) = active else { return Move::None };
    let anchors: Vec<(usize, usize)> = (0..model.rows())
        .flat_map(|r| (0..model.cols()).map(move |c| (r, c)))
        .filter(|&(r, c)| model.anchor(r, c) == (r, c))
        .collect();
    let i = anchors.iter().position(|a| *a == (r, c)).unwrap_or(0);
    if back {
        let (r, c) = anchors[i.saturating_sub(1)];
        return Move::Target(r, c);
    }
    match anchors.get(i + 1) {
        Some(&(r, c)) => Move::Target(r, c),
        None => Move::Append(0),
    }
}

/// Move down to the row below the active cell's merged region, or append one.
pub fn down(model: &Table, active: Option<(usize, usize)>) -> Move {
    let Some((r, c)) = active else { return Move::None };
    let below = model.region(r, c).bottom + 1;
    if below < model.rows() {
        Move::Target(below, c)
    } else {
        Move::Append(c)
    }
}

/// Tab-separated, newline-separated text of a selected range.
pub fn range_text(model: &Table, range: Range2) -> String {
    let row = |r: usize| (range.left..=range.right).map(|c| model.value(r, c).to_owned()).collect::<Vec<_>>().join("\t");
    (range.top..=range.bottom).map(row).collect::<Vec<_>>().join("\n")
}

/// Clamp a proposed row/column reorder gap to a valid position that does not
/// split the moved block or any merged region.
pub fn valid_gap(model: &Table, rows: bool, block: (usize, usize), raw: usize, count: usize) -> Option<usize> {
    let ok = |g: usize| {
        if g == block.0 || g == block.1 + 1 {
            return false;
        }
        if g > block.0 && g <= block.1 {
            return false;
        }
        !model.merges.iter().any(|m| if rows { m.top < g && g <= m.bottom } else { m.left < g && g <= m.right })
    };
    if ok(raw) {
        return Some(raw);
    }
    (1..=count).find_map(|d| [raw.checked_sub(d), Some(raw + d).filter(|g| *g <= count)].into_iter().flatten().find(|g| ok(*g)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Table {
        let mut table = Table::empty(2, 2);
        table.set(0, 0, "a");
        table.set(0, 1, "b");
        table.set(1, 0, "c");
        table.set(1, 1, "d");
        table
    }

    #[test]
    fn navigation_skips_merged_members_and_appends_past_the_end() {
        let mut table = table();
        assert_eq!(next(&table, None, false), Move::None);
        assert_eq!(next(&table, Some((0, 0)), false), Move::Target(0, 1));
        assert_eq!(next(&table, Some((1, 1)), false), Move::Append(0));
        assert_eq!(next(&table, Some((0, 1)), true), Move::Target(0, 0));
        assert_eq!(next(&table, Some((0, 0)), true), Move::Target(0, 0));
        assert!(table.merge(Range2::span((0, 0), (0, 1))));
        assert_eq!(next(&table, Some((0, 0)), false), Move::Target(1, 0));
        assert_eq!(down(&table, Some((0, 0))), Move::Target(1, 0));
        assert_eq!(down(&table, Some((1, 1))), Move::Append(1));
        assert_eq!(down(&table, None), Move::None);
    }

    #[test]
    fn selection_text_and_gaps_respect_values_and_merges() {
        let table = table();
        assert_eq!(range_text(&table, Range2 { top: 0, left: 0, bottom: 1, right: 1 }), "a\tb\nc\td");
        assert_eq!(range_text(&table, Range2::cell(1, 0)), "c");
        assert_eq!(valid_gap(&table, true, (1, 1), 0, 2), Some(0));
        assert_eq!(valid_gap(&table, true, (0, 0), 1, 2), Some(2));
        assert_eq!(valid_gap(&table, false, (0, 0), 0, 2), Some(2));
    }
}
