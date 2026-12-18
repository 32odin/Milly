use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PropertiesMut, PropertiesRef, RegisterCtx, Widget, Update, UpdateCtx,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Rect, RoundedRect, Size, Vec2};
use masonry::layout::{LenReq, Length};
use masonry::peniko::Color;

use crate::ui::icons::Icon;
use crate::ui::tokens::{number, size};
use crate::ui::theme;

/// Semantic accent used by plugin icon tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginTone {
    Blue,
    Purple,
    Green,
    Orange,
    Teal,
    Pink,
    Neutral,
}

impl PluginTone {
    fn colors(self) -> (Color, Color) {
        let tm = theme::current();
        match self {
            PluginTone::Blue => (tm.plugin_tile_blue, tm.plugin_tile_blue_ink),
            PluginTone::Purple => (tm.plugin_tile_purple, tm.plugin_tile_purple_ink),
            PluginTone::Green => (tm.plugin_tile_green, tm.plugin_tile_green_ink),
            PluginTone::Orange => (tm.plugin_tile_orange, tm.plugin_tile_orange_ink),
            PluginTone::Teal => (tm.plugin_tile_teal, tm.plugin_tile_teal_ink),
            PluginTone::Pink => (tm.plugin_tile_pink, tm.plugin_tile_pink_ink),
            PluginTone::Neutral => (tm.plugin_tile_neutral, tm.plugin_tile_neutral_ink),
        }
    }
}

/// Lucide glyphs are authored on a 24-unit grid; Icon::draw scales strokes by it.
const ICON_GRID: f64 = 24.0;

/// Rounded tinted square with a centered glyph, used for plugin identity.
pub struct PluginTile {
    icon: Icon,
    tone: PluginTone,
    size: f64,
}

impl PluginTile {
    pub fn new(icon: Icon, tone: PluginTone, size: f64) -> NewWidget<Self> {
        NewWidget::new(PluginTile { icon, tone, size })
    }
}

impl Widget for PluginTile {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::FontsChanged) {
            ctx.request_paint_only();
        }
    }

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, _axis: masonry::kurbo::Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        Length::px(self.size)
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let bounds = ctx.content_box();
        let side = bounds.width().min(bounds.height());
        let center = bounds.center();
        let (fill, ink) = self.tone.colors();
        let rect = RoundedRect::from_rect(Rect::from_center_size(center, Size::new(side, side)), size::RADIUS_LG);
        painter.fill(rect, fill).draw();
        let large = self.size >= size::SIZE_40;
        let icon_size = if large { size::ICON_M_SIZE } else { size::ICON_S_SIZE };
        let stroke = if large { number::ICON_M_STRONG_STROKE } else { number::ICON_S_STROKE };
        let origin = center - Vec2::new(icon_size / 2.0, icon_size / 2.0);
        self.icon.draw(painter, origin, icon_size, stroke * ICON_GRID / icon_size, ink);
    }

    fn accessibility_role(&self) -> Role {
        Role::Image
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
