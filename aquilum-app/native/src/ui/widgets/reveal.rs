use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, ComposeCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PropertiesMut, PropertiesRef, RegisterCtx, Update, UpdateCtx, Widget, WidgetMut,
    WidgetPod,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Point, Rect, Size, Vec2};
use masonry::layout::{LenReq, Length};

use crate::ui::motion;

use super::Intro;

/// Fades a pane in while sliding it a short distance into place. Motion tokens
/// decide the duration and travel, so turning animations off makes it appear
/// instantly and a motion profile scales the same transition everywhere.
pub struct Reveal {
    child: WidgetPod<dyn Widget>,
    intro: Intro,
    distance: f64,
}

impl Reveal {
    pub fn new(child: NewWidget<impl Widget + ?Sized>, seconds: f64, distance: f64) -> NewWidget<Self> {
        NewWidget::new(Reveal { child: child.erased().to_pod(), intro: Intro::new(seconds), distance })
    }

    pub fn replay(this: &mut WidgetMut<'_, Self>) {
        this.widget.intro.restart();
        this.ctx.set_opacity(this.widget.intro.value() as f32);
        this.ctx.request_anim_frame();
        this.ctx.request_compose();
    }

    fn offset(&self) -> f64 {
        motion::travel(self.distance) * (1.0 - self.intro.value())
    }
}

impl Widget for Reveal {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.child);
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::WidgetAdded) {
            ctx.set_opacity(self.intro.value() as f32);
            if self.intro.running() {
                ctx.request_anim_frame();
            }
            ctx.request_compose();
        }
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        let running = self.intro.advance(interval);
        ctx.set_opacity(self.intro.value() as f32);
        ctx.request_compose();
        if running {
            ctx.request_anim_frame();
        }
    }

    fn compose(&mut self, ctx: &mut ComposeCtx<'_>) {
        let offset = self.offset();
        ctx.set_child_scroll_translation(&mut self.child, Vec2::new(0.0, offset));
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        ctx.context_size().length(axis).unwrap_or(Length::ZERO)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        ctx.run_layout(&mut self.child, size);
        ctx.place_child(&mut self.child, Point::ORIGIN);
        ctx.set_clip_path(Rect::from_origin_size(Point::ORIGIN, size));
    }

    fn paint(&mut self, _ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, _painter: &mut Painter<'_>) {}

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.child.id()])
    }
}
