use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, CursorIcon, EventCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, Widget,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Point, Size};
use masonry::layout::{LenReq, Length};

use crate::ui::icons::{self, Icon};
use crate::ui::tokens::{number, size};

/// Pointer drag emitted by [`WindowGrip`]: move a floating window by `dx`/`dy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DialogMoved {
    pub dx: f64,
    pub dy: f64,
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
        match event {
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                self.last = Some(ctx.local_position(e.state.position));
                ctx.capture_pointer();
                ctx.request_focus();
                ctx.request_paint_only();
                ctx.set_handled();
            }
            PointerEvent::Move(update) if let Some(last) = self.last => {
                let position = ctx.local_position(update.current.position);
                let delta = position - last;
                self.last = Some(position);
                if delta.x != 0.0 || delta.y != 0.0 {
                    ctx.submit_action::<DialogMoved>(DialogMoved { dx: delta.x, dy: delta.y });
                }
                ctx.set_handled();
            }
            PointerEvent::Up(e) if crate::ui::keymap::pointer::press(e.button) && self.last.is_some() => {
                self.last = None;
                ctx.request_paint_only();
                ctx.set_handled();
            }
            PointerEvent::Cancel(_) => {
                self.last = None;
                ctx.request_paint_only();
            }
            _ => {}
        }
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
