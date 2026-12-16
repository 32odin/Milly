use milly_editor::document::window::{self, JUMP, MARGIN, SPAN_BYTES};

use super::{Document, classify, heights, lines};

impl Document {
    fn back(&self, from: usize, lines: usize) -> usize {
        let line = self.line_of(from);
        let by_bytes = self.line_of(from.saturating_sub(SPAN_BYTES));
        self.line_start(window::back_line(line, by_bytes, lines))
    }

    fn forth(&self, from: usize, lines: usize) -> usize {
        let line = self.line_of(from);
        let last = self.count() - 1;
        let by_bytes = self.line_of((from + SPAN_BYTES).min(self.len()));
        self.line_end(window::forth_line(line, by_bytes, lines, last))
    }

    pub fn y_of(&self, offset: usize) -> f64 {
        let (len, end, inner) = (self.len(), self.end(), self.heights.total());
        match window::outside_y(offset, self.base, end, len, self.above, inner, self.below) {
            Some(y) => y,
            None => self.top(self.at_offset(offset)),
        }
    }

    fn byte_at(&self, y: f64) -> usize {
        window::byte_at(y, self.base, self.end(), self.len(), self.heights.total(), self.above, self.below)
    }

    pub fn track(&mut self, view: (f64, f64)) -> bool {
        self.view = view;
        let before = (self.base, self.end(), self.entry);
        self.refresh_entry();
        self.follow();
        (self.base, self.end(), self.entry) != before
    }

    fn follow(&mut self) {
        if !self.windowed {
            return;
        }
        let (top, bottom) = self.view;
        if bottom <= top || !self.placed {
            return;
        }
        if bottom < self.above || top > self.above + self.heights.total() {
            let byte = self.byte_at(top);
            self.load(byte, Some(top));
            self.grew = true;
            return;
        }
        let (first, last, count) = (self.at_y(top), self.at_y(bottom), self.lines.count());
        if !self.grew && (first < MARGIN / 2 && self.base > 0 || count - 1 - last < MARGIN / 2 && self.end() < self.len()) {
            let a = self.back(self.start(first), MARGIN).max(self.back(self.base, JUMP));
            let b = self.forth(self.start(last), MARGIN).min(self.forth(self.end(), JUMP));
            self.reach(a, b);
            self.grew = true;
        }
    }

    pub fn growing(&self) -> bool {
        self.grew
    }

    pub fn next_frame(&mut self) -> bool {
        std::mem::take(&mut self.grew)
    }

    pub(super) fn load(&mut self, byte: usize, align: Option<f64>) {
        let start = self.line_start(self.line_of(byte.min(self.len())));
        let reach = if align.is_some() { JUMP } else { MARGIN };
        let (a, b) = if self.windowed { (self.back(start, reach), self.forth(start, reach)) } else { (0, self.len()) };
        let total = self.height();
        self.base = a;
        self.text = self.full.byte_slice(a..b).to_string();
        self.lines = lines::Lines::new(&self.text);
        let count = self.lines.count();
        self.blocks = classify::Blocks::new(count);
        self.heights = heights::Heights::new(count);
        self.laid.clear();
        self.embeds.clear();
        self.entry = self.checkpoint(a);
        (self.placed, self.anchor, self.dirty) = (false, None, Some(0..count));
        self.above = self.guess(0..a);
        self.below = self.guess(b..self.len());
        self.jump = align.map(|y| (self.lines.at(start - a), y, total));
        self.classify();
    }

    pub(super) fn aligned(&mut self) -> bool {
        let Some((line, y, total)) = self.jump.take() else { return false };
        let inner = self.heights.total();
        let (above, below) = window::aligned(self.base, self.end(), self.len(), inner, total, self.heights.top(line), y);
        self.above = above;
        self.below = below;
        true
    }

    pub(super) fn reguess(&mut self) {
        if self.windowed {
            self.above = self.guess(0..self.base);
            self.below = self.guess(self.end()..self.len());
        }
    }
}
