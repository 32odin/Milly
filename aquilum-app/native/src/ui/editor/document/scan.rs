use std::sync::mpsc::Sender;

use milly_editor::document::{Batcher, Walker};

use super::super::markdown::State;

pub(super) fn walk(text: &crop::Rope, from: usize, state: State, front: usize, mut visit: impl FnMut(usize, &State) -> bool) -> State {
    let mut walker = Walker::new(from, state, front);
    crate::rope::each_line(text.byte_slice(from..), |line| walker.line(line, &mut visit));
    walker.finish(&mut visit)
}

pub(super) fn scan(rope: crop::Rope, from: usize, state: State, until: usize, tx: Sender<Vec<(usize, State)>>) {
    let front = if from == 0 { crate::frontmatter::bounds_of(&crate::rope::Text(&rope)).map_or(0, |found| found.body) } else { 0 };
    let mut batcher = Batcher::new(until);
    let mut send = |batch: Vec<(usize, State)>| tx.send(batch).is_ok();
    walk(&rope, from, state, front, |start, state| batcher.visit(start, *state, &mut send));
    batcher.finish(&mut send);
}
