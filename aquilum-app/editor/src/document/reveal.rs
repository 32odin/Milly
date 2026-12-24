//! Pure reveal-block selection ranges and stale-line bookkeeping.

use std::ops::Range;

use crate::markdown::{Block, Callout, Part, Reveal};

use super::ranges;

/// Line source for reveal-block entry tracking.
pub trait RevealLines {
    fn line_count(&self) -> usize;
    fn line_at_offset(&self, offset: usize) -> usize;
    fn line_start(&self, line: usize) -> usize;
    fn block(&self, line: usize) -> &Block;
    fn panels(&self, line: usize) -> u8;
}

fn unit(source: &impl RevealLines, i: usize) -> (usize, usize) {
    let header = |j: usize| {
        source.panels(j) == 1
            && matches!(
                source.block(j),
                Block::Callout {
                    kind: Callout::Typed(_),
                    ..
                }
            )
    };
    match (source.panels(i) > 0, source.block(i)) {
        (true, _) if Part::Callout.reveal() == Reveal::Block => {
            ranges::around(source.line_count(), i, |j| source.panels(j) > 0, header)
        }
        (false, Block::Code { .. }) if Part::Fence.reveal() == Reveal::Block => ranges::around(
            source.line_count(),
            i,
            |j| source.block(j).is_code(),
            |j| matches!(source.block(j), Block::Code { first: true, .. }),
        ),
        (false, Block::Heading { marker: 0, .. }) if Part::Setext.reveal() == Reveal::Block => {
            (i, (i + 1).min(source.line_count().saturating_sub(1)))
        }
        (false, Block::Underline) if Part::Setext.reveal() == Reveal::Block => {
            (i.saturating_sub(1), i)
        }
        _ => (i, i),
    }
}

/// Byte span of the reveal block(s) touched by `selection` inside the loaded
/// window `base..end`.
pub fn entered_range(
    source: &impl RevealLines,
    selection: Option<&Range<usize>>,
    base: usize,
    end: usize,
) -> Option<(usize, usize)> {
    selection
        .filter(|s| s.start <= end && base <= s.end)
        .map(|s| {
            let (first, last) = (
                unit(source, source.line_at_offset(s.start.max(base))).0,
                unit(source, source.line_at_offset(s.end.min(end))).1,
            );
            (source.line_start(first), source.line_start(last))
        })
}

/// Lines whose cached layout must be dropped because a reveal block was left.
pub fn stale_lines(
    source: &impl RevealLines,
    old: Option<(usize, usize)>,
    new: Option<(usize, usize)>,
) -> Vec<usize> {
    let mut stale = Vec::new();
    for (from, to) in [(old, new), (new, old)] {
        let Some((first, last)) = from else { continue };
        for i in source.line_at_offset(first)..=source.line_at_offset(last) {
            let kept = to.is_some_and(|(a, b)| (a..=b).contains(&source.line_start(i)));
            if !kept
                && (source.panels(i) > 0
                    || matches!(
                        source.block(i),
                        Block::Code { fence: true, .. } | Block::Underline
                    ))
            {
                stale.push(i);
            }
        }
    }
    stale
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::classify;

    struct Fake {
        lines: Vec<&'static str>,
        starts: Vec<usize>,
        blocks: Vec<(crate::markdown::Frame, Block)>,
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
                blocks: classify(lines.iter().copied()),
            }
        }
        fn line_at(&self, offset: usize) -> usize {
            self.starts
                .iter()
                .rposition(|&start| start <= offset)
                .unwrap_or(0)
        }
    }

    impl RevealLines for Fake {
        fn line_count(&self) -> usize {
            self.lines.len()
        }
        fn line_at_offset(&self, offset: usize) -> usize {
            self.line_at(offset)
        }
        fn line_start(&self, line: usize) -> usize {
            self.starts[line]
        }
        fn block(&self, line: usize) -> &Block {
            &self.blocks[line].1
        }
        fn panels(&self, line: usize) -> u8 {
            self.blocks[line].0.panels
        }
    }

    #[test]
    fn fenced_code_and_setext_headings_enter_their_whole_blocks() {
        let code = Fake::new(&["```", "let x = 1;", "```", "after"]);
        let at = code.starts[1];
        assert_eq!(
            entered_range(&code, Some(&(at..at)), 0, u32::MAX as usize),
            Some((code.starts[0], code.starts[2]))
        );
        let heading = Fake::new(&["Title", "=====", "body"]);
        assert_eq!(
            entered_range(&heading, Some(&(0..0)), 0, u32::MAX as usize),
            Some((heading.starts[0], heading.starts[1]))
        );
        assert_eq!(
            entered_range(
                &heading,
                Some(&(heading.starts[2]..heading.starts[2])),
                0,
                u32::MAX as usize
            ),
            Some((heading.starts[2], heading.starts[2]))
        );
    }

    #[test]
    fn selection_outside_loaded_window_and_stale_fenced_lines() {
        let code = Fake::new(&["```", "body", "```"]);
        assert_eq!(entered_range(&code, Some(&(0..0)), 10, 20), None);
        let old = Some((code.starts[0], code.starts[2]));
        assert_eq!(stale_lines(&code, old, None), vec![0, 2]);
        assert!(stale_lines(&code, old, old).is_empty());
    }
}
