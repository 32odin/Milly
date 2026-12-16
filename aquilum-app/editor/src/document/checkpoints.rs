//! Pure checkpoint tracking for background document scans.
//!
//! The native editor supplies the rope, thread and channel; this type owns the
//! point list, edit remapping, coverage and requested horizon.

use crate::markdown::State;

type Edited = ((usize, usize), isize);

fn moved(at: usize, &((from, to), delta): &Edited) -> Option<usize> {
    match at {
        at if at <= from => Some(at),
        at if at > to => Some(at.wrapping_add_signed(delta)),
        _ => None,
    }
}

#[derive(Default)]
pub struct Checkpoints {
    points: Vec<(usize, State)>,
    edits: Vec<Edited>,
    covered: usize,
    wanted: usize,
    until: usize,
    active: bool,
}

impl Checkpoints {
    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn last(&self) -> Option<(usize, State)> {
        self.points.last().copied()
    }

    pub fn wanted(&self) -> usize {
        self.wanted
    }

    pub fn request(&mut self, byte: usize) {
        self.wanted = self.wanted.max(byte);
    }

    /// Begin a scan and return the horizon it should reach.
    pub fn begin(&mut self) -> usize {
        self.edits.clear();
        self.until = self.wanted;
        self.active = true;
        self.until
    }

    pub fn active(&self) -> bool {
        self.active
    }

    /// Apply a scanned batch, remapping points through edits made while the
    /// scan was running.
    pub fn apply(&mut self, batch: Vec<(usize, State)>) {
        let edits = &self.edits;
        let mapped: Vec<(usize, State)> = batch
            .into_iter()
            .filter_map(|(at, state)| Some((edits.iter().try_fold(at, moved)?, state)))
            .collect();
        self.points.extend(mapped);
    }

    pub fn finish(&mut self) {
        self.active = false;
        self.edits.clear();
        self.covered = self.covered.max(self.until);
    }

    pub fn reached(&self, byte: usize) -> bool {
        self.covered >= byte || self.points.last().is_some_and(|&(at, _)| at >= byte)
    }

    pub fn before(&self, byte: usize) -> Option<(usize, State)> {
        let at = self.points.partition_point(|(at, _)| *at <= byte);
        at.checked_sub(1).map(|i| self.points[i])
    }

    pub fn edited(&mut self, window: (usize, usize), delta: isize) {
        let edit = (window, delta);
        self.points.retain_mut(|(at, _)| moved(*at, &edit).map(|to| *at = to).is_some());
        self.covered = moved(self.covered, &edit).unwrap_or(window.0);
        if self.active {
            self.edits.push(edit);
        }
    }

    pub fn cut(&mut self, from: usize) {
        self.active = false;
        self.points.retain(|(at, _)| *at < from);
        self.covered = self.covered.min(from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_of_a_running_scan_follow_later_edits_and_the_end_is_reached() {
        let mut points = Checkpoints::default();
        points.request(400);
        assert_eq!(points.begin(), 400);
        assert!(points.active());
        points.edited((100, 200), 5);
        points.apply(vec![(50, State::default()), (150, State::default()), (300, State::default())]);
        assert_eq!(points.len(), 2);
        assert_eq!((points.last().unwrap().0), 305);
        assert_eq!((points.before(150).unwrap().0), 50);
        assert!(!points.reached(400));
        points.finish();
        assert!(!points.active());
        assert!(points.reached(400));
    }

    #[test]
    fn cuts_keep_only_points_before_the_window_and_lower_coverage() {
        let mut points = Checkpoints::default();
        points.request(1000);
        points.begin();
        points.apply(vec![(100, State::default()), (300, State::default()), (600, State::default())]);
        points.finish();
        points.request(800);
        points.cut(400);
        assert_eq!(points.len(), 2);
        assert_eq!(points.last().unwrap().0, 300);
        assert!(points.reached(400));
        assert!(!points.reached(401));
        assert_eq!(points.before(301).unwrap().0, 300);
        assert_eq!(points.before(150).unwrap().0, 100);
        assert!(points.before(50).is_none());
    }
}
