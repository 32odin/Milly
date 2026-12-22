mod slider;
mod switch;
mod segmented;
mod buttons;
mod input;
mod picker;
mod secret;

pub use slider::*;
pub use switch::*;
pub use segmented::*;
pub use buttons::*;
pub use input::*;
pub use picker::{ColorPicker, Picked};
pub use secret::*;

use masonry::accesskit::{Action, Node, Role, Toggled};
use masonry::core::{
    AccessCtx, AccessEvent, ChildrenIds, CursorIcon, EventCtx, LayoutCtx, MeasureCtx, NewWidget, PaintCtx,
    PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, Update, UpdateCtx, Widget,
    WidgetMut, WidgetPod, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Circle, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LenReq, Length};

use crate::ui::icons;
use crate::ui::menu::box_shadow;
use crate::ui::tokens::{Shadow, number, size};
use crate::ui::motion::EASE_DEFAULT;
use crate::ui::widgets::{ControlSize, MaxContent, Press, Tip, bezier, fit_height};
use crate::ui::{motion, text, theme};

#[derive(Clone, Debug, PartialEq)]
pub enum Changed {
    Bool(bool),
    Choice(usize),
    OpenMenu(Rect),
    OpenColor(Rect),
    Value(f64),
}

pub(super) fn field_measure(axis: Axis, len_req: LenReq, height: Length) -> Length {
    match (axis, len_req) {
        (Axis::Horizontal, LenReq::MinContent) => Length::ZERO,
        (Axis::Horizontal, _) => Length::px(size::INPUT_WIDTH),
        (Axis::Vertical, _) => height,
    }
}

pub(super) fn ring<S: masonry::imaging::PaintSink + ?Sized>(painter: &mut Painter<'_, S>, shape: RoundedRect, color: masonry::peniko::Color) {
    let outer = crate::ui::style::outside_border(shape.rect(), shape.radii().top_left);
    painter.stroke(&outer, &Stroke::new(size::BORDER_1), color).draw();
}
