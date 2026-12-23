//! Pure reveal-run ranges for multi-line blocks, images, callouts and plugins.
//!
//! The native editor supplies block state, quote depth, line text and plugin
//! renderer decisions through [`Lines`]; this module owns the run boundaries.

use crate::highlight::Lang;
use crate::markdown::{Block, Callout, Part, Reveal};

/// Line source used to resolve reveal runs.
pub trait Lines {
    fn line_count(&self) -> usize;
    fn block(&self, line: usize) -> &Block;
    fn quote(&self, line: usize) -> u8;
    fn is_blank(&self, line: usize) -> bool;
    fn drawn(&self, line: usize, lang: Option<Lang>) -> Option<Part>;
    fn has_resolver(&self) -> bool;
}

/// End line and reveal rule for the block run starting at `line`.
pub fn run_end(lines: &impl Lines, line: usize) -> Option<(usize, Reveal)> {
    let count = lines.line_count();
    let until = |pred: &dyn Fn(&Block) -> bool| (line..count).find(|j| pred(lines.block(*j)));
    match lines.block(line) {
        Block::Table { first: true, .. } => {
            until(&|b| matches!(b, Block::Table { last: true, .. }))
                .map(|end| (end, Part::Table.reveal()))
        }
        Block::Code {
            first: true, lang, ..
        } => {
            let part = lines.drawn(line, *lang)?;
            until(&|b| matches!(b, Block::Code { last: true, .. })).map(|end| (end, part.reveal()))
        }
        Block::Image if lines.has_resolver() => Some((line, Part::Image.reveal())),
        Block::Callout {
            kind: Callout::Book,
            ..
        } if lines.has_resolver() => {
            let mut end = line;
            let mut next = line + 1;
            while next < count {
                if is_book(lines, next) || is_quoted(lines, next) && !lines.is_blank(next) {
                    end = next;
                    next += 1;
                    continue;
                }
                let after = (next..count).find(|j| !lines.is_blank(*j));
                match after.filter(|j| is_book(lines, *j)) {
                    Some(j) => next = j,
                    None => break,
                }
            }
            Some((end, Part::Book.reveal()))
        }
        _ => None,
    }
}

/// First line of the reveal run covering `line`.
pub fn run_start(lines: &impl Lines, line: usize) -> usize {
    let covers = |head: usize| run_end(lines, head).is_some_and(|(end, _)| end >= line);
    let code = match lines.block(line) {
        Block::Code { lang, .. } if lines.drawn(line, *lang).is_some() => (0..=line)
            .rev()
            .find(|&j| matches!(lines.block(j), Block::Code { first: true, .. })),
        _ => None,
    };
    book_head(lines, line)
        .or(code.filter(|&head| covers(head)))
        .unwrap_or(line)
}

fn book_head(lines: &impl Lines, line: usize) -> Option<usize> {
    let from = (0..=line)
        .rev()
        .take_while(|&j| lines.quote(j) > 0 || lines.is_blank(j))
        .last()?;
    let mut head = (from..=line).find(|&j| is_book(lines, j))?;
    loop {
        let (end, _) = run_end(lines, head)?;
        if end >= line {
            return Some(head);
        }
        head = (end + 1..=line).find(|&j| is_book(lines, j))?;
    }
}

fn is_book(lines: &impl Lines, line: usize) -> bool {
    matches!(
        lines.block(line),
        Block::Callout {
            kind: Callout::Book,
            ..
        }
    )
}

fn is_quoted(lines: &impl Lines, line: usize) -> bool {
    lines.quote(line) > 0 && !matches!(lines.block(line), Block::Callout { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Source {
        blocks: Vec<Block>,
        quotes: Vec<u8>,
        blanks: Vec<bool>,
        resolver: bool,
        drawn: Option<Part>,
    }

    impl Lines for Source {
        fn line_count(&self) -> usize {
            self.blocks.len()
        }
        fn block(&self, line: usize) -> &Block {
            &self.blocks[line]
        }
        fn quote(&self, line: usize) -> u8 {
            self.quotes[line]
        }
        fn is_blank(&self, line: usize) -> bool {
            self.blanks[line]
        }
        fn drawn(&self, _line: usize, _lang: Option<Lang>) -> Option<Part> {
            self.drawn
        }
        fn has_resolver(&self) -> bool {
            self.resolver
        }
    }

    fn source(blocks: Vec<Block>, quotes: Vec<u8>, blanks: Vec<bool>) -> Source {
        Source {
            blocks,
            quotes,
            blanks,
            resolver: false,
            drawn: None,
        }
    }

    fn book() -> Block {
        Block::Callout {
            range: 0..0,
            kind: Callout::Book,
        }
    }

    #[test]
    fn table_and_drawn_code_runs_span_to_their_last_line() {
        let table = source(
            vec![
                Block::Text,
                Block::Table {
                    first: true,
                    last: false,
                },
                Block::Table {
                    first: false,
                    last: true,
                },
            ],
            vec![0; 3],
            vec![false; 3],
        );
        assert_eq!(run_end(&table, 1), Some((2, Reveal::Never)));
        assert_eq!(run_start(&table, 2), 2);
        assert_eq!(run_end(&table, 2), None);

        let mut code = source(
            vec![
                Block::Text,
                Block::Code {
                    first: true,
                    last: false,
                    fence: true,
                    lang: Some(Lang::Math),
                },
                Block::Code {
                    first: false,
                    last: true,
                    fence: false,
                    lang: None,
                },
            ],
            vec![0; 3],
            vec![false; 3],
        );
        assert_eq!(run_end(&code, 1), None, "undrawn code has no reveal run");
        assert_eq!(run_start(&code, 2), 2);

        code.drawn = Some(Part::Math);
        assert_eq!(run_end(&code, 1), Some((2, Reveal::Below)));
        assert_eq!(run_start(&code, 2), 1);
    }

    #[test]
    fn images_and_book_callouts_need_a_resolver() {
        let mut image = source(vec![Block::Image], vec![0], vec![false]);
        assert_eq!(run_end(&image, 0), None);
        image.resolver = true;
        assert_eq!(run_end(&image, 0), Some((0, Reveal::Above)));

        let mut book = source(
            vec![book(), book(), Block::Text, book()],
            vec![1, 1, 1, 1],
            vec![false, false, true, false],
        );
        assert_eq!(run_end(&book, 0), None);
        book.resolver = true;
        assert_eq!(
            run_end(&book, 0),
            Some((3, Reveal::Block)),
            "a quoted blank gap joins the next book line"
        );
        assert_eq!(run_start(&book, 3), 0);
    }
}
