mod blocks;
mod code;
mod guides;

use std::ops::{Range, RangeInclusive};

use masonry::core::render_text;
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Rect, Vec2};
use masonry::parley::{Affinity, Cursor};
use masonry::peniko::{Brush, Color};

use super::document::{Document, Embed, Fold};
use super::embed::MediaOverlay;
use super::markdown;
use super::markdown::FrameLayout;
use super::table::Overlay;

pub(super) use code::Code;

pub type Clips = Vec<(RangeInclusive<usize>, Rect)>;

pub trait Chrome {
    fn code_button(&self, _start: usize) -> Option<(bool, bool)> {
        None
    }

    fn block_bar(&self, _painter: &mut Painter<'_>, _start: usize) {}

    /// Local 0-based Mermaid body line under the caret, when the caret is inside `body`.
    fn source_line(&self, _body: &RangeInclusive<usize>) -> Option<usize> {
        None
    }

    /// Local line of the Mermaid element currently hovered inside the diagram.
    fn source_hover(&self, _start: usize) -> Option<usize> {
        None
    }
}

impl Chrome for () {}

pub struct FocusView {
    pub line: usize,
    pub range: Option<Range<usize>>,
}

pub struct Sheet<'a> {
    pub doc: &'a Document,
    pub shift: Vec2,
    pub width: f64,
    pub shown: (f64, f64),
    pub chrome: &'a dyn Chrome,
    pub guides: bool,
    pub focus: Option<FocusView>,
}

impl<'a> Sheet<'a> {
    fn texts(&self, range: RangeInclusive<usize>) -> impl Iterator<Item = usize> + 'a {
        let doc = self.doc;
        range.filter(move |&i| {
            let p = doc.paragraph(i);
            p.laid().is_some() && !matches!((p.fold, &p.embed), (Fold::Member, _) | (Fold::Head, Some(_)))
        })
    }

    pub fn embeds(&self, range: RangeInclusive<usize>) -> impl Iterator<Item = (usize, f64, &'a Embed)> + 'a {
        let doc = self.doc;
        doc.placed(range).filter_map(move |(i, top, _)| {
            let p = doc.paragraph(i);
            match (p.fold, p.embed) {
                (Fold::Head | Fold::Above, Some(embed)) => Some((i, top, embed)),
                _ => None,
            }
        })
    }

    pub(super) fn edges(&self, i: usize) -> (f64, f64) {
        let (left, width) = self.doc.slot(i).unwrap_or((0.0, self.width));
        (self.shift.x + left, self.shift.x + left + width)
    }

    pub fn embed_x(&self, i: usize) -> f64 {
        self.shift.x + self.doc.paragraph(i).embed.map_or(0.0, |embed| embed.x)
    }

    pub fn under(&self, painter: &mut Painter<'_>, range: RangeInclusive<usize>, palette: &[Brush]) -> Clips {
        if self.doc.markdown.is_none() {
            return Vec::new();
        }
        let clips = self.blocks(painter, *range.start(), *range.end(), palette);
        for i in self.texts(range) {
            self.backdrop(painter, i);
        }
        clips
    }

    fn line(&self, painter: &mut Painter<'_>, clips: &Clips, i: usize, palette: &[Brush]) {
        clipped(painter, clips, i, |painter| {
            render_text(
                painter,
                Affine::translate(self.shift + self.doc.origin(i)),
                self.doc.paragraph(i).layout(),
                palette,
                true,
            );
        });
    }

    pub fn over(&self, painter: &mut Painter<'_>, clips: &Clips, range: RangeInclusive<usize>, palette: &[Brush]) {
        let dimmed = self.focus.as_ref().map(|_| dim_palette(palette));
        for i in self.texts(range) {
            let focused = self.focus.as_ref().filter(|focus| i == focus.line);
            if self.doc.markdown.is_some() {
                self.marks(painter, i, if focused.is_some() { palette } else { dimmed.as_deref().unwrap_or(palette) });
            }
            if let Some(local) = focused.and_then(|focus| focus.range.as_ref()) {
                let origin = self.shift + self.doc.origin(i);
                let layout = self.doc.paragraph(i).layout();
                let dim = dimmed.as_deref().unwrap_or(palette);
                clipped(painter, clips, i, |painter| {
                    render_text(painter, Affine::translate(origin), layout, dim, true);
                    for (bounds, _) in markdown::range_rects(layout, local.start, local.end) {
                        painter.push_fill_clip(bounds + origin);
                        render_text(painter, Affine::translate(origin), layout, palette, true);
                        painter.pop_clip();
                    }
                });
                continue;
            }
            let fill = if focused.is_some() { palette } else { dimmed.as_deref().unwrap_or(palette) };
            self.line(painter, clips, i, fill);
        }
    }

    pub fn range(&self, painter: &mut Painter<'_>, clips: &Clips, shown: RangeInclusive<usize>, range: Range<usize>, color: Color) {
        for i in shown {
            let p = self.doc.paragraph(i);
            if p.start > range.end || p.end() < range.start {
                continue;
            }
            if p.fold == Fold::Head && p.embed.is_some() && range.start <= p.start && self.doc.folded_end(i) <= range.end {
                let right = self.edges(i).1 - p.frame.right();
                painter.fill(Rect::new(self.embed_x(i), self.shift.y + self.doc.top(i), right, self.shift.y + self.doc.bottom(i)), color).draw();
            }
            if matches!(p.fold, Fold::Head | Fold::Member) || p.laid().is_none() {
                continue;
            }
            let origin = self.shift + self.doc.origin(i);
            let layout = p.layout();
            let a = range.start.max(p.start) - p.start;
            let b = range.end.min(p.end()) - p.start;
            clipped(painter, clips, i, |painter| {
                for (bounds, _) in markdown::range_rects(layout, a, b) {
                    painter.fill(bounds + origin, color).draw();
                }
            });
            if range.end > p.end() && b == p.len as usize {
                let end = Cursor::from_byte_index(layout, p.len as usize, Affinity::Upstream).geometry(layout, 1.0);
                painter.fill(Rect::new(end.x0, end.y0, end.x0 + 8.0, end.y1) + origin, color).draw();
            }
        }
    }

    pub fn paint(&self, painter: &mut Painter<'_>, palette: &[Brush], found: impl Iterator<Item = Range<usize>>, color: Color) {
        let Some(last) = self.doc.line_count().checked_sub(1) else { return };
        let clips = self.under(painter, 0..=last, palette);
        for range in found {
            self.range(painter, &clips, 0..=last, range, color);
        }
        for (i, top, embed) in self.embeds(0..=last) {
            embed.view.paint(painter, self.embed_x(i), self.shift.y + top, palette, &Overlay { print: self.doc.print, ..Default::default() }, &MediaOverlay::default(), None);
        }
        self.over(painter, &clips, 0..=last, palette);
    }
}

fn dim_palette(palette: &[Brush]) -> Vec<Brush> {
    const FOCUS_DIM: f32 = 0.32;
    palette
        .iter()
        .map(|brush| match brush {
            Brush::Solid(color) => Brush::Solid(color.multiply_alpha(FOCUS_DIM)),
            other => other.clone(),
        })
        .collect()
}

pub fn clipped(painter: &mut Painter<'_>, clips: &Clips, i: usize, paint: impl FnOnce(&mut Painter<'_>)) {
    let clip = clips.iter().find(|(lines, _)| lines.contains(&i)).map(|(_, clip)| *clip);
    if let Some(clip) = clip {
        painter.push_fill_clip(clip);
    }
    paint(painter);
    if clip.is_some() {
        painter.pop_clip();
    }
}
