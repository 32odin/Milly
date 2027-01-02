//! Shared mapping from the neutral [`milly_api::Scene`] to native drawing
//! primitives. Both the plugin view and fenced-block renderers use it, so the
//! transform/clip/brush rules have one home.

use masonry::imaging::{PaintSink, Painter};
use masonry::kurbo::{Affine, BezPath, Point, Rect, RoundedRect, Shape, Stroke};
use masonry::peniko::{Blob, Color, FontData, ImageBrush};
use milly_api::{Brush, GlyphRun, PathSegment, SceneItem, TextMeasure, Transform};

use super::theme;

pub(crate) struct Edge {
    pub(crate) width: f64,
    pub(crate) color: Color,
}

pub(crate) enum Outline {
    Rounded(RoundedRect),
    Path(BezPath),
}

impl Outline {
    pub(crate) fn fill_with<S: PaintSink + ?Sized>(
        &self,
        painter: &mut Painter<'_, S>,
        at: Affine,
        color: Color,
    ) {
        match self {
            Outline::Rounded(shape) => painter.fill(*shape, color).transform(at).draw(),
            Outline::Path(path) => painter.fill(path, color).transform(at).draw(),
        }
    }

    pub(crate) fn stroke_with<S: PaintSink + ?Sized>(
        &self,
        painter: &mut Painter<'_, S>,
        at: Affine,
        edge: &Edge,
    ) {
        match self {
            Outline::Rounded(shape) => painter
                .stroke(shape, &Stroke::new(edge.width), edge.color)
                .transform(at)
                .draw(),
            Outline::Path(path) => painter
                .stroke(path, &Stroke::new(edge.width), edge.color)
                .transform(at)
                .draw(),
        }
    }
}

pub(crate) enum Draw {
    Clip(Rect, Vec<Draw>),
    Shape {
        outline: Outline,
        fill: Option<Color>,
        stroke: Option<Edge>,
    },
    Text {
        at: Point,
        /// Runs on one line; each span may override the item brush.
        spans: Vec<(String, Color)>,
        size: f32,
    },
    Glyphs(GlyphRun),
    Image {
        rect: Rect,
        image: ImageBrush,
    },
}

pub(crate) fn flatten(items: &[SceneItem]) -> Vec<Draw> {
    flatten_with(items, &image_source)
}

pub(crate) fn flatten_with(
    items: &[SceneItem],
    resolve: &dyn Fn(&str) -> Option<ImageBrush>,
) -> Vec<Draw> {
    let mut out = Vec::new();
    collect(items, Affine::IDENTITY, resolve, &mut out);
    out
}

/// Load an image a scene refers to: inline `data:` bytes or a local file.
/// Network URLs are never fetched while painting.
pub(crate) fn image_source(source: &str) -> Option<ImageBrush> {
    let source = source.trim();
    if source.starts_with("data:image/") {
        return crate::images::inline(source).map(|picture| picture.image);
    }
    if source.contains("://") {
        return None;
    }
    let path = source
        .strip_prefix("file:///")
        .or_else(|| source.strip_prefix("file://"))
        .unwrap_or(source);
    let decoded = crate::paths::percent_decode(path);
    if aquilum_core::paths::is_network(&decoded) {
        return None;
    }
    let path = std::path::Path::new(&decoded);
    if !path.is_absolute() {
        return None;
    }
    crate::images::load(path)
}

fn collect(
    items: &[SceneItem],
    transform: Affine,
    resolve: &dyn Fn(&str) -> Option<ImageBrush>,
    out: &mut Vec<Draw>,
) {
    for item in items {
        match item {
            SceneItem::Group {
                transform: local,
                clip,
                items,
            } => {
                let inner = transform * affine(*local);
                let mut nested = Vec::new();
                collect(items, inner, resolve, &mut nested);
                match clip {
                    Some(clip) => out.push(Draw::Clip(
                        inner.transform_rect_bbox(to_rect(*clip)),
                        nested,
                    )),
                    None => out.extend(nested),
                }
            }
            SceneItem::Rect {
                rect,
                radius,
                fill,
                stroke,
            } => out.push(Draw::Shape {
                outline: Outline::Rounded(RoundedRect::from_rect(
                    transform.transform_rect_bbox(to_rect(*rect)),
                    *radius,
                )),
                fill: fill_of(fill),
                stroke: edge_of(stroke),
            }),
            SceneItem::Text {
                spans,
                at,
                size,
                brush,
            } => out.push(Draw::Text {
                at: transform * to_point(*at),
                spans: spans
                    .iter()
                    .map(|span| {
                        (
                            span.text.clone(),
                            color(span.brush.as_ref().unwrap_or(brush)),
                        )
                    })
                    .collect(),
                size: *size,
            }),
            SceneItem::Path {
                segments,
                fill,
                stroke,
            } => out.push(Draw::Shape {
                outline: Outline::Path(transform * path(segments)),
                fill: fill_of(fill),
                stroke: edge_of(stroke),
            }),
            SceneItem::Image { source, rect } => {
                if let Some(image) = resolve(source) {
                    out.push(Draw::Image {
                        rect: transform.transform_rect_bbox(to_rect(*rect)),
                        image,
                    });
                }
            }
            SceneItem::Glyphs(run) => {
                let mut run = run.clone();
                for glyph in &mut run.glyphs {
                    let point = transform * Point::new(f64::from(glyph.x), f64::from(glyph.y));
                    glyph.x = point.x as f32;
                    glyph.y = point.y as f32;
                }
                out.push(Draw::Glyphs(run));
            }
        }
    }
}

pub(crate) fn bounds(draws: &[Draw]) -> Option<Rect> {
    let mut found: Option<Rect> = None;
    for draw in draws {
        let rect = match draw {
            Draw::Clip(_, inner) => bounds(inner),
            Draw::Shape { outline, .. } => Some(match outline {
                Outline::Rounded(shape) => shape.bounding_box(),
                Outline::Path(path) => path.bounding_box(),
            }),
            Draw::Text { at, spans, size } => {
                let mut width = 0.0;
                let mut height = f64::from(*size) * 1.3;
                for (text, _) in spans {
                    let metrics = crate::text_measure::Native.measure_text(text, *size, None);
                    width += metrics.width;
                    height = height.max(metrics.height);
                }
                Some(Rect::new(
                    at.x,
                    at.y,
                    at.x + width,
                    at.y + height,
                ))
            }
            Draw::Glyphs(run) => {
                let mut bounds: Option<Rect> = None;
                for glyph in &run.glyphs {
                    let half = f64::from(run.size) * 0.5;
                    let rect = Rect::new(
                        f64::from(glyph.x) - half,
                        f64::from(glyph.y) - half,
                        f64::from(glyph.x) + half,
                        f64::from(glyph.y) + half,
                    );
                    bounds = Some(bounds.map_or(rect, |current| current.union(rect)));
                }
                bounds
            }
            Draw::Image { rect, .. } => Some(*rect),
        };
        if let Some(rect) = rect.filter(|rect| rect.width() > 0.0 && rect.height() > 0.0) {
            found = Some(match found {
                Some(current) => current.union(rect),
                None => rect,
            });
        }
    }
    found
}

/// Resolve an API brush. Unknown theme tokens fall back to the main text color
/// so a scene stays visible instead of silently disappearing.
pub(crate) fn color(brush: &Brush) -> Color {
    match brush {
        Brush::Color(color) => Color::from_rgba8(color.r, color.g, color.b, color.a),
        Brush::Token(name) => token(name),
    }
}

pub(crate) fn font_data(run: &GlyphRun) -> FontData {
    FontData::new(
        Blob::new(std::sync::Arc::new(run.font.data.to_vec())),
        run.font.index,
    )
}

pub(crate) fn glyph_list(run: &GlyphRun) -> Vec<masonry::imaging::record::Glyph> {
    run.glyphs
        .iter()
        .map(|glyph| masonry::imaging::record::Glyph {
            id: glyph.id,
            x: glyph.x,
            y: glyph.y,
        })
        .collect()
}

/// Theme tokens a plugin scene may name through [`Brush::Token`]. The plugin UI
/// guide (`docs/PLUGIN-UI.md`) must document every entry; a test keeps the list
/// and the guide in sync.
pub(crate) const HOST_UI_TOKENS: &[&str] = &[
    "text",
    "text-primary",
    "foreground",
    "text-muted",
    "text-secondary",
    "accent",
    "link",
    "surface",
    "surface-subtle",
    "background",
    "border",
    "border-subtle",
    "danger",
    "success",
    "warning",
    "info",
];

fn token(name: &str) -> Color {
    let theme = theme::current();
    if !HOST_UI_TOKENS.contains(&name) {
        return theme.text_primary;
    }
    match name {
        "text" | "text-primary" | "foreground" => theme.text_primary,
        "text-muted" | "text-secondary" => theme.text_secondary,
        "accent" => theme.bg_accent,
        "link" => theme.text_link,
        "surface" | "surface-subtle" => theme.bg_surface_subtle,
        "background" => theme.editor_bg,
        "border" => theme.border_default,
        "border-subtle" => theme.border_subtle,
        "danger" => theme.text_danger,
        "success" => theme.text_success,
        "warning" => theme.text_warning,
        "info" => theme.text_info,
        _ => theme.text_primary,
    }
}

fn fill_of(fill: &Option<Brush>) -> Option<Color> {
    fill.as_ref().map(color)
}

fn edge_of(stroke: &Option<milly_api::Stroke>) -> Option<Edge> {
    stroke.as_ref().map(|stroke| Edge {
        width: stroke.width,
        color: color(&stroke.brush),
    })
}

pub(crate) fn affine(transform: Transform) -> Affine {
    let [a, b, c, d, e, f] = transform.matrix;
    Affine::new([a, b, c, d, e, f])
}

fn to_point(point: milly_api::Point) -> Point {
    Point::new(point.x, point.y)
}

fn to_rect(rect: milly_api::Rect) -> Rect {
    Rect::new(rect.x, rect.y, rect.x + rect.width, rect.y + rect.height)
}

fn path(segments: &[PathSegment]) -> BezPath {
    let mut path = BezPath::new();
    for segment in segments {
        match *segment {
            PathSegment::MoveTo(point) => path.move_to(to_point(point)),
            PathSegment::LineTo(point) => path.line_to(to_point(point)),
            PathSegment::QuadTo(one, two) => path.quad_to(to_point(one), to_point(two)),
            PathSegment::CubicTo(one, two, three) => {
                path.curve_to(to_point(one), to_point(two), to_point(three))
            }
            PathSegment::Close => path.close_path(),
        }
    }
    path
}
