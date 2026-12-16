use masonry::parley::{Alignment, AlignmentOptions};
use milly_editor::document::align;

use super::super::markdown::FrameLayout;
use super::Document;

impl Document {
    pub fn slot(&self, i: usize) -> Option<(f64, f64)> {
        self.slots.get(i).copied()
    }

    pub(super) fn seat(&mut self) {
        self.slots.clear();
        let share = match self.align {
            Alignment::Center => 0.5,
            Alignment::End => 1.0,
            _ => return,
        };
        let Some(width) = self.width.map(f64::from) else { return };
        let extent = |i: usize| {
            let p = self.paragraph(i);
            let left = p.decor().x;
            (left > 0.0, left + p.laid().map_or(0.0, |layout| f64::from(layout.width())) + p.frame.right())
        };
        let lines: Vec<(bool, f64)> = (0..self.line_count()).map(extent).collect();
        self.slots = align::fill(&lines, width, share);
        for (i, (boxed, _)) in lines.into_iter().enumerate() {
            if let Some(laid) = self.laid.get_mut(i) {
                laid.layout.align(if boxed { Alignment::Start } else { self.align }, AlignmentOptions::default());
            }
        }
    }
}
