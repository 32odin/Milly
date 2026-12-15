use super::*;

pub struct Switch {
    on: bool,
    label: String,
    press: Press,
    travel: f64,
}

impl Switch {
    pub fn new(on: bool, label: &str) -> NewWidget<Self> {
        NewWidget::new(Switch { on, label: label.to_owned(), press: Press::default(), travel: if on { 1.0 } else { 0.0 } })
    }

    pub fn locked(on: bool, label: &str) -> NewWidget<Self> {
        Switch::new(on, label).disabled(true)
    }

    pub fn travel(&self) -> f64 {
        self.travel
    }

    pub fn resume(this: &mut WidgetMut<'_, Self>, travel: f64) {
        this.widget.travel = travel;
        if travel != if this.widget.on { 1.0 } else { 0.0 } {
            this.ctx.request_anim_frame();
            this.ctx.request_paint_only();
        }
    }

    pub fn set(this: &mut WidgetMut<'_, Self>, on: bool) {
        if this.widget.on != on {
            this.widget.on = on;
            this.ctx.request_anim_frame();
            this.ctx.request_paint_only();
            this.ctx.request_accessibility_update();
        }
    }

    fn target() -> (f64, f64) {
        let height = ControlSize::Xs.touch_target(size::SWITCH_HEIGHT);
        (size::SWITCH_WIDTH.max(height), height)
    }

    fn track(bounds: Rect) -> Rect {
        Rect::from_center_size(bounds.center(), Size::new(size::SWITCH_WIDTH, size::SWITCH_HEIGHT))
    }

    fn toggle(&mut self, ctx: &mut EventCtx<'_>) {
        if ctx.is_disabled() {
            return;
        }
        self.on = !self.on;
        ctx.request_anim_frame();
        ctx.request_paint_only();
        ctx.request_accessibility_update();
        ctx.submit_action::<Changed>(Changed::Bool(self.on));
    }
}

impl Widget for Switch {
    type Action = Changed;

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        let goal = if self.on { 1.0 } else { 0.0 };
        self.travel = motion::approach(self.travel, goal, motion::step(interval as f64 / 1e9, motion::NORMAL));
        ctx.request_paint_only();
        if self.travel != goal {
            ctx.request_anim_frame();
        }
    }

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if self.press.pointer(ctx, event) {
            self.toggle(ctx);
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &masonry::core::TextEvent) {
        use masonry::core::keyboard::{Key, KeyState, NamedKey};
        if let masonry::core::TextEvent::Keyboard(key) = event
            && key.state == KeyState::Down
            && (matches!(&key.key, Key::Named(NamedKey::Enter))
                || matches!(&key.key, Key::Character(text) if text.as_str() == " "))
        {
            self.toggle(ctx);
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if let Update::FocusChanged(_) = event {
            ctx.request_paint_only();
        }
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        if event.action == Action::Click {
            self.toggle(ctx);
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        let (width, height) = Self::target();
        Length::px(match axis {
            Axis::Horizontal => width,
            Axis::Vertical => height,
        })
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = Self::track(ctx.content_box());
        let disabled = ctx.is_disabled();
        let alpha: f32 = if disabled { number::OPACITY_50 as f32 } else { 1.0 };
        let track = RoundedRect::from_rect(bounds, bounds.height() / 2.0);
        let track_color = if self.on { t.bg_accent } else { t.bg_surface_active };
        painter.fill(track, track_color.multiply_alpha(alpha)).draw();
        let inset = size::SWITCH_HANDLE_INSET;
        let x = bounds.x0 + inset + size::SWITCH_HANDLE_TRAVEL * bezier(EASE_DEFAULT, self.travel);
        let r = size::SWITCH_HANDLE_SIZE / 2.0;
        let handle = Circle::new((x + r, bounds.center().y), r);
        let rect = RoundedRect::from_rect(Rect::from_center_size(handle.center, Size::new(r * 2.0, r * 2.0)), r);
        let glow = |blur, color: masonry::peniko::Color| Shadow { x: 0.0, y: 0.0, blur, spread: 0.0, color: color.multiply_alpha(alpha) };
        box_shadow(painter, rect, &[glow(1.0, t.shadow_sm), glow(3.0, t.shadow_md)]);
        painter.fill(handle, t.bg_static_white.multiply_alpha(alpha)).draw();
        if ctx.has_focus_target() && !disabled {
            crate::ui::widgets::focus_ring(painter, bounds, bounds.height() / 2.0);
        }
    }

    fn get_cursor(&self, ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if ctx.is_disabled() { CursorIcon::Default } else { CursorIcon::Pointer }
    }

    fn accessibility_role(&self) -> Role {
        Role::Switch
    }

    fn accessibility(&mut self, ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
        node.set_toggled(if self.on { Toggled::True } else { Toggled::False });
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

#[cfg(test)]
mod tests {
    use masonry::app::RenderRootSignal;
    use masonry::core::keyboard::{Key, Modifiers, NamedKey};
    use masonry::core::{NewWidget, PointerEvent, WidgetId};
    use masonry::properties::types::CrossAxisAlignment;
    use masonry::widgets::Flex;

    use super::*;
    use crate::test_dir;

    fn mount(switch: NewWidget<Switch>) -> (masonry::app::RenderRoot, crate::test_dir::Signals, WidgetId) {
        let id = switch.id();
        let row = NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Start).with_fixed(switch));
        let (mut root, signals) = test_dir::watched(row.erased(), 160, 48);
        let _ = root.redraw();
        (root, signals, id)
    }

    fn toggles(signals: &crate::test_dir::Signals) -> Vec<bool> {
        let signals = std::mem::take(&mut *signals.borrow_mut());
        signals
            .into_iter()
            .filter_map(|signal| match signal {
                RenderRootSignal::Action(action, _) => action.downcast_ref::<Changed>().and_then(|changed| match changed {
                    Changed::Bool(on) => Some(*on),
                    _ => None,
                }),
                _ => None,
            })
            .collect()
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
    fn the_switch_uses_the_switch_tokens_and_toggles_with_keyboard_and_pointer() {
        let _theme = crate::ui::theme::test_lock();
        let (mut root, signals, id) = mount(Switch::new(false, "demo"));
        assert_eq!(
            (size::SWITCH_WIDTH, size::SWITCH_HEIGHT, size::SWITCH_HANDLE_SIZE, size::SWITCH_HANDLE_INSET, size::SWITCH_HANDLE_TRAVEL),
            (36.0, 20.0, 16.0, 2.0, 16.0)
        );
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        assert_eq!((bounds.width(), bounds.height()), (size::SWITCH_WIDTH, size::SWITCH_HEIGHT));

        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), Some(id));
        test_dir::key(&mut root, Key::Named(NamedKey::Enter), Modifiers::empty());
        let _ = root.redraw();
        assert_eq!(toggles(&signals), [true]);

        click(&mut root, bounds);
        assert_eq!(toggles(&signals), [false]);
    }

    #[test]
    fn a_locked_or_disabled_switch_neither_focuses_nor_toggles() {
        let _theme = crate::ui::theme::test_lock();
        for switch in [Switch::locked(false, "locked"), Switch::new(true, "disabled").disabled(true)] {
            let (mut root, signals, id) = mount(switch);
            let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
            root.focus_on(Some(id));
            assert_eq!(root.focused_widget(), None, "a disabled switch took focus");
            test_dir::key(&mut root, Key::Named(NamedKey::Enter), Modifiers::empty());
            test_dir::key(&mut root, Key::Character(" ".into()), Modifiers::empty());
            click(&mut root, bounds);
            assert!(toggles(&signals).is_empty(), "a disabled switch emitted a toggle");
            let inner = root.get_widget(id).unwrap().downcast::<Switch>().unwrap().inner();
            assert_eq!(inner.travel(), if inner.on { 1.0 } else { 0.0 }, "a disabled switch changed state");
        }
    }
}
