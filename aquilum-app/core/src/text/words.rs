//! Count words in a note, across rope chunk boundaries.
//!
//! A word is a run of non-whitespace that contains at least one alphanumeric
//! character, so Markdown markers such as `#`, `---` or `>` are not words.

/// Average adult reading speed used for the optional reading-time hint.
pub const READING_WORDS_PER_MINUTE: usize = 200;

/// Estimated reading time in whole minutes, rounded up (0 words -> 0).
pub fn reading_minutes(words: usize) -> usize {
    words.div_ceil(READING_WORDS_PER_MINUTE)
}

#[derive(Default)]
pub struct Counter {
    in_word: bool,
    word: bool,
    count: usize,
}

impl Counter {
    pub fn push(&mut self, text: &str) {
        for ch in text.chars() {
            if ch.is_whitespace() {
                self.finish_word();
            } else {
                self.in_word = true;
                self.word |= ch.is_alphanumeric();
            }
        }
    }

    pub fn finish(mut self) -> usize {
        self.finish_word();
        self.count
    }

    fn finish_word(&mut self) {
        if self.in_word && self.word {
            self.count += 1;
        }
        self.in_word = false;
        self.word = false;
    }
}

#[cfg(test)]
mod tests {
    use super::Counter;

    fn count(text: &str) -> usize {
        let mut counter = Counter::default();
        counter.push(text);
        counter.finish()
    }

    #[test]
    fn markdown_markers_are_not_words() {
        assert_eq!(count("# Заголовок\n\n**жирный** и `код`\n---\n> цитата"), 5);
    }

    #[test]
    fn a_word_split_between_chunks_is_still_one_word() {
        let mut counter = Counter::default();
        for chunk in ["# Заго", "ловок\n**жир", "ный**"] {
            counter.push(chunk);
        }
        assert_eq!(counter.finish(), 2);
    }

    #[test]
    fn punctuation_only_is_empty() {
        assert_eq!(count("--- *** > #"), 0);
    }

    #[test]
    fn reading_time_rounds_up_at_two_hundred_words_per_minute() {
        assert_eq!(super::reading_minutes(0), 0);
        assert_eq!(super::reading_minutes(1), 1);
        assert_eq!(super::reading_minutes(200), 1);
        assert_eq!(super::reading_minutes(201), 2);
        assert_eq!(super::reading_minutes(1000), 5);
    }
}
