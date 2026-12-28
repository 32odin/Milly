use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, CursorIcon, EventCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, Widget, WidgetPod,
};
use masonry::dpi::PhysicalPosition;
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Point, Size};
use masonry::layout::{LenReq, Length};

use crate::ui::icons::{self, Icon};
use crate::ui::tokens::{number, size};

/// Pointer drag emitted by [`WindowGrip`] / [`WindowDragArea`]: move a
/// floating window by `dx`/`dy` in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogMoved {
    pub dx: f64,
    pub dy: f64,
}

/// Pointer position in window logical coordinates. The transform includes the
/// card's current drag offset, so taking a delta of this point stays stable
/// while the window itself moves under the pointer.
fn window_point(ctx: &EventCtx<'_>, position: PhysicalPosition<f64>) -> Point {
    ctx.window_transform() * ctx.local_position(position)
}

fn drag_pointer(last: &mut Option<Point>, ctx: &mut EventCtx<'_>, event: &PointerEvent, focus: bool) -> bool {
    match event {
        PointerEvent::Down(e)
            if crate::ui::keymap::pointer::press(e.button)
                && ctx.pointer_capture_target_id().is_none() =>
        {
            *last = Some(window_point(ctx, e.state.position));
            ctx.capture_pointer();
            if focus {
                ctx.request_focus();
            }
            ctx.request_paint_only();
            ctx.set_handled();
            true
        }
        PointerEvent::Move(update) if let Some(previous) = *last => {
            let position = window_point(ctx, update.current.position);
            let delta = position - previous;
            *last = Some(position);
            if delta.x != 0.0 || delta.y != 0.0 {
                ctx.submit_action::<DialogMoved>(DialogMoved { dx: delta.x, dy: delta.y });
            }
            ctx.set_handled();
            true
        }
        PointerEvent::Up(e) if crate::ui::keymap::pointer::press(e.button) && last.is_some() => {
            *last = None;
            ctx.request_paint_only();
            ctx.set_handled();
            true
        }
        PointerEvent::Cancel(_) if last.is_some() => {
            *last = None;
            ctx.request_paint_only();
            true
        }
        _ => false,
    }
}

/// Small grab handle in a floating dialog header. Dragging it moves the
/// settings window without blocking clicks on the controls around it.
pub struct WindowGrip {
    icon: Icon,
    label: String,
    last: Option<Point>,
}

impl WindowGrip {
    pub fn new(label: &str) -> NewWidget<Self> {
        NewWidget::new(WindowGrip { icon: icons::MOVE_HORIZONTAL, label: label.to_owned(), last: None })
    }
}

impl Widget for WindowGrip {
    type Action = DialogMoved;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        let _ = drag_pointer(&mut self.last, ctx, event, true);
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        match axis {
            Axis::Horizontal | Axis::Vertical => Length::px(size::SIZE_32),
        }
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = crate::ui::theme::current();
        let bounds = ctx.content_box();
        let active = ctx.is_hovered() || self.last.is_some();
        let background = active.then(|| t.icon_button_bg_hover);
        let color = if active { t.icon_button_icon_hover } else { t.icon_faint };
        crate::ui::widgets::paint_glyph(painter, bounds, self.icon, background, color, size::ICON_BUTTON_ICON_SIZE, number::ICON_BUTTON_ICON_STROKE);
        if ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, bounds, size::RADIUS_LG);
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if self.last.is_some() { CursorIcon::Grabbing } else { CursorIcon::Grab }
    }

    fn accessibility_role(&self) -> Role {
        Role::Button
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

/// Draggable floating-dialog header area. Empty header space moves the window;
/// interactive children (close button, grip, fields) keep their own pointer
/// handling by capturing the pointer first.
pub struct WindowDragArea {
    child: WidgetPod<dyn Widget>,
    last: Option<Point>,
}

impl WindowDragArea {
    pub fn new(child: NewWidget<impl Widget + ?Sized>) -> NewWidget<Self> {
        NewWidget::new(WindowDragArea { child: child.erased().to_pod(), last: None })
    }
}

impl Widget for WindowDragArea {
    type Action = DialogMoved;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        let _ = drag_pointer(&mut self.last, ctx, event, false);
    }

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.child);
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, cross: Option<Length>) -> Length {
        ctx.compute_length(&mut self.child, len_req.into(), masonry::layout::LayoutSize::maybe(axis.cross(), cross), axis, cross)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        ctx.run_layout(&mut self.child, size);
        ctx.place_child(&mut self.child, Point::ZERO);
    }

    fn paint(&mut self, _ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, _painter: &mut Painter<'_>) {}

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if self.last.is_some() { CursorIcon::Grabbing } else { CursorIcon::Grab }
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.child.id()])
    }
}
