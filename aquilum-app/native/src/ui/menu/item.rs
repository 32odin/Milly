use masonry::accesskit::{Action, Node, Role, Toggled};
use masonry::core::{
    AccessCtx, AccessEvent, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, RegisterCtx, Update, UpdateCtx,
    Widget, WidgetMut, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Circle, Point, Rect, RoundedRect, Size, Stroke};
use masonry::parley::{Affinity, Cursor};
use masonry::layout::{LenReq, Length};
use masonry::peniko::Color;
use std::ops::Range;

use super::MenuChoice;
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{ControlSize, EASE_OUT, FAST, Press, Tween, fixed_height};
use crate::ui::{icons, text, theme};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Plain,
    Watched,
    Parent,
    Disclosure,
    Sub,
}

pub(super) struct MenuItem {
    index: usize,
    parent: usize,
    label: String,
    icon: Option<icons::Icon>,
    disabled: bool,
    checked: bool,
    checkable: bool,
    kind: Kind,
    shortcut: Option<String>,
    swatch: Option<Option<Color>>,
    line: text::Line,
    shortcut_line: text::Line,
    press: Press,
    touch: bool,
    hovered: bool,
    pub(super) current: bool,
    pub(super) found: Option<Range<usize>>,
    reveal: bool,
    highlight: Tween,
}

impl MenuItem {
    pub(super) fn new(index: usize, label: &str, icon: Option<icons::Icon>, disabled: bool, checked: bool, checkable: bool, kind: Kind, shortcut: Option<&str>, swatch: Option<Color>) -> Self {
        MenuItem {
            index,
            parent: 0,
            label: label.to_owned(),
            icon,
            disabled,
            checked,
            checkable,
            kind,
            shortcut: shortcut.map(str::to_owned),
            swatch: swatch.map(Some),
            line: text::Line::default(),
            shortcut_line: text::Line::default(),
            press: Press::default(),
            touch: false,
            hovered: false,
            current: false,
            found: None,
            reveal: false,
            highlight: Tween::new(0.0, FAST, EASE_OUT),
        }
    }

    pub(super) fn set_initial_current(&mut self, current: bool) {
        self.current = current;
        if current {
            self.highlight.set(1.0);
            self.highlight.finish();
        }
    }

    pub(super) fn set_current(this: &mut WidgetMut<'_, Self>, current: bool) {
        if this.widget.current != current {
            this.widget.current = current;
            this.widget.reveal = current;
            let target = if current || this.widget.hovered { 1.0 } else { 0.0 };
            this.widget.highlight.set(target);
            this.ctx.request_anim_frame();
            this.ctx.request_layout();
        }
    }

    pub(super) fn swatch(parent: usize, index: usize, swatch: &super::Swatch<'_>, checked: bool) -> Self {
        MenuItem { parent, swatch: Some(swatch.color), ..Self::new(index, swatch.label, None, false, checked, true, Kind::Sub, None, None) }
    }

    pub(super) fn index(&self) -> usize {
        self.index
    }

    #[cfg(test)]
    pub(super) fn checked(&self) -> bool {
        self.checked
    }

    #[cfg(test)]
    pub(super) fn shortcut(&self) -> Option<&str> {
        self.shortcut.as_deref()
    }

    #[cfg(test)]
    pub(super) fn swatch_color(&self) -> Option<Color> {
        self.swatch.flatten()
    }

    #[cfg(test)]
    pub(super) fn highlight(&self) -> f64 {
        self.highlight.value()
    }

    fn choice(&self) -> Option<MenuChoice> {
        match self.kind {
            Kind::Parent => Some(MenuChoice::Hover(self.index)),
            Kind::Sub => Some(MenuChoice::Sub(self.parent, self.index)),
            Kind::Plain | Kind::Watched | Kind::Disclosure => Some(MenuChoice::Item(self.index)),
        }
    }

    fn leads(&self) -> bool {
        self.icon.is_some() || self.swatch.is_some()
    }

    fn style() -> text::Style {
        text::Style::ui(size::SIZE_20)
    }

    fn shortcut_style() -> text::Style {
        text::Style::small()
    }

    pub(super) fn height() -> f64 {
        let line = Self::style().line_height;
        size::MENU_ROW_HEIGHT
            .max(line + (size::MENU_ROW_HEIGHT - size::SIZE_20))
            .max(ControlSize::Xs.fit().height())
    }
}

impl Widget for MenuItem {
    type Action = MenuChoice;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if let PointerEvent::Move(update) = event {
            self.touch = !crate::ui::keymap::pointer::hovers(update.pointer.pointer_type);
        }
        if self.press.pointer(ctx, event) && !self.disabled
            && let Some(choice) = self.choice()
        {
            ctx.submit_action::<MenuChoice>(choice);
        }
    }

    fn on_access_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &AccessEvent) {
        if event.action == Action::Click && !self.disabled
            && let Some(choice) = self.choice()
        {
            ctx.submit_action::<MenuChoice>(choice);
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::HoveredChanged(hovered) => {
                self.hovered = *hovered;
                let target = if self.hovered || self.current { 1.0 } else { 0.0 };
                if self.highlight.set(target) {
                    ctx.request_anim_frame();
                }
                ctx.request_paint_only();
                if *hovered && !self.touch && matches!(self.kind, Kind::Watched | Kind::Parent) {
                    ctx.submit_action::<MenuChoice>(MenuChoice::Hover(self.index));
                }
            }
            Update::FontsChanged => {
                self.line.clear();
                self.shortcut_line.clear();
                ctx.request_layout();
            }
            _ => {}
        }
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        if self.highlight.advance(interval) {
            ctx.request_anim_frame();
        }
        ctx.request_paint_only();
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        fixed_height(axis, len_req, Self::height(), || {
            let (fcx, lcx) = ctx.text_contexts();
            let width = self.line.width(fcx, lcx, &self.label, Self::style());
            let shortcut = self.shortcut.as_deref().map_or(0.0, |shortcut| self.shortcut_line.width(fcx, lcx, shortcut, Self::shortcut_style()).ceil() + size::GAP_MD);
            let icon = if self.leads() { size::SIZE_20 + size::GAP_MD } else { 0.0 };
            let check = if self.checkable || matches!(self.kind, Kind::Parent | Kind::Disclosure) { size::SIZE_20 + size::GAP_MD } else { 0.0 };
            width.ceil() + size::PADDING_XS * 2.0 + icon + shortcut + check
        })
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        if std::mem::take(&mut self.reveal) {
            ctx.request_scroll_to(size.to_rect());
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let style = Self::style();
        let line = style.line_height;
        let top = bounds.y0 + size::PADDING_2XS;
        let icon_top = top + (line - size::SIZE_20).max(0.0) / 2.0;
        let hovered = (self.hovered || self.current) && !self.disabled;
        let alpha = self.highlight.value().clamp(0.0, 1.0) as f32;
        if alpha > 0.0 && !self.disabled {
            painter.fill(RoundedRect::from_rect(bounds, size::RADIUS_LG), t.bg_accent.multiply_alpha(alpha)).draw();
        }
        let lead = if self.leads() { size::SIZE_20 + size::GAP_MD } else { 0.0 };
        if let Some(color) = self.swatch {
            let dot = Circle::new(Point::new(bounds.x0 + size::PADDING_XS + size::SIZE_20 / 2.0, top + line / 2.0), size::SIZE_20 * 0.3);
            match color {
                Some(color) => painter.fill(dot, color).draw(),
                None => painter.stroke(&dot, &Stroke::new(size::BORDER_1), t.icon_muted).draw(),
            }
        }
        if let Some(icon) = self.icon {
            let color = if self.disabled {
                t.text_disabled
            } else if hovered {
                t.icon_on_accent
            } else {
                t.icon_muted
            };
            icon.draw(painter, Point::new(bounds.x0 + size::PADDING_XS, icon_top), size::ICON_M_SIZE, number::ICON_M_STROKE, color);
        }
        let check = if self.checkable || matches!(self.kind, Kind::Parent | Kind::Disclosure) { size::SIZE_20 + size::GAP_MD } else { 0.0 };
        let color = if self.disabled {
            t.text_disabled
        } else if hovered {
            t.text_on_accent
        } else {
            t.text_primary
        };
        let shortcut_width = if let Some(shortcut) = &self.shortcut {
            let style = Self::shortcut_style();
            let layout = self.shortcut_line.layout(ctx, shortcut, bounds.width(), style);
            let width = f64::from(layout.width());
            let color = if self.disabled {
                t.text_disabled
            } else if hovered {
                t.text_on_accent
            } else {
                t.text_tertiary
            };
            render_text(
                painter,
                Affine::translate((bounds.x1 - size::PADDING_XS - check - width, bounds.center().y - style.line_height / 2.0)),
                layout,
                &[color.into()],
                true,
            );
            width + size::GAP_MD
        } else {
            0.0
        };
        let available = (bounds.width() - size::PADDING_XS * 2.0 - check - lead - shortcut_width).max(0.0);
        let layout = self.line.layout(ctx, &self.label, available, style);
        let left = bounds.x0 + size::PADDING_XS + lead;
        if let Some(found) = &self.found {
            let x = |at, affinity| Cursor::from_byte_index(layout, at, affinity).geometry(layout, 0.0).x0;
            let mark = Rect::new(left + x(found.start, Affinity::Downstream), top, left + x(found.end, Affinity::Upstream), top + line);
            painter.fill(RoundedRect::from_rect(mark, size::RADIUS_SM), t.search_match_bg).draw();
        }
        render_text(painter, Affine::translate((left, top)), layout, &[color.into()], true);
        if self.checked || matches!(self.kind, Kind::Parent | Kind::Disclosure) {
            let at = Point::new(bounds.x1 - size::PADDING_XS - size::SIZE_20, icon_top);
            let color = if self.disabled {
                t.text_disabled
            } else if hovered {
                t.icon_on_accent
            } else {
                t.icon_muted
            };
            let icon = if matches!(self.kind, Kind::Parent | Kind::Disclosure) { icons::CHEVRON_RIGHT } else { icons::CHECK };
            icon.draw(painter, at, size::ICON_M_SIZE, number::ICON_M_STRONG_STROKE, color);
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::MenuItem
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
        if let Some(shortcut) = &self.shortcut {
            node.set_description(shortcut.clone());
        }
        if self.checkable {
            node.set_toggled(if self.checked { Toggled::True } else { Toggled::False });
        } else if self.checked {
            node.set_selected(true);
        }
        if self.disabled {
            node.set_disabled();
        } else {
            node.add_action(Action::Click);
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
