//! Pure caret/text-offset editing primitives shared with the editor widget.
//!
//! Layout-dependent hit-testing and visual stepping stay in native.

use std::ops::Range;

use unicode_segmentation::{GraphemeCursor, UnicodeSegmentation};

const AROUND: usize = 1900;
const MARGIN: usize = 400;

pub fn on_boundary(text: &str, index: usize) -> bool {
    GraphemeCursor::new(index, text.len(), true).is_boundary(text, 0).unwrap_or(true)
}

pub fn nearest_boundary(text: &str, index: usize) -> usize {
    let index = index.min(text.len());
    if on_boundary(text, index) {
        return index;
    }
    let before = GraphemeCursor::new(index, text.len(), true).prev_boundary(text, 0).ok().flatten().unwrap_or(0);
    let after = GraphemeCursor::new(index, text.len(), true).next_boundary(text, 0).ok().flatten().unwrap_or(text.len());
    if index - before <= after - index { before } else { after }
}

fn reach<'a>(parts: impl Iterator<Item = &'a str>) -> usize {
    let mut len = 0;
    for part in parts {
        len += part.len();
        if !part.chars().all(char::is_whitespace) {
            break;
        }
    }
    len
}

pub fn erase(text: &str, at: usize, forward: bool, word: bool) -> Range<usize> {
    let at = text.floor_char_boundary(at);
    let (before, after) = text.split_at(at);
    if forward {
        let len = if word { reach(after.split_word_bounds()) } else { reach(after.graphemes(true).take(1)) };
        at..at + len
    } else {
        let len = if word { reach(before.split_word_bounds().rev()) } else { reach(before.graphemes(true).rev().take(1)) };
        at - len..at
    }
}

/// Compute the document range removed by backspace/delete, falling back to a
/// single byte at a line boundary when the line-local erase is empty.
pub fn erase_range(line: &str, line_start: usize, at: usize, forward: bool, word: bool, len: usize) -> Range<usize> {
    let local = erase(line, at.saturating_sub(line_start), forward, word);
    match (local.is_empty(), forward) {
        (false, _) => line_start + local.start..line_start + local.end,
        (true, true) => at..(at + 1).min(len),
        (true, false) => at.saturating_sub(1)..at.min(len),
    }
}

pub fn around(selection: Range<usize>, before: usize, after: usize, len: usize, floor: impl Fn(usize) -> usize) -> [Range<usize>; 2] {
    [floor(selection.start.saturating_sub(before))..selection.start, selection.end..floor((selection.end + after).min(len))]
}

/// Choose a surrounding-text window around the caret, keeping `base` stable
/// while the caret stays inside its margins.
pub fn excerpt(len: usize, caret: usize, anchor: usize, base: Option<usize>, floor: impl Fn(usize) -> usize) -> (Range<usize>, usize, usize) {
    let fits = |base: usize| base <= caret && (base == 0 || caret >= base + MARGIN) && (caret + MARGIN <= base + 2 * AROUND || base + 2 * AROUND >= len);
    let start = floor(base.filter(|&base| fits(base)).unwrap_or(caret.saturating_sub(AROUND)));
    let end = floor((start + 2 * AROUND).min(len));
    let local = |at: usize| at.clamp(start, end) - start;
    (start..end, local(caret), local(anchor))
}

#[cfg(test)]
mod tests {
    use super::{around, erase, erase_range, excerpt};

    #[test]
    fn one_character_goes_whole_in_either_direction() {
        let text = "a👨‍👩‍👧b";
        assert_eq!(erase(text, 1, true, false), 1..19);
        assert_eq!(erase(text, 19, false, false), 1..19);
        assert_eq!(erase(text, 0, false, false), 0..0);
        assert_eq!(erase(text, text.len(), true, false), text.len()..text.len());
    }

    #[test]
    fn a_word_takes_its_spaces_on_the_side_it_goes() {
        assert_eq!(erase("раз два три", 20, false, true), 14..20);
        assert_eq!(erase("раз два три ", 21, false, true), 14..21);
        assert_eq!(erase("раз два три", 0, true, true), 0..6);
        assert_eq!(erase("раз два три", 6, true, true), 6..13);
        assert_eq!(erase("раз, два", 8, false, true), 6..8);
        assert_eq!(erase("раз два", 0, false, true), 0..0);
    }

    #[test]
    fn an_offset_off_the_text_or_inside_a_letter_is_floored() {
        assert_eq!(erase("ab", 9, false, false), 1..2);
        assert_eq!(erase("яб", 1, true, false), 0..2);
    }
    #[test]
    fn erase_range_maps_line_local_erase_and_boundary_fallback() {
        assert_eq!(erase_range("abc", 10, 12, false, false, 13), 11..12);
        assert_eq!(erase_range("abc", 10, 10, false, false, 13), 9..10);
        assert_eq!(erase_range("abc", 10, 13, true, false, 13), 13..13);
        assert_eq!(erase_range("", 10, 10, true, false, 10), 10..10);
    }

    #[test]
    fn around_and_excerpt_keep_offsets_local_to_the_window() {
        assert_eq!(around(6..8, 2, 3, 10, |at| at), [4..6, 8..10]);
        assert_eq!(around(1..2, 5, 5, 10, |at| at), [0..1, 2..7]);
        let (range, caret, anchor) = excerpt(10_000, 5000, 3000, None, |at| at);
        assert_eq!((range, caret, anchor), (3100..6900, 1900, 0));
        let (range, caret, anchor) = excerpt(10_000, 5000, 3000, Some(3000), |at| at);
        assert_eq!((range, caret, anchor), (3000..6800, 2000, 0));
        let (range, caret, anchor) = excerpt(300, 100, 250, None, |at| at.min(300));
        assert_eq!((range, caret, anchor), (0..300, 100, 250));
    }
}
