//! Pure batching policy for background checkpoint scans.
//!
//! The native editor owns rope traversal, frontmatter detection and channels;
//! this type decides when a visited line becomes a checkpoint and when the
//! current batch is flushed.

use crate::markdown::State;

const EVERY: usize = 1024;
const BATCH: usize = 64;

pub struct Batcher {
    batch: Vec<(usize, State)>,
    lines: usize,
    until: usize,
}

impl Batcher {
    pub fn new(until: usize) -> Self {
        Batcher { batch: Vec::new(), lines: 0, until }
    }

    /// Record one visited line. Returns `false` when the scan should stop.
    pub fn visit(&mut self, start: usize, state: State, send: &mut impl FnMut(Vec<(usize, State)>) -> bool) -> bool {
        if self.lines.is_multiple_of(EVERY) {
            self.batch.push((start, state));
            if start >= self.until {
                return false;
            }
            if self.batch.len() == BATCH && !send(std::mem::take(&mut self.batch)) {
                return false;
            }
        }
        self.lines += 1;
        true
    }

    /// Flush the final partial batch (even when empty, matching the scan
    /// protocol where the receiver uses channel closure to finish).
    pub fn finish(self, send: &mut impl FnMut(Vec<(usize, State)>) -> bool) {
        let _ = send(self.batch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_the_requested_horizon_and_flushes_the_final_batch() {
        let mut batcher = Batcher::new(0);
        let mut sent = Vec::new();
        let mut send = |batch: Vec<(usize, State)>| {
            sent.push(batch);
            true
        };
        assert!(!batcher.visit(0, State::default(), &mut send));
        batcher.finish(&mut send);
        drop(send);
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].len(), 1);
        assert_eq!(sent[0][0].0, 0);
    }

    #[test]
    fn every_1024th_line_is_kept_and_64_points_flush_a_batch() {
        let mut batcher = Batcher::new(usize::MAX);
        let mut batches = Vec::new();
        let mut send = |batch: Vec<(usize, State)>| {
            batches.push(batch);
            true
        };
        for line in 0..=(63 * EVERY) {
            assert!(batcher.visit(line, State::default(), &mut send));
        }
        batcher.finish(&mut send);
        drop(send);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].len(), BATCH);
        assert_eq!(batches[0].first().unwrap().0, 0);
        assert_eq!(batches[0].last().unwrap().0, 63 * EVERY);
        assert!(batches[1].is_empty());
    }

    #[test]
    fn a_failed_send_stops_the_scan() {
        let mut batcher = Batcher::new(usize::MAX);
        let mut send = |_| false;
        let mut alive = true;
        for line in 0..=(63 * EVERY) {
            alive = batcher.visit(line, State::default(), &mut send);
            if !alive {
                break;
            }
        }
        assert!(!alive);
    }
}
