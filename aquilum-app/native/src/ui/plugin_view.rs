//! Renderer for plugin-provided [`milly_api::Scene`]s.
//!
//! A command can return a scene; the app shows it in this modal plugin view.
//! The adapter maps the neutral display list onto Masonry's painter without
//! exposing vello or widgets to the plugin. v0 draws rects, paths and text;
//! nested groups apply translate/scale/clip, images and rotation come later.

use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, BrushIndex, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx,
    PointerEvent, PropertiesMut, PropertiesRef, RegisterCtx, TextEvent, Update, UpdateCtx, Widget,
    render_text,
};
use masonry::imaging::{PaintSink, Painter};
use masonry::kurbo::{Affine, Axis, BezPath, Point, Rect, RoundedRect, Shape, Size, Stroke};
use masonry::layout::{LenReq, Length};
use masonry::parley::{FontContext, Layout, LayoutContext};
use masonry::peniko::Color;

use milly_api::{Brush, PathSegment, Scene, SceneItem, Transform};

use super::keymap::{self, Command, Scope};
use super::tokens::size;
use super::{text, theme};

const MARGIN: f64 = size::SPACE_24;
const PADDING: f64 = size::SPACE_16;
const FALLBACK: Size = Size::new(360.0, 160.0);

#[derive(Debug)]
pub struct PluginViewClosed;

struct Edge {
    width: f64,
    color: Color,
}

enum Outline {
    Rounded(RoundedRect),
    Path(BezPath),
}

impl Outline {
    fn fill_with<S: PaintSink + ?Sized>(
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

    fn stroke_with<S: PaintSink + ?Sized>(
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

enum Draw {
    Clip(Rect, Vec<Draw>),
    Shape {
        outline: Outline,
        fill: Option<Color>,
        stroke: Option<Edge>,
    },
    Text {
        at: Point,
        text: String,
        size: f32,
        color: Color,
    },
}

pub struct PluginView {
    draws: Vec<Draw>,
    texts: Vec<Option<Layout<BrushIndex>>>,
    content: Rect,
    room: Size,
}

impl PluginView {
    pub fn new(scene: Scene) -> NewWidget<Self> {
        let mut draws = Vec::new();
        flatten(&scene.items, Affine::IDENTITY, &mut draws);
        let content =
            bounds(&draws).unwrap_or_else(|| Rect::from_origin_size(Point::ORIGIN, FALLBACK));
        let texts = vec![None; text_count(&draws)];
        NewWidget::new(PluginView {
            draws,
            texts,
            content,
            room: Size::ZERO,
        })
    }

    fn card(&self) -> (RoundedRect, Affine) {
        let room = self.content_box(self.room);
        let scale = (room.width() / self.content.width().max(1.0))
            .min(room.height() / self.content.height().max(1.0))
            .min(1.0);
        let (width, height) = (self.content.width() * scale, self.content.height() * scale);
        let card = Rect::from_center_size(
            room.center(),
            (width + PADDING * 2.0, height + PADDING * 2.0),
        );
        let at = Affine::translate((
            card.x0 + PADDING - self.content.x0 * scale,
            card.y0 + PADDING - self.content.y0 * scale,
        )) * Affine::scale(scale);
        (card.to_rounded_rect(size::RADIUS_2XL), at)
    }

    fn content_box(&self, room: Size) -> Rect {
        Rect::new(
            MARGIN,
            MARGIN,
            (room.width - MARGIN).max(MARGIN),
            (room.height - MARGIN).max(MARGIN),
        )
    }
}

fn flatten(items: &[SceneItem], transform: Affine, out: &mut Vec<Draw>) {
    for item in items {
        match item {
            SceneItem::Group {
                transform: local,
                clip,
                items,
            } => {
                let inner = transform * affine(*local);
                let mut nested = Vec::new();
                flatten(items, inner, &mut nested);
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
                text,
                at,
                size,
                brush,
            } => out.push(Draw::Text {
                at: transform * to_point(*at),
                text: text.clone(),
                size: *size,
                color: paint(brush),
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
            SceneItem::Image { .. } => {}
        }
    }
}

fn fill_of(fill: &Option<Brush>) -> Option<Color> {
    fill.as_ref().map(paint)
}

fn edge_of(stroke: &Option<milly_api::Stroke>) -> Option<Edge> {
    stroke.as_ref().map(|stroke| Edge {
        width: stroke.width,
        color: paint(&stroke.brush),
    })
}

fn affine(transform: Transform) -> Affine {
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

/// Resolve an API brush. Unknown theme tokens fall back to the main text color
/// so a scene stays visible instead of silently disappearing.
fn paint(brush: &Brush) -> Color {
    match brush {
        Brush::Color(color) => Color::from_rgba8(color.r, color.g, color.b, color.a),
        Brush::Token(name) => token(name),
    }
}

fn token(name: &str) -> Color {
    let theme = theme::current();
    match name {
        "text" | "text-primary" | "foreground" => theme.text_primary,
        "text-muted" | "text-secondary" => theme.text_secondary,
        "accent" => theme.bg_accent,
        "link" => theme.text_link,
        "surface" | "background" => theme.editor_bg,
        _ => theme.text_primary,
    }
}

fn bounds(draws: &[Draw]) -> Option<Rect> {
    let mut found: Option<Rect> = None;
    for draw in draws {
        let rect = match draw {
            Draw::Clip(_, inner) => bounds(inner),
            Draw::Shape { outline, .. } => Some(match outline {
                Outline::Rounded(shape) => shape.bounding_box(),
                Outline::Path(path) => path.bounding_box(),
            }),
            Draw::Text { at, text, size, .. } => Some(Rect::new(
                at.x,
                at.y,
                at.x + f64::from(*size) * 0.62 * text.chars().count() as f64,
                at.y + f64::from(*size) * 1.3,
            )),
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

fn text_count(draws: &[Draw]) -> usize {
    draws
        .iter()
        .map(|draw| match draw {
            Draw::Clip(_, inner) => text_count(inner),
            Draw::Text { .. } => 1,
            _ => 0,
        })
        .sum()
}

fn paint_draws<S: PaintSink + ?Sized>(
    draws: &[Draw],
    painter: &mut Painter<'_, S>,
    at: Affine,
    texts: &mut [Option<Layout<BrushIndex>>],
    index: &mut usize,
    font_cx: &mut FontContext,
    layout_cx: &mut LayoutContext<BrushIndex>,
) {
    for draw in draws {
        match draw {
            Draw::Clip(rect, inner) => painter
                .with_fill_clip(RoundedRect::from_rect(*rect, 0.0), |painter| {
                    paint_draws(inner, painter, at, texts, index, font_cx, layout_cx)
                }),
            Draw::Shape {
                outline,
                fill,
                stroke,
            } => {
                if let Some(color) = fill {
                    outline.fill_with(painter, at, *color);
                }
                if let Some(edge) = stroke {
                    outline.stroke_with(painter, at, edge);
                }
            }
            Draw::Text {
                at: position,
                text,
                size,
                color,
            } => {
                let slot = &mut texts[*index];
                *index += 1;
                let layout = slot.get_or_insert_with(|| {
                    let settings = theme::ui_font_settings();
                    let builder = text::font_builder(
                        font_cx,
                        layout_cx,
                        text,
                        theme::ui_font(&settings.family),
                        *size,
                        settings.weight,
                    );
                    let mut layout = builder.build(text);
                    layout.break_all_lines(None);
                    layout
                });
                render_text(
                    painter,
                    at * Affine::translate(position.to_vec2()),
                    layout,
                    &[(*color).into()],
                    true,
                );
            }
        }
    }
}

impl Widget for PluginView {
    type Action = PluginViewClosed;

    fn accepts_focus(&self) -> bool {
        true
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::FontsChanged) {
            self.texts.iter_mut().for_each(|layout| *layout = None);
            ctx.request_layout();
        }
    }

    fn on_pointer_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &PointerEvent,
    ) {
        if matches!(event, PointerEvent::Down(_)) {
            ctx.submit_action::<PluginViewClosed>(PluginViewClosed);
            ctx.set_handled();
        }
    }

    fn on_text_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &TextEvent,
    ) {
        if keymap::pressed(&[Scope::Dialog], event) == Some(Command::Close) {
            ctx.submit_action::<PluginViewClosed>(PluginViewClosed);
            ctx.set_handled();
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        axis: Axis,
        _len_req: LenReq,
        _cross: Option<Length>,
    ) -> Length {
        ctx.context_size().length(axis).unwrap_or(Length::ZERO)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        self.room = size;
    }

    fn paint(
        &mut self,
        ctx: &mut PaintCtx<'_>,
        _props: &PropertiesRef<'_>,
        painter: &mut Painter<'_>,
    ) {
        let room = self.room.to_rect();
        let theme = theme::current();
        painter.fill(room, theme.viewer_bg.with_alpha(0.9)).draw();
        let (card, at) = self.card();
        painter.fill(card, theme.editor_bg).draw();
        painter
            .stroke(
                card,
                &Stroke::new(1.0),
                theme.text_secondary.with_alpha(0.2),
            )
            .draw();
        let (font_cx, layout_cx) = ctx.text_contexts();
        let mut index = 0;
        let draws = &self.draws;
        let texts = &mut self.texts;
        painter.with_fill_clip(card, |painter| {
            paint_draws(draws, painter, at, texts, &mut index, font_cx, layout_cx);
        });
    }

    fn accessibility_role(&self) -> Role {
        Role::Dialog
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        node: &mut Node,
    ) {
        node.set_modal();
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }

    fn as_layer(&mut self) -> Option<&mut dyn masonry::core::Layer> {
        Some(self)
    }
}

impl masonry::core::Layer for PluginView {
    fn capture_pointer_event(
        &mut self,
        _ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        _event: &PointerEvent,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Color as ApiColor, Stroke as ApiStroke};

    fn rect() -> SceneItem {
        SceneItem::Rect {
            rect: milly_api::Rect::new(10.0, 20.0, 100.0, 40.0),
            radius: 4.0,
            fill: Some(Brush::Color(ApiColor::rgb(10, 20, 30))),
            stroke: Some(ApiStroke::new(1.0, ApiColor::rgb(200, 0, 0))),
        }
    }

    #[test]
    fn a_rect_scene_gets_bounds_and_a_draw_command() {
        let mut scene = Scene::new();
        scene.push(rect());
        let mut draws = Vec::new();
        flatten(&scene.items, Affine::IDENTITY, &mut draws);
        assert_eq!(draws.len(), 1);
        assert_eq!(bounds(&draws), Some(Rect::new(10.0, 20.0, 110.0, 60.0)));
        assert_eq!(text_count(&draws), 0);
    }

    #[test]
    fn a_group_translates_its_children_and_clip() {
        let mut scene = Scene::new();
        scene.push(SceneItem::Group {
            transform: Transform::translate(5.0, 7.0),
            clip: Some(milly_api::Rect::new(0.0, 0.0, 50.0, 50.0)),
            items: vec![rect()],
        });
        let mut draws = Vec::new();
        flatten(&scene.items, Affine::IDENTITY, &mut draws);
        let Draw::Clip(clip, inner) = &draws[0] else {
            panic!("группа с клипом не превратилась в Clip");
        };
        assert_eq!(*clip, Rect::new(5.0, 7.0, 55.0, 57.0));
        assert!(
            matches!(&inner[0], Draw::Shape { outline: Outline::Rounded(shape), .. } if shape.rect() == Rect::new(15.0, 27.0, 115.0, 67.0))
        );
    }

    #[test]
    fn a_path_is_built_from_segments_and_text_is_counted() {
        let mut scene = Scene::new();
        scene.push(SceneItem::Path {
            segments: vec![
                PathSegment::MoveTo(milly_api::Point::new(0.0, 0.0)),
                PathSegment::LineTo(milly_api::Point::new(10.0, 0.0)),
                PathSegment::LineTo(milly_api::Point::new(10.0, 10.0)),
                PathSegment::Close,
            ],
            fill: None,
            stroke: Some(ApiStroke::new(2.0, Brush::Token("accent".into()))),
        });
        scene.push(SceneItem::Text {
            text: "Milly".into(),
            at: milly_api::Point::new(0.0, 20.0),
            size: 16.0,
            brush: Brush::Token("text".into()),
        });
        let mut draws = Vec::new();
        flatten(&scene.items, Affine::IDENTITY, &mut draws);
        assert_eq!(text_count(&draws), 1);
        assert!(
            bounds(&draws).is_some_and(|bounds| bounds.width() > 10.0 && bounds.height() > 20.0)
        );
    }
}
