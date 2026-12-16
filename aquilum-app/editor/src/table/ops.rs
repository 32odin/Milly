//! Pure table-widget navigation, selection text and reorder-gap helpers.

use super::{Align, Range2, Table};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Copy,
    Merge,
    Unmerge,
    AlignLeft,
    AlignCenter,
    AlignRight,
    DeleteRow,
    DeleteColumn,
    DeleteTable,
}

/// Availability flags for the table context menu.
pub fn command_context(model: &Table, range: Range2, cell: (usize, usize)) -> Vec<(Command, bool)> {
    let (r, c) = cell;
    let align = model.aligns.get(c).copied().flatten();
    vec![
        (Command::Copy, true),
        (Command::Merge, !range.single() && model.can_merge(range) && model.merge_at(range.top, range.left) != Some(range)),
        (Command::Unmerge, model.merge_at(r, c).is_some()),
        (Command::AlignLeft, align != Some(Align::Left)),
        (Command::AlignCenter, align != Some(Align::Center)),
        (Command::AlignRight, align != Some(Align::Right)),
        (Command::DeleteRow, model.rows() > 2),
        (Command::DeleteColumn, model.cols() > 1),
        (Command::DeleteTable, true),
    ]
}

pub enum Applied {
    None,
    Copy(String),
    Remove,
    Written { model: Table, cell: (usize, usize), caret: usize },
}

/// Apply a table context-menu command to a model clone.
pub fn apply_command(model: &Table, range: Option<Range2>, cell: (usize, usize), command: Command) -> Applied {
    let (r, c) = cell;
    let mut next = model.clone();
    let (ar, ac) = next.anchor(r, c);
    let resume = match command {
        Command::Copy => return Applied::Copy(model.serialize()),
        Command::Merge => {
            let Some(range) = range else { return Applied::None };
            if !next.merge(range) {
                return Applied::None;
            }
            (range.top, range.left)
        }
        Command::Unmerge => {
            next.unmerge(r, c);
            (ar, ac)
        }
        Command::AlignLeft | Command::AlignCenter | Command::AlignRight => {
            let align = match command {
                Command::AlignLeft => Align::Left,
                Command::AlignCenter => Align::Center,
                _ => Align::Right,
            };
            next.set_align(ac, Some(align));
            (0, ac)
        }
        Command::DeleteRow => {
            if !next.delete_row(r) {
                return Applied::None;
            }
            (r.min(next.rows() - 1), c.min(next.cols() - 1))
        }
        Command::DeleteColumn => {
            if !next.delete_col(c) {
                return Applied::None;
            }
            (r.min(next.rows() - 1), c.min(next.cols() - 1))
        }
        Command::DeleteTable => return Applied::Remove,
    };
    let caret = next.value(resume.0, resume.1).len();
    Applied::Written { cell: next.anchor(resume.0, resume.1), model: next, caret }
}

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
    fn command_context_and_apply_cover_merge_align_and_delete_rules() {
        let mut table = table();
        let ctx = command_context(&table, Range2::cell(0, 0), (0, 0));
        assert!(ctx.iter().any(|(cmd, enabled)| *cmd == Command::Copy && *enabled));
        assert!(ctx.iter().any(|(cmd, enabled)| *cmd == Command::DeleteColumn && *enabled));
        assert!(!ctx.iter().any(|(cmd, enabled)| *cmd == Command::DeleteRow && *enabled));
        assert_eq!(ctx.len(), 9);
        let out = apply_command(&table, None, (0, 0), Command::AlignCenter);
        match out {
            Applied::Written { model, cell, caret } => {
                assert_eq!(cell, (0, 0));
                assert_eq!(caret, 1);
                assert_eq!(model.aligns[0], Some(Align::Center));
            }
            _ => panic!("expected written"),
        }
        assert!(matches!(apply_command(&table, None, (0, 0), Command::Copy), Applied::Copy(_)));
        assert!(matches!(apply_command(&table, None, (0, 0), Command::DeleteTable), Applied::Remove));
        table.add_row();
        table.add_row();
        let out = apply_command(&table, None, (0, 0), Command::DeleteRow);
        assert!(matches!(out, Applied::Written { model, .. } if model.rows() == 3));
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
