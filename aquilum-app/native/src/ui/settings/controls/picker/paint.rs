use masonry::peniko::{Color, ColorStop, Gradient};

use super::color::color;
use super::*;

fn knob(painter: &mut Painter<'_>, at: Point, fill: Color) {
    let t = theme::current();
    let radius = size::COLOR_PICKER_KNOB_RADIUS;
    painter.fill(Circle::new(at, radius), fill).draw();
    painter.stroke(&Circle::new(at, radius), &Stroke::new(size::BORDER_2), t.color_picker_knob_ring).draw();
    painter.stroke(&Circle::new(at, radius + size::BORDER_1), &Stroke::new(size::BORDER_1), t.color_picker_knob_outline).draw();
}

impl ColorPicker {
    pub(super) fn draw(&mut self, ctx: &mut PaintCtx<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let card = RoundedRect::from_rect(bounds, size::RADIUS_XL);
        box_shadow(painter, card, t.elevation_float);
        painter.fill(card, t.menu_bg).draw();
        box_shadow(painter, card, t.shadow_ring);

        let current = self.hex();
        for (index, preset) in presets::colors().into_iter().enumerate() {
            let swatch = presets::swatch(bounds, index);
            let circle = Circle::new(swatch.center(), swatch.width() / 2.0);
            painter.fill(circle, preset).draw();
            painter.stroke(&circle, &Stroke::new(size::BORDER_1), t.color_picker_swatch_border).draw();
            if presets::hex(preset) == current {
                painter.stroke(&Circle::new(swatch.center(), swatch.width() / 2.0 + 3.0), &Stroke::new(size::BORDER_2), preset).draw();
            }
        }

        let field = Self::field(bounds);
        let shape = RoundedRect::from_rect(field, size::RADIUS_MD);
        painter.fill(shape, color(self.hue, 1.0, 1.0)).draw();
        let clear = number::OPACITY_0 as f32;
        let across = Gradient::new_linear((field.x0, field.y0), (field.x1, field.y0))
            .with_stops([ColorStop::from((0.0, t.color_picker_field_light)), ColorStop::from((1.0, t.color_picker_field_light.multiply_alpha(clear)))]);
        painter.fill(shape, &across).draw();
        let down = Gradient::new_linear((field.x0, field.y0), (field.x0, field.y1))
            .with_stops([ColorStop::from((0.0, t.color_picker_field_dark.multiply_alpha(clear))), ColorStop::from((1.0, t.color_picker_field_dark))]);
        painter.fill(shape, &down).draw();
        ring(painter, shape, t.border_default);
        let at = Point::new(field.x0 + field.width() * self.saturation, field.y0 + field.height() * (1.0 - self.value));
        knob(painter, at, color(self.hue, self.saturation, self.value));

        let bar = Self::hue_bar(bounds);
        let stops: Vec<ColorStop> = (0..=6).map(|i| ColorStop::from((i as f32 / 6.0, color(f64::from(i) * 60.0, 1.0, 1.0)))).collect();
        let rainbow = Gradient::new_linear((bar.x0, bar.y0), (bar.x1, bar.y0)).with_stops(stops.as_slice());
        let bar_shape = RoundedRect::from_rect(bar, size::COLOR_PICKER_HUE_HEIGHT / 2.0);
        painter.fill(bar_shape, &rainbow).draw();
        ring(painter, bar_shape, t.border_default);
        let at = Point::new(bar.x0 + bar.width() * self.hue / 360.0, bar.center().y);
        knob(painter, at, color(self.hue, 1.0, 1.0));
    }
}
