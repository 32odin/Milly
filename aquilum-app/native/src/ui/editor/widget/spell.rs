use std::ops::{Range, RangeInclusive};

use super::*;
use crate::ui::editor::markdown;
use crate::ui::tokens::Theme;
use masonry::core::BrushIndex;
use masonry::kurbo::{BezPath, Stroke};
use masonry::parley::Layout;

impl TextEditor {
    fn spell_ready(&self) -> bool {
        self.smart.spellcheck
            && !self.single_line
            && !self.readonly
            && !self.doc.print
            && self.doc.markdown.is_some()
    }

    fn spell_paragraph(&self, p: &Paragraph<'_>) -> bool {
        p.start >= self.doc.front()
            && p.fold == Fold::None
            && p.embed.is_none()
            && !p.block.is_code()
    }

    pub(super) fn spell_range_at(&self, point: Point) -> Option<(usize, usize)> {
        if !self.spell_ready() {
            return None;
        }
        let (offset, _) = self.hit(point);
        let p = self.doc.paragraph(self.doc.at_offset(offset));
        if !self.spell_paragraph(&p) {
            return None;
        }
        let text = self.doc.slice(p.range());
        let range = crate::spellcheck::misspelled_at(text, offset.saturating_sub(p.start))?;
        Some((p.start + range.start, p.start + range.end))
    }

    pub fn spell_suggestions(&self, range: (usize, usize)) -> Vec<String> {
        if range.0 >= range.1 || range.1 > self.doc.len() {
            return Vec::new();
        }
        let word = self.doc.copy(range.0..range.1);
        crate::spellcheck::suggestions(&word).unwrap_or_default()
    }

    pub fn replace_range(this: &mut WidgetMut<'_, Self>, range: Range<usize>, text: &str) {
        this.widget.replace(range, text, Kind::Other);
        Self::edited(this);
    }

    pub(super) fn paint_spellcheck(
        &self,
        painter: &mut Painter<'_>,
        shown: RangeInclusive<usize>,
        tm: &Theme,
    ) {
        if !self.spell_ready() {
            return;
        }
        for i in shown {
            let p = self.doc.paragraph(i);
            if !self.spell_paragraph(&p) {
                continue;
            }
            let Some(layout) = p.laid() else { continue };
            let text = self.doc.slice(p.range());
            let ranges = crate::spellcheck::misspellings(text);
            if ranges.is_empty() {
                continue;
            }
            let origin = self.shift() + self.doc.origin(i);
            for range in ranges {
                self.paint_spell_range(painter, layout, origin, range, tm);
            }
        }
    }

    fn paint_spell_range(
        &self,
        painter: &mut Painter<'_>,
        layout: &Layout<BrushIndex>,
        origin: Vec2,
        range: Range<usize>,
        tm: &Theme,
    ) {
        let amplitude = size::BORDER_1 * 1.25;
        let step = size::SPACE_4;
        let offset = size::BORDER_1 * 1.5;
        for (bounds, _) in markdown::range_rects(layout, range.start, range.end) {
            let rect = bounds + origin;
            if rect.x1 - rect.x0 < 1.0 {
                continue;
            }
            let y = rect.y1 + offset;
            let mut path = BezPath::new();
            path.move_to((rect.x0, y));
            let mut x = rect.x0;
            let mut up = true;
            while x < rect.x1 {
                x = (x + step).min(rect.x1);
                path.line_to((x, if up { y - amplitude } else { y + amplitude }));
                up = !up;
            }
            painter
                .stroke(&path, &Stroke::new(size::BORDER_1), tm.text_danger)
                .draw();
        }
    }
}
