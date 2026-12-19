use masonry::accesskit::{Node, Role};
use masonry::core::{AccessCtx, ChildrenIds, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PropertiesRef, RegisterCtx, Widget};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, RoundedRect, Size, Stroke};
use masonry::layout::{LenReq, Length};
use masonry::peniko::ImageBrush;

use crate::ui::style;
use crate::ui::theme;
use crate::ui::tokens::size;

/// Small rounded preview image for catalog themes.
pub struct ThemePreview {
    image: ImageBrush,
}

impl ThemePreview {
    pub fn new(image: ImageBrush) -> NewWidget<Self> {
        NewWidget::new(Self { image })
    }
}

impl Widget for ThemePreview {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        Length::px(match axis {
            Axis::Horizontal => size::THEME_PREVIEW_WIDTH,
            Axis::Vertical => size::THEME_PREVIEW_HEIGHT,
        })
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let bounds = ctx.content_box();
        let radius = size::THEME_PREVIEW_RADIUS;
        let shape = RoundedRect::from_rect(bounds, radius);
        let scale_x = bounds.width() / f64::from(self.image.image.width);
        let scale_y = bounds.height() / f64::from(self.image.image.height);
        painter.with_fill_clip(shape, |painter| {
            painter.draw_image(&self.image, Affine::translate(bounds.origin().to_vec2()) * Affine::scale_non_uniform(scale_x, scale_y));
        });
        painter.stroke(&style::inside_border(bounds, radius), &Stroke::new(size::BORDER_1), theme::current().border_subtle).draw();
    }

    fn accessibility_role(&self) -> Role {
        Role::Image
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
