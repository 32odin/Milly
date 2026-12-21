//! Pure sentence boundaries for focus-on-sentence mode.

use std::ops::Range;

fn char_at(text: &str, at: usize) -> Option<char> {
    text.get(at..)?.chars().next()
}

fn closing(ch: char) -> bool {
    matches!(ch, '"' | '\'' | ')' | ']' | '}' | '»' | '”' | '’')
}

/// The sentence around a byte offset in one paragraph. A sentence ends after
/// `.`, `!`, `?` or `…` (plus following terminators/closing quotes/brackets)
/// only when followed by whitespace or the end of the paragraph. Leading
/// whitespace is excluded; text without sentence punctuation is one sentence.
pub fn around(text: &str, caret: usize) -> Range<usize> {
    if text.is_empty() {
        return 0..0;
    }
    let caret = caret.min(text.len());
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let mut start = 0usize;
    let mut at = 0usize;
    while at < text.len() {
        let Some(ch) = char_at(text, at) else { break };
        let next = at + ch.len_utf8();
        if !matches!(ch, '.' | '!' | '?' | '…') {
            at = next;
            continue;
        }
        let mut end = next;
        while let Some(other) = char_at(text, end) {
            if matches!(other, '.' | '!' | '?' | '…') {
                end += other.len_utf8();
            } else {
                break;
            }
        }
        while let Some(other) = char_at(text, end) {
            if closing(other) {
                end += other.len_utf8();
            } else {
                break;
            }
        }
        let boundary = char_at(text, end).is_none_or(char::is_whitespace);
        if boundary {
            let mut from = start;
            while let Some(space) = char_at(text, from) {
                if space.is_whitespace() {
                    from += space.len_utf8();
                } else {
                    break;
                }
            }
            if from <= end {
                ranges.push(from..end);
            }
            start = end;
        }
        at = end;
    }
    let mut from = start;
    while let Some(space) = char_at(text, from) {
        if space.is_whitespace() {
            from += space.len_utf8();
        } else {
            break;
        }
    }
    if from <= text.len() && (ranges.last().is_none_or(|last| last.end < text.len())) {
        ranges.push(from..text.len());
    }
    ranges.retain(|range| !range.is_empty());
    if ranges.is_empty() {
        return 0..text.len();
    }
    for range in &ranges {
        if caret >= range.start && caret <= range.end {
            return range.clone();
        }
    }
    for range in &ranges {
        if caret <= range.start {
            return range.clone();
        }
    }
    ranges.last().cloned().unwrap_or(0..text.len())
}

#[cfg(test)]
mod tests {
    use super::around;

    #[test]
    fn a_sentence_stops_at_terminators_followed_by_space() {
        let text = "One. Two! Three? End";
        assert_eq!(around(text, 0), 0..4);
        assert_eq!(around(text, 2), 0..4);
        assert_eq!(around(text, 6), 5..9);
        assert_eq!(around(text, 11), 10..16);
        assert_eq!(around(text, 18), 17..20);
    }

    #[test]
    fn closing_quotes_and_repeated_marks_stay_with_the_sentence() {
        let text = "Wait... \"Really?\" Yes.";
        assert_eq!(around(text, 0), 0..7);
        assert_eq!(around(text, 10), 8..17);
        assert_eq!(around(text, 18), 18..22);
    }

    #[test]
    fn cyrillic_and_a_trailing_whitespace_work() {
        let text = "  Первое предложение. Второе — ещё одно!  ";
        let second_start = text.find("Второе").unwrap();
        let second_end = text.find("одно!").unwrap() + "одно!".len();
        assert_eq!(
            around(text, text.find("Первое").unwrap()),
            2..second_start - 1
        );
        assert_eq!(
            around(text, text.find("предложение").unwrap()),
            2..second_start - 1
        );
        assert_eq!(around(text, second_start), second_start..second_end);
        assert_eq!(around(text, text.len()), second_start..second_end);
    }

    #[test]
    fn text_without_punctuation_is_one_sentence_and_empty_is_empty() {
        assert_eq!(around("just words", 4), 0..10);
        assert_eq!(around("", 0), 0..0);
        assert_eq!(around("...", 1), 0..3);
    }
}
