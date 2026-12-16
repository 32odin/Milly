use std::sync::mpsc::Sender;

use milly_editor::document::Walker;

use super::super::markdown::State;

const EVERY: usize = 1024;
const BATCH: usize = 64;

pub(super) fn walk(text: &crop::Rope, from: usize, state: State, front: usize, mut visit: impl FnMut(usize, &State) -> bool) -> State {
    let mut walker = Walker::new(from, state, front);
    crate::rope::each_line(text.byte_slice(from..), |line| walker.line(line, &mut visit));
    walker.finish(&mut visit)
}

pub(super) fn scan(rope: crop::Rope, from: usize, state: State, until: usize, tx: Sender<Vec<(usize, State)>>) {
    let front = if from == 0 { crate::frontmatter::bounds_of(&crate::rope::Text(&rope)).map_or(0, |found| found.body) } else { 0 };
    let (mut batch, mut lines) = (Vec::new(), 0usize);
    walk(&rope, from, state, front, |start, state| {
        if lines % EVERY == 0 {
            batch.push((start, *state));
            if start >= until {
                return false;
            }
            if batch.len() == BATCH && tx.send(std::mem::take(&mut batch)).is_err() {
                return false;
            }
        }
        lines += 1;
        true
    });
    let _ = tx.send(batch);
}
