use masonry::accesskit::{Action, Node, Role};
use masonry::core::{
    AccessCtx, AccessEvent, CursorIcon, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, TextEvent, Update,
    UpdateCtx, Widget, WidgetMut, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Rect, RoundedRect, Size};
use masonry::layout::{LenReq, Length};

use crate::ui::icons::Icon;
use crate::ui::motion;
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{ControlSize, Press, Pressed, fixed_height};
use crate::ui::{text, theme};

pub struct ItemButton {
    icon: Icon,
    text: String,
    line: text::Line,
    press: Press,
    active: bool,
    selection: f64,
    chevron: bool,
}

impl ItemButton {
    pub fn new(icon: Icon, text: impl Into<String>) -> Self {
        ItemButton {
            icon,
            text: text.into(),
            line: text::Line::default(),
            press: Press::default(),
            active: false,
            selection: 0.0,
            chevron: false,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self.selection = if active { 1.0 } else { 0.0 };
        self
    }

    /// Reserve a trailing disclosure chevron for navigation rows that open a page.
    pub fn chevron(mut self) -> Self {
        self.chevron = true;
        self
    }

    #[cfg(test)]
    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn set_active(this: &mut WidgetMut<'_, Self>, active: bool) {
        if this.widget.active != active {
            this.widget.active = active;
            this.ctx.request_anim_frame();
            this.ctx.request_paint_only();
            this.ctx.request_accessibility_update();
        }
    }
}

impl Widget for ItemButton {
    type Action = Pressed;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        self.press.tap(ctx, event);
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        Press::access(ctx, event);
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        if crate::ui::widgets::activates_key(event) {
            ctx.submit_action::<Pressed>(Pressed);
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        self.line.refresh(ctx, event);
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        let goal = if self.active { 1.0 } else { 0.0 };
        let previous = self.selection;
        self.selection = motion::approach(self.selection, goal, motion::step(interval as f64 / 1e9, motion::FAST));
        if self.selection != previous {
            ctx.request_paint_only();
        }
        if self.selection != goal {
            ctx.request_anim_frame();
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        let line = text::Style::ui(size::SIDEBAR_ICON_SIZE).line_height;
        let height = size::SIZE_32
            .max(line + (size::SIZE_32 - size::SIDEBAR_ICON_SIZE))
            .max(ControlSize::Xs.fit().height());
        fixed_height(axis, len_req, height, || size::SIZE_32)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let hovered = ctx.is_hovered() || self.press.down;
        let shape = RoundedRect::from_rect(bounds, size::SIDEBAR_ITEM_RADIUS);
        if hovered && !self.active {
            painter.fill(shape, t.bg_surface_hover).draw();
        }
        if self.selection > 0.0 {
            painter.fill(shape, t.bg_accent_subtle.multiply_alpha(self.selection as f32)).draw();
        }
        let pad = size::SIDEBAR_ITEM_PADDING;
        let slot = size::SIDEBAR_ICON_SIZE;
        let glyph = size::ICON_S_SIZE;
        let inset = (slot - glyph) / 2.0;
        let (icon_color, text_color) = if self.active {
            (t.icon_accent, t.text_accent)
        } else if hovered {
            (t.sidebar_icon_hover, t.sidebar_text)
        } else {
            (t.sidebar_icon, t.sidebar_text)
        };
        self.icon.draw(painter, Point::new(bounds.x0 + pad + inset, bounds.center().y - glyph / 2.0), glyph, number::ICON_S_STROKE, icon_color);

        let text_x = pad + slot + size::SIDEBAR_ITEM_GAP;
        let trailing = if self.chevron { size::ICON_M_SIZE + pad } else { 0.0 };
        let available = (bounds.width() - text_x - pad - trailing).max(0.0);
        let style = text::Style::ui(slot);
        let layout = self.line.layout(ctx, &self.text, available, style);
        let origin = Affine::translate((bounds.x0 + text_x, bounds.center().y - style.line_height / 2.0));
        render_text(painter, origin, layout, &[text_color.into()], true);
        if self.chevron {
            let color = if self.active { t.icon_accent } else { t.icon_muted };
            let at = Point::new(bounds.x1 - pad - size::ICON_M_SIZE, bounds.center().y - size::ICON_M_SIZE / 2.0);
            crate::ui::icons::CHEVRON_RIGHT.draw(painter, at, size::ICON_M_SIZE, number::ICON_M_STRONG_STROKE, color);
        }
        if ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, bounds, size::SIDEBAR_ITEM_RADIUS);
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        CursorIcon::Pointer
    }

    fn accessibility_role(&self) -> Role {
        Role::Button
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.text.clone());
        if self.active {
            node.set_selected(true);
        }
        node.add_action(Action::Click);
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

pub fn paint_item_bg(painter: &mut Painter<'_>, bounds: Rect, active: bool, hovered: bool) {
    let bg = crate::ui::widgets::row_fill(hovered, active);
    if bg != masonry::peniko::Color::TRANSPARENT {
        painter.fill(RoundedRect::from_rect(bounds, size::SIDEBAR_ITEM_RADIUS), bg).draw();
    }
}
