use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PropertiesRef, RegisterCtx,
    Widget, WidgetMut, WidgetPod,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Insets, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LenDef, LenReq, Length};
use masonry::peniko::Color;

use super::layout::MaxContent;
use crate::ui::menu::{box_shadow, shadow_reach};
use crate::ui::theme;
use crate::ui::tokens::{Shadow, size};

pub(crate) fn paint_shell(painter: &mut Painter<'_>, bounds: Rect, shadow: &[Shadow], fill: Color) {
    let radius = bounds.height() / 2.0;
    let shape = RoundedRect::from_rect(bounds, radius);
    box_shadow(painter, shape, shadow);
    painter.fill(shape, fill).draw();
    for ring in theme::current().shadow_ring {
        let inner = RoundedRect::from_rect(bounds.inset(-ring.spread / 2.0), radius - ring.spread / 2.0);
        painter.stroke(&inner, &Stroke::new(ring.spread), ring.color).draw();
    }
}

pub(crate) fn dock_measure(
    ctx: &mut MeasureCtx<'_>,
    child: &mut WidgetPod<dyn Widget>,
    axis: Axis,
    len_req: LenReq,
    vertical_extra: f64,
    horizontal_extra: f64,
) -> Length {
    match (axis, len_req) {
        (Axis::Horizontal, LenReq::FitContent(space)) => space,
        (Axis::Horizontal, _) => Length::px(ctx.max_content(child, Axis::Horizontal, None).get() + horizontal_extra),
        (Axis::Vertical, _) => Length::px(ctx.max_content(child, Axis::Vertical, None).get() + vertical_extra),
    }
}

pub(crate) fn dock_fit(ctx: &mut LayoutCtx<'_>, child: &mut WidgetPod<dyn Widget>, size_: Size, horizontal_inset: f64) -> (f64, f64) {
    let room = (size_.width - horizontal_inset).max(0.0);
    let width = ctx.compute_length(child, LenDef::FitContent(Length::px(room)), size_.into(), Axis::Horizontal, None).get();
    let height = ctx.max_content(child, Axis::Vertical, Some(Length::px(width))).get();
    ctx.run_layout(child, Size::new(width, height));
    (width, height)
}

/// A restrained floating pill that groups compact actions over content.
pub struct Capsule {
    children: Vec<WidgetPod<dyn Widget>>,
    shadow: bool,
}

impl Capsule {
    pub fn new() -> Self {
        Capsule { children: Vec::new(), shadow: true }
    }

    /// A toolbar-embedded capsule without floating shadow paint insets.
    pub fn flat(mut self) -> Self {
        self.shadow = false;
        self
    }

    pub fn with(mut self, child: NewWidget<impl Widget + ?Sized>) -> Self {
        self.children.push(child.erased().to_pod());
        self
    }

    fn widths(&mut self, ctx: &mut impl MaxContent) -> Vec<f64> {
        self.children
            .iter_mut()
            .map(|child| ctx.max_content(child, Axis::Horizontal, None).get())
            .collect()
    }

    fn visible(widths: &[f64]) -> usize {
        widths.iter().filter(|width| **width > 0.0).count()
    }

    fn natural_width(widths: &[f64]) -> f64 {
        let count = Self::visible(widths);
        let content: f64 = widths.iter().sum();
        let gaps = size::CAPSULE_GAP * count.saturating_sub(1) as f64;
        size::CAPSULE_PADDING_X * 2.0 + content + gaps
    }
}

impl Default for Capsule {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Capsule {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        for child in &mut self.children {
            ctx.register_child(child);
        }
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, cross: Option<Length>) -> Length {
        match axis {
            Axis::Horizontal => {
                let widths = self.widths(ctx);
                let natural = Self::natural_width(&widths);
                Length::px(match len_req {
                    LenReq::MinContent => natural.min(size::CAPSULE_PADDING_X * 2.0 + size::CAPSULE_GAP * Self::visible(&widths).saturating_sub(1) as f64),
                    LenReq::MaxContent => natural,
                    LenReq::FitContent(space) => natural.min(space.get()),
                })
            }
            Axis::Vertical => {
                let width = cross.map_or(f64::INFINITY, |width| width.get());
                let mut height = 0.0_f64;
                for child in &mut self.children {
                    let child_width = ctx.max_content(child, Axis::Horizontal, None).get();
                    if child_width <= 0.0 {
                        continue;
                    }
                    let child_height = ctx.max_content(child, Axis::Vertical, Some(Length::px(child_width.min(width)))).get();
                    height = height.max(child_height);
                }
                Length::px(height + size::CAPSULE_PADDING_Y * 2.0)
            }
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size_: Size) {
        if self.shadow {
            ctx.set_paint_insets(Insets::uniform(shadow_reach(theme::current().capsule_shadow)));
        }
        let widths = self.widths(ctx);
        let natural = Self::natural_width(&widths);
        let available = (size_.width - size::CAPSULE_PADDING_X * 2.0).max(0.0);
        let content: f64 = widths.iter().sum();
        let count = Self::visible(&widths);
        let gaps = size::CAPSULE_GAP * count.saturating_sub(1) as f64;
        let overflow = (content + gaps - available).max(0.0);
        let gap = if count > 1 { (size::CAPSULE_GAP - overflow / (count - 1) as f64).max(0.0) } else { 0.0 };
        let mut x = if natural > size_.width {
            size::CAPSULE_PADDING_X - overflow.min(size::CAPSULE_PADDING_X)
        } else {
            (size_.width - natural) / 2.0 + size::CAPSULE_PADDING_X
        };
        let mut first = true;
        for (child, width) in self.children.iter_mut().zip(widths) {
            if width <= 0.0 {
                ctx.run_layout(child, Size::ZERO);
                ctx.place_child(child, Point::ORIGIN);
                continue;
            }
            if !first {
                x += gap;
            }
            first = false;
            let height = ctx.max_content(child, Axis::Vertical, Some(Length::px(width))).get().min(size_.height - size::CAPSULE_PADDING_Y * 2.0);
            ctx.run_layout(child, Size::new(width, height));
            ctx.place_child(child, Point::new(x.round(), ((size_.height - height) / 2.0).round()));
            x += width;
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let shadow = if self.shadow { t.capsule_shadow } else { &[] };
        paint_shell(painter, ctx.content_box(), shadow, t.capsule_bg);
    }

    fn accessibility_role(&self) -> Role {
        Role::Toolbar
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        self.children.iter().map(WidgetPod::id).collect()
    }
}

/// Centers a floating capsule above the bottom edge while letting pointer
/// events outside the capsule pass through to the content below.
pub struct FloatingDock {
    child: WidgetPod<dyn Widget>,
    inset: f64,
    lift: f64,
}

impl FloatingDock {
    pub fn bottom_center(child: NewWidget<impl Widget + ?Sized>) -> NewWidget<Self> {
        NewWidget::new(FloatingDock { child: child.erased().to_pod(), inset: size::CAPSULE_INSET, lift: 0.0 })
    }

    pub fn set_lift(this: &mut WidgetMut<'_, Self>, lift: f64) {
        if (this.widget.lift - lift).abs() > 0.01 {
            this.widget.lift = lift;
            this.ctx.request_layout();
        }
    }
}

impl Widget for FloatingDock {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.child);
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        dock_measure(ctx, &mut self.child, axis, len_req, self.inset * 2.0 + self.lift, self.inset * 2.0)
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size_: Size) {
        let (width, height) = dock_fit(ctx, &mut self.child, size_, self.inset * 2.0);
        let x = ((size_.width - width) / 2.0).max(0.0).round();
        let y = (size_.height - self.inset - self.lift - height).max(0.0).round();
        ctx.place_child(&mut self.child, Point::new(x, y));
    }

    fn paint(&mut self, _ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, _painter: &mut Painter<'_>) {}

    fn accepts_pointer_interaction(&self) -> bool {
        false
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.child.id()])
    }
}
