//! Line-driven Markdown block-state walker used by background checkpoint scans.
//!
//! Rope iteration, frontmatter detection and channel/thread handling stay in
//! native; this type owns the pure "previous/current line" stepping protocol.

use crate::markdown::State;

pub struct Walker {
    state: State,
    prev: String,
    start: Option<usize>,
    at: usize,
    front: usize,
    go: bool,
}

impl Walker {
    pub fn new(from: usize, state: State, front: usize) -> Self {
        Walker { state, prev: String::new(), start: None, at: from, front, go: true }
    }

    /// Feed one line. Returns `false` when the visitor asked to stop.
    pub fn line(&mut self, line: &str, visit: &mut impl FnMut(usize, &State) -> bool) -> bool {
        if let Some(begin) = self.start.filter(|begin| *begin >= self.front) {
            self.go = visit(begin, &self.state);
            if !self.go {
                return false;
            }
            self.state.step(&self.prev, Some(line));
        }
        self.prev.clear();
        self.prev.push_str(line);
        self.start = Some(self.at);
        self.at += line.len() + 1;
        true
    }

    /// Visit the final buffered line and return the resulting block state.
    pub fn finish(&mut self, visit: &mut impl FnMut(usize, &State) -> bool) -> State {
        if self.go && self.start.is_some_and(|begin| begin >= self.front && visit(begin, &self.state)) {
            self.state.step(&self.prev, None);
        }
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(lines: &[&str], from: usize, state: State, front: usize, stop_at: Option<usize>) -> Vec<(usize, State)> {
        let mut walker = Walker::new(from, state, front);
        let mut visited = Vec::new();
        let mut visit = |start: usize, state: &State| {
            visited.push((start, *state));
            stop_at != Some(start)
        };
        for line in lines {
            if !walker.line(line, &mut visit) {
                break;
            }
        }
        let result = walker.finish(&mut visit);
        assert_eq!(result, walker.state);
        visited
    }

    #[test]
    fn lines_are_visited_with_offsets_and_the_previous_line_transition() {
        let visited = feed(&["# a", "- b", "> c"], 0, State::default(), 0, None);
        assert_eq!(visited.iter().map(|(start, _)| *start).collect::<Vec<_>>(), [0, 4, 8]);
        let mut expected = State::default();
        expected.step("# a", Some("- b"));
        assert_eq!(visited[1].1, expected);
    }

    #[test]
    fn frontmatter_prefixes_are_skipped_and_a_visitor_can_stop_early() {
        let visited = feed(&["---", "a: 1", "---", "# a"], 0, State::default(), 13, None);
        assert_eq!(visited.iter().map(|(start, _)| *start).collect::<Vec<_>>(), [13]);
        let stopped = feed(&["# a", "- b", "> c"], 0, State::default(), 0, Some(4));
        assert_eq!(stopped.iter().map(|(start, _)| *start).collect::<Vec<_>>(), [0, 4]);
    }
}
