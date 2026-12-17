use masonry::accesskit::{Node, Role};
use masonry::core::{AccessCtx, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, RegisterCtx, Update, UpdateCtx, Widget, WidgetMut};
use masonry::imaging::Painter;
use masonry::kurbo::{Axis, Point, Rect, RoundedRect, Size};
use masonry::layout::{LenReq, Length};

use super::MenuChoice;
use super::item::MenuItem;
use crate::ui::icons::{self, Icon};
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{EASE_OUT, FAST, Press, Tween};
use crate::ui::theme;

pub(super) struct IconGrid {
    parent: usize,
    lead: Vec<Icon>,
    catalog: bool,
    shown: Vec<usize>,
    checked: usize,
    columns: usize,
    hovered: Option<usize>,
    hover: Tween,
    press: Press,
}

fn step() -> f64 {
    MenuItem::height() + size::GAP_XS
}

impl IconGrid {
    pub(super) fn new(parent: usize, lead: Vec<Icon>, catalog: bool, checked: usize, columns: usize) -> Self {
        let mut grid = IconGrid { parent, lead, catalog, shown: Vec::new(), checked, columns: columns.max(1), hovered: None, hover: Tween::new(0.0, FAST, EASE_OUT), press: Press::default() };
        grid.filter("");
        grid
    }

    fn filter(&mut self, query: &str) {
        let lead = self.lead.len();
        let found = if self.catalog { icons::search(query) } else { Vec::new() };
        self.shown = (0..if query.trim().is_empty() { lead } else { 0 }).chain(found.into_iter().map(|index| index + lead)).collect();
    }

    pub(super) fn set_query(this: &mut WidgetMut<'_, Self>, query: &str) {
        this.widget.filter(query);
        this.widget.hovered = None;
        this.widget.hover.set(0.0);
        this.ctx.request_layout();
    }

    fn hover_at(&mut self, ctx: &mut EventCtx<'_>, hovered: Option<usize>) {
        if self.hovered != hovered {
            self.hovered = hovered;
            if self.hover.set(if hovered.is_some() { 1.0 } else { 0.0 }) {
                ctx.request_anim_frame();
            }
            ctx.request_paint_only();
        }
    }

    fn icon(&self, index: usize) -> Icon {
        self.lead.get(index).copied().unwrap_or_else(|| Icon::nth(index - self.lead.len()))
    }

    fn cell(&self, at: usize) -> Rect {
        let origin = Point::new((at % self.columns) as f64 * step(), (at / self.columns) as f64 * step());
        Rect::from_origin_size(origin, Size::new(MenuItem::height(), MenuItem::height()))
    }

    fn at(&self, point: Point) -> Option<usize> {
        let (column, row) = ((point.x / step()).floor(), (point.y / step()).floor());
        let at = row as usize * self.columns + column as usize;
        (point.x >= 0.0 && point.y >= 0.0 && (column as usize) < self.columns && at < self.shown.len()).then_some(at)
    }
}

impl Widget for IconGrid {
    type Action = MenuChoice;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if let PointerEvent::Move(update) = event {
            let hovered = self.at(ctx.local_position(update.current.position));
            self.hover_at(ctx, hovered);
        }
        if let Some(click) = self.press.click(ctx, event)
            && let Some(at) = self.at(ctx.local_position(click.state.position))
        {
            ctx.submit_action::<MenuChoice>(MenuChoice::Sub(self.parent, self.shown[at]));
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::HoveredChanged(false)) {
            self.hovered = None;
            if self.hover.set(0.0) {
                ctx.request_anim_frame();
            }
            ctx.request_paint_only();
        }
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        if self.hover.advance(interval) {
            ctx.request_anim_frame();
        }
        ctx.request_paint_only();
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        let count = match axis {
            Axis::Horizontal => self.columns,
            Axis::Vertical => self.shown.len().div_ceil(self.columns).max(1),
        };
        Length::px(count as f64 * step() - size::GAP_XS + if axis == Axis::Horizontal { size::SCROLLBAR_WIDTH } else { 0.0 })
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, _ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let hover_alpha = self.hover.value().clamp(0.0, 1.0) as f32;
        for (at, &index) in self.shown.iter().enumerate() {
            let (cell, hovered) = (self.cell(at), self.hovered == Some(at));
            let shape = RoundedRect::from_rect(cell, size::RADIUS_LG);
            if index == self.checked || (hovered && hover_alpha > 0.0) {
                let base = if index == self.checked { t.bg_accent_subtle } else { t.bg_accent.multiply_alpha(hover_alpha) };
                painter.fill(shape, base).draw();
                if hovered && index == self.checked && hover_alpha > 0.0 {
                    painter.fill(shape, t.bg_accent.multiply_alpha(hover_alpha)).draw();
                }
            }
            let origin = cell.center() - (size::SIZE_20 / 2.0, size::SIZE_20 / 2.0);
            self.icon(index).draw(painter, origin, size::ICON_M_SIZE, number::ICON_M_STROKE, if hovered { t.icon_on_accent } else { t.icon_muted });
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::Grid
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
