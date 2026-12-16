//! Per-line interned block classification cache.
//!
//! Stores compact ids for the block/state pair of each line while keeping
//! repeated values deduplicated in two interning tables.

use std::collections::HashMap;
use std::hash::Hash;
use std::ops::RangeInclusive;

use foldhash::fast::FixedState;

use crate::markdown::{Block, Frame, State};

struct Interned<T> {
    list: Vec<T>,
    ids: HashMap<T, u32, FixedState>,
    last: u32,
}

impl<T: Clone + Eq + Hash> Interned<T> {
    fn new(first: T) -> Self {
        let mut ids = HashMap::default();
        ids.insert(first.clone(), 0);
        Interned { list: vec![first], ids, last: 0 }
    }

    fn id(&mut self, value: T) -> u32 {
        if self.list[self.last as usize] != value {
            self.last = match self.ids.get(&value) {
                Some(&id) => id,
                None => {
                    self.list.push(value.clone());
                    self.ids.insert(value, (self.list.len() - 1) as u32);
                    (self.list.len() - 1) as u32
                }
            };
        }
        self.last
    }
}

pub struct Blocks {
    states: Vec<u32>,
    kinds: Vec<u32>,
    state_ids: Interned<State>,
    block_ids: Interned<(Frame, Block)>,
}

impl Blocks {
    pub fn new(count: usize) -> Self {
        Blocks {
            states: vec![u32::MAX; count],
            kinds: vec![0; count],
            state_ids: Interned::new(State::default()),
            block_ids: Interned::new((Frame::default(), Block::Text)),
        }
    }

    pub fn get(&self, line: usize) -> &(Frame, Block) {
        &self.block_ids.list[self.kinds[line] as usize]
    }

    pub fn state(&self, line: usize) -> Option<State> {
        self.state_ids.list.get(self.states[line] as usize).copied()
    }

    /// Store a line classification; returns `(block_changed, state_same)`.
    pub fn set(&mut self, line: usize, state: State, block: (Frame, Block)) -> (bool, bool) {
        let (state, kind) = (self.state_ids.id(state), self.block_ids.id(block));
        let changed = std::mem::replace(&mut self.kinds[line], kind) != kind;
        let same = std::mem::replace(&mut self.states[line], state) == state;
        (changed, same)
    }

    pub fn splice(&mut self, lines: RangeInclusive<usize>, count: usize) {
        self.states.splice(lines.clone(), std::iter::repeat_n(u32::MAX, count));
        self.kinds.splice(lines, std::iter::repeat_n(0, count));
    }

    pub fn drop_front(&mut self, lines: usize) {
        self.states.drain(..lines);
        self.kinds.drain(..lines);
    }

    pub fn truncate(&mut self, keep: usize) {
        self.states.truncate(keep);
        self.kinds.truncate(keep);
    }

    pub fn extend(&mut self, count: usize) {
        self.states.extend(std::iter::repeat_n(u32::MAX, count));
        self.kinds.extend(std::iter::repeat_n(0, count));
    }

    pub fn prepend(&mut self, count: usize) {
        self.states.splice(0..0, std::iter::repeat_n(u32::MAX, count));
        self.kinds.splice(0..0, std::iter::repeat_n(0, count));
    }

    pub fn bytes(&self) -> usize {
        (self.states.capacity() + self.kinds.capacity()) * 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_blocks_share_interned_ids_and_resize_columns() {
        let mut blocks = Blocks::new(3);
        let state = State::default();
        let mut next = state;
        let item = next.step("- a", None);
        let text = (Frame::default(), Block::Text);
        assert_eq!(blocks.get(0), &text);
        assert_eq!(blocks.state(0), None);
        let (changed, same) = blocks.set(0, state, item.clone());
        assert!(changed && !same);
        assert_eq!(blocks.get(0), &item);
        assert_eq!(blocks.state(0), Some(state));
        let (changed, same) = blocks.set(0, state, item.clone());
        assert!(!changed && same);
        blocks.set(1, state, text.clone());
        blocks.prepend(2);
        assert_eq!(blocks.get(2), &item);
        assert_eq!(blocks.get(3), &text);
        blocks.drop_front(2);
        assert_eq!(blocks.get(1), &text);
        blocks.truncate(1);
        blocks.extend(2);
        assert_eq!(blocks.get(1), &text);
        assert_eq!(blocks.state(1), None);
        blocks.splice(0..=0, 2);
        assert_eq!(blocks.get(2), &text);
        assert_eq!(blocks.state(2), None);
    }
}
