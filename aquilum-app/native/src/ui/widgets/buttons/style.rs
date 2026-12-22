use masonry::core::{BrushIndex, render_text};
use masonry::imaging::{PaintSink, Painter};
use masonry::kurbo::{Affine, Line, Point, Rect, RoundedRect, Stroke};
use masonry::parley::Layout;

use crate::ui::icons::Icon;
use crate::ui::menu::box_shadow;
use crate::ui::tokens::{Shadow, number, size};
use crate::ui::theme;
use crate::ui::widgets::ControlSize;

#[derive(Clone, Copy, PartialEq)]
pub enum Variant {
    Primary,
    Secondary,
    Ghost,
    Link,
    /// Destructive actions: same shape as `Primary`, danger fill.
    Danger,
}

#[derive(Clone, Copy)]
pub enum Joined {
    Left,
    Right,
}

#[derive(Clone, Copy)]
pub struct Look {
    pub variant: Variant,
    pub size: ControlSize,
    pub hovered: bool,
    pub active: bool,
    pub joined: Option<Joined>,
    pub icon_only: bool,
}

pub fn paint_button<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, bounds: Rect, look: Look, layout: &Layout<BrushIndex>, icons: &[Option<Icon>; 2]) {
    let t = theme::current();
    let radius = look.size.radius();
    let left = if matches!(look.joined, Some(Joined::Right)) { 0.0 } else { radius };
    let right = if matches!(look.joined, Some(Joined::Left)) { 0.0 } else { radius };
    let shape = RoundedRect::from_rect(bounds, (left, right, right, left));
    let (text_color, icon_color) = match look.variant {
        Variant::Primary => {
            let shadow = if look.joined.is_some() { &[][..] } else if look.size == ControlSize::Xs { t.shadow_action_xs } else { t.shadow_action };
            paint_primary(painter, shape, look.hovered, shadow);
            (t.text_on_accent, t.icon_on_accent)
        }
        Variant::Danger => {
            let shadow = if look.joined.is_some() { &[][..] } else if look.size == ControlSize::Xs { t.shadow_action_xs } else { t.shadow_action };
            paint_danger(painter, shape, look.hovered, shadow);
            (t.text_on_accent, t.icon_on_accent)
        }
        Variant::Secondary => {
            painter.fill(shape, if look.active { t.button_secondary_bg_hover } else { t.button_secondary_bg }).draw();
            (t.button_secondary_text, t.icon_muted)
        }
        Variant::Ghost => {
            if look.active {
                painter.fill(shape, t.bg_surface_overlay).draw();
            }
            (t.text_tertiary, t.icon_muted)
        }
        Variant::Link => (t.text_link, t.icon_accent),
    };
    if look.icon_only {
        if let Some(icon) = icons.iter().flatten().next() {
            let side = look.size.icon();
            icon.draw(painter, bounds.center() - (side / 2.0, side / 2.0), side, number::BUTTON_ICON_STROKE, icon_color);
        }
        return;
    }
    let width = f64::from(layout.width());
    let (icon, label, line_height) = (look.size.icon(), size::BUTTON_LABEL_PADDING_X, look.size.text().line_height);
    let chrome = look.size.chrome(icons.iter().flatten().count());
    let x = bounds.x0 + (bounds.width() - width - chrome) / 2.0 + look.size.padding();
    let [before, after] = icons;
    let text = Point::new(x + if before.is_some() { icon } else { 0.0 } + label, bounds.y0 + (bounds.height() - line_height) / 2.0);
    for (glyph, at) in [(before, x), (after, text.x + width + label)] {
        if let Some(glyph) = glyph {
            glyph.draw(painter, Point::new(at, bounds.center().y - icon / 2.0), icon, number::BUTTON_ICON_STROKE, icon_color);
        }
    }
    render_text(painter, Affine::translate(text.to_vec2()), layout, &[text_color.into()], true);
    if look.variant == Variant::Link && look.active {
        let y = text.y + line_height - 2.0;
        painter.stroke(Line::new((text.x, y), (text.x + width, y)), &Stroke::new(size::BORDER_1), text_color).draw();
    }
}

pub fn paint_primary<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, shape: RoundedRect, hovered: bool, shadow: &[Shadow]) {
    let t = theme::current();
    paint_solid_action(painter, shape, hovered, shadow, t.bg_accent, t.button_primary_hover, t.button_edge);
}

pub fn paint_danger<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, shape: RoundedRect, hovered: bool, shadow: &[Shadow]) {
    let t = theme::current();
    paint_solid_action(painter, shape, hovered, shadow, t.bg_danger, t.button_danger_hover, t.button_edge);
}

/// Flat matte action: solid tinted fill, hairline inner edge, no gloss gradient.
fn paint_solid_action<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, shape: RoundedRect, hovered: bool, shadow: &[Shadow], fill: masonry::peniko::Color, hover: masonry::peniko::Color, edge_color: masonry::peniko::Color) {
    let (bounds, radii, edge) = (shape.rect(), shape.radii(), size::BUTTON_HIGHLIGHT_WIDTH);
    let inset = |by: f64| RoundedRect::from_rect(bounds.inset(-by), (
        (radii.top_left - by).max(0.0), (radii.top_right - by).max(0.0),
        (radii.bottom_right - by).max(0.0), (radii.bottom_left - by).max(0.0),
    ));
    box_shadow(painter, shape, shadow);
    painter.fill(shape, if hovered { hover } else { fill }).draw();
    painter.stroke(&inset(edge / 2.0), &Stroke::new(edge), edge_color).draw();
}
