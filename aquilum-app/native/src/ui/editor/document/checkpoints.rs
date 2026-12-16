use std::sync::mpsc::{Receiver, TryRecvError, channel};

use milly_editor::document::Checkpoints as Points;

use super::super::markdown::State;
use super::Document;
use super::scan::{scan, walk};

#[derive(Default)]
pub(super) struct Checkpoints {
    points: Points,
    rx: Option<Receiver<Vec<(usize, State)>>>,
}

impl Checkpoints {
    fn start(&mut self, rope: crop::Rope, from: usize, state: State) {
        let until = self.points.begin();
        let (tx, rx) = channel();
        self.rx = Some(rx);
        let _ = aquilum_core::threads::background("контрольные точки", move || {
            let _zone = aq_trace::zone("фон: контрольные точки разбора");
            scan(rope, from, state, until, tx);
        });
    }

    fn poll(&mut self) -> bool {
        let Some(rx) = &self.rx else { return false };
        let before = self.points.len();
        let finished = loop {
            match rx.try_recv() {
                Ok(batch) => self.points.apply(batch),
                Err(TryRecvError::Empty) => break false,
                Err(TryRecvError::Disconnected) => break true,
            }
        };
        if finished {
            self.rx = None;
            self.points.finish();
        }
        finished || self.points.len() != before
    }

    fn reached(&self, byte: usize) -> bool {
        self.points.reached(byte)
    }

    fn before(&self, byte: usize) -> Option<(usize, State)> {
        self.points.before(byte)
    }

    fn last(&self) -> Option<(usize, State)> {
        self.points.last()
    }

    fn wanted(&self) -> usize {
        self.points.wanted()
    }

    fn request(&mut self, byte: usize) {
        self.points.request(byte);
    }

    fn edited(&mut self, window: (usize, usize), delta: isize) {
        self.points.edited(window, delta);
    }

    fn cut(&mut self, from: usize) {
        self.rx = None;
        self.points.cut(from);
    }
}

impl Document {
    pub(super) fn rescan(&mut self) {
        self.points = Checkpoints::default();
    }

    fn want(&mut self, byte: usize) {
        self.points.request(byte);
        if self.windowed && self.points.rx.is_none() && !self.points.reached(self.points.wanted()) {
            let (from, state) = self.points.last().unwrap_or_default();
            self.points.start(self.full.clone(), from, state);
        }
    }

    pub(super) fn checkpoint(&mut self, byte: usize) -> State {
        self.points.poll();
        self.want(byte);
        match self.points.before(byte) {
            Some((at, state)) if self.points.reached(byte) => walk(&self.full, at, state, 0, |start, _| start < byte),
            _ => State::default(),
        }
    }

    pub(super) fn refresh_entry(&mut self) {
        if self.base == 0 || !self.points.poll() {
            return;
        }
        self.want(self.base);
        if self.points.reached(self.base) {
            let entry = self.checkpoint(self.base);
            if entry != self.entry {
                self.entry = entry;
                self.classify();
            }
        }
    }

    pub(super) fn rescan_from(&mut self, at: usize) {
        if self.windowed {
            let (from, state) = self.points.before(at).unwrap_or_default();
            self.points.cut(from);
            self.points.start(self.full.clone(), from, state);
        }
    }

    pub(super) fn checkpoints_edited(&mut self, window: (usize, usize), delta: isize, exit_changed: bool) {
        self.points.edited(window, delta);
        if exit_changed {
            self.rescan_from(window.0);
        }
    }
}
