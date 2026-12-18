//! Line-level history diff presentation for the version viewer.

use crate::documents::merge::line_diff::{line_diff, split_lines};
use crate::history::changes::Hunk;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Same,
    Added,
    Removed,
}

/// Build a full line diff between an optional previous version and `text`.
pub fn diff(previous: Option<&str>, text: &str) -> Vec<(Change, String)> {
    let next = split_lines(text);
    let Some(previous) = previous else {
        return next
            .into_iter()
            .map(|line| (Change::Same, line.to_owned()))
            .collect();
    };
    let base = split_lines(previous);
    let hunks = line_diff(&base, &next).hunks;
    let mut lines = Vec::new();
    let mut at = 0;
    for hunk in hunks {
        lines.extend(
            base[at..hunk.from]
                .iter()
                .map(|line| (Change::Same, (*line).to_owned())),
        );
        lines.extend(
            base[hunk.from..hunk.to]
                .iter()
                .map(|line| (Change::Removed, (*line).to_owned())),
        );
        lines.extend(hunk.lines.into_iter().map(|line| (Change::Added, line)));
        at = hunk.to;
    }
    lines.extend(
        base[at..]
            .iter()
            .map(|line| (Change::Same, (*line).to_owned())),
    );
    lines
}

/// Expand core history hunks into displayable removed/added lines.
pub fn hunk_lines(hunks: &[Hunk]) -> Vec<(Change, String)> {
    let mut lines = Vec::new();
    for (index, hunk) in hunks.iter().enumerate() {
        if index > 0 {
            lines.push((Change::Same, "⋯".to_owned()));
        }
        let (head, lead) = hunk.before.rsplit_once('\n').unwrap_or(("", &hunk.before));
        let (trail, tail) = hunk.after.split_once('\n').unwrap_or((&hunk.after, ""));
        let same = |text: &str| {
            text.split('\n')
                .map(|line| (Change::Same, line.to_owned()))
                .collect::<Vec<_>>()
        };
        if hunk.before.contains('\n') {
            lines.extend(same(head));
        }
        lines.extend(
            format!("{lead}{}{trail}", hunk.removed)
                .split('\n')
                .map(|line| (Change::Removed, line.to_owned())),
        );
        lines.extend(
            format!("{lead}{}{trail}", hunk.added)
                .split('\n')
                .map(|line| (Change::Added, line.to_owned())),
        );
        if !tail.is_empty() {
            lines.extend(same(tail.strip_suffix('\n').unwrap_or(tail)));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_marks_added_and_removed_lines() {
        let lines = diff(Some("a\nb\nc"), "a\nB\nc\nd");
        let kinds: Vec<_> = lines.iter().map(|(kind, line)| (*kind, line.as_str())).collect();
        assert_eq!(
            kinds,
            [
                (Change::Same, "a"),
                (Change::Removed, "b"),
                (Change::Added, "B"),
                (Change::Same, "c"),
                (Change::Added, "d"),
            ]
        );
    }

    #[test]
    fn a_big_version_shows_only_its_changed_lines() {
        let hunk = Hunk {
            before: "раз\nдва ".to_owned(),
            removed: "три".to_owned(),
            added: "ТРИ".to_owned(),
            after: " конец\nчетыре\n".to_owned(),
        };
        let lines = hunk_lines(&[hunk]);
        let kinds: Vec<_> = lines.iter().map(|(kind, line)| (*kind, line.as_str())).collect();
        assert_eq!(
            kinds,
            [
                (Change::Same, "раз"),
                (Change::Removed, "два три конец"),
                (Change::Added, "два ТРИ конец"),
                (Change::Same, "четыре"),
            ]
        );
    }
}
