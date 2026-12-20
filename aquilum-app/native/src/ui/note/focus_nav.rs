//! Focus-mode navigators: a translucent chapter outline on the left and a
//! miniature document map on the right, both living in the free page margins.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, BrushIndex, ChildrenIds, CursorIcon, EventCtx, LayoutCtx, MeasureCtx, NewWidget,
    PaintCtx, PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, Update, UpdateCtx,
    Widget, WidgetMut, WidgetPod, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LenReq, Length};
use masonry::parley::style::StyleProperty;
use masonry::parley::{FontWeight, Layout, LineHeight};

use crate::i18n::t;
use crate::ui::handle::Handle;
use crate::ui::text;
use crate::ui::theme;
use crate::ui::tokens::size;

/// A heading line in the active note, with byte offsets relative to the body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineHeading {
    pub title: String,
    pub depth: usize,
    pub level: u8,
    pub start: usize,
    pub end: usize,
}

/// Opacity range and defaults for the focus-mode navigators.
pub const FOCUS_NAV_OPACITY_MIN: f64 = 0.2;
pub const FOCUS_NAV_OPACITY_MAX: f64 = 1.0;
pub const FOCUS_NAV_OPACITY_STEP: f64 = 0.05;
pub const FOCUS_NAV_OPACITY_DEFAULT: f64 = 0.6;

/// What the note page should show in focus mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusNavState {
    pub focus: bool,
    pub outline: bool,
    pub map: bool,
    pub opacity: f64,
}

impl Default for FocusNavState {
    fn default() -> Self {
        FocusNavState {
            focus: false,
            outline: true,
            map: true,
            opacity: FOCUS_NAV_OPACITY_DEFAULT,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FocusNavAction {
    Outline { start: usize, end: usize },
    Minimap(f64),
}

pub struct FocusNav {
    pub layer: Handle<FocusNavLayer>,
    pub outline: masonry::core::WidgetId,
    pub minimap: masonry::core::WidgetId,
}

const OUTLINE_ROW: f64 = size::SIZE_24;
const OUTLINE_PAD_Y: f64 = size::SPACE_8;
const OUTLINE_PAD_X: f64 = size::SPACE_8;
const OUTLINE_MAX_WIDTH: f64 = size::SIZE_160 + size::SIZE_64;
const OUTLINE_MIN_WIDTH: f64 = size::SIZE_128;
const NAV_INSET: f64 = size::SPACE_12;
const NAV_TOP: f64 = size::SPACE_24;
const MAP_WIDTH: f64 = size::SIZE_64;
const MAP_PAD: f64 = size::SPACE_4;
const MAP_FONT: f32 = size::SIZE_4 as f32;
const MAP_LINE: f64 = size::SIZE_4 + size::BORDER_1;
const MAP_WRAP: f32 = size::SIZE_64 as f32;

fn active_index(items: &[OutlineHeading], anchor: Option<usize>) -> Option<usize> {
    let anchor = anchor?;
    items.iter().rposition(|item| item.start <= anchor)
}

fn visible_rows(height: f64, count: usize, first: usize) -> usize {
    let room = ((height - OUTLINE_PAD_Y * 2.0).max(0.0) / OUTLINE_ROW).floor() as usize;
    room.max(1).min(count.saturating_sub(first))
}

fn paint_panel(painter: &mut Painter<'_>, bounds: Rect) {
    let tm = theme::current();
    let shape = RoundedRect::from_rect(bounds, size::RADIUS_XL);
    painter.fill(shape, tm.bg_surface_overlay).draw();
    painter
        .stroke(shape, &Stroke::new(size::BORDER_1), tm.border_subtle)
        .draw();
}

struct OutlineNav {
    items: Vec<OutlineHeading>,
    active: Option<usize>,
    hover: Option<usize>,
    first: usize,
    lines: Vec<text::Line>,
    level_lines: Vec<text::Line>,
}

impl OutlineNav {
    fn new(items: Vec<OutlineHeading>, anchor: Option<usize>) -> Self {
        let lines = items.iter().map(|_| text::Line::default()).collect();
        let level_lines = items.iter().map(|_| text::Line::default()).collect();
        let active = active_index(&items, anchor);
        OutlineNav {
            items,
            active,
            hover: None,
            first: 0,
            lines,
            level_lines,
        }
    }

    fn style() -> text::Style {
        text::Style::ui(size::SIZE_16)
    }

    fn set(this: &mut WidgetMut<'_, Self>, items: Vec<OutlineHeading>, anchor: Option<usize>) {
        let height = this.ctx.content_box().height();
        let changed = this.widget.items != items;
        if changed {
            this.widget.lines = items.iter().map(|_| text::Line::default()).collect();
            this.widget.level_lines = items.iter().map(|_| text::Line::default()).collect();
            this.widget.items = items;
            this.widget.hover = None;
            this.widget.first = this
                .widget
                .first
                .min(this.widget.items.len().saturating_sub(1));
            this.ctx.request_layout();
            this.ctx.request_paint_only();
            this.ctx.request_accessibility_update();
        }
        this.widget.active = active_index(&this.widget.items, anchor);
        this.widget.reveal_active(height);
        this.ctx.request_paint_only();
    }

    fn set_active(this: &mut WidgetMut<'_, Self>, anchor: Option<usize>) {
        let active = active_index(&this.widget.items, anchor);
        if active != this.widget.active {
            this.widget.active = active;
            this.widget.reveal_active(this.ctx.content_box().height());
            this.ctx.request_paint_only();
        }
    }

    fn reveal_active(&mut self, height: f64) {
        let Some(active) = self.active.filter(|_| height > 0.0) else {
            return;
        };
        let visible = visible_rows(height, self.items.len(), 0).max(1);
        if active < self.first {
            self.first = active;
        } else if active >= self.first + visible {
            self.first = active + 1 - visible;
        }
    }

    fn row_at(&self, at: Point, bounds: Rect) -> Option<usize> {
        if !bounds.contains(at) || at.y < bounds.y0 + OUTLINE_PAD_Y {
            return None;
        }
        let row = ((at.y - bounds.y0 - OUTLINE_PAD_Y) / OUTLINE_ROW).floor() as usize;
        if row >= visible_rows(bounds.height(), self.items.len(), self.first) {
            return None;
        }
        let index = self.first + row;
        (index < self.items.len()).then_some(index)
    }
}

impl Widget for OutlineNav {
    type Action = FocusNavAction;

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::FontsChanged) {
            for line in &mut self.lines {
                line.clear();
            }
            for line in &mut self.level_lines {
                line.clear();
            }
            ctx.request_layout();
        }
    }

    fn on_pointer_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &PointerEvent,
    ) {
        let bounds = ctx.content_box();
        match event {
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                let at = ctx.local_position(e.state.position);
                if let Some(index) = self.row_at(at, bounds) {
                    let item = &self.items[index];
                    ctx.submit_action::<FocusNavAction>(FocusNavAction::Outline {
                        start: item.start,
                        end: item.end,
                    });
                    ctx.set_handled();
                }
            }
            PointerEvent::Move(update) => {
                let at = ctx.local_position(update.current.position);
                let next = self.row_at(at, bounds);
                if next != self.hover {
                    self.hover = next;
                    ctx.request_paint_only();
                }
            }
            PointerEvent::Leave(_) => {
                if self.hover.take().is_some() {
                    ctx.request_paint_only();
                }
            }
            PointerEvent::Scroll(scroll) => {
                let at = ctx.local_position(scroll.state.position);
                let total = self.items.len();
                let visible = visible_rows(bounds.height(), total, 0);
                if bounds.contains(at) && total > visible {
                    let delta = crate::ui::scroll::pixels(
                        &scroll.delta,
                        ctx.scale_factor(),
                        bounds.height(),
                    );
                    let step = if delta.y < 0.0 {
                        1
                    } else if delta.y > 0.0 {
                        -1
                    } else {
                        0
                    };
                    if step != 0 {
                        let max = total.saturating_sub(visible);
                        let next = (self.first as isize + step).clamp(0, max as isize) as usize;
                        if next != self.first {
                            self.first = next;
                            self.hover = None;
                            ctx.request_paint_only();
                        }
                        ctx.set_handled();
                    }
                }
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
        _len_req: LenReq,
        _cross: Option<Length>,
    ) -> Length {
        match axis {
            Axis::Horizontal => Length::px(OUTLINE_MIN_WIDTH),
            Axis::Vertical => {
                Length::px(OUTLINE_PAD_Y * 2.0 + OUTLINE_ROW * self.items.len().min(12) as f64)
            }
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        ctx.set_clip_path(size.to_rect());
    }

    fn paint(
        &mut self,
        ctx: &mut PaintCtx<'_>,
        _props: &PropertiesRef<'_>,
        painter: &mut Painter<'_>,
    ) {
        let bounds = ctx.content_box();
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 || self.items.is_empty() {
            return;
        }
        let tm = theme::current();
        paint_panel(painter, bounds);
        let style = Self::style();
        let badge_style = text::heading_level_style();
        let visible = visible_rows(bounds.height(), self.items.len(), self.first);
        let OutlineNav {
            items,
            lines,
            level_lines,
            active,
            hover,
            first,
            ..
        } = self;
        for slot in 0..visible {
            let index = *first + slot;
            let item = &items[index];
            let row_top = bounds.y0 + OUTLINE_PAD_Y + slot as f64 * OUTLINE_ROW;
            let row = Rect::new(
                bounds.x0 + size::SPACE_2,
                row_top,
                bounds.x1 - size::SPACE_2,
                row_top + OUTLINE_ROW,
            );
            let is_active = *active == Some(index);
            let is_hover = *hover == Some(index);
            if is_active {
                painter
                    .fill(
                        RoundedRect::from_rect(row, size::RADIUS_XL),
                        tm.bg_accent_subtle,
                    )
                    .draw();
            } else if is_hover {
                painter
                    .fill(
                        RoundedRect::from_rect(row, size::RADIUS_XL),
                        tm.bg_surface_hover,
                    )
                    .draw();
            }
            let color = if is_active {
                tm.text_accent
            } else if is_hover {
                tm.text_secondary
            } else {
                tm.text_tertiary
            };
            let left = row.x0 + OUTLINE_PAD_X + item.depth.min(6) as f64 * size::SPACE_8;
            let badge = level_lines[index].layout(
                ctx,
                text::heading_level(item.level),
                size::SIZE_24,
                badge_style,
            );
            let badge_y = row_top + (OUTLINE_ROW - badge_style.line_height) / 2.0;
            render_text(
                painter,
                Affine::translate((left, badge_y)),
                badge,
                &[color.into()],
                true,
            );
            let text_left = left + size::SIZE_24 + size::SPACE_6;
            let width = (row.x1 - OUTLINE_PAD_X - text_left).max(0.0);
            let y = row_top + (OUTLINE_ROW - style.line_height) / 2.0;
            let layout = lines[index].layout(ctx, &item.title, width, style);
            render_text(
                painter,
                Affine::translate((text_left, y)),
                layout,
                &[color.into()],
                true,
            );
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        CursorIcon::Pointer
    }

    fn accessibility_role(&self) -> Role {
        Role::List
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        node: &mut Node,
    ) {
        node.set_label(t("editor.focusOutline"));
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

struct MapCache {
    layout: Layout<BrushIndex>,
    width: f64,
    height: f64,
}

struct Minimap {
    text: String,
    fraction: f64,
    ratio: f64,
    drag: bool,
    cache: Option<MapCache>,
}

impl Minimap {
    fn new(text: String, fraction: f64, ratio: f64) -> Self {
        Minimap {
            text,
            fraction: fraction.clamp(0.0, 1.0),
            ratio: ratio.clamp(0.0, 1.0),
            drag: false,
            cache: None,
        }
    }

    fn inner(bounds: Rect) -> Rect {
        bounds.inset(-MAP_PAD)
    }

    fn fraction_at(&self, bounds: Rect, y: f64) -> f64 {
        let inner = Self::inner(bounds);
        if inner.height() <= 0.0 {
            0.0
        } else {
            ((y - inner.y0) / inner.height()).clamp(0.0, 1.0)
        }
    }

    fn seek(&self, ctx: &mut EventCtx<'_>, bounds: Rect, y: f64) {
        let fraction = self.fraction_at(bounds, y);
        ctx.submit_action::<FocusNavAction>(FocusNavAction::Minimap(fraction));
        ctx.set_handled();
    }

    fn set_text(this: &mut WidgetMut<'_, Self>, text: String) {
        if this.widget.text != text {
            this.widget.text = text;
            this.widget.cache = None;
            this.ctx.request_paint_only();
            this.ctx.request_accessibility_update();
        }
    }

    fn set_viewport(this: &mut WidgetMut<'_, Self>, fraction: f64, ratio: f64) {
        let fraction = fraction.clamp(0.0, 1.0);
        let ratio = ratio.clamp(0.0, 1.0);
        if (this.widget.fraction - fraction).abs() > 0.0005
            || (this.widget.ratio - ratio).abs() > 0.0005
        {
            this.widget.fraction = fraction;
            this.widget.ratio = ratio;
            this.ctx.request_paint_only();
        }
    }

    fn ensure_layout(&mut self, ctx: &mut PaintCtx<'_>) {
        if self.cache.is_some() {
            return;
        }
        let font = theme::editor_font_settings();
        let (font_cx, layout_cx) = ctx.text_contexts();
        let family = theme::editor_font(&font.family);
        let mut builder = layout_cx.ranged_builder(font_cx, &self.text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(family));
        builder.push_default(StyleProperty::FontSize(MAP_FONT));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(font.weight)));
        builder.push_default(StyleProperty::LineHeight(LineHeight::Absolute(
            MAP_LINE as f32,
        )));
        let mut layout = builder.build(&self.text);
        layout.break_all_lines(Some(MAP_WRAP));
        let width = f64::from(layout.width()).max(1.0);
        let height = f64::from(layout.height()).max(1.0);
        self.cache = Some(MapCache {
            layout,
            width,
            height,
        });
    }
}

impl Widget for Minimap {
    type Action = FocusNavAction;

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::FontsChanged) {
            self.cache = None;
            ctx.request_layout();
        }
    }

    fn on_pointer_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _props: &mut PropertiesMut<'_>,
        event: &PointerEvent,
    ) {
        let bounds = ctx.content_box();
        match event {
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                self.drag = true;
                ctx.capture_pointer();
                self.seek(ctx, bounds, ctx.local_position(e.state.position).y);
            }
            PointerEvent::Move(update) if self.drag => {
                let y = ctx.local_position(update.current.position).y;
                self.seek(ctx, bounds, y);
            }
            PointerEvent::Up(e) if self.drag && crate::ui::keymap::pointer::press(e.button) => {
                self.drag = false;
                self.seek(ctx, bounds, ctx.local_position(e.state.position).y);
            }
            PointerEvent::Cancel(_) => self.drag = false,
            _ => {}
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        axis: Axis,
        _len_req: LenReq,
        _cross: Option<Length>,
    ) -> Length {
        match axis {
            Axis::Horizontal => Length::px(MAP_WIDTH),
            Axis::Vertical => Length::px(size::SIZE_64),
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        ctx.set_clip_path(size.to_rect());
    }

    fn paint(
        &mut self,
        ctx: &mut PaintCtx<'_>,
        _props: &PropertiesRef<'_>,
        painter: &mut Painter<'_>,
    ) {
        let bounds = ctx.content_box();
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 || self.text.is_empty() {
            return;
        }
        let tm = theme::current();
        paint_panel(painter, bounds);
        let inner = Self::inner(bounds);
        if inner.width() <= 0.0 || inner.height() <= 0.0 {
            return;
        }
        self.ensure_layout(ctx);
        let Some(cache) = &self.cache else { return };
        let scale_x = (inner.width() / cache.width).min(1.0);
        let scale_y = (inner.height() / cache.height).min(1.0).min(scale_x);
        let drawn_w = cache.width * scale_x;
        let x = inner.x0 + ((inner.width() - drawn_w) / 2.0).max(0.0);
        let transform =
            Affine::translate((x, inner.y0)) * Affine::scale_non_uniform(scale_x, scale_y);
        render_text(
            painter,
            transform,
            &cache.layout,
            &[tm.text_tertiary.into()],
            true,
        );
        let ratio = self.ratio.clamp(0.0, 1.0);
        if ratio < 0.995 {
            let height =
                (inner.height() * ratio).clamp(size::SPACE_12.min(inner.height()), inner.height());
            let top = inner.y0 + (inner.height() - height) * self.fraction.clamp(0.0, 1.0);
            let viewport = RoundedRect::from_rect(
                Rect::new(inner.x0, top, inner.x1, top + height),
                size::RADIUS_SM,
            );
            painter.fill(viewport, tm.bg_accent_subtle).draw();
            painter
                .stroke(
                    viewport,
                    &Stroke::new(size::BORDER_1),
                    tm.border_accent_subtle,
                )
                .draw();
        }
    }

    fn get_cursor(&self, _ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        CursorIcon::Pointer
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        node: &mut Node,
    ) {
        node.set_label(t("editor.focusMap"));
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

pub struct FocusNavLayer {
    outline: WidgetPod<OutlineNav>,
    minimap: WidgetPod<Minimap>,
    editor_width: Arc<AtomicU64>,
    rows: usize,
    state: FocusNavState,
}

impl FocusNavLayer {
    pub fn new(
        headings: Vec<OutlineHeading>,
        text: String,
        anchor: Option<usize>,
        fraction: f64,
        ratio: f64,
        editor_width: Arc<AtomicU64>,
        state: FocusNavState,
    ) -> (NewWidget<Self>, FocusNav) {
        let rows = headings.len();
        let outline = NewWidget::new(OutlineNav::new(headings, anchor));
        let minimap = NewWidget::new(Minimap::new(text, fraction, ratio));
        let (outline_id, minimap_id) = (outline.id(), minimap.id());
        let layer = NewWidget::new(FocusNavLayer {
            outline: outline.to_pod(),
            minimap: minimap.to_pod(),
            editor_width,
            rows,
            state,
        });
        let handle = Handle::of(&layer);
        (
            layer,
            FocusNav {
                layer: handle,
                outline: outline_id,
                minimap: minimap_id,
            },
        )
    }

    pub fn set_state(this: &mut WidgetMut<'_, Self>, state: FocusNavState) {
        if this.widget.state != state {
            let relayout = this.widget.state.focus != state.focus
                || this.widget.state.outline != state.outline
                || this.widget.state.map != state.map;
            this.widget.state = state;
            this.ctx.set_opacity(state.opacity.clamp(0.0, 1.0) as f32);
            if relayout {
                this.ctx.request_layout();
            }
        }
    }

    #[cfg(test)]
    pub fn opacity(&self) -> f64 {
        self.state.opacity
    }

    pub fn set_outline(
        this: &mut WidgetMut<'_, Self>,
        headings: Vec<OutlineHeading>,
        anchor: Option<usize>,
    ) {
        let rows = headings.len();
        {
            let mut outline = this.ctx.get_mut(&mut this.widget.outline);
            OutlineNav::set(&mut outline, headings, anchor);
        }
        if rows != this.widget.rows {
            this.widget.rows = rows;
            this.ctx.request_layout();
        }
    }

    pub fn set_active(this: &mut WidgetMut<'_, Self>, anchor: Option<usize>) {
        let mut outline = this.ctx.get_mut(&mut this.widget.outline);
        OutlineNav::set_active(&mut outline, anchor);
    }

    pub fn set_map(this: &mut WidgetMut<'_, Self>, text: String) {
        let mut minimap = this.ctx.get_mut(&mut this.widget.minimap);
        Minimap::set_text(&mut minimap, text);
    }

    pub fn set_viewport(this: &mut WidgetMut<'_, Self>, fraction: f64, ratio: f64) {
        let mut minimap = this.ctx.get_mut(&mut this.widget.minimap);
        Minimap::set_viewport(&mut minimap, fraction, ratio);
    }
}

impl Widget for FocusNavLayer {
    type Action = masonry::core::NoAction;

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::WidgetAdded => {
                ctx.set_opacity(self.state.opacity.clamp(0.0, 1.0) as f32);
            }
            Update::FontsChanged => ctx.request_layout(),
            _ => {}
        }
    }

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.outline);
        ctx.register_child(&mut self.minimap);
    }

    fn measure(
        &mut self,
        _ctx: &mut MeasureCtx<'_>,
        _props: &PropertiesRef<'_>,
        _axis: Axis,
        _len_req: LenReq,
        _cross: Option<Length>,
    ) -> Length {
        Length::ZERO
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        let total = size.width;
        let stored = f64::from_bits(self.editor_width.load(Ordering::Relaxed));
        let editor = if stored.is_finite() && stored > 0.0 {
            stored.min(total)
        } else {
            total
        };
        let margin = ((total - editor) / 2.0).max(0.0);
        let top = NAV_TOP;
        let available = (size.height - top * 2.0).max(0.0);
        let outline_width = (margin - NAV_INSET * 2.0).min(OUTLINE_MAX_WIDTH);
        let outline_shown = self.state.focus
            && self.state.outline
            && self.rows > 0
            && outline_width >= OUTLINE_MIN_WIDTH
            && available >= OUTLINE_ROW + OUTLINE_PAD_Y * 2.0;
        ctx.set_stashed(&mut self.outline, !outline_shown);
        if outline_shown {
            let height = (OUTLINE_PAD_Y * 2.0 + OUTLINE_ROW * self.rows as f64).min(available);
            ctx.run_layout(&mut self.outline, Size::new(outline_width, height));
            ctx.place_child(&mut self.outline, Point::new(NAV_INSET, top));
        }
        let map_shown = self.state.focus
            && self.state.map
            && margin >= MAP_WIDTH + NAV_INSET * 2.0
            && available >= size::SIZE_64;
        ctx.set_stashed(&mut self.minimap, !map_shown);
        if map_shown {
            ctx.run_layout(&mut self.minimap, Size::new(MAP_WIDTH, available));
            ctx.place_child(
                &mut self.minimap,
                Point::new(total - NAV_INSET - MAP_WIDTH, top),
            );
        }
    }

    fn paint(
        &mut self,
        _ctx: &mut PaintCtx<'_>,
        _props: &PropertiesRef<'_>,
        _painter: &mut Painter<'_>,
    ) {
    }

    fn accepts_pointer_interaction(&self) -> bool {
        false
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(
        &mut self,
        _ctx: &mut AccessCtx<'_>,
        _props: &PropertiesRef<'_>,
        _node: &mut Node,
    ) {
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.outline.id(), self.minimap.id()])
    }
}
