use masonry::accesskit::{Action, Node, Role};
use masonry::core::{
    AccessCtx, AccessEvent, CursorIcon, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx,
    PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, TextEvent, Update,
    UpdateCtx, Widget, WidgetMut, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Rect, Size};
use masonry::layout::{LenReq, Length};

use crate::ui::tokens::size;
use crate::ui::{text, theme};

use super::{ControlSize, Press};

#[derive(Clone, Debug, PartialEq)]
pub enum ItemAction {
    Open { new_tab: bool },
    Menu(Point),
    Hover(bool),
}

pub struct DocumentItem {
    label: String,
    counter: Option<String>,
    selected: bool,
    depth: usize,
    level: Option<u8>,
    interactive: bool,
    line: text::Line,
    counter_line: text::Line,
    level_line: text::Line,
    press: Press,
}

impl DocumentItem {
    pub fn new(label: &str, counter: Option<String>) -> NewWidget<Self> {
        Self::item(label, counter, false, 0, None, true)
    }

    /// Read-only list row without hover, pointer affordance or actions.
    pub fn plain(label: &str, counter: Option<String>) -> NewWidget<Self> {
        Self::item(label, counter, false, 0, None, false)
    }

    pub fn heading(label: &str, depth: usize, level: u8) -> NewWidget<Self> {
        Self::item(label, None, false, depth, Some(level), true)
    }

    pub fn with_selection(label: &str, counter: Option<String>, selected: bool) -> NewWidget<Self> {
        Self::item(label, counter, selected, 0, None, true)
    }

    fn item(label: &str, counter: Option<String>, selected: bool, depth: usize, level: Option<u8>, interactive: bool) -> NewWidget<Self> {
        NewWidget::new(DocumentItem {
            label: label.to_owned(),
            counter,
            selected,
            depth,
            level,
            interactive,
            line: text::Line::default(),
            counter_line: text::Line::default(),
            level_line: text::Line::default(),
            press: Press::default(),
        })
    }

    pub fn set_label(this: &mut WidgetMut<'_, Self>, label: &str) {
        if this.widget.label != label {
            this.widget.label = label.to_owned();
            this.widget.line.clear();
            this.ctx.request_paint_only();
            this.ctx.request_accessibility_update();
        }
    }

    #[cfg(test)]
    pub fn is_interactive(&self) -> bool {
        self.interactive
    }

    #[cfg(test)]
    pub fn heading_level(&self) -> Option<u8> {
        self.level
    }
}

impl Widget for DocumentItem {
    type Action = ItemAction;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if !self.interactive {
            return;
        }
        if let PointerEvent::Down(e) = event
            && crate::ui::keymap::pointer::middle(e.button)
        {
            ctx.submit_action::<ItemAction>(ItemAction::Open { new_tab: true });
            ctx.set_handled();
            return;
        }
        if let PointerEvent::Down(e) = event
            && crate::ui::keymap::pointer::context(e.button)
        {
            let at = ctx.to_window(ctx.local_position(e.state.position));
            ctx.submit_action::<ItemAction>(ItemAction::Menu(at));
        } else if let Some(e) = self.press.click(ctx, event) {
            let m = e.state.modifiers;
            ctx.submit_action::<ItemAction>(ItemAction::Open { new_tab: crate::ui::keymap::pointer::new_tab(m) });
        }
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        if self.interactive && event.action == Action::Click {
            ctx.submit_action::<ItemAction>(ItemAction::Open { new_tab: false });
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        if self.interactive && crate::ui::widgets::activates_key(event) {
            ctx.submit_action::<ItemAction>(ItemAction::Open { new_tab: false });
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        self.interactive
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::HoveredChanged(hovered) if self.interactive => {
                ctx.submit_action::<ItemAction>(ItemAction::Hover(*hovered));
                ctx.request_paint_only();
            }
            Update::FocusChanged(_) => ctx.request_paint_only(),
            Update::FontsChanged => {
                self.line.clear();
                self.counter_line.clear();
                self.level_line.clear();
                ctx.request_layout();
            }
            _ => {}
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        let line = text::Style::ui(size::SIZE_20).line_height;
        let height = size::SIZE_32
            .max(line + (size::SIZE_32 - size::SIZE_20))
            .max(ControlSize::Xs.fit().height());
        super::fixed_height(axis, len_req, height, || 0.0)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        super::paint_item_bg(painter, bounds, self.selected, self.interactive && ctx.is_hovered());
        let pad = size::SPACE_6;
        let style = text::Style::ui(size::SIZE_20);
        let y = bounds.center().y - style.line_height / 2.0;
        let mut right = bounds.x1 - pad;
        if let Some(counter) = &self.counter {
            let layout = self.counter_line.layout(ctx, counter, bounds.width(), style);
            right -= f64::from(layout.width());
            render_text(painter, Affine::translate((right, y)), layout, &[t.text_tertiary.into()], true);
            right -= size::SPACE_8;
        }
        let indent = size::SIDEBAR_TREE_INDENT;
        for column in 0..self.depth {
            let x = bounds.x0 + pad + (column as f64 + 0.5) * indent;
            painter.fill(Rect::new(x, bounds.y0, x + 1.0, bounds.y1), t.sidebar_tree_guide).draw();
        }
        let mut left = bounds.x0 + pad + self.depth as f64 * indent;
        if let Some(level) = self.level {
            let badge_style = text::heading_level_style();
            let badge_y = bounds.center().y - badge_style.line_height / 2.0;
            let badge = self.level_line.layout(ctx, text::heading_level(level), size::SIZE_24, badge_style);
            render_text(painter, Affine::translate((left, badge_y)), badge, &[t.text_tertiary.into()], true);
            left += size::SIZE_24 + size::SPACE_6;
        }
        let width = (right - left).max(0.0);
        let layout = self.line.layout(ctx, &self.label, width, style);
        render_text(painter, Affine::translate((left, y)), layout, &[t.text_link.into()], true);
        if self.interactive && ctx.has_focus_target() {
            super::focus_ring(painter, bounds, size::SIDEBAR_ITEM_RADIUS);
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if self.interactive { CursorIcon::Pointer } else { CursorIcon::Default }
    }

    fn accessibility_role(&self) -> Role {
        if self.interactive { Role::Link } else { Role::Label }
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
        if self.interactive {
            node.add_action(Action::Click);
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
