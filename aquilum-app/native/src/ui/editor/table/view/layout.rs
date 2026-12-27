use std::collections::HashMap;

use masonry::core::BrushIndex;
use masonry::kurbo::{Point, Rect};
use masonry::parley::{Alignment, Layout};

use super::{ADD, GAP, Line, PAD_Y, STRIP, STRIP_PAD, TOP, Cell, TableView, letters};
use crate::ui::editor::document::Document;
use crate::ui::editor::table::{NARROWEST, fit_columns};
use crate::ui::editor::table::model::{Align, DEFAULT_ROW, MIN_COL, MIN_ROW, Range2, Table};
use crate::ui::scroll::bar::Span;
use crate::ui::tokens::size;

pub type Laid = (Document, Option<f64>);

pub trait Typeset {
    fn label(&mut self, text: &str) -> Layout<BrushIndex>;
    fn cell(&mut self, text: &str, align: Alignment, header: bool) -> Laid;
    fn fit(&mut self, doc: &mut Document, width: Option<f64>);
    fn coordinates(&self) -> bool {
        true
    }
}

pub trait TableLayout {
    fn alignment(&self, c: usize) -> Alignment;
    fn layout(&self, available: f64, editing: Option<((usize, usize), f64)>, print: bool, set: &mut impl Typeset) -> TableView;
}

impl TableLayout for Table {
    fn alignment(&self, c: usize) -> Alignment {
        match self.aligns[c] {
            Some(Align::Center) => Alignment::Center,
            Some(Align::Right) => Alignment::End,
            _ => Alignment::Start,
        }
    }

    fn layout(&self, available: f64, editing: Option<((usize, usize), f64)>, print: bool, set: &mut impl Typeset) -> TableView {
        let (n, m) = (self.rows(), self.cols());
        let labels = print || set.coordinates();
        let (numbers, columns, corner) = if labels {
            let numbers: Vec<Layout<BrushIndex>> = (0..n).map(|r| set.label(&(r + 1).to_string())).collect();
            let columns: Vec<Layout<BrushIndex>> = (0..m).map(|c| set.label(&letters(c))).collect();
            let corner = numbers.iter().map(|l| f64::from(l.width()) + STRIP_PAD * 2.0).fold(STRIP, f64::max);
            (numbers, columns, corner)
        } else {
            (Vec::new(), Vec::new(), 0.0)
        };
        let top = if labels { TOP } else { PAD_Y };
        let scroll_w = (available - ADD).max(STRIP * 2.0);
        let pad = size::EDITOR_TABLE_CELL_PADDING;
        let mut natural: Vec<f64> = vec![0.0; m];
        let compact: Vec<bool> = (0..m)
            .map(|c| {
                (0..n).all(|r| {
                    let region = self.region(r, c);
                    (region.top, region.left) != (r, c) || self.cells[r][c].trim().chars().count() <= 3
                })
            })
            .collect();
        let mut laid = Vec::new();
        for r in 0..n {
            for c in 0..m {
                let region = self.region(r, c);
                if (region.top, region.left) != (r, c) {
                    continue;
                }
                let (mut doc, mut width) = set.cell(&self.cells[r][c], self.alignment(c), r == 0);
                if !self.explicit && region.right == c {
                    if width.is_none() {
                        set.fit(&mut doc, None);
                        width = Some(doc.natural());
                    }
                    natural[c] = natural[c].max(width.unwrap_or(0.0) + pad * 2.0);
                }
                laid.push((r, c, region, doc, width));
            }
        }
        for w in &mut natural {
            *w = w.max(MIN_COL);
        }
        let widths = if self.explicit {
            self.widths.clone()
        } else {
            let room = scroll_w - corner - GAP - size::BORDER_1;
            let (compact_any, flex_any) = (compact.iter().any(|&c| c), compact.iter().any(|&c| !c));
            if compact_any && flex_any {
                let mut widths = vec![0.0; m];
                let mut used = 0.0;
                for c in 0..m {
                    if compact[c] {
                        widths[c] = natural[c];
                        used += widths[c];
                    }
                }
                let flex: Vec<usize> = (0..m).filter(|&c| !compact[c]).collect();
                let flex_natural: Vec<f64> = flex.iter().map(|&c| natural[c]).collect();
                let flex_widths = fit_columns(&flex_natural, (room - used).max(0.0), if print { 0.0 } else { NARROWEST });
                for (c, width) in flex.into_iter().zip(flex_widths) {
                    widths[c] = width;
                }
                widths
            } else {
                fit_columns(&natural, room, if print { 0.0 } else { NARROWEST })
            }
        };
        let mut xs = vec![0.0];
        for w in &widths {
            xs.push(xs.last().copied().unwrap_or(0.0) + w);
        }
        let layout_w = xs[m] + corner + GAP + size::BORDER_1;
        let auto_rows: Vec<bool> = self.heights.iter().map(|h| (*h - DEFAULT_ROW).abs() < 0.5).collect();
        let mut heights: Vec<f64> = self.heights.iter().enumerate().map(|(r, h)| if auto_rows[r] { MIN_ROW } else { *h }).collect();
        for (r, c, region, doc, _) in &mut laid {
            set.fit(doc, Some((xs[region.right + 1] - xs[*c] - pad * 2.0).max(1.0)));
            let edited = editing.filter(|(cell, _)| *cell == (*r, *c)).map(|(_, height)| height);
            let need = doc.height().max(edited.unwrap_or(0.0)) + pad * 2.0;
            let have: f64 = heights[*r..=region.bottom].iter().sum();
            if need > have {
                heights[region.bottom] += need - have;
            }
        }
        let mut ys = vec![0.0];
        for h in &heights {
            ys.push(ys.last().copied().unwrap_or(0.0) + h);
        }
        let cells = laid
            .into_iter()
            .map(|(row, col, region, doc, natural)| Cell { row, col, rect: Rect::new(xs[col], ys[row], xs[region.right + 1], ys[region.bottom + 1]), doc, natural })
            .collect();
        let bar = if layout_w > scroll_w { size::SCROLLBAR_WIDTH } else { 0.0 };
        TableView { model: self.clone(), height: top + ys[n] + ADD + bar + PAD_Y, top, corner, scroll_w, layout_w, xs, ys, cells, labels, columns, numbers }
    }
}

impl TableView {
    pub fn into_laid(self, laid: &mut HashMap<String, Vec<Laid>>) {
        for cell in self.cells {
            laid.entry(self.model.value(cell.row, cell.col).to_owned()).or_default().push((cell.doc, cell.natural));
        }
    }

    pub fn viewport(&self) -> Rect {
        Rect::new(self.corner, 0.0, self.scroll_w, self.height)
    }

    pub fn edge(&self) -> f64 {
        self.layout_w.min(self.scroll_w)
    }

    pub fn max_scroll(&self) -> f64 {
        (self.layout_w - self.scroll_w).max(0.0)
    }

    pub fn bar_track(&self) -> Option<Rect> {
        let bottom = self.top + self.ys[self.ys.len() - 1] + ADD;
        (self.max_scroll() > 0.0).then(|| Rect::new(0.0, bottom, self.scroll_w, bottom + size::SCROLLBAR_WIDTH))
    }

    pub fn bar_span(&self, scroll_x: f64) -> Option<Span> {
        Some(Span { track: self.bar_track()?, viewport: self.scroll_w, content: self.layout_w, offset: scroll_x })
    }

    pub(super) fn table_x(&self, scroll_x: f64) -> f64 {
        self.corner + GAP - scroll_x.clamp(0.0, self.max_scroll())
    }

    pub fn resized_line(&self, index: usize, width: f64, scroll_x: f64) -> Line {
        let delta = width - (self.xs[index + 1] - self.xs[index]);
        let max = (self.layout_w + delta - self.scroll_w).max(0.0);
        Line::Col(self.corner + GAP - scroll_x.clamp(0.0, max) + self.xs[index + 1] + delta, true)
    }

    pub fn cell_origin(&self, cell: &Cell, scroll_x: f64) -> Point {
        let pad = size::EDITOR_TABLE_CELL_PADDING;
        Point::new(self.table_x(scroll_x) + cell.rect.x0 + pad, self.top + cell.rect.y0 + pad)
    }

    pub fn cell(&self, r: usize, c: usize) -> Option<&Cell> {
        let (r, c) = self.model.anchor(r, c);
        self.cells.iter().find(|cell| cell.row == r && cell.col == c)
    }

    pub fn range_rect(&self, range: Range2, scroll_x: f64) -> Rect {
        let x = self.table_x(scroll_x);
        Rect::new(x + self.xs[range.left], self.top + self.ys[range.top], x + self.xs[range.right + 1], self.top + self.ys[range.bottom + 1])
    }

    pub fn widths(&self) -> Vec<f64> {
        self.xs.windows(2).map(|w| w[1] - w[0]).collect()
    }

    pub fn heights(&self) -> Vec<f64> {
        self.ys.windows(2).map(|w| w[1] - w[0]).collect()
    }
}
