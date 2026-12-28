use super::*;

#[derive(Debug)]
pub struct Committed;

pub struct InputBox<W: Widget> {
    child: WidgetPod<W>,
    width: Option<f64>,
    filled: bool,
    size: ControlSize,
    dense: bool,
}

impl<W: Widget> InputBox<W> {
    pub fn new(child: NewWidget<W>, width: f64) -> NewWidget<Self> {
        NewWidget::new(InputBox { child: child.to_pod(), width: Some(width), filled: true, size: ControlSize::M.fit(), dense: false })
    }

    pub fn compact(child: NewWidget<W>) -> NewWidget<Self> {
        NewWidget::new(InputBox { child: child.to_pod(), width: None, filled: true, size: ControlSize::Xs.fit(), dense: false })
    }

    /// Compact property-row field: stays short on touch layouts and fits its
    /// content width instead of promoting to the large touch control.
    pub fn dense(child: NewWidget<W>) -> NewWidget<Self> {
        NewWidget::new(InputBox { child: child.to_pod(), width: None, filled: true, size: ControlSize::Xs, dense: true })
    }

    pub fn unfilled(mut input: NewWidget<Self>) -> NewWidget<Self> {
        input.widget.filled = false;
        input
    }

    fn padding(&self) -> (f64, f64) {
        if self.dense {
            (size::PROPERTY_FIELD_PADDING_X, size::PROPERTY_FIELD_PADDING_Y)
        } else {
            self.size.field_padding()
        }
    }

    fn content_height(&self) -> f64 {
        if self.dense {
            text::control_line_height(size::SIZE_20)
        } else {
            self.size.field_content()
        }
    }
}

impl<W: Widget> Widget for InputBox<W> {
    type Action = Committed;

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if let Update::ChildFocusChanged(focused) = event {
            ctx.request_paint_only();
            if !focused {
                ctx.submit_action::<Committed>(Committed);
            }
        }
    }

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.child);
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, cross: Option<Length>) -> Length {
        let (padding_x, padding_y) = self.padding();
        match (axis, self.width, len_req) {
            (Axis::Horizontal, Some(width), _) => Length::px(width),
            (Axis::Horizontal, None, LenReq::FitContent(space)) => space,
            (Axis::Horizontal, None, LenReq::MaxContent) if self.dense => {
                let width = ctx.max_content(&mut self.child, Axis::Horizontal, None);
                Length::px(width.get().ceil() + padding_x * 2.0)
            }
            (Axis::Horizontal, None, _) => Length::px(padding_x * 2.0),
            (Axis::Vertical, ..) => {
                let inner = self.width.or(cross.map(Length::get)).unwrap_or(0.0) - padding_x * 2.0;
                let height = ctx.max_content(&mut self.child, Axis::Vertical, Some(Length::px(inner)));
                Length::px(height.get().max(self.content_height()) + padding_y * 2.0)
            }
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size_: Size) {
        let (padding_x, padding_y) = self.padding();
        let inner = Size::new(size_.width - padding_x * 2.0, size_.height - padding_y * 2.0);
        let child = Size::new(inner.width, fit_height(ctx, &mut self.child, inner.width, inner.into()));
        ctx.run_layout(&mut self.child, child);
        let y = (size_.height - child.height) / 2.0;
        ctx.place_child(&mut self.child, Point::new(padding_x, y));
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let shape = RoundedRect::from_rect(ctx.content_box(), size::RADIUS_XL);
        if self.filled {
            painter.fill(shape, t.bg_surface).draw();
        }
        if ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, ctx.content_box(), size::RADIUS_XL);
            ring(painter, shape, t.border_focus);
        } else {
            ring(painter, shape, t.border_default);
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.child.id()])
    }
}
