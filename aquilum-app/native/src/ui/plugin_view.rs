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
use masonry::kurbo::{Affine, Axis, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LenReq, Length};
use masonry::parley::{FontContext, Layout, LayoutContext};
use masonry::peniko::{Brush, Color, Fill, Style};

use milly_api::{HitRegion, Scene};

use super::keymap::{self, Command, Scope};
use super::scene_paint::{Draw, bounds, flatten};
use super::tokens::{number, size};
use super::{icons, text, theme};

const MARGIN: f64 = size::SPACE_24;
const PADDING: f64 = size::SPACE_16;
const FALLBACK: Size = Size::new(size::PLUGIN_VIEW_FALLBACK_WIDTH, size::PLUGIN_VIEW_FALLBACK_HEIGHT);

#[derive(Debug)]
pub enum PluginViewAction {
    Closed,
    Hit(String),
    Drag { id: String, dx: f64, dy: f64 },
}

pub struct PluginView {
    draws: Vec<Draw>,
    texts: Vec<Option<Layout<BrushIndex>>>,
    content: Rect,
    room: Size,
    hits: Vec<HitRegion>,
    press: Option<(String, Point)>,
    embedded: bool,
}

impl PluginView {
    pub fn new(scene: Scene) -> NewWidget<Self> {
        Self::build(scene, false)
    }

    /// A plugin view embedded in a main-area tab: no modal card, close button
    /// or backdrop dismissal; the host page owns scrolling and chrome.
    pub fn new_embedded(scene: Scene) -> NewWidget<Self> {
        Self::build(scene, true)
    }

    fn build(scene: Scene, embedded: bool) -> NewWidget<Self> {
        let draws = flatten(&scene.items);
        let content =
            bounds(&draws).unwrap_or_else(|| Rect::from_origin_size(Point::ORIGIN, FALLBACK));
        let texts = vec![None; text_count(&draws)];
        NewWidget::new(PluginView {
            draws,
            texts,
            content,
            room: Size::ZERO,
            hits: scene.hits,
            press: None,
            embedded,
        })
    }

    fn card_scale(&self) -> f64 {
        let room = self.content_box(self.room);
        (room.width() / self.content.width().max(1.0))
            .min(room.height() / self.content.height().max(1.0))
            .min(1.0)
    }

    fn embedded_scale(&self, width: f64) -> f64 {
        (width / self.content.width().max(1.0)).min(1.0)
    }

    fn embedded_affine(&self) -> Affine {
        let scale = self.embedded_scale(self.room.width);
        let left = ((self.room.width - self.content.width() * scale) / 2.0).max(0.0);
        Affine::translate((left - self.content.x0 * scale, -self.content.y0 * scale))
            * Affine::scale(scale)
    }

    fn hit_at(&self, local: Point) -> Option<String> {
        let at = if self.embedded {
            self.embedded_affine()
        } else {
            let (card, at) = self.card();
            if !card.rect().contains(local) {
                return None;
            }
            at
        };
        self.hits
            .iter()
            .rev()
            .find(|hit| {
                let rect = Rect::new(
                    hit.rect.x,
                    hit.rect.y,
                    hit.rect.x + hit.rect.width,
                    hit.rect.y + hit.rect.height,
                );
                at.transform_rect_bbox(rect).contains(local)
            })
            .map(|hit| hit.id.clone())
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

    fn close_rect(&self) -> Rect {
        let (card, _) = self.card();
        let side = size::SIZE_32;
        let inset = size::SPACE_8;
        Rect::from_origin_size(
            Point::new(card.rect().x1 - side - inset, card.rect().y0 + inset),
            Size::new(side, side),
        )
    }
}

fn text_count(draws: &[Draw]) -> usize {
    draws
        .iter()
        .map(|draw| match draw {
            Draw::Clip(_, inner) => text_count(inner),
            Draw::Text { spans, .. } => spans.len(),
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
                spans,
                size,
            } => {
                let mut x = 0.0;
                for (text, color) in spans {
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
                    let advance = f64::from(layout.width());
                    render_text(
                        painter,
                        at * Affine::translate(
                            position.to_vec2() + masonry::kurbo::Vec2::new(x, 0.0),
                        ),
                        layout,
                        &[(*color).into()],
                        true,
                    );
                    x += advance;
                }
            }
            Draw::Glyphs(run) => paint_glyphs(painter, run, at),
            Draw::Image { rect, image } => paint_image(painter, *rect, image, at),
        }
    }
}

fn paint_image<S: PaintSink + ?Sized>(
    painter: &mut Painter<'_, S>,
    rect: Rect,
    image: &masonry::peniko::ImageBrush,
    at: Affine,
) {
    let (natural_width, natural_height) = (
        f64::from(image.image.width),
        f64::from(image.image.height),
    );
    if natural_width <= 0.0 || natural_height <= 0.0 {
        return;
    }
    // SVG images default to "meet": scale to fit and centre in the box.
    let target = at.transform_rect_bbox(rect);
    let scale = (target.width() / natural_width).min(target.height() / natural_height);
    let size = masonry::kurbo::Size::new(natural_width * scale, natural_height * scale);
    let origin = masonry::kurbo::Point::new(
        target.x0 + (target.width() - size.width) / 2.0,
        target.y0 + (target.height() - size.height) / 2.0,
    );
    painter.with_fill_clip(RoundedRect::from_rect(target, 0.0), |painter| {
        painter.draw_image(
            image,
            Affine::translate(origin.to_vec2()) * Affine::scale(scale),
        );
    });
}

fn paint_glyphs<S: PaintSink + ?Sized>(
    painter: &mut Painter<'_, S>,
    run: &milly_api::GlyphRun,
    at: Affine,
) {
    let face = crate::ui::scene_paint::font_data(run);
    let glyphs = crate::ui::scene_paint::glyph_list(run);
    let color = run
        .color
        .map(|color| Color::from_rgba8(color.r, color.g, color.b, color.a))
        .unwrap_or_else(|| theme::current().text_primary);
    painter
        .glyphs(&face, Brush::Solid(color))
        .transform(at)
        .font_size(run.size)
        .hint(true)
        .draw(&Style::Fill(Fill::NonZero), &glyphs);
}

impl Widget for PluginView {
    type Action = PluginViewAction;

    fn accepts_focus(&self) -> bool {
        !self.embedded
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
        match event {
            PointerEvent::Down(press) => {
                // Modal clicks inside the scene card belong to the plugin; the
                // close button, backdrop and Esc dismiss the view. Embedded
                // tab views only react to hit regions.
                let local = ctx.local_position(press.state.position);
                if self.embedded {
                    if let Some(hit) = self.hit_at(local) {
                        self.press = Some((hit, local));
                        ctx.capture_pointer();
                        ctx.set_handled();
                    }
                } else {
                    let inside = self.card().0.rect().contains(local);
                    if self.close_rect().contains(local) || !inside {
                        ctx.submit_action::<PluginViewAction>(PluginViewAction::Closed);
                        ctx.set_handled();
                    } else if let Some(hit) = self.hit_at(local) {
                        self.press = Some((hit, local));
                        ctx.capture_pointer();
                        ctx.set_handled();
                    }
                }
            }
            PointerEvent::Move(_) if self.press.is_some() => {
                ctx.set_handled();
            }
            PointerEvent::Up(up) => {
                let Some((hit, start)) = self.press.take() else {
                    return;
                };
                let local = ctx.local_position(up.state.position);
                let scale = if self.embedded {
                    self.embedded_scale(self.room.width)
                } else {
                    self.card_scale()
                }
                .max(0.0001);
                let (dx, dy) = ((local.x - start.x) / scale, (local.y - start.y) / scale);
                if dx.hypot(dy) > 2.0 {
                    ctx.submit_action::<PluginViewAction>(PluginViewAction::Drag { id: hit, dx, dy });
                } else {
                    ctx.submit_action::<PluginViewAction>(PluginViewAction::Hit(hit));
                }
                ctx.set_handled();
            }
            PointerEvent::Cancel(_) => {
                self.press = None;
            }
            _ => {}
        }
    }

    fn on_text_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &TextEvent,
    ) {
        if !self.embedded
            && keymap::pressed(&[Scope::Dialog], event) == Some(Command::Close)
        {
            ctx.submit_action::<PluginViewAction>(PluginViewAction::Closed);
            ctx.set_handled();
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        axis: Axis,
        len_req: LenReq,
        cross: Option<Length>,
    ) -> Length {
        if !self.embedded {
            return ctx.context_size().length(axis).unwrap_or(Length::ZERO);
        }
        match axis {
            Axis::Horizontal => match len_req {
                LenReq::MinContent => Length::ZERO,
                LenReq::MaxContent => Length::px(self.content.width().ceil()),
                LenReq::FitContent(space) => {
                    Length::px(self.content.width().ceil().min(space.get()))
                }
            },
            Axis::Vertical => {
                let width = cross.map_or(self.content.width(), |length| length.get());
                let scale = self.embedded_scale(width);
                Length::px((self.content.height() * scale).ceil())
            }
        }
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
        let (font_cx, layout_cx) = ctx.text_contexts();
        let mut index = 0;
        if self.embedded {
            let at = self.embedded_affine();
            painter.fill(room, theme.editor_bg).draw();
            let draws = &self.draws;
            let texts = &mut self.texts;
            painter.with_fill_clip(room, |painter| {
                paint_draws(draws, painter, at, texts, &mut index, font_cx, layout_cx);
            });
            return;
        }
        painter.fill(room, theme.plugin_view_backdrop).draw();
        let (card, at) = self.card();
        painter.fill(card, theme.editor_bg).draw();
        painter
            .stroke(
                card,
                &Stroke::new(size::BORDER_1),
                theme.plugin_view_border,
            )
            .draw();
        let draws = &self.draws;
        let texts = &mut self.texts;
        painter.with_fill_clip(card, |painter| {
            paint_draws(draws, painter, at, texts, &mut index, font_cx, layout_cx);
        });
        let close = self.close_rect();
        painter
            .fill(
                RoundedRect::from_rect(close, size::RADIUS_LG),
                theme.bg_surface_overlay,
            )
            .draw();
        icons::X.draw(
            painter,
            close.center() - (size::SIZE_16 / 2.0, size::SIZE_16 / 2.0),
            size::SIZE_16,
            number::BUTTON_ICON_STROKE,
            theme.icon_primary,
        );
    }

    fn accessibility_role(&self) -> Role {
        if self.embedded {
            Role::GenericContainer
        } else {
            Role::Dialog
        }
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        node: &mut Node,
    ) {
        if !self.embedded {
            node.set_modal();
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }

    fn as_layer(&mut self) -> Option<&mut dyn masonry::core::Layer> {
        (!self.embedded).then_some(self as &mut dyn masonry::core::Layer)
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
    use crate::ui::scene_paint::{Outline, affine, color};
    use milly_api::{
        Brush, Color as ApiColor, PathSegment, SceneItem, Stroke as ApiStroke, Transform,
    };

    fn rect() -> SceneItem {
        SceneItem::Rect {
            rect: milly_api::Rect::new(10.0, 20.0, 100.0, 40.0),
            radius: 4.0,
            fill: Some(Brush::Color(ApiColor::rgb(10, 20, 30))),
            stroke: Some(ApiStroke::new(1.0, ApiColor::rgb(200, 0, 0))),
        }
    }

    #[test]
    fn a_plugin_view_closes_from_its_button_and_backdrop_but_not_card_clicks() {
        use masonry::app::RenderRootSignal;
        use masonry::core::PointerEvent;
        use crate::test_dir;

        let _theme = theme::test_lock();
        let mut scene = Scene::new();
        scene.push(rect());
        let view = PluginView::new(scene);
        let id = view.id();
        let (mut root, signals) = test_dir::watched(view.erased(), 640, 480);
        let _ = root.redraw();
        let closed = |signals: &test_dir::Signals| {
            let signals = std::mem::take(&mut *signals.borrow_mut());
            signals.into_iter().any(|signal| match signal {
                RenderRootSignal::Action(action, _) => matches!(
                    action.downcast_ref::<PluginViewAction>(),
                    Some(PluginViewAction::Closed)
                ),
                _ => false,
            })
        };
        let click = |root: &mut masonry::app::RenderRoot, x: f64, y: f64| {
            let state = test_dir::pointer_at(x, y, 1.0);
            root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, state.clone()));
            root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state)));
            let _ = root.redraw();
        };
        let (close, card) = {
            let widget = root.get_widget(id).unwrap();
            let view = widget.downcast::<PluginView>().unwrap().inner();
            (view.close_rect(), view.card().0.rect())
        };
        click(&mut root, card.center().x, card.center().y);
        assert!(!closed(&signals), "клик внутри карточки закрыл просмотр");
        click(&mut root, close.center().x, close.center().y);
        assert!(closed(&signals), "кнопка закрытия не закрыла просмотр");
        click(&mut root, 2.0, 2.0);
        assert!(closed(&signals), "клик по фону не закрыл просмотр");
    }

    #[test]
    fn clicking_a_hit_region_submits_its_structured_id() {
        use masonry::app::RenderRootSignal;
        use masonry::core::PointerEvent;
        use crate::test_dir;

        let _theme = theme::test_lock();
        let mut scene = Scene::new();
        scene.push(rect());
        scene.hits.push(milly_api::HitRegion {
            id: "open:Notes/Plan.md".into(),
            rect: milly_api::Rect::new(10.0, 20.0, 100.0, 40.0),
        });
        let view = PluginView::new(scene);
        let id = view.id();
        let (mut root, signals) = test_dir::watched(view.erased(), 640, 480);
        let _ = root.redraw();
        let (at, target) = {
            let widget = root.get_widget(id).unwrap();
            let view = widget.downcast::<PluginView>().unwrap().inner();
            let (_, at) = view.card();
            let point = at * masonry::kurbo::Point::new(60.0, 40.0);
            (point, view.hit_at(point))
        };
        assert_eq!(target.as_deref(), Some("open:Notes/Plan.md"));
        let state = test_dir::pointer_at(at.x, at.y, 1.0);
        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, state.clone()));
        root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state.clone())));
        root.handle_pointer_event(PointerEvent::Up(test_dir::primary(state)));
        let signals = std::mem::take(&mut *signals.borrow_mut());
        assert!(signals.into_iter().any(|signal| match signal {
            RenderRootSignal::Action(action, _) => matches!(
                action.downcast_ref::<PluginViewAction>(),
                Some(PluginViewAction::Hit(hit)) if hit == "open:Notes/Plan.md"
            ),
            _ => false,
        }));
    }

    #[test]
    fn an_embedded_plugin_view_submits_hits_without_modal_close_actions() {
        use masonry::app::RenderRootSignal;
        use masonry::core::PointerEvent;
        use crate::test_dir;

        let _theme = theme::test_lock();
        let mut scene = Scene::new();
        scene.push(rect());
        scene.hits.push(milly_api::HitRegion {
            id: "open:Notes/Plan.md".into(),
            rect: milly_api::Rect::new(10.0, 20.0, 100.0, 40.0),
        });
        let view = PluginView::new_embedded(scene);
        let id = view.id();
        let (mut root, signals) = test_dir::watched(view.erased(), 640, 480);
        let _ = root.redraw();
        let click = |root: &mut masonry::app::RenderRoot, x: f64, y: f64| {
            let state = test_dir::pointer_at(x, y, 1.0);
            root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, state.clone()));
            root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state.clone())));
            root.handle_pointer_event(PointerEvent::Up(test_dir::primary(state)));
        };
        let point = {
            let widget = root.get_widget(id).unwrap();
            let view = widget.downcast::<PluginView>().unwrap().inner();
            assert!(view.embedded, "the view is in embedded tab mode");
            view.embedded_affine() * masonry::kurbo::Point::new(60.0, 40.0)
        };
        click(&mut root, point.x, point.y);
        let first = std::mem::take(&mut *signals.borrow_mut());
        assert!(first.into_iter().any(|signal| match signal {
            RenderRootSignal::Action(action, _) => matches!(
                action.downcast_ref::<PluginViewAction>(),
                Some(PluginViewAction::Hit(hit)) if hit == "open:Notes/Plan.md"
            ),
            _ => false,
        }));
        click(&mut root, 2.0, 2.0);
        let second = std::mem::take(&mut *signals.borrow_mut());
        assert!(
            second.into_iter().all(|signal| match signal {
                RenderRootSignal::Action(action, _) => !matches!(
                    action.downcast_ref::<PluginViewAction>(),
                    Some(PluginViewAction::Closed)
                ),
                _ => true,
            }),
            "an embedded tab view must not emit Closed from a backdrop click"
        );
    }

    #[test]
    fn later_hit_regions_win_over_overlapping_earlier_ones() {
        use crate::test_dir;

        let _theme = theme::test_lock();
        let mut scene = Scene::new();
        scene.push(rect());
        scene.hits.push(milly_api::HitRegion {
            id: "canvas:g|select".into(),
            rect: milly_api::Rect::new(10.0, 20.0, 100.0, 40.0),
        });
        scene.hits.push(milly_api::HitRegion {
            id: "canvas:t|select".into(),
            rect: milly_api::Rect::new(20.0, 25.0, 30.0, 20.0),
        });
        let view = PluginView::new(scene);
        let id = view.id();
        let (mut root, _) = test_dir::watched(view.erased(), 640, 480);
        let _ = root.redraw();
        let target = {
            let widget = root.get_widget(id).unwrap();
            let view = widget.downcast::<PluginView>().unwrap().inner();
            let (_, at) = view.card();
            let inside = at * masonry::kurbo::Point::new(30.0, 30.0);
            let outside = at * masonry::kurbo::Point::new(90.0, 50.0);
            (view.hit_at(inside), view.hit_at(outside))
        };
        assert_eq!(target.0.as_deref(), Some("canvas:t|select"));
        assert_eq!(target.1.as_deref(), Some("canvas:g|select"));
    }

    #[test]
    fn dragging_a_hit_region_submits_scene_space_delta() {
        use masonry::app::RenderRootSignal;
        use masonry::core::PointerEvent;
        use crate::test_dir;

        let _theme = theme::test_lock();
        let mut scene = Scene::new();
        scene.push(rect());
        scene.hits.push(milly_api::HitRegion {
            id: "canvas:a|select".into(),
            rect: milly_api::Rect::new(10.0, 20.0, 100.0, 40.0),
        });
        let view = PluginView::new(scene);
        let id = view.id();
        let (mut root, signals) = test_dir::watched(view.erased(), 640, 480);
        let _ = root.redraw();
        let (start, end) = {
            let widget = root.get_widget(id).unwrap();
            let view = widget.downcast::<PluginView>().unwrap().inner();
            let (_, at) = view.card();
            (
                at * masonry::kurbo::Point::new(60.0, 40.0),
                at * masonry::kurbo::Point::new(90.0, 50.0),
            )
        };
        let down = test_dir::pointer_at(start.x, start.y, 1.0);
        let moved_state = test_dir::pointer_at(end.x, end.y, 1.0);
        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, down.clone()));
        root.handle_pointer_event(PointerEvent::Down(test_dir::primary(down)));
        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, moved_state.clone()));
        root.handle_pointer_event(PointerEvent::Up(test_dir::primary(moved_state)));
        let action = std::mem::take(&mut *signals.borrow_mut())
            .into_iter()
            .find_map(|signal| match signal {
                RenderRootSignal::Action(action, _) => {
                    let action = action.downcast_ref::<PluginViewAction>()?;
                    match action {
                        PluginViewAction::Drag { id, dx, dy } => Some((id.clone(), *dx, *dy)),
                        _ => None,
                    }
                }
                _ => None,
            })
            .expect("drag action");
        assert_eq!(action.0, "canvas:a|select");
        assert!((action.1 - 30.0).abs() < 0.01 && (action.2 - 10.0).abs() < 0.01, "{action:?}");
    }

    #[test]
    fn a_rect_scene_gets_bounds_and_a_draw_command() {
        let draws = flatten(&[rect()]);
        assert_eq!(draws.len(), 1);
        assert_eq!(bounds(&draws), Some(Rect::new(10.0, 20.0, 110.0, 60.0)));
        assert_eq!(text_count(&draws), 0);
    }

    #[test]
    fn a_data_uri_image_becomes_an_image_draw() {
        use base64::Engine;
        let png = include_bytes!("../../assets/icon-64.png");
        let source = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        );
        let draws = flatten(&[SceneItem::Image {
            source,
            rect: milly_api::Rect::new(0.0, 0.0, 16.0, 16.0),
        }]);
        assert!(matches!(draws.first(), Some(Draw::Image { .. })));
        assert_eq!(bounds(&draws), Some(Rect::new(0.0, 0.0, 16.0, 16.0)));
    }

    #[test]
    fn a_group_translates_its_children_and_clip() {
        let mut scene = Scene::new();
        scene.push(SceneItem::Group {
            transform: Transform::translate(5.0, 7.0),
            clip: Some(milly_api::Rect::new(0.0, 0.0, 50.0, 50.0)),
            items: vec![rect()],
        });
        let draws = flatten(&scene.items);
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
            spans: vec![milly_api::TextSpan::new("Milly")],
            at: milly_api::Point::new(0.0, 20.0),
            size: 16.0,
            brush: Brush::Token("text".into()),
        });
        let draws = flatten(&scene.items);
        assert_eq!(text_count(&draws), 1);
        assert!(
            bounds(&draws).is_some_and(|bounds| bounds.width() > 10.0 && bounds.height() > 20.0)
        );
        assert_eq!(
            color(&Brush::Token("missing".into())),
            theme::current().text_primary
        );
        let current = theme::current();
        assert_eq!(color(&Brush::Token("surface".into())), current.bg_surface_subtle);
        assert_eq!(color(&Brush::Token("border".into())), current.border_default);
        assert_eq!(color(&Brush::Token("danger".into())), current.text_danger);
        assert_eq!(affine(Transform::identity()), Affine::IDENTITY);
    }

    #[test]
    fn the_plugin_ui_guide_lists_every_supported_scene_token() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/PLUGIN-UI.md");
        let guide = std::fs::read_to_string(&path).expect("docs/PLUGIN-UI.md is readable");
        for token in crate::ui::scene_paint::HOST_UI_TOKENS {
            assert!(
                guide.contains(&format!("`{token}`")),
                "docs/PLUGIN-UI.md does not document scene token `{token}`"
            );
        }
    }
}
