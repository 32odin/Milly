//! Pure line classification pass over a loaded document window.

use std::borrow::Cow;
use std::ops::Range;

use crate::markdown::{Block, Frame, State};

use super::Blocks;

/// Line source for classification: native supplies the loaded text window and
/// frontmatter fence detection while this module owns state stepping and cache
/// updates.
pub trait Source {
    fn line_count(&self) -> usize;
    fn line(&self, line: usize) -> &str;
    fn line_start(&self, line: usize) -> usize;
    fn following(&self, line: usize) -> Option<Cow<'_, str>>;
    fn front_fence(&self, line: &str) -> bool;
}

/// Classify lines from `from` until the block state stops changing at `until`.
/// Returns the line range that should be marked dirty.
pub fn classify_from(
    blocks: &mut Blocks,
    source: &impl Source,
    entry: State,
    front: usize,
    from: usize,
    until: usize,
    mut invalidated: impl FnMut(usize),
) -> Range<usize> {
    let count = source.line_count();
    let mut state = from
        .checked_sub(1)
        .and_then(|i| blocks.state(i))
        .unwrap_or(entry);
    for j in from..count {
        let line = source.line(j);
        let next = source.following(j);
        let block = if source.line_start(j) >= front {
            state.step(line, next.as_deref())
        } else if source.front_fence(line) {
            (Frame::default(), Block::Rule)
        } else {
            (Frame::default(), Block::Meta)
        };
        drop(next);
        let (changed, same) = blocks.set(j, state, block);
        if changed {
            invalidated(j);
        }
        if j + 1 >= until && same {
            return from..j + 1;
        }
    }
    from..count
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        lines: Vec<&'static str>,
        starts: Vec<usize>,
        called: std::cell::Cell<usize>,
    }

    impl Fake {
        fn new(lines: &[&'static str]) -> Self {
            let mut starts = Vec::new();
            let mut at = 0;
            for line in lines {
                starts.push(at);
                at += line.len() + 1;
            }
            Fake {
                lines: lines.to_vec(),
                starts,
                called: std::cell::Cell::new(0),
            }
        }
    }

    impl Source for Fake {
        fn line_count(&self) -> usize {
            self.lines.len()
        }
        fn line(&self, line: usize) -> &str {
            self.called.set(self.called.get() + 1);
            self.lines[line]
        }
        fn line_start(&self, line: usize) -> usize {
            self.starts[line]
        }
        fn following(&self, line: usize) -> Option<Cow<'_, str>> {
            self.lines.get(line + 1).map(|line| Cow::Borrowed(*line))
        }
        fn front_fence(&self, line: &str) -> bool {
            line == "---"
        }
    }

    #[test]
    fn frontmatter_lines_become_meta_and_rule_until_the_body_starts() {
        let fake = Fake::new(&["---", "title: x", "---", "# Head", "- item", "body"]);
        let front = fake.starts[3];
        let mut blocks = Blocks::new(fake.lines.len());
        let range = classify_from(
            &mut blocks,
            &fake,
            State::default(),
            front,
            0,
            fake.lines.len(),
            |_| {},
        );
        assert_eq!(range, 0..fake.lines.len());
        assert_eq!(blocks.get(0).1, Block::Rule);
        assert_eq!(blocks.get(1).1, Block::Meta);
        assert_eq!(blocks.get(2).1, Block::Rule);
        assert!(matches!(blocks.get(3).1, Block::Heading { level: 1, .. }));
        assert!(matches!(blocks.get(4).1, Block::Item(_)));
        assert_eq!(blocks.get(5).1, Block::Text);
    }

    #[test]
    fn classification_stops_once_state_stays_same_at_until() {
        let fake = Fake::new(&["plain", "plain", "# later"]);
        let mut blocks = Blocks::new(fake.lines.len());
        classify_from(&mut blocks, &fake, State::default(), 0, 0, 0, |_| {});
        fake.called.set(0);
        let mut changed = Vec::new();
        let range = classify_from(&mut blocks, &fake, State::default(), 0, 0, 2, |line| {
            changed.push(line)
        });
        assert_eq!(range, 0..2);
        assert_eq!(
            fake.called.get(),
            2,
            "the unchanged tail after `until` is not revisited"
        );
        assert_eq!(changed, Vec::<usize>::new());
    }

    #[test]
    fn changed_lines_are_reported_to_the_invalidator() {
        let fake = Fake::new(&["# Head", "- item", "body"]);
        let mut blocks = Blocks::new(fake.lines.len());
        let mut changed = Vec::new();
        classify_from(&mut blocks, &fake, State::default(), 0, 0, 0, |line| {
            changed.push(line)
        });
        assert_eq!(changed, vec![0, 1]);
        assert!(matches!(blocks.get(0).1, Block::Heading { level: 1, .. }));
        assert!(matches!(blocks.get(1).1, Block::Item(_)));
    }
}
