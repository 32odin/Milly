use super::*;

pub struct DropdownButton {
    label: String,
    line: text::Line,
    press: Press,
    open: bool,
    size: ControlSize,
}

impl DropdownButton {
    pub fn new(label: &str) -> NewWidget<Self> {
        NewWidget::new(DropdownButton { label: label.to_owned(), line: text::Line::default(), press: Press::default(), open: false, size: ControlSize::M.fit() })
    }

    pub fn set_open(this: &mut WidgetMut<'_, Self>, open: bool) {
        this.widget.open = open;
        this.ctx.request_paint_only();
    }

    #[cfg(test)]
    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn set_label(this: &mut WidgetMut<'_, Self>, label: &str) {
        this.widget.label = label.to_owned();
        this.ctx.request_paint_only();
        this.ctx.request_accessibility_update();
    }
}

fn open(ctx: &mut EventCtx<'_>, action: fn(Rect) -> Changed) {
    let rect = ctx.window_transform().transform_rect_bbox(ctx.border_box());
    ctx.submit_action::<Changed>(action(rect));
}

impl Widget for DropdownButton {
    type Action = Changed;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if ctx.is_disabled() {
            return;
        }
        if self.press.pointer(ctx, event) {
            open(ctx, Changed::OpenMenu);
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &masonry::core::TextEvent) {
        use masonry::core::keyboard::{Key, KeyState, NamedKey};
        if ctx.is_disabled() {
            return;
        }
        if let masonry::core::TextEvent::Keyboard(key) = event
            && key.state == KeyState::Down
            && (matches!(&key.key, Key::Named(NamedKey::Enter))
                || matches!(&key.key, Key::Character(text) if text.as_str() == " "))
        {
            open(ctx, Changed::OpenMenu);
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        if ctx.is_disabled() {
            return;
        }
        if event.action == Action::Click {
            open(ctx, Changed::OpenMenu);
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::HoveredChanged(_) | Update::FocusChanged(_) => ctx.request_paint_only(),
            Update::FontsChanged => {
                self.line.clear();
                ctx.request_layout();
            }
            _ => {}
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        match (axis, len_req) {
            (Axis::Horizontal, LenReq::MinContent) => Length::ZERO,
            (Axis::Horizontal, _) => Length::px(size::INPUT_WIDTH),
            (Axis::Vertical, _) => Length::px(self.size.field_padding().1 * 2.0 + self.size.field_content()),
        }
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let disabled = ctx.is_disabled();
        let enabled = !disabled;
        let active = enabled && (ctx.is_hovered() || self.press.down || self.open);
        let alpha: f32 = if disabled { number::OPACITY_50 as f32 } else { 1.0 };
        let shape = RoundedRect::from_rect(bounds, size::RADIUS_XL);
        let fill = if active { t.bg_surface_overlay } else { t.bg_surface };
        painter.fill(shape, fill.multiply_alpha(alpha)).draw();
        let focused = enabled && (ctx.has_focus_target() || self.open);
        let edge = if focused { t.border_focus } else { t.border_default };
        super::ring(painter, shape, edge.multiply_alpha(alpha));
        if enabled && ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, bounds, size::RADIUS_XL);
        }
        let ((padding_x, padding_y), icon) = (self.size.field_padding(), self.size.field_icon());
        let text_width = bounds.width() - padding_x * 2.0 - icon - size::INPUT_GAP;
        let style = text::Style::ui(self.size.field_content());
        let layout = self.line.layout(ctx, &self.label, text_width.max(0.0), style);
        let origin = Affine::translate((bounds.x0 + padding_x, bounds.y0 + padding_y));
        render_text(painter, origin, layout, &[t.text_primary.multiply_alpha(alpha).into()], true);
        let chevron = Point::new(bounds.x1 - padding_x - icon, bounds.center().y - icon / 2.0);
        let glyph = if self.open { icons::CHEVRON_UP } else { icons::CHEVRON_DOWN };
        glyph.draw(painter, chevron, icon, number::BUTTON_ICON_STROKE, t.icon_faint.multiply_alpha(alpha));
    }

    fn get_cursor(&self, ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if ctx.is_disabled() { CursorIcon::Default } else { CursorIcon::Pointer }
    }

    fn accessibility_role(&self) -> Role {
        Role::ComboBox
    }

    fn accessibility(&mut self, ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
        node.set_value(self.label.clone());
        if ctx.is_disabled() {
            node.set_disabled();
        } else {
            node.add_action(Action::Click);
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

pub struct Swatch {
    press: Press,
    color: Option<[u8; 3]>,
    label: String,
    tip: Tip,
}

impl Swatch {
    /// Colour chip showing the current value; falls back to the accent colour
    /// when the field is not a valid hex RGB value yet.
    pub fn new(hex: &str, label: &str) -> NewWidget<Self> {
        NewWidget::new(Swatch {
            press: Press::default(),
            color: theme::parse_hex(hex),
            label: label.to_owned(),
            tip: Tip::new(true),
        })
    }
}

impl Widget for Swatch {
    type Action = Changed;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        self.tip.pointer(ctx, event);
        if self.press.pointer(ctx, event) {
            open(ctx, Changed::OpenColor);
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &masonry::core::TextEvent) {
        use masonry::core::keyboard::{Key, KeyState, NamedKey};
        if let masonry::core::TextEvent::Keyboard(key) = event
            && key.state == KeyState::Down
            && (matches!(&key.key, Key::Named(NamedKey::Enter))
                || matches!(&key.key, Key::Character(text) if text.as_str() == " "))
        {
            open(ctx, Changed::OpenColor);
            ctx.set_handled();
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if let Update::FocusChanged(_) = event {
            ctx.request_paint_only();
        }
        self.tip.update(ctx, event);
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, _interval: u64) {
        self.tip.anim_frame(ctx, &self.label);
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, _axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        Length::px(ControlSize::M.fit().field_content())
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let shape = RoundedRect::from_rect(ctx.content_box(), size::RADIUS_MD);
        let fill = self
            .color
            .map_or(t.bg_accent, |[r, g, b]| masonry::peniko::Color::from_rgb8(r, g, b));
        painter.fill(shape, fill).draw();
        if ctx.is_hovered() {
            painter.fill(shape, t.bg_surface_overlay).draw();
        }
        ring(painter, shape, if self.press.down { t.border_focus } else { t.border_default });
        if ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, ctx.content_box(), size::RADIUS_MD);
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        CursorIcon::Pointer
    }

    fn accessibility_role(&self) -> Role {
        Role::Button
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
        node.add_action(Action::Click);
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        if event.action == Action::Click {
            open(ctx, Changed::OpenColor);
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

#[cfg(test)]
mod tests {
    use masonry::app::RenderRootSignal;
    use masonry::core::keyboard::{Key, Modifiers, NamedKey};
    use masonry::core::{NewWidget, WidgetId};
    use masonry::properties::types::CrossAxisAlignment;
    use masonry::widgets::Flex;

    use super::*;
    use crate::test_dir;

    fn mount(dropdown: NewWidget<DropdownButton>) -> (masonry::app::RenderRoot, crate::test_dir::Signals, WidgetId) {
        let id = dropdown.id();
        let row = NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Start).with_fixed(dropdown));
        let (mut root, signals) = test_dir::watched(row.erased(), 260, 48);
        let _ = root.redraw();
        (root, signals, id)
    }

    fn opens(signals: &crate::test_dir::Signals) -> usize {
        let signals = std::mem::take(&mut *signals.borrow_mut());
        signals
            .into_iter()
            .filter(|signal| match signal {
                RenderRootSignal::Action(action, _) => matches!(action.downcast_ref::<Changed>(), Some(Changed::OpenMenu(_))),
                _ => false,
            })
            .count()
    }

    fn click(root: &mut masonry::app::RenderRoot, bounds: Rect) {
        let mut state = test_dir::pointer_at(bounds.center().x, bounds.center().y, 1.0);
        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, state.clone()));
        root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state.clone())));
        state.buttons.remove(masonry::core::PointerButton::Primary);
        root.handle_pointer_event(PointerEvent::Up(test_dir::primary(state)));
        let _ = root.redraw();
    }

    #[test]
    fn the_dropdown_uses_the_field_size_and_opens_from_the_keyboard() {
        let _theme = crate::ui::theme::test_lock();
        let (mut root, signals, id) = mount(DropdownButton::new("Dark"));
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        let field_height = size::INPUT_PADDING_Y * 2.0 + size::INPUT_CONTENT_HEIGHT;
        assert_eq!((bounds.width(), bounds.height()), (size::INPUT_WIDTH, field_height));
        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), Some(id));
        test_dir::key(&mut root, Key::Named(NamedKey::Enter), Modifiers::empty());
        test_dir::key(&mut root, Key::Character(" ".into()), Modifiers::empty());
        let _ = root.redraw();
        assert_eq!(opens(&signals), 2);
        click(&mut root, bounds);
        assert_eq!(opens(&signals), 1);
    }

    #[test]
    fn a_disabled_dropdown_neither_focuses_nor_opens() {
        let _theme = crate::ui::theme::test_lock();
        let (mut root, signals, id) = mount(DropdownButton::new("Dark").disabled(true));
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), None);
        test_dir::key(&mut root, Key::Named(NamedKey::Enter), Modifiers::empty());
        test_dir::key(&mut root, Key::Character(" ".into()), Modifiers::empty());
        click(&mut root, bounds);
        assert_eq!(opens(&signals), 0);
    }
}
