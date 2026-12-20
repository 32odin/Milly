use masonry::accesskit::{Action, Node, Role};
use masonry::core::{
    AccessCtx, AccessEvent, ChildrenIds, CursorIcon, EventCtx, LayoutCtx, MeasureCtx, NewWidget,
    PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, Update, UpdateCtx,
    Widget, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Circle, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LenReq, Length};

use super::MenuChoice;
use crate::ui::text;
use crate::ui::theme;
use crate::ui::tokens::size;
use crate::ui::widgets::fixed_height;

/// An inline menu row with a label, a percentage hint and a track. Values are
/// normalized to `0.0..=1.0` and emitted as `MenuChoice::Slide`.
pub(super) struct MenuSlider {
    index: usize,
    label: String,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    disabled: bool,
    dragging: bool,
    label_line: text::Line,
    hint_line: text::Line,
}

impl MenuSlider {
    pub(super) fn new(
        index: usize,
        label: &str,
        value: f64,
        min: f64,
        max: f64,
        step: f64,
        disabled: bool,
    ) -> NewWidget<Self> {
        let min = min.min(max).clamp(0.0, 1.0);
        let max = max.max(min).clamp(0.0, 1.0);
        NewWidget::new(MenuSlider {
            index,
            label: label.to_owned(),
            value: value.clamp(min, max),
            min,
            max,
            step: step.abs().max(f64::EPSILON),
            disabled,
            dragging: false,
            label_line: text::Line::default(),
            hint_line: text::Line::default(),
        })
    }

    fn style() -> text::Style {
        text::Style::ui(size::SIZE_20)
    }

    fn hint_style() -> text::Style {
        text::Style::small()
    }

    pub(super) fn height() -> f64 {
        Self::style().line_height + size::SPACE_4 + size::SIZE_16 + size::PADDING_2XS * 2.0
    }

    fn track(bounds: Rect) -> (f64, f64, f64) {
        let radius = size::SIZE_12 / 2.0;
        let top = bounds.y0 + size::PADDING_2XS;
        let y = top + Self::style().line_height + size::SPACE_4 + size::SIZE_16 / 2.0;
        (bounds.x0 + radius, bounds.x1 - radius, y)
    }

    fn hint(&self) -> String {
        format!("{:.0}%", self.value * 100.0)
    }

    fn snap(&self, value: f64) -> f64 {
        let round = ((value - self.min) / self.step).round();
        let snapped = (self.min + round * self.step).clamp(self.min, self.max);
        // Keep persisted values free of binary floating-point tails.
        (snapped * 1000.0).round() / 1000.0
    }

    fn share(&self) -> f64 {
        if self.max > self.min {
            ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn value_at(&self, bounds: Rect, x: f64) -> f64 {
        let (left, right, _) = Self::track(bounds);
        let ratio = ((x - left) / (right - left).max(1.0)).clamp(0.0, 1.0);
        self.snap(self.min + (self.max - self.min) * ratio)
    }

    fn set_from(&mut self, ctx: &mut EventCtx<'_>, x: f64) {
        let next = self.value_at(ctx.content_box(), x);
        self.move_to(ctx, next);
    }

    fn move_to(&mut self, ctx: &mut EventCtx<'_>, value: f64) {
        if (value - self.value).abs() > f64::EPSILON {
            self.value = value;
            ctx.request_paint_only();
            ctx.submit_action::<MenuChoice>(MenuChoice::Slide(self.index, value));
        }
    }

    fn key_target(&self, event: &masonry::core::TextEvent) -> Option<f64> {
        use crate::ui::keymap::{self, Command, Scope};
        let command = keymap::pressed(&[Scope::Slider], event)?;
        let next = match command {
            Command::Increase => self.value + self.step,
            Command::Decrease => self.value - self.step,
            Command::First => self.min,
            Command::Last => self.max,
            _ => return None,
        };
        Some(self.snap(next))
    }
}

impl Widget for MenuSlider {
    type Action = MenuChoice;

    fn on_pointer_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &PointerEvent,
    ) {
        if self.disabled {
            return;
        }
        match event {
            PointerEvent::Down(down) if crate::ui::keymap::pointer::press(down.button) => {
                ctx.capture_pointer();
                ctx.request_focus();
                self.dragging = true;
                let at = ctx.local_position(down.state.position);
                self.set_from(ctx, at.x);
                ctx.set_handled();
            }
            PointerEvent::Move(update) if self.dragging => {
                let at = ctx.local_position(update.current.position);
                self.set_from(ctx, at.x);
                ctx.set_handled();
            }
            PointerEvent::Up(up)
                if self.dragging && crate::ui::keymap::pointer::press(up.button) =>
            {
                self.dragging = false;
                let at = ctx.local_position(up.state.position);
                self.set_from(ctx, at.x);
                ctx.set_handled();
            }
            PointerEvent::Cancel(_) if self.dragging => self.dragging = false,
            _ => {}
        }
    }

    fn on_text_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &masonry::core::TextEvent,
    ) {
        if self.disabled {
            return;
        }
        if let Some(next) = self.key_target(event) {
            self.move_to(ctx, next);
            ctx.set_handled();
        }
    }

    fn on_access_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &AccessEvent,
    ) {
        if self.disabled {
            return;
        }
        let delta = match event.action {
            Action::Increment => self.step,
            Action::Decrement => -self.step,
            _ => return,
        };
        let next = self.snap(self.value + delta);
        self.move_to(ctx, next);
    }

    fn accepts_focus(&self) -> bool {
        !self.disabled
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::FontsChanged) {
            self.label_line.clear();
            self.hint_line.clear();
            ctx.request_layout();
        } else if matches!(event, Update::FocusChanged(_)) {
            ctx.request_paint_only();
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(
        &mut self,
        ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        axis: Axis,
        len_req: LenReq,
        _cross: Option<Length>,
    ) -> Length {
        fixed_height(axis, len_req, Self::height(), || {
            let (fcx, lcx) = ctx.text_contexts();
            let width = self.label_line.width(fcx, lcx, &self.label, Self::style());
            width.ceil() + size::SIZE_64 + size::PADDING_XS * 2.0
        })
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(
        &mut self,
        ctx: &mut PaintCtx<'_>,
        _props: &PropertiesRef<'_>,
        painter: &mut Painter<'_>,
    ) {
        let t = theme::current();
        let bounds = ctx.content_box();
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
            return;
        }
        let style = Self::style();
        let hint_style = Self::hint_style();
        let top = bounds.y0 + size::PADDING_2XS;
        let hint = self.hint();
        let hint_layout = self
            .hint_line
            .layout(ctx, &hint, bounds.width(), hint_style);
        let hint_width = f64::from(hint_layout.width());
        let hint_color = if self.disabled {
            t.text_disabled
        } else {
            t.text_muted
        };
        render_text(
            painter,
            Affine::translate((
                bounds.x1 - size::PADDING_XS - hint_width,
                top + (style.line_height - hint_style.line_height) / 2.0,
            )),
            hint_layout,
            &[hint_color.into()],
            true,
        );
        let available =
            (bounds.width() - size::PADDING_XS * 2.0 - hint_width - size::SPACE_8).max(1.0);
        let label_layout = self.label_line.layout(ctx, &self.label, available, style);
        let label_color = if self.disabled {
            t.text_disabled
        } else {
            t.text_primary
        };
        render_text(
            painter,
            Affine::translate((bounds.x0 + size::PADDING_XS, top)),
            label_layout,
            &[label_color.into()],
            true,
        );
        let (x0, x1, y) = Self::track(bounds);
        let half = size::UNIT_3 / 2.0;
        let bar = RoundedRect::new(
            bounds.x0 + size::PADDING_XS,
            y - half,
            bounds.x1 - size::PADDING_XS,
            y + half,
            size::RADIUS_SM,
        );
        painter.fill(bar, t.bg_surface_overlay).draw();
        let center = Point::new(x0 + (x1 - x0) * self.share(), y);
        let knob = if self.disabled {
            t.text_disabled
        } else {
            t.text_accent
        };
        painter
            .fill(Circle::new(center, size::SIZE_12 / 2.0), knob)
            .draw();
        if ctx.is_focus_target() && !self.disabled {
            let ring = RoundedRect::from_rect(
                Rect::new(
                    bounds.x0 + size::PADDING_XS,
                    y - size::SIZE_16 / 2.0,
                    bounds.x1 - size::PADDING_XS,
                    y + size::SIZE_16 / 2.0,
                ),
                size::RADIUS_SM,
            );
            painter
                .stroke(ring, &Stroke::new(size::BORDER_1), t.text_accent)
                .draw();
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if self.disabled {
            CursorIcon::Default
        } else if self.dragging {
            CursorIcon::Grabbing
        } else {
            CursorIcon::Grab
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::Slider
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        node: &mut Node,
    ) {
        let (value, min, max, step) = (self.value, self.min, self.max, self.step);
        node.set_value(self.hint());
        node.set_label(self.label.clone());
        node.set_numeric_value(value);
        node.set_min_numeric_value(min);
        node.set_max_numeric_value(max);
        node.set_numeric_value_step(step);
        if !self.disabled {
            node.add_action(Action::Decrement);
            node.add_action(Action::Increment);
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
