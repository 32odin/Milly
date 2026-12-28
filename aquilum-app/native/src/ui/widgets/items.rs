use std::time::{Duration, Instant, SystemTime};

use masonry::accesskit::{Action, Node, Role};
use masonry::core::{
    AccessCtx, AccessEvent, CursorIcon, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx,
    PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, TextEvent, Update,
    UpdateCtx, Widget, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, RoundedRect, Size};
use masonry::layout::{LenReq, Length};
use masonry::peniko::Color;

use crate::ui::icons::{self, Icon};
use crate::ui::icons::logos::Logo;
use crate::ui::tokens::{number, size};
use crate::ui::{text, theme};

use super::{Paint, Press, Pressed};

/// Иконка без действия: квадрат `container`, внутри иконка `size` с обводкой `stroke` в
/// пикселях (как `vector-effect: non-scaling-stroke`).
pub struct IconView {
    icon: Icon,
    container: f64,
    size: f64,
    stroke: f64,
    color: Paint,
    spin: bool,
}

const SPIN_FRAMES: f64 = 36.0;

fn spin_frame() -> Duration {
    Duration::from_secs_f64(crate::ui::motion::LOOP / SPIN_FRAMES)
}

impl IconView {
    pub fn new(icon: Icon, container: f64, size: f64, stroke: f64, color: Paint) -> NewWidget<Self> {
        NewWidget::new(IconView { icon, container, size, stroke, color, spin: false })
    }

    pub fn spinning(mut view: NewWidget<Self>) -> NewWidget<Self> {
        view.widget.spin = true;
        view
    }

    fn spins(&self) -> bool {
        self.spin && crate::ui::motion::on()
    }

    fn turn(&self) -> f64 {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
        let period = crate::ui::motion::LOOP;
        if self.spins() { now.as_secs_f64() % period / period * std::f64::consts::TAU } else { 0.0 }
    }
}

impl Widget for IconView {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::WidgetAdded) && self.spins() {
            ctx.request_anim_frame();
        }
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, _interval: u64) {
        if self.spins() {
            ctx.request_paint_only();
            crate::ui::timer::wake(ctx.widget_id(), Instant::now() + spin_frame());
        }
    }

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, _axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        Length::px(self.container)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let origin = ctx.content_box().center() - masonry::kurbo::Vec2::new(self.size / 2.0, self.size / 2.0);
        // Обводка задана в пикселях, а `draw` ждёт единицы сетки 24×24.
        let stroke = self.stroke * 24.0 / self.size;
        self.icon.turned(self.turn()).draw(painter, origin, self.size, stroke, (self.color)(&theme::current()));
    }

    fn accessibility_role(&self) -> Role {
        Role::Image
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
pub struct LogoView(&'static Logo);

impl LogoView {
    pub fn new(logo: &'static Logo) -> NewWidget<Self> {
        NewWidget::new(LogoView(logo))
    }
}

impl Widget for LogoView {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, _axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        Length::px(size::SIZE_24)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        self.0.draw(painter, ctx.content_box().origin(), size::SIZE_24, theme::current().text_primary);
    }

    fn accessibility_role(&self) -> Role {
        Role::Image
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipTone {
    Success,
    Danger,
    Muted,
    Neutral,
}

pub struct Chip {
    label: String,
    selected: bool,
    icon: Option<Icon>,
    tail: Option<Icon>,
    warning: bool,
    badge: Option<ChipTone>,
    tint: Option<(Color, Color)>,
    link: bool,
    compact: bool,
    line: text::Line,
    press: Option<Press>,
}

impl Chip {
    pub fn new(label: &str, selected: bool) -> NewWidget<Self> {
        NewWidget::new(Chip { label: label.to_owned(), selected, icon: None, tail: None, warning: false, badge: None, tint: None, link: false, compact: false, line: text::Line::default(), press: Some(Press::default()) })
    }

    /// Non-interactive warning pill used inside the dictation capsule.
    pub fn warning(icon: Icon, label: String) -> NewWidget<Self> {
        NewWidget::new(Chip { label, selected: false, icon: Some(icon), tail: None, warning: true, badge: None, tint: None, link: false, compact: false, line: text::Line::default(), press: None })
    }

    /// Interactive accent pill with a trailing arrow, used to open a background note.
    pub fn link(label: String) -> NewWidget<Self> {
        NewWidget::new(Chip { label, selected: true, icon: None, tail: Some(icons::ARROW_RIGHT), warning: false, badge: None, tint: None, link: true, compact: false, line: text::Line::default(), press: Some(Press::default()) })
    }

    /// Non-interactive status pill for settings and plugin rows.
    pub fn badge(label: &str, tone: ChipTone) -> NewWidget<Self> {
        NewWidget::new(Chip { label: label.to_owned(), selected: false, icon: None, tail: None, warning: false, badge: Some(tone), tint: None, link: false, compact: false, line: text::Line::default(), press: None })
    }

    /// Compact neutral property pill that keeps text room without growing the row.
    pub fn compact_removable(label: &str) -> NewWidget<Self> {
        NewWidget::new(Chip { label: label.to_owned(), selected: false, icon: None, tail: Some(icons::X), warning: false, badge: None, tint: None, link: false, compact: true, line: text::Line::default(), press: Some(Press::default()) })
    }

    /// Compact colored property pill for tags.
    pub fn compact_tinted(label: &str, fill: Color, ink: Color) -> NewWidget<Self> {
        NewWidget::new(Chip { label: label.to_owned(), selected: false, icon: None, tail: Some(icons::X), warning: false, badge: None, tint: Some((fill, ink)), link: false, compact: true, line: text::Line::default(), press: Some(Press::default()) })
    }

    #[cfg(test)]
    pub fn label(&self) -> &str {
        &self.label
    }

    fn interactive(&self) -> bool {
        self.press.is_some()
    }

    fn icon_size(&self) -> f64 {
        if self.compact { size::PROPERTY_CHIP_ICON_SIZE } else { size::CHIP_ICON_SIZE }
    }

    fn icon_stroke(&self) -> f64 {
        if self.compact { number::PROPERTY_CHIP_ICON_STROKE } else { number::CHIP_ICON_STROKE }
    }

    fn padding_x(&self) -> f64 {
        if self.compact { size::PROPERTY_CHIP_PADDING_X } else { size::CHIP_PADDING_X }
    }

    fn lead_gap(&self) -> f64 {
        if self.compact { size::PROPERTY_CHIP_GAP } else { size::SPACE_6 }
    }

    fn tail_gap(&self) -> f64 {
        if self.compact { size::PROPERTY_CHIP_GAP } else { size::SPACE_4 }
    }

    fn chrome(&self) -> f64 {
        let icon = self.icon_size();
        let lead = if self.icon.is_some() { icon + self.lead_gap() } else { 0.0 };
        let tail = if self.tail.is_some() { self.tail_gap() + icon } else { 0.0 };
        self.padding_x() * 2.0 + lead + tail
    }
}

impl Widget for Chip {
    type Action = Pressed;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if let Some(press) = &mut self.press {
            press.tap(ctx, event);
        }
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        if self.interactive() {
            Press::access(ctx, event);
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        if self.interactive() && super::activates_key(event) {
            ctx.submit_action::<Pressed>(Pressed);
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        self.interactive()
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        self.line.refresh(ctx, event);
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        let (fcx, lcx) = ctx.text_contexts();
        let style = text::Style::ui(size::SIZE_20);
        Length::px(match axis {
            Axis::Horizontal => self.line.width(fcx, lcx, &self.label, style).ceil() + self.chrome(),
            Axis::Vertical if self.compact => size::PROPERTY_CHIP_HEIGHT.max(style.line_height),
            Axis::Vertical => size::CHIP_HEIGHT.max(style.line_height + size::SPACE_2 * 2.0),
        })
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let active = self.press.as_ref().is_some_and(|press| press.down) || (self.interactive() && ctx.is_hovered());
        let (fill, ink, icon_ink) = if let Some((fill, ink)) = self.tint {
            (fill, ink, ink)
        } else if let Some(tone) = self.badge {
            match tone {
                ChipTone::Success => (t.bg_success_subtle, t.text_success, t.icon_success),
                ChipTone::Danger => (t.bg_danger_subtle, t.text_danger, t.icon_danger),
                ChipTone::Muted => (t.bg_surface_subtle, t.text_tertiary, t.text_tertiary),
                ChipTone::Neutral => (t.bg_surface_subtle, t.text_secondary, t.text_secondary),
            }
        } else if self.warning {
            (t.bg_danger_subtle, t.text_danger, t.icon_danger)
        } else if self.selected {
            (if active { t.border_accent_subtle } else { t.bg_accent_subtle }, t.text_accent, t.text_accent)
        } else if active {
            (t.bg_surface_hover, t.text_secondary, t.text_secondary)
        } else {
            (t.bg_surface_subtle, t.text_secondary, t.text_secondary)
        };
        painter.fill(RoundedRect::from_rect(bounds, bounds.height() / 2.0), fill).draw();
        let icon_side = self.icon_size();
        let stroke = self.icon_stroke();
        let padding_x = self.padding_x();
        let middle = bounds.center().y;
        let style = text::Style::ui(size::SIZE_20);
        let mut x = bounds.x0 + padding_x;
        if let Some(icon) = self.icon {
            icon.draw(painter, Point::new(x, middle - icon_side / 2.0), icon_side, stroke, icon_ink);
            x += icon_side + self.lead_gap();
        }
        let tail = if self.tail.is_some() { self.tail_gap() + icon_side } else { 0.0 };
        let width = (bounds.x1 - padding_x - tail - x).max(0.0);
        let layout = self.line.layout(ctx, &self.label, width, style);
        let text_width = f64::from(layout.width());
        render_text(painter, Affine::translate((x, middle - style.line_height / 2.0)), layout, &[ink.into()], true);
        if let Some(arrow) = self.tail {
            arrow.draw(painter, Point::new(x + text_width + self.tail_gap(), middle - icon_side / 2.0), icon_side, stroke, icon_ink);
        }
        if self.interactive() && ctx.has_focus_target() {
            super::focus_ring(painter, bounds, bounds.height() / 2.0);
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if self.interactive() { CursorIcon::Pointer } else { CursorIcon::Default }
    }

    fn accessibility_role(&self) -> Role {
        if self.link {
            Role::Link
        } else if self.interactive() {
            Role::Button
        } else {
            Role::Label
        }
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
        if self.interactive() {
            node.set_selected(self.selected);
            node.add_action(Action::Click);
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
