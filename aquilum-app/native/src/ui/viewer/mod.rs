mod video;

use std::path::PathBuf;
use std::time::Instant;

use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, CursorIcon, EventCtx, Layer, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, ScrollDelta, TextEvent,
    Update, UpdateCtx, Widget, WidgetId,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Rect, Size, Vec2};
use masonry::layout::{LenReq, Length};
use masonry::peniko::ImageBrush;

use super::keymap::{self, Command, Scope};
use super::player::{Control, Session};
use super::theme;
use super::widgets::{Intro, NORMAL};

#[derive(Debug)]
pub struct ViewerClosed;

/// Embedded video's "expand" control asks the host to show the full-window player.
#[derive(Clone, Debug)]
pub struct ViewerExpanded(pub PathBuf);

enum Shown {
    Image(ImageBrush),
    Video { path: PathBuf, owner: Option<WidgetId> },
}

pub struct Viewer {
    shown: Shown,
    embedded: bool,
    size: Size,
    intro: Intro,
    session: Session,
    seen: u64,
    layer: crate::render::fade::LayerId,
    zoom: f64,
    pan: Vec2,
    drag: Option<(Point, Vec2)>,
    initial_focus: bool,
}

impl Viewer {
    pub fn image(image: ImageBrush) -> NewWidget<Self> {
        Self::open(Shown::Image(image), false)
    }

    /// Image preview embedded in the editor area (no modal backdrop or click-to-close).
    pub fn image_embedded(image: ImageBrush) -> NewWidget<Self> {
        Self::open(Shown::Image(image), true)
    }

    pub fn video(path: PathBuf, owner: WidgetId) -> NewWidget<Self> {
        Self::open(Shown::Video { path, owner: Some(owner) }, false)
    }

    /// Video preview embedded in the editor area.
    pub fn video_embedded(path: PathBuf) -> NewWidget<Self> {
        Self::open(Shown::Video { path, owner: None }, true)
    }

    fn open(shown: Shown, embedded: bool) -> NewWidget<Self> {
        NewWidget::new(Viewer {
            shown,
            embedded,
            size: Size::ZERO,
            intro: Intro::new(NORMAL),
            session: Session::default(),
            seen: 0,
            layer: Default::default(),
            zoom: 1.0,
            pan: Vec2::ZERO,
            drag: None,
            initial_focus: false,
        })
    }

    fn placed_image(&self, room: Rect, image: &ImageBrush) -> Rect {
        let base = fit(image, room, 1.0);
        let center = base.center() + self.pan;
        Rect::from_center_size(center, base.size() * self.zoom)
    }

    fn image_pointer(&mut self, ctx: &mut EventCtx<'_>, event: &PointerEvent) -> bool {
        let image = match &self.shown {
            Shown::Image(image) => image.clone(),
            Shown::Video { .. } => return false,
        };
        let room = self.size.to_rect();
        match event {
            PointerEvent::Down(down) if crate::ui::keymap::pointer::press(down.button) => {
                if down.state.count >= 2 {
                    self.zoom = 1.0;
                    self.pan = Vec2::ZERO;
                    self.drag = None;
                    ctx.request_paint_only();
                    ctx.set_handled();
                    return true;
                }
                if !self.embedded {
                    return false;
                }
                let p = ctx.local_position(down.state.position);
                self.drag = Some((p, self.pan));
                ctx.capture_pointer();
                ctx.request_focus();
                ctx.request_paint_only();
                ctx.set_handled();
                true
            }
            PointerEvent::Move(update) if let Some((start, base)) = self.drag => {
                let p = ctx.local_position(update.current.position);
                self.pan = base + (p - start);
                ctx.request_paint_only();
                ctx.set_handled();
                true
            }
            PointerEvent::Up(_) | PointerEvent::Cancel(_) if self.drag.is_some() => {
                self.drag = None;
                ctx.request_paint_only();
                ctx.set_handled();
                true
            }
            PointerEvent::Scroll(scroll) if self.embedded => {
                let delta = match scroll.delta {
                    ScrollDelta::LineDelta(_, y) => f64::from(y),
                    ScrollDelta::PixelDelta(p) => p.y / 50.0,
                    ScrollDelta::PageDelta(_, y) => f64::from(y) * 4.0,
                };
                let p = ctx.local_position(scroll.state.position);
                let old = self.placed_image(room, &image);
                let next = (self.zoom * (delta * 0.15).exp()).clamp(0.25, 8.0);
                if (next - self.zoom).abs() > 1e-9 && old.width() > 0.0 && old.height() > 0.0 {
                    let fx = (p.x - old.x0) / old.width();
                    let fy = (p.y - old.y0) / old.height();
                    let width = old.width() * next / self.zoom;
                    let height = old.height() * next / self.zoom;
                    let center = Point::new(p.x - fx * width + width * 0.5, p.y - fy * height + height * 0.5);
                    self.pan += center - old.center();
                    self.zoom = next;
                    ctx.request_paint_only();
                }
                ctx.set_handled();
                true
            }
            _ => false,
        }
    }
}

fn fit(image: &ImageBrush, room: Rect, most: f64) -> Rect {
    let (width, height) = (f64::from(image.image.width), f64::from(image.image.height));
    let k = (room.width() / width).min(room.height() / height).min(most);
    Rect::from_center_size(room.center(), (width * k, height * k))
}

fn draw(ctx: &PaintCtx<'_>, painter: &mut Painter<'_>, image: &ImageBrush, place: Rect) {
    let scale = ctx.scale_factor();
    let snap = |v: f64| (v * scale).round() / scale;
    let k = place.width() / f64::from(image.image.width);
    let k = if (k * scale - 1.0).abs() < 0.01 { 1.0 / scale } else { k };
    painter.draw_image(image, Affine::translate((snap(place.x0), snap(place.y0))) * Affine::scale(k));
}

impl Drop for Viewer {
    fn drop(&mut self) {
        if let Shown::Video { path, owner } = &self.shown {
            crate::video::fit(path, None);
            if let Some(owner) = owner {
                crate::ui::timer::wake(*owner, Instant::now());
            }
        }
    }
}

impl Widget for Viewer {
    type Action = ViewerClosed;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if matches!(self.shown, Shown::Image(_)) {
            if self.image_pointer(ctx, event) {
                return;
            }
            if !self.embedded && matches!(event, PointerEvent::Down(_)) {
                ctx.submit_action::<ViewerClosed>(ViewerClosed);
            }
            return;
        }
        self.video_pointer(ctx, event);
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        match keymap::pressed(&[Scope::Viewer], event) {
            Some(Command::Close) => ctx.submit_action::<ViewerClosed>(ViewerClosed),
            Some(command) => self.video_key(ctx, command),
            None => return,
        }
        ctx.set_handled();
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        let mut more = false;
        if !self.embedded {
            more = self.intro.advance(interval);
            ctx.set_opacity(self.intro.value() as f32);
            self.layer.covers(ctx.widget_id().to_raw(), !more);
        }
        if let Shown::Video { path, .. } = &self.shown {
            let busy = crate::video::tick(std::slice::from_ref(path)).1;
            let serial = crate::video::state(path).map_or(0, |state| state.serial);
            let (repaint, animating, due) = self.session.tick();
            more |= busy || animating;
            if let Some(at) = due {
                crate::ui::timer::wake(ctx.widget_id(), at);
            }
            if repaint || std::mem::replace(&mut self.seen, serial) != serial {
                ctx.request_render();
            }
        }
        if more {
            ctx.request_anim_frame();
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::WidgetAdded) {
            if !self.embedded {
                ctx.set_opacity(0.0);
                ctx.request_anim_frame();
            }
            if matches!(self.shown, Shown::Video { .. }) {
                self.session.stir();
                ctx.request_anim_frame();
            }
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        ctx.context_size().length(axis).unwrap_or(Length::ZERO)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        self.size = size;
        if self.embedded && !self.initial_focus {
            self.initial_focus = true;
            ctx.request_focus();
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let room = self.size.to_rect();
        let background = if self.embedded { theme::current().editor_bg } else { theme::current().viewer_bg };
        painter.fill(room, background).draw();
        match &self.shown {
            Shown::Image(image) => {
                let place = if self.embedded {
                    self.placed_image(room, image)
                } else {
                    fit(image, room, 1.0)
                };
                draw(ctx, painter, image, place);
            }
            Shown::Video { .. } => self.paint_video(ctx, painter),
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, pos: Point) -> CursorIcon {
        if self.embedded && matches!(self.shown, Shown::Image(_)) {
            return if self.drag.is_some() { CursorIcon::Grabbing } else { CursorIcon::Grab };
        }
        match self.controls().hit(pos).filter(|_| self.controls_shown()) {
            Some(Control::Track) => CursorIcon::Grab,
            Some(_) => CursorIcon::Pointer,
            None => CursorIcon::Default,
        }
    }

    fn accessibility_role(&self) -> Role {
        if self.embedded {
            Role::GenericContainer
        } else {
            Role::Dialog
        }
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        if !self.embedded {
            node.set_modal();
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }

    fn as_layer(&mut self) -> Option<&mut dyn Layer> {
        (!self.embedded).then_some(self as &mut dyn Layer)
    }
}

impl Layer for Viewer {
    fn capture_pointer_event(&mut self, _ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, _event: &PointerEvent) {}
}

#[cfg(test)]
mod tests {
    use masonry::core::{PointerScrollEvent, ScrollDelta};

    use super::*;
    use crate::test_dir;

    fn picture() -> ImageBrush {
        ImageBrush::new(masonry::peniko::ImageData {
            data: masonry::peniko::Blob::new(std::sync::Arc::new([10u8, 20, 30, 255])),
            format: masonry::peniko::ImageFormat::Rgba8,
            alpha_type: masonry::peniko::ImageAlphaType::Alpha,
            width: 1,
            height: 1,
        })
    }

    #[test]
    fn an_embedded_image_zooms_pans_and_resets() {
        let _theme = theme::test_lock();
        let view = Viewer::image_embedded(picture());
        let id = view.id();
        let (mut root, _signals) = test_dir::watched(view.erased(), 640, 480);
        let _ = root.redraw();
        let state = test_dir::pointer_at(200.0, 180.0, 1.0);
        root.handle_pointer_event(PointerEvent::Scroll(PointerScrollEvent {
            pointer: test_dir::MOUSE,
            delta: ScrollDelta::LineDelta(0.0, 3.0),
            state: state.clone(),
        }));
        let zoom = root.get_widget(id).unwrap().downcast::<Viewer>().unwrap().inner().zoom;
        assert!(zoom > 1.2, "wheel zooms the embedded image: {zoom}");

        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, state.clone()));
        root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state.clone())));
        let moved = test_dir::pointer_at(260.0, 210.0, 1.0);
        let mut pressed = moved.clone();
        pressed.buttons.insert(masonry::core::PointerButton::Primary);
        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, pressed.clone()));
        root.handle_pointer_event(PointerEvent::Move(masonry::core::PointerUpdate {
            pointer: test_dir::MOUSE,
            current: pressed,
            coalesced: vec![],
            predicted: vec![],
        }));
        root.handle_pointer_event(PointerEvent::Up(test_dir::primary(moved)));
        let pan = root.get_widget(id).unwrap().downcast::<Viewer>().unwrap().inner().pan;
        assert!(pan.x.abs() > 1.0 || pan.y.abs() > 1.0, "drag pans the zoomed image: {pan:?}");

        let mut double = state;
        double.count = 2;
        root.handle_pointer_event(PointerEvent::Down(test_dir::primary(double)));
        let viewer = root.get_widget(id).unwrap().downcast::<Viewer>().unwrap().inner();
        assert_eq!((viewer.zoom, viewer.pan), (1.0, Vec2::ZERO), "double click resets zoom and pan");
    }
}
