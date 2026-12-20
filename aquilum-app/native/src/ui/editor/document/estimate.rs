use std::ops::Range;

use milly_editor::document::estimate;

use super::{Document, Fold};

impl Document {
    pub fn line_height(&self) -> f64 {
        estimate::line_height(self.line, self.markdown.as_ref().map(|fonts| fonts.size))
    }

    fn columns(&self) -> Option<f64> {
        estimate::columns(self.width, self.markdown.as_ref().map_or(0.0, |fonts| fonts.ch))
    }

    pub(super) fn estimate(&self, line: usize, height: f64) -> f64 {
        if self.collapses_blank(line, None) {
            return 0.0;
        }
        let chars = self.text[self.lines.range(line)].chars().count();
        estimate::estimate_line(chars, self.columns(), height)
    }

    pub(super) fn guess(&self, bytes: Range<usize>) -> f64 {
        if bytes.is_empty() {
            return 0.0;
        }
        let lines = self.line_of(bytes.end) - self.line_of(bytes.start) + 1;
        let units = self.full.utf16_code_unit_of_byte(bytes.end) - self.full.utf16_code_unit_of_byte(bytes.start);
        estimate::guess_height(lines, units, self.columns(), self.line_height())
    }

    pub(super) fn estimated(&mut self, lines: Range<usize>) -> f64 {
        let line = self.line_height();
        let mut sum = 0.0;
        for i in lines {
            let height = self.estimate(i, line);
            self.heights.set_text(i, height);
            self.heights.set(i, height, Fold::None);
            sum += height;
        }
        sum
    }
}
