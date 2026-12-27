pub(super) mod paint;
mod pointer;

pub(super) use paint::{Look, Texts, paint as paint_row};

use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, AccessEvent, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, PaintCtx, PointerEvent,
    PropertiesMut, PropertiesRef, RegisterCtx, TextEvent, Update, UpdateCtx, Widget, WidgetMut,
};
use masonry::core::keyboard::{Key, KeyState, NamedKey};
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Point, Size};
use masonry::layout::{LenReq, Length};

use super::model::{Modifiers, Row};
use crate::ui::tokens::size;

#[derive(Debug)]
pub enum RowAction {
    Press(Modifiers),
    DragStart(Point),
    DragMove(Point),
    Drop(Option<Point>),
    ContextMenu(Point),
    ContextMenuKey,
    Focus(isize),
}

pub struct TreeRow {
    row: Row,
    pressed: bool,
    down_at: Option<Point>,
    dragging: bool,
    held: bool,
    drop_over: bool,
    texts: Texts,
}

impl TreeRow {
    pub fn new(row: Row) -> Self {
        TreeRow { row, pressed: false, down_at: None, dragging: false, held: false, drop_over: false, texts: Texts::default() }
    }

    #[cfg(test)]
    pub fn name(&self) -> &str {
        &self.row.name
    }

    pub fn set_drop_over(this: &mut WidgetMut<'_, Self>, drop_over: bool) {
        if this.widget.drop_over != drop_over {
            this.widget.drop_over = drop_over;
            this.ctx.request_paint_only();
        }
    }

    fn height() -> f64 {
        size::SIDEBAR_ITEM_PADDING * 2.0 + size::SIDEBAR_ICON_SIZE
    }

}

impl Widget for TreeRow {
    type Action = RowAction;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        self.pointer(ctx, event);
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        match event.action {
            masonry::accesskit::Action::Click => ctx.submit_action::<RowAction>(RowAction::Press(Modifiers::default())),
            masonry::accesskit::Action::ShowContextMenu => ctx.submit_action::<RowAction>(RowAction::ContextMenuKey),
            _ => {}
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        let TextEvent::Keyboard(key) = event else { return };
        if key.state != KeyState::Down {
            return;
        }
        let action = if crate::ui::widgets::shows_context_menu(event) {
            Some(RowAction::ContextMenuKey)
        } else {
            match &key.key {
                Key::Named(NamedKey::ArrowDown) => Some(RowAction::Focus(1)),
                Key::Named(NamedKey::ArrowUp) => Some(RowAction::Focus(-1)),
                _ if crate::ui::widgets::activates_key(event) => Some(RowAction::Press(Modifiers::default())),
                _ => None,
            }
        };
        if let Some(action) = action {
            ctx.submit_action::<RowAction>(action);
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::HoveredChanged(_) | Update::FocusChanged(_) => ctx.request_paint_only(),
            Update::FontsChanged => {
                self.texts.clear();
                ctx.request_layout();
            }
            _ => {}
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        axis: Axis,
        len_req: LenReq,
        _cross_length: Option<Length>,
    ) -> Length {
        crate::ui::widgets::fixed_height(axis, len_req, Self::height(), || paint::text_x(&self.row) + size::SIDEBAR_ITEM_PADDING)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let look = Look { hovered: ctx.is_hovered(), drop_over: self.drop_over, focused: ctx.has_focus_target() };
        let bounds = ctx.content_box();
        paint_row(ctx, painter, bounds, &self.row, look, &mut self.texts);
    }

    fn get_cursor(&self, _ctx: &masonry::core::QueryCtx<'_>, _pos: Point) -> masonry::core::CursorIcon {
        if self.dragging { masonry::core::CursorIcon::Grabbing } else { masonry::core::CursorIcon::ContextMenu }
    }

    fn accessibility_role(&self) -> Role {
        Role::TreeItem
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.row.name.clone());
        if self.row.conflict {
            node.set_description(crate::i18n::t("fileTree.syncthingConflict"));
        }
        if self.row.folder {
            node.set_expanded(self.row.expanded);
        }
        node.set_selected(self.row.selected || self.row.active);
        node.add_action(masonry::accesskit::Action::Click);
        node.add_action(masonry::accesskit::Action::ShowContextMenu);
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
