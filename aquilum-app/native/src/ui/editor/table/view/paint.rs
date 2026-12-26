use masonry::core::{BrushIndex, render_text};
use masonry::imaging::{PaintSink, Painter};
use masonry::kurbo::{Affine, Axis, BezPath, Point, Rect, RoundedRect, Stroke, Vec2};
use masonry::parley::Layout;
use masonry::peniko::Brush;

use super::{ADD, Hit, Line, Overlay, PAD_Y, PLUS, STRIP, TableView};
use crate::ui::editor::embed::panel;
use crate::ui::editor::sheet::Sheet;
use crate::ui::scroll::bar::{Scrollbar, Span};
use crate::ui::theme;
use crate::ui::tokens::size;

impl TableView {
    pub fn paint(&self, painter: &mut Painter<'_>, x: f64, y: f64, palette: &[Brush], overlay: &Overlay) {
        let tm = theme::current();
        let width = if overlay.print { self.layout_w - self.corner } else { self.scroll_w + ADD };
        panel::frame(painter, Rect::new(x, y, x + width, y + self.height), false);
        let x = if overlay.print { x - self.corner } else { x };
        let s = overlay.scroll_x;
        let n = self.ys.len() - 1;
        let m = self.xs.len() - 1;
        let tx = self.table_x(s);
        let bottom = self.top + self.ys[n];
        let stroke = Stroke::new(size::BORDER_1);
        let hover = if overlay.editing.is_some() { None } else { overlay.hover };
        let active_col = |c: usize| matches!(hover, Some(Hit::Column(cc) | Hit::Cell(_, cc, _)) if cc == c);
        let active_row = |r: usize| matches!(hover, Some(Hit::Row(rr) | Hit::Cell(rr, _, _)) if rr == r);
        let band = |r: usize| Rect::new(tx + self.xs[0], self.top + self.ys[r], tx + self.xs[m], self.top + self.ys[r + 1]);
        let paint_rect = |painter: &mut Painter<'_>, rect: Rect, color: masonry::peniko::Color| {
            painter.fill(rect + Vec2::new(x, y), color).draw();
        };
        painter.push_fill_clip(self.viewport() + Vec2::new(x, y));
        if let Some(&first) = self.ys.get(1) {
            paint_rect(painter, Rect::new(tx + self.xs[0], self.top, tx + self.xs[m], self.top + first), tm.editor_table_header_bg);
        }
        for r in 1..n {
            if r % 2 == 0 {
                paint_rect(painter, band(r), tm.bg_surface_subtle);
            }
        }
        match hover {
            Some(Hit::Cell(r, _, _) | Hit::Row(r)) if r < n => paint_rect(painter, band(r), tm.bg_surface_hover),
            Some(Hit::Column(c)) if c < m => paint_rect(painter, Rect::new(tx + self.xs[c], self.top, tx + self.xs[c + 1], self.top + self.ys[n]), tm.bg_surface_hover),
            _ => {}
        }
        if !overlay.print && self.labels {
            for (c, label) in self.columns.iter().enumerate() {
                let rect = Rect::new(tx + self.xs[c], PAD_Y, tx + self.xs[c + 1], PAD_Y + STRIP) + Vec2::new(x, y);
                header(painter, rect, label, active_col(c).then_some(tm.bg_surface_hover), palette);
            }
        }
        let mut seen = 0;
        for cell in &self.cells {
            let r = Rect::new(tx + cell.rect.x0, self.top + cell.rect.y0, tx + cell.rect.x1, self.top + cell.rect.y1);
            let px = Rect::new(x + r.x0.round() + 0.5, y + r.y0.round() + 0.5, x + r.x1.round() + 0.5, y + r.y1.round() + 0.5);
            painter.stroke(px, &stroke, tm.border_subtle).draw();
            let found: Vec<_> = overlay.search.iter().flat_map(|search| search.ranges(self.model.value(cell.row, cell.col), &mut seen)).collect();
            if overlay.editing != Some((cell.row, cell.col)) {
                let sheet = Sheet { doc: &cell.doc, shift: Vec2::new(x, y) + self.cell_origin(cell, s).to_vec2(), width: cell.rect.width() - 2.0 * size::EDITOR_TABLE_CELL_PADDING, shown: (f64::NEG_INFINITY, f64::INFINITY), chrome: &(), guides: overlay.guides, focus: None };
                sheet.paint(painter, palette, found.into_iter(), tm.search_match_bg);
            }
        }
        if let Some(range) = overlay.selection {
            let r = self.range_rect(range, s) + Vec2::new(x, y);
            painter.fill(r, tm.editor_table_selection_bg).draw();
            painter.stroke(r.inset(-1.0), &Stroke::new(2.0), tm.border_accent).draw();
        }
        painter.pop_clip();
        if !overlay.print && self.labels {
            painter.with_fill_clip(Rect::new(x, y + self.top, x + self.corner, y + bottom), |painter| {
                for (r, label) in self.numbers.iter().enumerate() {
                    let rect = Rect::new(0.0, self.top + self.ys[r], self.corner, self.top + self.ys[r + 1]) + Vec2::new(x, y);
                    header(painter, rect, label, active_row(r).then_some(tm.bg_surface_hover), palette);
                }
            });
        }
        if overlay.hovered {
            let row = Rect::new(x, y + bottom, x + self.edge(), y + bottom + ADD);
            let col = Rect::new(x + self.edge(), y + PAD_Y, x + self.edge() + ADD, y + bottom);
            for band in [row, col] {
                painter.fill(band, tm.editor_table_add_bg).draw();
                painter.stroke(band.inset(-0.5), &stroke, tm.editor_table_add_border).draw();
                plus(painter, band.center(), tm.icon_faint);
            }
        }
        if let Some(span) = self.bar_span(s).filter(|_| !overlay.print) {
            let mut bar = Scrollbar::new(Axis::Horizontal);
            bar.set_hovered(overlay.bar_active);
            bar.paint(painter, &Span { track: span.track + Vec2::new(x, y), ..span });
        }
        let (valid, invalid) = (tm.bg_accent, tm.text_muted.multiply_alpha(0.6));
        let line = if overlay.line == Line::None { overlay.hover.map_or(Line::None, |hit| self.border_line(hit, s)) } else { overlay.line };
        match line {
            Line::Row(ly, ok) => painter.fill(RoundedRect::new(x, y + ly - 1.0, x + self.edge(), y + ly + 1.0, 1.0), if ok { valid } else { invalid }).draw(),
            Line::Col(lx, ok) if lx >= self.corner && lx <= self.scroll_w => painter.fill(RoundedRect::new(x + lx - 1.0, y + PAD_Y, x + lx + 1.0, y + bottom, 1.0), if ok { valid } else { invalid }).draw(),
            Line::Col(..) | Line::None => {}
        }
    }
}

fn header(painter: &mut Painter<'_, impl PaintSink + ?Sized>, rect: Rect, label: &Layout<BrushIndex>, hover: Option<masonry::peniko::Color>, palette: &[Brush]) {
    if let Some(color) = hover {
        painter.fill(RoundedRect::from_rect(rect, size::RADIUS_SM), color).draw();
    }
    let at = Affine::translate((rect.center().x - f64::from(label.width()) / 2.0, rect.center().y - f64::from(label.height()) / 2.0));
    render_text(painter, at, label, palette, true);
}

fn plus(painter: &mut Painter<'_>, c: Point, color: masonry::peniko::Color) {
    let h = PLUS / 2.0 - 2.0;
    let mut path = BezPath::new();
    path.move_to((c.x - h, c.y));
    path.line_to((c.x + h, c.y));
    path.move_to((c.x, c.y - h));
    path.line_to((c.x, c.y + h));
    painter.stroke(&path, &Stroke::new(1.5).with_caps(masonry::kurbo::Cap::Round), color).draw();
}
