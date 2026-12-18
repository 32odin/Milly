use std::ops::RangeInclusive;

use masonry::core::{render_text, BrushIndex};
use masonry::imaging::Painter;
use masonry::kurbo::Affine;
use masonry::parley::Layout;
use masonry::peniko::Brush;

use super::*;
use crate::ui::editor::markdown;
use crate::ui::theme;

impl TextEditor {
    pub(super) fn paint_line_numbers(&self, painter: &mut Painter<'_>, shown: RangeInclusive<usize>, palette: &[Brush]) {
        if !self.line_numbers_visible() {
            return;
        }
        let Some(fonts) = self.doc.number_fonts() else { return };
        if fonts.ch <= 0.0 || fonts.digits.is_empty() {
            return;
        }
        let mut palette = palette.to_vec();
        palette[markdown::MUTED.0] = theme::current().editor_line_number_color.into();
        let baseline = |layout: &Layout<BrushIndex>| layout.lines().next().map_or(0.0, |line| f64::from(line.metrics().baseline));
        let zero = baseline(&fonts.digits[0]);
        let shift = self.shift();
        let right = shift.x - size::EDITOR_LINE_NUMBER_GAP;
        let cell = f64::from(fonts.ch);
        let count = self.doc.line_count();
        for i in shown {
            if i >= count {
                continue;
            }
            let p = self.doc.paragraph(i);
            if p.fold == Fold::Member || self.doc.bottom(i) - self.doc.top(i) <= 0.0 {
                continue;
            }
            let base = p.laid().map_or(zero, baseline);
            let y = shift.y + self.doc.origin(i).y + base - zero;
            let number = (i + 1).to_string();
            let mut x = right - cell * number.len() as f64;
            for ch in number.chars() {
                let digit = ch.to_digit(10).unwrap_or(0) as usize;
                render_text(painter, Affine::translate((x, y)), &fonts.digits[digit], &palette, true);
                x += cell;
            }
        }
    }
}
