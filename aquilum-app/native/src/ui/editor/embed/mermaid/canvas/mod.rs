mod card;
mod math;
mod pen;
mod text;

use masonry::core::BrushIndex;
use masonry::kurbo::{Affine, BezPath, Point, Rect, RoundedRect, Shape, Stroke, Vec2};
use masonry::parley::Layout;
use masonry::peniko::Color;

use super::super::drawing::{Drawing, Item, SourceKind, SourceRegion, SourceShape};
use super::super::panel::{PAD, Tone as Hue};
use super::super::shade::{Look, Shade};
use super::super::tone::{Paint, Tone, ink};
use super::super::{Font, Spec};
use crate::ui::tokens::size;
pub(super) use pen::Pen;
pub(super) use text::{Label, Text, chip_rect, single, width};
use text::{CHIP, aligned};

pub(super) use super::style::{BODY, BORDER, FONT, LINK, SMALL};
use super::style::{self, CHIP_RADIUS, MIN_SCALE, SLACK};
const MARGIN: f64 = PAD;

fn plate(r: Rect, hue: Hue, items: &mut Vec<Item>) {
    let path = RoundedRect::from_rect(r, CHIP_RADIUS).to_path(0.1);
    let shade = Shade { hue, look: Look::Plate, rim: false };
    items.push(Item::Path(path.clone(), Paint::Shade(shade), None));
    items.push(Item::Path(path, Paint::Shade(Shade { rim: true, ..shade }), Some(Stroke::new(BORDER))));
}

enum Mark {
    Path(BezPath, Option<Paint>, Option<(Paint, Stroke)>),
    Blur(RoundedRect, Vec2, Color, f64),
}

struct SourceMark {
    line: usize,
    kind: SourceKind,
    shape: SourceShape,
}

#[derive(Default)]
pub(super) struct Canvas {
    shapes: Vec<Mark>,
    labels: Vec<Label>,
    bounds: Option<Rect>,
    head: Option<card::Head>,
    source: Vec<SourceMark>,
}

impl Canvas {
    pub fn new(_room: f64) -> Self {
        Canvas::default()
    }

    pub fn source_box(&mut self, line: usize, kind: SourceKind, shape: RoundedRect) {
        self.source.push(SourceMark { line, kind, shape: SourceShape::Box(shape) });
    }

    pub fn source_box_at(&mut self, line: Option<usize>, kind: SourceKind, rect: Rect, radius: f64) {
        if let Some(line) = line {
            self.source_box(line, kind, RoundedRect::from_rect(rect, radius));
        }
    }

    pub fn source_circle(&mut self, line: Option<usize>, kind: SourceKind, center: Point, radius: f64) {
        if let Some(line) = line {
            let rect = Rect::from_center_size(center, (radius * 2.0, radius * 2.0))
                .inflate(size::GAP_XS, size::GAP_XS);
            self.source_box(
                line,
                kind,
                RoundedRect::from_rect(rect, style::radius(size::RADIUS_FULL)),
            );
        }
    }

    pub fn source_label(&mut self, line: Option<usize>, kind: SourceKind, label: &Label, radius: f64) {
        if let Some(line) = line {
            let rect = label.rect().inflate(size::GAP_XS, size::GAP_XS);
            self.source_box(line, kind, RoundedRect::from_rect(rect, radius));
        }
    }

    pub fn source_line_at(&mut self, line: Option<usize>, kind: SourceKind, points: &[milly_mermaid::layout::Point]) {
        if let Some(line) = line {
            self.source_line(line, kind, points);
        }
    }

    pub fn source_line(&mut self, line: usize, kind: SourceKind, points: &[milly_mermaid::layout::Point]) {
        if points.len() < 2 {
            return;
        }
        let points = points
            .iter()
            .map(|point| Point::new(point.x, point.y))
            .collect();
        self.source.push(SourceMark { line, kind, shape: SourceShape::Line(points) });
    }

    pub fn source_poly(&mut self, line: usize, kind: SourceKind, points: &[Point]) {
        if points.len() < 3 {
            return;
        }
        self.source.push(SourceMark {
            line,
            kind,
            shape: SourceShape::Poly(points.to_vec()),
        });
    }

    pub fn shape(&mut self, path: impl Shape, fill: Option<Tone>, pen: Option<Pen>) {
        let path = path.to_path(0.1);
        let spread = pen.map_or(0.0, |pen| pen.width / 2.0);
        self.grow(path.bounding_box().inflate(spread, spread));
        let fill = fill.map(|tone| pen::fill(&path, tone));
        let pen = pen.or_else(|| pen::rim(fill));
        let pen = pen.map(|pen| (pen.paint(fill), pen.stroke()));
        self.shapes.push(Mark::Path(path, fill, pen));
    }

    pub fn wash(&mut self, path: impl Shape, hue: Hue, to: Option<Hue>) {
        let path = path.to_path(0.1);
        self.grow(path.bounding_box());
        self.shapes.push(Mark::Path(path, Some(Paint::Shade(Shade { hue, look: Look::Wash(to), rim: false })), None));
    }

    pub fn shadow(&mut self, shape: RoundedRect, shift: Vec2, color: Color, blur: f64) {
        if style::appearance().shadows {
            self.shapes.push(Mark::Blur(shape, shift, color, blur));
        }
    }

    pub fn label(&mut self, label: Label) {
        if label.text.trim().is_empty() {
            return;
        }
        self.grow(label.rect());
        self.labels.push(label);
    }

    pub fn chip(&mut self, at: Point, text: &Text, hue: Hue) {
        self.grow(chip_rect(at, text));
        self.label(Label { chip: Some(hue), ..Label::block(at, text, CHIP, ink(hue)).bold() });
    }

    fn grow(&mut self, rect: Rect) {
        self.bounds = Some(self.bounds.map_or(rect, |b| b.union(rect)));
    }

    /// Диаграмма ужимается до колонки, но не мельче `MIN_SCALE` (мельче подписи не читаются), шире — прокручивается вбок.
    /// На бумаге прокрутки нет: в печати такая диаграмма уменьшается целиком (`Drawing::zoom`), подписи вместе с рамками.
    pub fn finish(mut self, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
        self.heading();
        let bounds = self.bounds.filter(|b| b.width() > 0.0 && b.height() > 0.0)?;
        let fit = (available / bounds.width()).min(style::current().scale);
        let scale = fit.max(MIN_SCALE);
        let width = bounds.width() * scale;
        let left = ((available - width) / 2.0).max(0.0);
        let at = Affine::translate((left, MARGIN)) * Affine::scale(scale) * Affine::translate(-bounds.origin().to_vec2());
        let mut items = Vec::with_capacity(self.shapes.len() + self.labels.len());
        for mark in self.shapes {
            match mark {
                Mark::Path(mut path, fill, pen) => {
                    path.apply_affine(at);
                    if let Some(paint) = fill {
                        items.push(Item::Path(path.clone(), paint, None));
                    }
                    if let Some((paint, stroke)) = pen {
                        items.push(Item::Path(path, paint, Some(stroke)));
                    }
                }
                Mark::Blur(shape, shift, color, blur) => {
                    let hole = at.transform_rect_bbox(shape.rect()).to_rounded_rect(shape.radii().top_left * scale);
                    let cast = (hole.rect() + shift * scale).to_rounded_rect(hole.radii().top_left);
                    let reach = blur * 2.0 * scale;
                    let mut clip = cast.rect().inflate(reach, reach).union(hole.rect()).to_path(0.1);
                    clip.extend(hole.path_elements(0.1));
                    items.push(Item::Masked(clip, vec![Item::Blur(cast, color, blur / 2.0 * scale)]));
                }
            }
        }
        let lines = items.len();
        let mut holes = BezPath::new();
        for label in self.labels {
            if label.text.contains("$$") {
                math::mixed(&label, at, scale, make, &mut items);
                continue;
            }
            let px = (label.size * scale).round().clamp(8.0, 40.0) as u8;
            let tall = (label.rect().height() + size::GAP_XS * 2.0) * scale;
            let wrap = (label.width > 0.0 && label.chip.is_none()).then(|| label.width * scale * 1.1 + SLACK);
            let layout = make(&Spec { weight: label.weight, wrap, align: label.align, ..Spec::plain(&label.text, if label.mono { Font::Mono(px) } else { Font::Ui(px) }, label.brush) });
            let anchor = at * label.at;
            let (w, h) = (wrap.unwrap_or(f64::from(layout.width())), f64::from(layout.height()));
            if let Some(hue) = label.chip {
                plate(Rect::from_center_size(anchor, (w + size::GAP_LG * 2.0 * scale, tall)), hue, &mut items);
            }
            let x = aligned(label.align, anchor.x, w);
            if label.backed {
                let (top, pad) = (anchor.y - h / 2.0, size::GAP_XS * scale);
                let rotate = Affine::translate(anchor.to_vec2())
                    * Affine::rotate(label.rotation.to_radians())
                    * Affine::translate(-anchor.to_vec2());
                for line in layout.lines() {
                    let m = line.metrics();
                    let left = x + f64::from(m.offset);
                    let ink = Rect::new(left, top + f64::from(m.content_block_min_coord), left + f64::from(m.advance - m.hanging_advance), top + f64::from(m.content_block_max_coord));
                    let mut hole = RoundedRect::from_rect(ink.inflate(pad, pad / 2.0), pad).to_path(0.1);
                    if label.rotation.abs() > f64::EPSILON {
                        hole.apply_affine(rotate);
                    }
                    holes.extend(hole.path_elements(0.1));
                }
            }
            if label.rotation.abs() > f64::EPSILON {
                items.push(Item::RotatedText(
                    anchor,
                    Vec2::new(x - anchor.x, -h / 2.0),
                    layout,
                    label.text,
                    label.rotation.to_radians(),
                ));
            } else {
                items.push(Item::Text(Point::new(x, anchor.y - h / 2.0), layout, label.text));
            }
        }
        let (area, zoom) = (Rect::new(0.0, 0.0, available.max(width), bounds.height() * scale + MARGIN * 2.0), if print { fit / scale } else { 1.0 });
        let mut regions = Vec::with_capacity(self.source.len());
        for mark in self.source {
            let shape = match mark.shape {
                SourceShape::Box(shape) => {
                    let rect = at.transform_rect_bbox(shape.rect());
                    SourceShape::Box(rect.to_rounded_rect(shape.radii()))
                }
                SourceShape::Line(points) => {
                    let points: Vec<Point> = points.into_iter().map(|point| at * point).collect();
                    SourceShape::Line(points)
                }
                SourceShape::Poly(points) => {
                    let points: Vec<Point> = points.into_iter().map(|point| at * point).collect();
                    SourceShape::Poly(points)
                }
            };
            let bounds = match &shape {
                SourceShape::Box(shape) => shape.rect(),
                SourceShape::Line(points) | SourceShape::Poly(points) => {
                    let mut points = points.iter();
                    let Some(first) = points.next() else { continue };
                    let mut bounds = Rect::new(first.x, first.y, first.x, first.y);
                    for point in points {
                        bounds = bounds.union(Rect::new(point.x, point.y, point.x, point.y));
                    }
                    bounds
                }
            };
            regions.push(SourceRegion { line: mark.line, kind: mark.kind, shape, bounds });
        }
        let mut drawing = Drawing { glow: true, zoom, ..Drawing::card(available, area.height() * zoom, items) };
        drawing.source = regions;
        if !print {
            drawing.width = drawing.width.max(area.width());
        }
        if !holes.elements().is_empty() {
            let mut clip = area.inflate(MARGIN, MARGIN).to_path(0.1);
            clip.extend(holes);
            let under = drawing.items.drain(..lines).collect();
            drawing.items.insert(0, Item::Masked(clip, under));
        }
        Some(drawing)
    }
}
