mod color;
mod paint;
mod presets;

use masonry::core::keyboard::{Key, KeyState, NamedKey};
use masonry::core::{Layer, TextEvent};

use super::*;
use color::{hsv, rgb};

fn field_size() -> Size {
    Size::new(size::COLOR_PICKER_FIELD_WIDTH, size::COLOR_PICKER_FIELD_HEIGHT)
}

#[derive(Debug)]
pub enum Picked {
    Color(String),
    Closed(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Field,
    Hue,
}

pub struct ColorPicker {
    hue: f64,
    saturation: f64,
    value: f64,
    drag: Option<Part>,
    anchor: Rect,
}

impl ColorPicker {
    pub fn new(hex: &str, anchor: Rect) -> NewWidget<Self> {
        let accent = theme::current().bg_accent.to_rgba8();
        let [r, g, b] = theme::parse_hex(hex).unwrap_or([accent.r, accent.g, accent.b]);
        let (hue, saturation, value) = hsv(r, g, b);
        NewWidget::new(ColorPicker { hue, saturation, value, drag: None, anchor })
    }

    #[cfg(test)]
    pub(crate) fn hex_value(&self) -> String {
        self.hex()
    }

    pub fn size() -> Size {
        let field = field_size();
        Size::new(
            size::SPACE_12 * 2.0 + field.width,
            size::SPACE_12 * 2.0 + size::COLOR_PICKER_SWATCH_SIZE + size::COLOR_PICKER_GAP + field.height + size::COLOR_PICKER_GAP + size::COLOR_PICKER_HUE_HEIGHT,
        )
    }

    fn field(bounds: Rect) -> Rect {
        Rect::from_origin_size(
            (
                bounds.x0 + size::SPACE_12,
                bounds.y0 + size::SPACE_12 + size::COLOR_PICKER_SWATCH_SIZE + size::COLOR_PICKER_GAP,
            ),
            field_size(),
        )
    }

    fn choose(&mut self, ctx: &mut EventCtx<'_>, color: masonry::peniko::Color) {
        let before = self.hex();
        let rgba = color.to_rgba8();
        (self.hue, self.saturation, self.value) = hsv(rgba.r, rgba.g, rgba.b);
        self.changed(ctx, &before);
    }

    fn changed(&self, ctx: &mut EventCtx<'_>, before: &str) {
        let hex = self.hex();
        if hex != before {
            ctx.submit_action::<Picked>(Picked::Color(hex));
        }
        ctx.request_paint_only();
    }

    fn hue_bar(bounds: Rect) -> Rect {
        let field = Self::field(bounds);
        Rect::new(field.x0, field.y1 + size::COLOR_PICKER_GAP, field.x1, field.y1 + size::COLOR_PICKER_GAP + size::COLOR_PICKER_HUE_HEIGHT)
    }

    fn hex(&self) -> String {
        let [r, g, b] = rgb(self.hue, self.saturation, self.value);
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    fn pick(&mut self, ctx: &mut EventCtx<'_>, part: Part, at: Point) {
        let before = self.hex();
        let bounds = ctx.content_box();
        match part {
            Part::Field => {
                let f = Self::field(bounds);
                self.saturation = ((at.x - f.x0) / f.width()).clamp(0.0, 1.0);
                self.value = 1.0 - ((at.y - f.y0) / f.height()).clamp(0.0, 1.0);
            }
            Part::Hue => {
                let h = Self::hue_bar(bounds);
                self.hue = ((at.x - h.x0) / h.width()).clamp(0.0, 1.0) * 360.0;
            }
        }
        self.changed(ctx, &before);
    }

    fn close(&self, ctx: &mut EventCtx<'_>) {
        ctx.submit_action::<Picked>(Picked::Closed(self.hex()));
        ctx.remove_layer(ctx.widget_id());
    }
}

impl Widget for ColorPicker {
    type Action = Picked;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        match event {
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                let at = ctx.local_position(e.state.position);
                let bounds = ctx.content_box();
                if let Some(index) = presets::at(bounds, at) {
                    self.choose(ctx, presets::colors()[index]);
                    ctx.set_handled();
                    return;
                }
                let part = if Self::field(bounds).inflate(size::COLOR_PICKER_KNOB_RADIUS, size::COLOR_PICKER_KNOB_RADIUS).contains(at) {
                    Part::Field
                } else if Self::hue_bar(bounds).inflate(size::COLOR_PICKER_KNOB_RADIUS, size::COLOR_PICKER_KNOB_RADIUS).contains(at) {
                    Part::Hue
                } else {
                    return;
                };
                self.drag = Some(part);
                ctx.capture_pointer();
                self.pick(ctx, part, at);
            }
            PointerEvent::Move(update) => {
                if let Some(part) = self.drag {
                    let at = ctx.local_position(update.current.position);
                    self.pick(ctx, part, at);
                }
            }
            PointerEvent::Up(_) | PointerEvent::Cancel(_) => self.drag = None,
            _ => {}
        }
        ctx.set_handled();
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        use crate::ui::keymap::{self, Command, Scope};
        if matches!(keymap::pressed(&[Scope::Dialog], event), Some(Command::Close | Command::Confirm)) {
            self.close(ctx);
            ctx.set_handled();
            return;
        }
        let TextEvent::Keyboard(key) = event else { return };
        if key.state != KeyState::Down {
            return;
        }
        if let Key::Character(digit) = &key.key
            && let Ok(number) = digit.parse::<usize>()
            && (1..=presets::COUNT).contains(&number)
        {
            self.choose(ctx, presets::colors()[number - 1]);
            ctx.set_handled();
            return;
        }
        let before = self.hex();
        let step = if key.modifiers.shift() { 0.01 } else { 0.05 };
        match &key.key {
            Key::Named(NamedKey::ArrowLeft) if key.modifiers.shift() => self.hue = (self.hue - 5.0).rem_euclid(360.0),
            Key::Named(NamedKey::ArrowRight) if key.modifiers.shift() => self.hue = (self.hue + 5.0).rem_euclid(360.0),
            Key::Named(NamedKey::ArrowLeft) => self.saturation = (self.saturation - step).clamp(0.0, 1.0),
            Key::Named(NamedKey::ArrowRight) => self.saturation = (self.saturation + step).clamp(0.0, 1.0),
            Key::Named(NamedKey::ArrowUp) => self.value = (self.value + step).clamp(0.0, 1.0),
            Key::Named(NamedKey::ArrowDown) => self.value = (self.value - step).clamp(0.0, 1.0),
            Key::Named(NamedKey::PageUp) => self.hue = (self.hue + 15.0).rem_euclid(360.0),
            Key::Named(NamedKey::PageDown) => self.hue = (self.hue - 15.0).rem_euclid(360.0),
            _ => return,
        }
        self.changed(ctx, &before);
        ctx.set_handled();
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        Length::px(Self::size().get_coord(axis))
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        self.draw(ctx, painter);
        if ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, ctx.content_box(), size::RADIUS_XL);
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::ColorWell
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(crate::i18n::t("colorPicker.label"));
        node.set_description(crate::i18n::t("colorPicker.hint"));
        node.set_value(self.hex());
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }

    fn as_layer(&mut self) -> Option<&mut dyn Layer> {
        Some(self)
    }
}

impl Layer for ColorPicker {
    fn capture_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        let position = match event {
            PointerEvent::Down(e) => e.state.position,
            _ => return,
        };
        let local = ctx.local_position(position);
        if ctx.border_box().contains(local) || self.anchor.contains(ctx.to_window(local)) {
            return;
        }
        self.close(ctx);
    }
}

#[cfg(test)]
mod tests {
    use masonry::app::RenderRootSignal;
    use masonry::core::WidgetId;
    use masonry::core::keyboard::Modifiers;

    use super::*;

    fn mount(hex: &str) -> (masonry::app::RenderRoot, crate::test_dir::Signals, WidgetId) {
        let picker = ColorPicker::new(hex, Rect::ZERO);
        let id = picker.id();
        let (mut root, signals) = crate::test_dir::watched(picker.erased(), 260, 260);
        let _ = root.redraw();
        root.focus_on(Some(id));
        (root, signals, id)
    }

    fn hex(root: &masonry::app::RenderRoot, id: WidgetId) -> String {
        root.get_widget(id).unwrap().downcast::<ColorPicker>().unwrap().inner().hex_value()
    }

    fn emitted(signals: &crate::test_dir::Signals) -> Vec<String> {
        std::mem::take(&mut *signals.borrow_mut())
            .into_iter()
            .filter_map(|signal| match signal {
                RenderRootSignal::Action(action, _) => action.downcast_ref::<Picked>().and_then(|picked| match picked {
                    Picked::Color(hex) => Some(hex.clone()),
                    Picked::Closed(_) => None,
                }),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn keyboard_adjusts_saturation_value_and_hue() {
        let _theme = theme::test_lock();
        let (mut root, signals, id) = mount("#ff0000");
        assert_eq!(hex(&root, id), "#ff0000");
        crate::test_dir::key(&mut root, Key::Named(NamedKey::ArrowLeft), Modifiers::empty());
        let lighter = hex(&root, id);
        assert_ne!(lighter, "#ff0000", "Left lowers saturation");
        assert_eq!(emitted(&signals), [lighter.clone()]);
        crate::test_dir::key(&mut root, Key::Named(NamedKey::ArrowDown), Modifiers::empty());
        let darker = hex(&root, id);
        assert_ne!(darker, lighter, "Down lowers brightness");
        crate::test_dir::key(&mut root, Key::Named(NamedKey::PageUp), Modifiers::empty());
        let warmer = hex(&root, id);
        assert_ne!(warmer, darker, "PageUp rotates hue");
        crate::test_dir::key(&mut root, Key::Named(NamedKey::ArrowRight), Modifiers::SHIFT);
        let finer = hex(&root, id);
        assert_ne!(finer, warmer, "Shift+Right rotates hue");
        crate::test_dir::key(&mut root, Key::Character("2".into()), Modifiers::empty());
        assert_eq!(hex(&root, id), presets::hex(presets::colors()[1]), "digits select accent presets");
        assert_eq!(root.focused_widget(), Some(id), "keyboard adjustment keeps focus on the picker");
    }
}
