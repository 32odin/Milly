use std::ops::Range;

pub fn shift(at: usize, range: &Range<usize>, inserted: usize) -> usize {
    if at < range.start || at == range.start && !range.is_empty() {
        at
    } else if at < range.end {
        range.start + inserted.min(at - range.start)
    } else {
        at - range.len() + inserted
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub at: usize,
    pub removed: String,
    pub inserted: String,
}

impl Change {
    pub fn map(&self, at: usize) -> usize {
        shift(at, &(self.at..self.at + self.removed.len()), self.inserted.len())
    }

    pub fn map_range(&self, range: &Range<usize>) -> Range<usize> {
        let start = self.map(range.start);
        let typed_after = range.end == self.at && self.removed.is_empty();
        start..if range.is_empty() { start } else if typed_after { range.end } else { self.map(range.end) }
    }
}

pub fn map(at: usize, changes: &[Change]) -> usize {
    changes.iter().fold(at, |at, change| change.map(at))
}

pub fn map_range(range: Range<usize>, changes: &[Change]) -> Range<usize> {
    changes.iter().fold(range, |range, change| change.map_range(&range))
}

pub fn narrowed(Change { at, removed, inserted }: Change, most: usize) -> Change {
    let mut head = removed.bytes().zip(inserted.bytes()).take_while(|(a, b)| a == b).count().min(most);
    while !removed.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = removed[head..].bytes().rev().zip(inserted[head..].bytes().rev()).take_while(|(a, b)| a == b).count();
    while !removed.is_char_boundary(removed.len() - tail) {
        tail -= 1;
    }
    Change { at: at + head, removed: removed[head..removed.len() - tail].to_owned(), inserted: inserted[head..inserted.len() - tail].to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(at: usize, removed: &str, inserted: &str) -> Change {
        Change { at, removed: removed.into(), inserted: inserted.into() }
    }

    #[test]
    fn a_position_moves_with_the_text_around_it() {
        let insert = change(4, "", "xx");
        assert_eq!([3, 4, 5].map(|at| insert.map(at)), [3, 6, 7]);
        let delete = change(4, "abc", "");
        assert_eq!([4, 5, 7, 9].map(|at| delete.map(at)), [4, 4, 4, 6]);
        let replace = change(4, "11", "9");
        assert_eq!([4, 5, 6, 8].map(|at| replace.map(at)), [4, 5, 5, 7]);
    }

    #[test]
    fn a_range_keeps_text_typed_at_either_edge_outside() {
        let range = 4..7;
        assert_eq!(change(4, "", "xx").map_range(&range), 6..9);
        assert_eq!(change(7, "", "xx").map_range(&range), 4..7);
        assert_eq!(change(5, "", "xx").map_range(&range), 4..9);
        assert_eq!(change(2, "ab", "").map_range(&range), 2..5);
        assert_eq!(change(4, "abc", "z").map_range(&range), 4..5);
        assert_eq!(change(3, "abcde", "").map_range(&range), 3..3);
        assert_eq!(change(4, "", "xx").map_range(&(4..4)), 6..6);
        assert_eq!(change(9, "", "xx").map_range(&range), 4..7);
    }

    #[test]
    fn changes_apply_one_after_another() {
        let changes = [change(8, "", "!"), change(2, "ab", "")];
        assert_eq!([0, 3, 9].map(|at| map(at, &changes)), [0, 2, 8]);
    }

    #[test]
    fn narrowing_strips_common_edges_on_char_boundaries() {
        assert_eq!(
            narrowed(change(4, "abcXYZ", "abc12XYZ"), usize::MAX),
            change(7, "", "12")
        );
        assert_eq!(narrowed(change(0, "привет", "привет"), usize::MAX), change(12, "", ""));
    }
}
