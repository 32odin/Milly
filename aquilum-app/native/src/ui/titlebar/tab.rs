use super::*;
use crate::ui::widgets::{EASE_OUT, FAST, Tween};

pub(super) fn tab_style() -> text::Style {
    text::Style { size: size::TABS_FONT_SIZE as f32, weight: crate::ui::tokens::number::FONT_WEIGHT_UI_BASE as f32, line_height: size::TAB_CONTENT_HEIGHT }
}

pub(super) fn tab_width(ctx: &mut MeasureCtx<'_>, line: &mut text::Line, title: &str, icon: bool) -> f64 {
    let (fcx, lcx) = ctx.text_contexts();
    let title = line.width(fcx, lcx, title, tab_style()).ceil();
    let icon = if icon { size::TAB_ICON_SIZE + size::TAB_GAP } else { 0.0 };
    (size::PADDING_MD + icon + title + size::TAB_GAP + CLOSE_SIZE + size::PADDING_2XS).clamp(size::TAB_MIN_WIDTH, size::TAB_MAX_WIDTH)
}

pub struct TabButton {
    id: Uuid,
    title: String,
    active: bool,
    selected: bool,
    document: bool,
    icon: Option<icons::Icon>,
    line: text::Line,
    close_hovered: bool,
    hover: Tween,
    down: Option<(Option<PointerButton>, f64, bool)>,
    tip: Tip,
}

impl TabButton {
    pub fn new(id: Uuid, title: &str, active: bool, selected: bool, document: bool, icon: Option<icons::Icon>) -> NewWidget<Self> {
        NewWidget::new(TabButton {
            id,
            title: title.to_owned(),
            active,
            selected,
            document,
            icon,
            line: text::Line::default(),
            close_hovered: false,
            hover: Tween::new(0.0, FAST, EASE_OUT),
            down: None,
            tip: Tip::new(false),
        })
    }

    pub(super) fn close_rect(&self, bounds: Rect) -> Rect {
        let body = tab_body(bounds);
        let frame = if self.active { size::BORDER_1 } else { 0.0 };
        let x = body.x1 - frame - size::PADDING_2XS - CLOSE_SIZE;
        let y = content_y(bounds) - CLOSE_SIZE / 2.0;
        Rect::new(x, y, x + CLOSE_SIZE, y + CLOSE_SIZE)
    }

    fn close_visible(&self, hovered: bool) -> bool {
        self.active || hovered
    }

    fn menu_at(ctx: &EventCtx<'_>) -> Point {
        let body = tab_body(ctx.content_box());
        ctx.to_window(Point::new(body.x0 + size::PADDING_MD, body.y1))
    }

    #[cfg(test)]
    pub fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Widget for TabButton {
    type Action = TitlebarAction;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        let bounds = ctx.content_box();
        self.tip.pointer(ctx, event);
        match event {
            PointerEvent::Move(update) => {
                let over = self.close_rect(bounds).contains(ctx.local_position(update.current.position));
                if over != self.close_hovered {
                    self.close_hovered = over;
                    ctx.request_paint_only();
                }
            }
            PointerEvent::Leave(_) => {
                self.close_hovered = false;
                ctx.request_paint_only();
            }
            PointerEvent::Down(e) => {
                let at = ctx.local_position(e.state.position);
                if pointer::press(e.button) || pointer::close(e.button) {
                    self.down = Some((e.button, at.x, e.state.count == 0));
                    ctx.capture_pointer();
                    ctx.request_paint_only();
                } else if pointer::context(e.button) {
                    ctx.set_handled();
                    ctx.submit_action::<TitlebarAction>(TitlebarAction::Menu(self.id, ctx.to_window(at)));
                }
            }
            PointerEvent::Up(e) if self.down.is_some_and(|(button, ..)| e.button == button) => {
                let Some((button, start, held)) = self.down.take() else { return };
                ctx.request_paint_only();
                let at = ctx.local_position(e.state.position);
                if !ctx.is_hovered() || (at.x - start).abs() >= pointer::drag_slop(e.pointer.pointer_type) {
                    return;
                }
                if held && self.document {
                    ctx.submit_action::<TitlebarAction>(TitlebarAction::Menu(self.id, ctx.to_window(at)));
                    return;
                }
                let close = pointer::close(button) || (self.close_visible(true) && self.close_rect(bounds).contains(at));
                let action = if close {
                    TitlebarAction::Close(self.id)
                } else if crate::ui::keymap::extend(e.state.modifiers) {
                    TitlebarAction::Extend(self.id)
                } else if pointer::toggle(e.state.modifiers) {
                    TitlebarAction::Toggle(self.id)
                } else {
                    TitlebarAction::Select(self.id)
                };
                ctx.submit_action::<TitlebarAction>(action);
            }
            PointerEvent::Cancel(_) => self.down = None,
            _ => {}
        }
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        match event.action {
            Action::Click => ctx.submit_action::<TitlebarAction>(TitlebarAction::Select(self.id)),
            Action::ShowContextMenu => ctx.submit_action::<TitlebarAction>(TitlebarAction::Menu(self.id, Self::menu_at(ctx))),
            _ => {}
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &masonry::core::TextEvent) {
        if crate::ui::widgets::shows_context_menu(event) {
            ctx.submit_action::<TitlebarAction>(TitlebarAction::Menu(self.id, Self::menu_at(ctx)));
            ctx.set_handled();
        } else if crate::ui::widgets::activates_key(event) {
            ctx.submit_action::<TitlebarAction>(TitlebarAction::Select(self.id));
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        self.tip.anim_frame(ctx, &self.title);
        if self.hover.advance(interval) {
            ctx.request_anim_frame();
        }
        ctx.request_paint_only();
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if let Update::HoveredChanged(hovered) = event
            && self.hover.set(if *hovered { 1.0 } else { 0.0 })
        {
            ctx.request_anim_frame();
        }
        self.tip.update(ctx, event);
        self.line.refresh(ctx, event);
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        match axis {
            Axis::Vertical => Length::px(size::TABS_HEIGHT),
            Axis::Horizontal => Length::px(tab_width(ctx, &mut self.line, &self.title, self.icon.is_some())),
        }
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let body = tab_body(bounds);
        let hover = self.hover.value().clamp(0.0, 1.0) as f32;
        paint_tab(painter, body, self.active, self.selected, hover);
        let style = tab_style();
        let mut left = body.x0 + size::PADDING_MD;
        if let Some(icon) = self.icon {
            let glyph = size::TAB_ICON_SIZE;
            let color = if self.selected { t.icon_accent } else if self.active { t.icon_primary } else { t.icon_secondary };
            icon.draw(painter, Point::new(left, content_y(bounds) - glyph / 2.0), glyph, number::TAB_ICON_STROKE, color);
            left += glyph + size::TAB_GAP;
        }
        let width = (self.close_rect(bounds).x0 - size::TAB_GAP - left).max(0.0);
        let color = if self.selected { t.text_accent } else if self.active { t.tab_text_active } else { t.tab_text };
        let layout = self.line.layout(ctx, &self.title, width, style);
        let origin = Point::new(left, content_y(bounds) - style.line_height / 2.0);
        render_text(painter, Affine::translate(origin.to_vec2()), layout, &[color.into()], true);
        self.tip.label = self.line.truncated(width);

        let close_alpha = if self.active { 1.0 } else { hover };
        if self.close_visible(self.active || hover > 0.0) && close_alpha > 0.0 {
            let (background, color) = if self.close_hovered {
                (Some(t.icon_button_bg_hover.multiply_alpha(close_alpha)), t.icon_button_icon_hover.multiply_alpha(close_alpha))
            } else {
                (None, t.icon_muted.multiply_alpha(close_alpha))
            };
            paint_glyph(painter, self.close_rect(bounds), icons::X, background, color, size::TAB_ICON_SIZE, number::TAB_ICON_STROKE);
        }
        if ctx.has_focus_target() {
            crate::ui::widgets::focus_ring(painter, body.inset(size::SPACE_2), size::TAB_RADIUS);
        }
    }

    fn get_cursor(&self, _ctx: &masonry::core::QueryCtx<'_>, _pos: Point) -> masonry::core::CursorIcon {
        masonry::core::CursorIcon::ContextMenu
    }

    fn accessibility_role(&self) -> Role {
        Role::Tab
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.title.clone());
        node.set_selected(self.active || self.selected);
        node.add_action(Action::Click);
        node.add_action(Action::ShowContextMenu);
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
