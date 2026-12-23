use masonry::accesskit::{Node, Role};
use masonry::app::RenderRoot;
use masonry::core::{
    AccessCtx, ChildrenIds, CollectionWidget, EventCtx, Layer, LayoutCtx, MeasureCtx, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, RegisterCtx, TextEvent, Update,
    UpdateCtx, Widget, WidgetId, WidgetMut, WidgetPod,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LayoutSize, LenReq, Length};
use masonry::widgets::Flex;

use super::build::{Row, lay};
use super::grid::IconGrid;
use super::item::{Kind, MenuItem};
use super::sub::Sub;
use super::{MenuChoice, box_shadow};
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::scroll::ScrollArea;
use crate::ui::search::Placeholder;
use crate::ui::widgets::Rule;
use crate::ui::theme;
use crate::ui::tokens::size;
use crate::ui::widgets::beside;

pub(super) struct Search {
    pub(super) placeholder: Handle<Placeholder>,
    pub(super) field: Handle<TextEditor>,
    pub(super) rows: Vec<Row>,
    /// Row indices currently displayed, in rank order.
    pub(super) shown: Vec<usize>,
    /// Positions inside `shown` that keyboard navigation may select.
    pub(super) selectable: Vec<usize>,
    pub(super) current: usize,
}

pub struct Menu {
    pub(super) child: WidgetPod<dyn Widget>,
    pub(super) list: Handle<ScrollArea<Flex>>,
    pub(super) label: String,
    pub(super) width: Option<f64>,
    pub(super) max_width: f64,
    pub(super) max_height: f64,
    pub(super) exclude: Option<Rect>,
    pub(super) room: Rect,
    pub(super) trigger: Option<Rect>,
    pub(super) natural: f64,
    pub(super) cap: f64,
    pub(super) subs: Vec<Sub>,
    pub(super) main: Size,
    pub(super) holds: Option<WidgetId>,
    pub(super) dismissible: bool,
    pub(super) search: Option<Search>,
    pub(super) enabled: Vec<usize>,
    pub(super) current: Option<usize>,
}

fn mark_current(list: &mut WidgetMut<Flex>, current: usize) {
    for index in 0..list.widget.len() {
        if let Some(mut item) = Flex::get_mut(list, index).try_downcast::<MenuItem>() {
            let marked = item.widget.index() == current;
            MenuItem::set_current(&mut item, marked);
        }
    }
}

impl Menu {
    pub fn wanted(&self) -> Size {
        Size::new(self.main.width, self.natural.min(self.cap))
    }

    pub fn trigger(&self) -> Option<Rect> {
        self.trigger
    }

    pub fn show_sub(this: &mut WidgetMut<'_, Self>, at: usize) {
        for sub in &mut this.widget.subs {
            let show = sub.at == at;
            if sub.shown != show {
                sub.shown = show;
                sub.current = None;
                this.ctx.set_stashed(&mut sub.panel, !show);
                this.ctx.request_layout();
            }
        }
    }

    /// Opens the submenu at `at` and moves keyboard selection to its checked
    /// item (or the first item when nothing is checked).
    pub fn enter_sub(root: &mut RenderRoot, layer: WidgetId, at: usize) -> bool {
        let opened = root.edit_widget(layer, |mut menu| {
            let mut menu = menu.downcast::<Menu>();
            let mut opened = None;
            for sub in &mut menu.widget.subs {
                let show = sub.at == at;
                if sub.shown != show {
                    sub.shown = show;
                    sub.current = None;
                    menu.ctx.set_stashed(&mut sub.panel, !show);
                    menu.ctx.request_layout();
                }
                if show {
                    let start = if sub.rows.is_some() && sub.count > 0 {
                        Some(if sub.checked < sub.count { sub.checked } else { 0 })
                    } else {
                        None
                    };
                    sub.current = start;
                    opened = Some((sub.rows.is_some(), start, sub.rows));
                }
            }
            opened
        });
        match opened {
            Some((true, Some(start), Some(rows))) => {
                Self::point_sub(root, rows, start);
                true
            }
            Some((_, _, _)) => true,
            None => false,
        }
    }

    pub fn leave_sub(root: &mut RenderRoot, layer: WidgetId) -> bool {
        root.edit_widget(layer, |mut menu| {
            let mut menu = menu.downcast::<Menu>();
            let mut left = false;
            for sub in &mut menu.widget.subs {
                if sub.shown {
                    sub.shown = false;
                    sub.current = None;
                    menu.ctx.set_stashed(&mut sub.panel, true);
                    left = true;
                }
            }
            if left {
                menu.ctx.request_layout();
            }
            left
        })
    }

    pub fn chosen_sub(root: &RenderRoot, layer: WidgetId) -> Option<(usize, usize)> {
        let menu = root.get_widget(layer)?.downcast::<Menu>()?;
        let sub = menu.inner().subs.iter().find(|sub| sub.shown && sub.current.is_some())?;
        Some((sub.at, sub.current?))
    }

    pub fn search_field(&self) -> Option<WidgetId> {
        self.search.as_ref().map(|search| search.field.id())
    }

    pub fn search(root: &mut RenderRoot, layer: WidgetId, query: &str) {
        let Some(menu) = root.get_widget(layer).and_then(|menu| menu.downcast::<Menu>()) else { return };
        let menu = menu.inner();
        if let Some(search) = &menu.search {
            let labels: Vec<&str> = search.rows.iter().map(|row| row.label.as_str()).collect();
            let order = crate::rank::order(&labels, query);
            let selectable: Vec<usize> = order.iter().enumerate().filter(|&(_, &index)| search.rows[index].selectable()).map(|(position, _)| position).collect();
            let highlight = selectable.first().map_or(usize::MAX, |&position| order[position]);
            let items: Vec<_> = lay(&search.rows, &order, query, None, None, |_| Kind::Plain).collect();
            let (placeholder, list) = (search.placeholder, menu.list);
            placeholder.edit(root, |mut placeholder| Placeholder::set_empty(&mut placeholder, query.is_empty()));
            list.edit(root, |mut scroll| {
                ScrollArea::set_offset(&mut scroll, 0.0);
                let mut list = ScrollArea::child_mut(&mut scroll);
                Flex::clear(&mut list);
                for (divided, item) in items {
                    if divided {
                        Flex::add_fixed(&mut list, Rule::separator());
                    }
                    Flex::add_fixed(&mut list, item);
                }
            });
            root.edit_widget(layer, |mut menu| {
                if let Some(search) = &mut menu.downcast::<Menu>().widget.search {
                    (search.shown, search.selectable, search.current) = (order, selectable, 0);
                }
            });
            Self::point(root, layer, highlight);
            return;
        }
        let Some((placeholder, grid)) = menu.subs.iter().find(|sub| sub.shown).and_then(|sub| sub.search) else { return };
        placeholder.edit(root, |mut placeholder| Placeholder::set_empty(&mut placeholder, query.is_empty()));
        grid.edit(root, |mut scroll| {
            ScrollArea::set_offset(&mut scroll, 0.0);
            IconGrid::set_query(&mut ScrollArea::child_mut(&mut scroll), query);
        });
    }

    pub fn query(root: &RenderRoot, layer: WidgetId) -> Option<String> {
        let field = root.get_widget(layer)?.downcast::<Menu>()?.inner().search.as_ref()?.field;
        Some(field.get(root)?.inner().text())
    }

    #[cfg(test)]
    pub fn slider_bounds(root: &RenderRoot, layer: WidgetId) -> Option<Rect> {
        fn walk(widget: masonry::core::WidgetRef<'_, dyn Widget>) -> Option<Rect> {
            if widget.downcast::<super::slider::MenuSlider>().is_some() {
                return Some(widget.ctx().border_box() + widget.ctx().window_transform().translation());
            }
            widget.children().into_iter().find_map(walk)
        }
        walk(root.get_widget(layer)?)
    }

    #[cfg(test)]
    pub fn swatches(root: &RenderRoot, layer: WidgetId) -> Vec<Option<masonry::peniko::Color>> {
        fn walk(widget: masonry::core::WidgetRef<'_, dyn Widget>, out: &mut Vec<Option<masonry::peniko::Color>>) {
            if let Some(item) = widget.downcast::<MenuItem>() {
                out.push(item.inner().swatch_color());
            }
            widget.children().into_iter().for_each(|child| walk(child, out));
        }
        let mut out = Vec::new();
        if let Some(widget) = root.get_widget(layer) {
            walk(widget, &mut out);
        }
        out
    }

    #[cfg(test)]
    pub fn shortcuts(root: &RenderRoot, layer: WidgetId) -> Vec<Option<String>> {
        fn walk(widget: masonry::core::WidgetRef<'_, dyn Widget>, out: &mut Vec<Option<String>>) {
            if let Some(item) = widget.downcast::<MenuItem>() {
                out.push(item.inner().shortcut().map(str::to_owned));
            }
            widget.children().into_iter().for_each(|child| walk(child, out));
        }
        let mut out = Vec::new();
        if let Some(widget) = root.get_widget(layer) {
            walk(widget, &mut out);
        }
        out
    }

    pub fn chosen(root: &RenderRoot, layer: WidgetId) -> Option<usize> {
        let menu = root.get_widget(layer)?.downcast::<Menu>()?;
        let menu = menu.inner();
        if let Some(search) = &menu.search {
            return search.selectable.get(search.current).and_then(|&position| search.shown.get(position)).copied();
        }
        menu.current
    }

    pub fn has_sub(&self, index: usize) -> bool {
        self.subs.iter().any(|sub| sub.at == index)
    }

    fn point_sub(root: &mut RenderRoot, rows: Handle<Flex>, current: usize) {
        rows.edit(root, |mut list| mark_current(&mut list, current));
    }

    fn step_sub(root: &mut RenderRoot, layer: WidgetId, down: bool) -> bool {
        let moved = root.edit_widget(layer, |mut menu| {
            let menu = menu.downcast::<Menu>();
            let sub = menu.widget.subs.iter_mut().find(|sub| sub.shown && sub.current.is_some())?;
            if sub.count == 0 {
                return None;
            }
            let next = crate::ui::keymap::cycle(sub.current.unwrap_or(0), sub.count, down);
            sub.current = Some(next);
            Some((next, sub.rows))
        });
        if let Some((next, Some(rows))) = moved {
            Self::point_sub(root, rows, next);
            true
        } else {
            moved.is_some()
        }
    }

    pub fn step(root: &mut RenderRoot, layer: WidgetId, down: bool) {
        if Self::step_sub(root, layer, down) {
            return;
        }
        let moved = root.edit_widget(layer, |mut menu| {
            let menu = menu.downcast::<Menu>();
            if let Some(search) = &mut menu.widget.search {
                if search.selectable.is_empty() {
                    return None;
                }
                search.current = crate::ui::keymap::cycle(search.current, search.selectable.len(), down);
                return Some(search.shown[search.selectable[search.current]]);
            }
            let enabled = &menu.widget.enabled;
            if enabled.is_empty() {
                return None;
            }
            let current = menu.widget.current.and_then(|current| enabled.iter().position(|&index| index == current));
            let next = match current {
                Some(position) => enabled[crate::ui::keymap::cycle(position, enabled.len(), down)],
                None if down => enabled[0],
                None => *enabled.last().expect("enabled menu item"),
            };
            menu.widget.current = Some(next);
            Some(next)
        });
        if let Some(current) = moved {
            Self::point(root, layer, current);
        }
    }

    pub fn point(root: &mut RenderRoot, layer: WidgetId, current: usize) {
        let Some(list) = root.get_widget(layer).and_then(|menu| Some(menu.downcast::<Menu>()?.inner().list)) else { return };
        list.edit(root, |mut scroll| {
            let mut list = ScrollArea::child_mut(&mut scroll);
            mark_current(&mut list, current);
        });
    }

    fn shown(&mut self) -> Option<&mut Sub> {
        self.subs.iter_mut().find(|sub| sub.shown)
    }

    fn sub_origin(&self, top: f64, panel: Size) -> Point {
        let (at, _) = beside(Rect::new(0.0, top, self.main.width, top), panel, self.room, Axis::Horizontal, false);
        let room = self.room.inset(-size::SPACE_8);
        Point::new(at.x.min(room.x1 - panel.width).max(room.x0), at.y)
    }
}

pub(super) fn paint_panel(painter: &mut Painter<'_>, rect: Rect) {
    let t = theme::current();
    let shape = RoundedRect::from_rect(rect, size::RADIUS_XL);
    box_shadow(painter, shape, t.elevation_float);
    painter.fill(shape, t.menu_bg).draw();
    for ring in t.shadow_ring {
        painter.stroke(&shape, &Stroke::new(ring.spread), ring.color).draw();
    }
}

impl Widget for Menu {
    type Action = MenuChoice;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if let (PointerEvent::Down(_), Some(focused)) = (event, self.holds) {
            ctx.set_focus(focused);
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        use crate::ui::keymap::{self, Command, Scope};
        let close = matches!(event, TextEvent::WindowFocusChange(false)) || keymap::pressed(&[Scope::Dialog], event) == Some(Command::Close);
        if close {
            if !matches!(event, TextEvent::WindowFocusChange(false)) && self.subs.iter().any(|sub| sub.shown) {
                ctx.submit_action::<MenuChoice>(MenuChoice::CloseSub);
                ctx.set_handled();
                return;
            }
            ctx.submit_action::<MenuChoice>(MenuChoice::Dismissed);
            ctx.remove_layer(ctx.widget_id());
            return;
        }
        let Some(nav) = (match keymap::pressed(&[Scope::List], event) {
            Some(Command::ListNext) => Some(MenuChoice::Next),
            Some(Command::ListPrevious) => Some(MenuChoice::Previous),
            Some(Command::ListOpen) => Some(MenuChoice::Open),
            _ => None,
        }) else {
            return;
        };
        ctx.submit_action::<MenuChoice>(nav);
        ctx.set_handled();
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::WidgetAdded) {
            for sub in &mut self.subs {
                ctx.set_stashed(&mut sub.panel, true);
            }
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.child);
        for sub in &mut self.subs {
            ctx.register_child(&mut sub.panel);
        }
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, cross: Option<Length>) -> Length {
        let context = LayoutSize::maybe(axis.cross(), cross);
        let length = ctx.compute_length(&mut self.child, len_req.into(), context, axis, cross);
        let max_width = self
            .max_width
            .min((self.room.width() - 2.0 * size::SPACE_8).max(size::MENU_MIN_WIDTH));
        let main = match (axis, self.width) {
            (Axis::Horizontal, Some(width)) => width.max(length.get()).max(size::MENU_MIN_WIDTH).min(max_width),
            (Axis::Horizontal, None) => length.get().max(size::MENU_MIN_WIDTH).min(max_width),
            (Axis::Vertical, _) => length.get().min(self.max_height),
        };
        match axis {
            Axis::Horizontal => self.main.width = main,
            Axis::Vertical => {
                self.main.height = main;
                self.natural = length.get();
            }
        }
        let limit = self.room.height() - 2.0 * size::SPACE_8;
        let Some(sub) = self.shown() else { return Length::px(main) };
        let (top, panel) = (sub.top, sub.measure(ctx, limit));
        let at = self.sub_origin(top, panel);
        match axis {
            Axis::Horizontal => Length::px(main.max(at.x + panel.width)),
            Axis::Vertical => Length::px(main.max(at.y + panel.height)),
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        let main = if self.shown().is_some() { Size::new(self.main.width, size.height.min(self.main.height)) } else { size };
        self.main = main;
        ctx.run_layout(&mut self.child, main);
        ctx.place_child(&mut self.child, Point::ORIGIN);
        if let Some((top, panel)) = self.shown().map(|sub| (sub.top, sub.rect.size())) {
            let origin = self.sub_origin(top, panel);
            self.shown().expect("подменю открыто").place(ctx, origin);
        }
    }

    fn paint(&mut self, _ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        paint_panel(painter, Rect::from_origin_size(Point::ORIGIN, self.main));
    }

    fn accessibility_role(&self) -> Role {
        Role::Menu
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label(self.label.clone());
    }

    fn children_ids(&self) -> ChildrenIds {
        let ids: Vec<_> = std::iter::once(self.child.id()).chain(self.subs.iter().map(|sub| sub.panel.id())).collect();
        ChildrenIds::from_slice(&ids)
    }

    fn as_layer(&mut self) -> Option<&mut dyn Layer> {
        Some(self)
    }
}

impl Layer for Menu {
    fn capture_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if self.holds.is_some() && (!self.dismissible || !matches!(event, PointerEvent::Down(_))) {
            return;
        }
        let (position, scroll) = match event {
            PointerEvent::Down(e) => (e.state.position, false),
            PointerEvent::Scroll(e) => (e.state.position, true),
            _ => return,
        };
        let local = ctx.local_position(position);
        let window = ctx.to_window(local);
        let on_sub = self.subs.iter().any(|sub| sub.shown && sub.rect.contains(local));
        if ctx.border_box().contains(local) || on_sub || !scroll && self.exclude.is_some_and(|r| r.contains(window)) {
            return;
        }
        ctx.submit_action::<MenuChoice>(MenuChoice::Dismissed);
        ctx.remove_layer(ctx.widget_id());
    }
}
