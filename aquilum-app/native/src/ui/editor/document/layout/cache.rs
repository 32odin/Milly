use std::ops::{Range, RangeInclusive};

use masonry::core::{BrushIndex, StyleSet};
use masonry::parley::{FontContext, LayoutContext};

use milly_editor::document::ranges;
use milly_editor::document::reveal::{self, RevealLines};

use super::super::Document;
use crate::ui::editor::markdown::Block;

impl Document {
    pub fn invalidate(&mut self, offset: usize) {
        let i = self.at_offset(offset);
        self.laid.remove(i);
        self.mark(i..i + 1);
    }

    pub(in super::super) fn invalidate_all(&mut self) {
        self.laid.clear();
        self.mark(0..self.lines.count());
    }
}

impl RevealLines for Document {
    fn line_count(&self) -> usize {
        self.lines.count()
    }

    fn line_at_offset(&self, offset: usize) -> usize {
        self.at_offset(offset)
    }

    fn line_start(&self, line: usize) -> usize {
        self.start(line)
    }

    fn block(&self, line: usize) -> &Block {
        Document::block(self, line)
    }

    fn panels(&self, line: usize) -> u8 {
        self.paragraph(line).frame.panels
    }
}

impl Document {

    pub fn around(&self, i: usize, same: impl Fn(usize) -> bool, starts: impl Fn(usize) -> bool) -> (usize, usize) {
        ranges::around(self.lines.count(), i, same, starts)
    }

    pub fn code_run(&self, i: usize) -> (usize, usize) {
        let block = |j: usize| &self.blocks.get(j).1;
        self.around(i, |j| block(j).is_code(), |j| matches!(block(j), Block::Code { first: true, .. }))
    }

    pub(super) fn enter(&mut self, selection: Option<&Range<usize>>) {
        let (base, end) = self.loaded_range();
        let entered = reveal::entered_range(self, selection, base, end);
        if entered == self.entered {
            return;
        }
        for i in reveal::stale_lines(self, self.entered, entered) {
            self.laid.remove(i);
        }
        self.entered = entered;
    }

    pub fn fonts_changed(&mut self) {
        if let Some(fonts) = self.markdown.as_mut() {
            fonts.ch = 0.0;
        }
        self.embeds.clear();
        self.invalidate_all();
    }

    pub fn measured(&self) -> bool {
        self.placed && self.dirty.is_none()
    }

    pub(super) fn pinned(&self) -> Vec<usize> {
        self.pins.iter().map(|&offset| self.at_offset(offset)).collect()
    }

    pub(super) fn evict(&mut self, pinned: &[usize]) {
        let (heights, keep) = (&self.heights, self.kept());
        self.laid.retain(|i| heights.near(i, keep) || pinned.contains(&i));
    }

    pub fn ensure(&mut self, shown: RangeInclusive<usize>, fcx: &mut FontContext, lcx: &mut LayoutContext<BrushIndex>, styles: &StyleSet, selection: Option<&Range<usize>>) {
        for i in shown {
            if self.laid.get(i).is_none() {
                let laid = self.lay(i, fcx, lcx, styles, None, selection);
                let height = if self.collapses_blank(i, selection) { 0.0 } else { laid.height() };
                self.heights.set_text(i, height);
                self.laid.insert(i, laid);
            }
        }
    }
}
