use std::ops::Range;

use masonry::core::{BrushIndex, render_text};
use masonry::imaging::record::Glyph;
use masonry::imaging::{BlurredRoundedRect, ClipRef, Composite, GroupRef, PaintSink, Painter};
use masonry::kurbo::{Affine, BezPath, Cap, Join, Point, Rect, RoundedRect, Stroke, Vec2};
use masonry::parley::Layout;
use masonry::peniko::{BlendMode, Brush, BrushRef, Color, Fill, FontData, ImageBrush, Style};

use super::super::markdown;
use super::card;
use super::tone::{Paint, Tone};
use crate::ui::scroll::bar::Span;
use crate::ui::theme;
use crate::ui::tokens::size;

const UNDERLINE: f64 = 1.0;
const UNDERLINE_GAP: f64 = 2.0;

pub(super) enum Item {
    Text(Point, Layout<BrushIndex>, String),
    RotatedText(Point, Vec2, Layout<BrushIndex>, String, f64),
    PaintedText(Point, Layout<BrushIndex>, masonry::peniko::Color),
    Fill(RoundedRect, Tone),
    Image(RoundedRect, ImageBrush, [f64; 4]),
    FitImage(Rect, ImageBrush),
    Check(Rect, bool),
    Bullet(Point),
    Button(RoundedRect, bool),
    Dim(Box<Item>),
    Path(BezPath, Paint, Option<Stroke>),
    Glyphs(FontData, f32, Vec<Glyph>, Option<Color>),
    Masked(BezPath, Vec<Item>),
    Blur(RoundedRect, Color, f64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Task { target: String, line: usize },
    Link { target: String },
    Read { file: std::path::PathBuf, page: Option<std::path::PathBuf> },
    InboxMove { target: String, folder: String },
    InboxTag { target: String, tag: String },
    InboxNew { folder: String },
    InboxUndo,
    CardReview { target: String, rating: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SourceKind {
    Group,
    Edge,
    Node,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum SourceShape {
    Box(RoundedRect),
    Line(Vec<Point>),
    Poly(Vec<Point>),
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct SourceRegion {
    pub line: usize,
    pub kind: SourceKind,
    pub shape: SourceShape,
    pub bounds: Rect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceHit {
    pub line: usize,
    pub text: String,
}

impl SourceRegion {
    fn priority(&self) -> u8 {
        match self.kind {
            SourceKind::Node => 3,
            SourceKind::Edge => 2,
            SourceKind::Group => 1,
        }
    }

    fn contains(&self, p: Point) -> bool {
        match &self.shape {
            SourceShape::Box(shape) => shape.rect().inflate(size::GAP_XS, size::GAP_XS).contains(p),
            SourceShape::Line(points) => source::polyline_distance(p, points) <= size::GAP_LG,
            SourceShape::Poly(points) => source::point_in_polygon(p, points),
        }
    }
}

mod source {
    use masonry::kurbo::Point;

    pub(super) fn polyline_distance(p: Point, points: &[Point]) -> f64 {
        if points.len() < 2 {
            return f64::INFINITY;
        }
        points
            .windows(2)
            .map(|segment| segment_distance(p, segment[0], segment[1]))
            .fold(f64::INFINITY, f64::min)
    }

    fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
        let (vx, vy) = (b.x - a.x, b.y - a.y);
        let length2 = vx * vx + vy * vy;
        let t = if length2 <= f64::EPSILON {
            0.0
        } else {
            (((p.x - a.x) * vx + (p.y - a.y) * vy) / length2).clamp(0.0, 1.0)
        };
        let closest = Point::new(a.x + vx * t, a.y + vy * t);
        (p - closest).hypot()
    }

    pub(super) fn point_in_polygon(p: Point, points: &[Point]) -> bool {
        if points.len() < 3 {
            return false;
        }
        let mut inside = false;
        let mut previous = points[points.len() - 1];
        for &current in points {
            let crosses = (current.y > p.y) != (previous.y > p.y);
            if crosses {
                let x = current.x + (p.y - current.y) * (previous.x - current.x) / (previous.y - current.y);
                if p.x < x {
                    inside = !inside;
                }
            }
            previous = current;
        }
        inside
    }
}

pub struct Drawing {
    pub height: f64,
    pub(super) items: Vec<Item>,
    pub hits: Vec<(Rect, Action, Option<f64>)>,
    pub(super) view: f64,
    pub(super) width: f64,
    pub(super) glow: bool,
    pub(super) rows: Vec<(f64, usize)>,
    pub(super) zoom: f64,
    pub(super) source: Vec<SourceRegion>,
    pub(super) source_lines: Vec<String>,
}

impl Drawing {
    pub(super) fn new(height: f64, items: Vec<Item>) -> Self {
        Drawing {
            height,
            items,
            hits: Vec::new(),
            view: 0.0,
            width: 0.0,
            glow: false,
            rows: Vec::new(),
            zoom: 1.0,
            source: Vec::new(),
            source_lines: Vec::new(),
        }
    }

    pub(super) fn card(width: f64, height: f64, items: Vec<Item>) -> Self {
        Drawing { view: width, width, ..Drawing::new(height, items) }
    }

    pub fn content_width(&self) -> f64 {
        self.width.max(self.view)
    }

    pub fn max_scroll(&self) -> f64 {
        (self.width - self.view).max(0.0)
    }

    pub fn scrolled(&self, offset: f64) -> f64 {
        offset.clamp(0.0, self.max_scroll())
    }

    pub fn scrollbar(&self, x: f64, y: f64, offset: f64) -> Option<Span> {
        let track = Rect::new(x, y + self.height - size::SCROLLBAR_WIDTH, x + self.view, y + self.height);
        (self.max_scroll() > 0.0).then(|| Span { track, viewport: self.view, content: self.width, offset: self.scrolled(offset) })
    }

    /// Ряд под высотой `y` от верха рисунка: строка исходника от начала вставки и верх ряда.
    /// У рисунка без рядов (таблица, диаграмма) это первая строка и верх рисунка.
    pub fn row_at(&self, y: f64) -> (usize, f64) {
        self.rows.iter().rev().find(|(top, _)| *top <= y).map_or((0, 0.0), |&(top, line)| (line, top))
    }

    pub fn action_at(&self, p: Point) -> Option<&Action> {
        self.hits.iter().find(|(r, ..)| r.contains(p)).map(|(_, a, _)| a)
    }

    pub fn link_at(&self, p: Point) -> Option<usize> {
        self.hits.iter().position(|(r, action, line)| (line.is_some() || matches!(action, Action::Read { .. })) && r.contains(p))
    }

    pub fn paint_hover(&self, painter: &mut Painter<'_>, x: f64, y: f64, hit: usize) {
        let Some((_, action, _)) = self.hits.get(hit) else { return };
        let same = |j: &usize| self.hits[*j].1 == *action && self.hits[*j].2.is_some();
        let first = (0..hit).rev().take_while(same).last().unwrap_or(hit);
        let last = (hit + 1..self.hits.len()).take_while(same).last().unwrap_or(hit);
        let color = theme::current().text_link;
        for (rect, _, line) in &self.hits[first..=last] {
            if let Some(line) = line {
                painter.fill(Rect::new(x + rect.x0, y + line, x + rect.x1, y + line + UNDERLINE), color).draw();
            }
        }
    }

    pub fn paint(
        &self,
        painter: &mut Painter<'_>,
        x: f64,
        y: f64,
        scroll: f64,
        palette: &[Brush],
        hover: Option<usize>,
        search: Option<&crate::ui::editor::Search>,
        source_hover: Option<usize>,
    ) {
        if self.view <= 0.0 {
            return self.draw(painter, x, y, palette, hover, search, None, source_hover);
        }
        let rect = Rect::new(x, y, x + self.view, y + self.height);
        let style = if self.glow { card::Style::Glow } else { card::Style::Surface };
        let inner = card::paint(painter, rect, style);
        painter.with_fill_clip(inner, |painter| {
            self.draw(painter, x - self.scrolled(scroll), y, palette, hover, search, None, source_hover)
        });
    }

    /// Paints just the content for previews embedded inside another card.
    pub fn paint_unframed(
        &self,
        painter: &mut Painter<'_>,
        x: f64,
        y: f64,
        palette: &[Brush],
        source_line: Option<usize>,
        source_hover: Option<usize>,
    ) {
        self.draw(painter, x, y, palette, None, None, source_line, source_hover);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw<S: PaintSink + ?Sized>(
        &self,
        painter: &mut Painter<'_, S>,
        x: f64,
        y: f64,
        palette: &[Brush],
        hover: Option<usize>,
        search: Option<&crate::ui::editor::Search>,
        source_line: Option<usize>,
        source_hover: Option<usize>,
    ) {
        let at = Affine::translate((x, y)) * Affine::scale(self.zoom);
        let hover = hover.and_then(|i| self.hits.get(i)).map(|(r, ..)| *r);
        let mut seen = 0;
        for item in &self.items {
            if let (Some(search), Item::Text(p, layout, text)) = (search, item) {
                let shown = layout.lines().last().map_or(0, |l| l.text_range().end);
                for found in search.ranges(text, &mut seen).into_iter().filter(|r| r.end <= shown) {
                    for (b, _) in markdown::range_rects(layout, found.start, found.end) {
                        painter.fill(at.transform_rect_bbox(Rect::new(p.x + b.x0, p.y + b.y0, p.x + b.x1, p.y + b.y1)), theme::current().search_match_bg).draw();
                    }
                }
            }
            paint_item(painter, item, at, palette, hover);
        }
        self.paint_source(painter, at, source_line, source_hover);
    }

    fn paint_source<S: PaintSink + ?Sized>(
        &self,
        painter: &mut Painter<'_, S>,
        at: Affine,
        source_line: Option<usize>,
        source_hover: Option<usize>,
    ) {
        let theme = theme::current();
        let paint = |painter: &mut Painter<'_, S>, region: &SourceRegion, hovered: bool| match &region.shape {
            SourceShape::Box(shape) => {
                let rect = at.transform_rect_bbox(shape.rect());
                let shape = rect.to_rounded_rect(shape.radii());
                let (fill, outline, width, halo) = if hovered {
                    (theme.selection_bg, theme.border_accent, size::BORDER_1, Some(theme.border_focus_ring))
                } else {
                    (theme.bg_accent_subtle, theme.border_accent_subtle, size::BORDER_1, None)
                };
                painter.fill(shape, fill).draw();
                if let Some(color) = halo {
                    painter.stroke(&shape, &Stroke::new(size::BORDER_4), color).draw();
                }
                painter.stroke(&shape, &Stroke::new(width), outline).draw();
            }
            SourceShape::Line(points) => {
                if points.len() < 2 {
                    return;
                }
                let mut path = BezPath::new();
                let first = at * points[0];
                path.move_to(first);
                for point in &points[1..] {
                    path.line_to(at * *point);
                }
                let (halo, halo_width, outline, width) = if hovered {
                    (theme.border_focus_ring, size::SPACE_8, theme.border_accent, size::BORDER_2)
                } else {
                    (theme.bg_accent_subtle, size::SPACE_6, theme.border_accent_subtle, size::BORDER_2)
                };
                painter.stroke(&path, &Stroke::new(halo_width).with_caps(Cap::Round).with_join(Join::Round), halo).draw();
                painter.stroke(&path, &Stroke::new(width).with_caps(Cap::Round).with_join(Join::Round), outline).draw();
            }
            SourceShape::Poly(points) => {
                if points.len() < 3 {
                    return;
                }
                let mut path = BezPath::new();
                let first = at * points[0];
                path.move_to(first);
                for point in &points[1..] {
                    path.line_to(at * *point);
                }
                path.close_path();
                let (fill, outline, halo) = if hovered {
                    (theme.selection_bg, theme.border_accent, Some(theme.border_focus_ring))
                } else {
                    (theme.bg_accent_subtle, theme.border_accent_subtle, None)
                };
                painter.fill(&path, fill).draw();
                if let Some(color) = halo {
                    painter.stroke(&path, &Stroke::new(size::BORDER_4), color).draw();
                }
                painter
                    .stroke(&path, &Stroke::new(size::BORDER_1).with_join(Join::Round), outline)
                    .draw();
            }
        };
        for region in &self.source {
            if source_line == Some(region.line) {
                paint(painter, region, false);
            }
        }
        for region in &self.source {
            if source_hover == Some(region.line) {
                paint(painter, region, true);
            }
        }
    }

    /// Finds the Mermaid source element under a point in drawing-local coordinates.
    pub fn source_at(&self, point: Point) -> Option<SourceHit> {
        if self.source.is_empty() || self.zoom <= 0.0 {
            return None;
        }
        let point = Point::new(point.x / self.zoom, point.y / self.zoom);
        let mut best: Option<usize> = None;
        for (index, region) in self.source.iter().enumerate() {
            if !region.contains(point) {
                continue;
            }
            let better = match best {
                None => true,
                Some(best) => {
                    let current = &self.source[best];
                    let (a, b) = (region.priority(), current.priority());
                    a > b || (a == b && region.bounds.width() * region.bounds.height() < current.bounds.width() * current.bounds.height())
                }
            };
            if better {
                best = Some(index);
            }
        }
        let region = &self.source[best?];
        Some(SourceHit {
            line: region.line,
            text: self.source_lines.get(region.line).cloned().unwrap_or_default(),
        })
    }
}

fn underline_y(layout: &Layout<BrushIndex>, line: usize) -> f64 {
    layout.get(line).map_or(0.0, |l| f64::from(l.metrics().baseline)) + UNDERLINE_GAP
}

pub(super) fn link_hits(layout: &Layout<BrushIndex>, at: Point, links: &[(Range<usize>, String)]) -> Vec<(Rect, Action, Option<f64>)> {
    let mut out = Vec::new();
    for (range, target) in links {
        for (rect, line) in markdown::range_rects(layout, range.start, range.end) {
            out.push((rect + at.to_vec2(), Action::Link { target: target.clone() }, Some(at.y + underline_y(layout, line))));
        }
    }
    out
}

fn dimmed<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, paint: impl FnOnce(&mut Painter<'_, S>)) {
    painter.with_group(GroupRef::new().with_composite(Composite::new(BlendMode::default(), 0.5)), paint);
}

pub(super) fn paint_item<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, item: &Item, at: Affine, palette: &[Brush], hover: Option<Rect>) {
    match item {
        Item::Text(p, layout, _) => render_text(painter, at * Affine::translate(p.to_vec2()), layout, palette, true),
        Item::RotatedText(anchor, offset, layout, text, angle) => {
            let _ = text;
            let transform = at
                * Affine::translate(anchor.to_vec2())
                * Affine::rotate(*angle)
                * Affine::translate(*offset);
            render_text(painter, transform, layout, palette, true);
        }
        Item::PaintedText(p, layout, color) => render_text(painter, at * Affine::translate(p.to_vec2()), layout, &[(*color).into()], true),
        Item::Fill(shape, tone) => painter.fill(at.transform_rect_bbox(shape.rect()).to_rounded_rect(shape.radii()), tone.color()).draw(),
        Item::Image(shape, image, [l, t, cr, cb]) => {
            let r = at.transform_rect_bbox(shape.rect());
            let (w, h) = (f64::from(image.image.width) * (cr - l) / 100.0, f64::from(image.image.height) * (cb - t) / 100.0);
            let k = (r.width() / w).max(r.height() / h);
            let x = r.x0 + (r.width() - w * k) / 2.0 - f64::from(image.image.width) * l / 100.0 * k;
            let y = r.y0 + (r.height() - h * k) / 2.0 - f64::from(image.image.height) * t / 100.0 * k;
            painter.with_fill_clip(r.to_rounded_rect(shape.radii()), |painter| painter.draw_image(image, Affine::translate((x, y)) * Affine::scale(k)));
        }
        Item::FitImage(rect, image) => {
            let r = at.transform_rect_bbox(*rect);
            let (w, h) = (f64::from(image.image.width), f64::from(image.image.height));
            if w <= 0.0 || h <= 0.0 {
                return;
            }
            let k = (r.width() / w).min(r.height() / h);
            let x = r.x0 + (r.width() - w * k) / 2.0;
            let y = r.y0 + (r.height() - h * k) / 2.0;
            painter.with_fill_clip(r.to_rounded_rect(0.0), |painter| {
                painter.draw_image(image, Affine::translate((x, y)) * Affine::scale(k));
            });
        }
        Item::Check(rect, done) => markdown::paint_check(painter, at.transform_rect_bbox(*rect), *done),
        Item::Button(shape, enabled) => {
            let hovered = *enabled && hover == Some(shape.rect());
            let shape = at.transform_rect_bbox(shape.rect()).to_rounded_rect(shape.radii());
            let paint = |painter: &mut Painter<'_, S>| crate::ui::widgets::paint_primary(painter, shape, hovered, theme::current().shadow_action_xs);
            if *enabled {
                paint(painter);
            } else {
                dimmed(painter, paint);
            }
        }
        Item::Bullet(p) => markdown::paint_bullet(painter, at * *p),
        Item::Dim(inner) => dimmed(painter, |painter| paint_item(painter, inner, at, palette, hover)),
        Item::Path(path, Paint::Shade(shade), stroke) => shade.paint(painter, path, stroke.as_ref(), at),
        Item::Path(path, paint, stroke) => {
            let brush = paint.brush(palette);
            match stroke {
                Some(stroke) => painter.stroke(path, stroke, brush).transform(at).draw(),
                None => painter.fill(path, brush).transform(at).draw(),
            }
        }
        Item::Glyphs(font, size, glyphs, color) => painter.glyphs(font, ink(color, palette)).transform(at).font_size(*size).hint(true).draw(&Style::Fill(Fill::NonZero), glyphs),
        Item::Masked(clip, inner) => painter.with_clip(ClipRef::fill_with_rule(clip, Fill::EvenOdd).with_transform(at), |painter| {
            for item in inner {
                paint_item(painter, item, at, palette, hover);
            }
        }),
        Item::Blur(shape, color, std_dev) => painter.blurred_rounded_rect(BlurredRoundedRect {
            transform: at,
            rect: shape.rect(),
            color: *color,
            radius: shape.radii().top_left,
            std_dev: *std_dev,
            composite: Composite::default(),
        }),
    }
}

fn ink<'a>(color: &'a Option<Color>, palette: &'a [Brush]) -> BrushRef<'a> {
    color.as_ref().map_or(BrushRef::from(&palette[markdown::TEXT.0]), BrushRef::from)
}
