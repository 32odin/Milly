use masonry::core::BrushIndex;
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Point, Rect, RoundedRect, Stroke};
use masonry::peniko::{Brush, Color, Gradient};

use super::super::markdown::{ACCENT, DANGER, IDEA, INFO, SECONDARY, SUCCESS, WARNING};
use crate::ui::icons::{self, Icon};
use crate::ui::theme;
use crate::ui::tokens::{number, size};

pub const PAD: f64 = size::GAP_XL;
pub const RADIUS: f64 = super::card::RADIUS;
pub const HEADER_PAD: f64 = size::GAP_MD;
pub const ICON: f64 = size::BUTTON_ICON_SIZE;
pub const ICON_GAP: f64 = size::GAP_MD;
pub const BUTTON: f64 = size::SIZE_32;
const STROKE: f64 = crate::ui::tokens::number::ICON_BUTTON_ICON_STROKE;
const GLOW: f64 = 0.6;
const METRICS: milly_editor_ui::panel::Metrics = milly_editor_ui::panel::Metrics { pad: PAD, header_pad: HEADER_PAD, button: BUTTON };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Surface,
    Accent,
    Info,
    Success,
    Warning,
    Danger,
    Idea,
}

pub struct Kind {
    pub icon: Icon,
    pub tone: Tone,
}

/// Panel presentation for each callout kind; the names/order live in
/// `milly_editor::markdown::blocks::CALLOUT_KINDS`.
pub const KINDS: &[Kind] = &[
    Kind { icon: icons::PENCIL, tone: Tone::Accent },
    Kind { icon: icons::CLIPBOARD_LIST, tone: Tone::Info },
    Kind { icon: icons::INFO, tone: Tone::Accent },
    Kind { icon: icons::CIRCLE_CHECK, tone: Tone::Accent },
    Kind { icon: icons::FLAME, tone: Tone::Info },
    Kind { icon: icons::CHECK, tone: Tone::Success },
    Kind { icon: icons::CIRCLE_HELP, tone: Tone::Warning },
    Kind { icon: icons::TRIANGLE_ALERT, tone: Tone::Warning },
    Kind { icon: icons::X, tone: Tone::Danger },
    Kind { icon: icons::ZAP, tone: Tone::Danger },
    Kind { icon: icons::BUG, tone: Tone::Danger },
    Kind { icon: icons::LIST, tone: Tone::Idea },
    Kind { icon: icons::QUOTE, tone: Tone::Surface },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_kinds_line_up_with_editor_callout_kinds() {
        assert_eq!(KINDS.len(), milly_editor::markdown::blocks::CALLOUT_KINDS.len());
    }

    #[test]
    fn callout_chrome_scales_down_with_font_and_line_height() {
        let reference = (size::EDITOR_FONT_SIZE * number::EDITOR_LINE_HEIGHT) as f32;
        let full = callout_scale(reference);
        let small = callout_scale(14.4);
        assert!((full - 1.0).abs() < 0.001);
        assert!(small < 0.7, "{small}");
        assert!(callout_header_pad(14.4, small) < header_pad(14.4));
        assert!(callout_header(14.4, small) < header(14.4));
        assert!(callout_icon(small) < ICON);
    }
}

impl Tone {
    fn colors(self) -> (Color, Color) {
        let tm = theme::current();
        match self {
            Tone::Surface => (tm.panel_bg, tm.icon_muted),
            Tone::Accent => (tm.bg_accent_subtle, tm.icon_accent),
            Tone::Info => (tm.bg_info_subtle, tm.icon_info),
            Tone::Success => (tm.bg_success_subtle, tm.icon_success),
            Tone::Warning => (tm.bg_warning_subtle, tm.icon_warning),
            Tone::Danger => (tm.bg_danger_subtle, tm.icon_danger),
            Tone::Idea => (tm.list_callout_idea.multiply_alpha(0.15), tm.list_callout_idea),
        }
    }

    pub fn fill(self) -> Color {
        self.colors().0
    }

    fn edge(self) -> Option<Color> {
        Some(theme::current().panel_border).filter(|color| self == Tone::Surface && color.components[3] > 0.0)
    }

    pub fn brush(self) -> BrushIndex {
        match self {
            Tone::Surface => SECONDARY,
            Tone::Accent => ACCENT,
            Tone::Info => INFO,
            Tone::Success => SUCCESS,
            Tone::Warning => WARNING,
            Tone::Danger => DANGER,
            Tone::Idea => IDEA,
        }
    }
}

pub fn header_pad(line: f32) -> f64 {
    milly_editor_ui::panel::header_pad(line, METRICS)
}

pub fn header(line: f32) -> f64 {
    milly_editor_ui::panel::header(line, METRICS)
}

pub fn callout_scale(line: f32) -> f64 {
    let reference = size::EDITOR_FONT_SIZE * number::EDITOR_LINE_HEIGHT;
    if reference <= 0.0 {
        return 1.0;
    }
    (f64::from(line) / reference).clamp(0.55, 1.0)
}

pub fn callout_header_pad(line: f32, scale: f64) -> f64 {
    let min_height = BUTTON * scale;
    ((f64::from(line).max(min_height) - f64::from(line)) / 2.0 + HEADER_PAD * scale).max(0.0)
}

pub fn callout_header(line: f32, scale: f64) -> f64 {
    f64::from(line) + callout_header_pad(line, scale) * 2.0
}

pub fn callout_icon(scale: f64) -> f64 {
    (ICON * scale).max(size::SPACE_12)
}

pub fn digits(lines: usize) -> usize {
    milly_editor_ui::panel::digits(lines)
}

pub fn gutter(digits: usize, ch: f32) -> f64 {
    milly_editor_ui::panel::gutter(digits, ch, METRICS)
}

pub fn button(rect: Rect, header: f64) -> Rect {
    milly_editor_ui::panel::button(rect, header, METRICS)
}

pub struct Header {
    pub height: f64,
    pub icon: Option<Icon>,
    pub button: Option<(Icon, bool, bool)>,
    pub icon_size: f64,
    pub pad: f64,
}

/// Paints the shared card surface, border and optional diagram glow.
pub fn frame(painter: &mut Painter<'_>, rect: Rect, glow: bool) -> RoundedRect {
    let shape = rect.to_rounded_rect(RADIUS);
    if glow && theme::is_dark() {
        let tm = theme::current();
        let [inner, edge] = [tm.diagram_glow, tm.diagram_bg].map(|c| tm.editor_bg.lerp_rect(c.with_alpha(1.0), c.components[3]));
        let oval = Affine::translate(rect.center().to_vec2()) * Affine::scale_non_uniform(rect.width() / 2.0 * GLOW, rect.height() / 2.0 * GLOW);
        let stops = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t: f32| (t, inner.lerp_rect(edge, t * t * (3.0 - 2.0 * t))));
        let gradient = Brush::from(Gradient::new_radial((0.0, 0.0), 1.0).with_stops(stops));
        painter.fill(shape, &gradient).brush_transform(Some(oval)).draw();
        outline(painter, shape, Tone::Surface)
    } else {
        backdrop(painter, shape, Tone::Surface)
    }
}

/// Подложка блока: заливка тона и обводка (`outline`). Возвращает область внутри обводки.
pub fn backdrop(painter: &mut Painter<'_>, shape: RoundedRect, tone: Tone) -> RoundedRect {
    painter.fill(shape, tone.fill()).draw();
    outline(painter, shape, tone)
}

/// Обводка по внутреннему краю, если она у тона есть (тёмная `Surface` без неё сливается со страницей).
/// Возвращает область внутри обводки: содержимое, обрезанное по ней, не ложится на рамку.
pub fn outline(painter: &mut Painter<'_>, shape: RoundedRect, tone: Tone) -> RoundedRect {
    let Some(color) = tone.edge() else { return shape };
    let (edge, radius) = (size::BORDER_1, shape.radii().top_left);
    let line = shape.rect().inset(-edge / 2.0).to_rounded_rect(radius - edge / 2.0);
    painter.stroke(&line, &Stroke::new(edge).with_miter_limit(1.0), color).draw();
    shape.rect().inset(-edge).to_rounded_rect(radius - edge)
}

pub fn paint(painter: &mut Painter<'_>, rect: Rect, tone: Tone, header: Option<Header>) {
    let inner = if tone == Tone::Surface {
        super::card::paint(painter, rect, super::card::Style::Surface).rect()
    } else {
        backdrop(painter, rect.to_rounded_rect(RADIUS), tone).rect()
    };
    let Some(header) = header else { return };
    let tm = theme::current();
    let ink = tone.colors().1;
    let bottom = rect.y0 + header.height;
    if bottom < rect.y1 {
        let band = Rect::new(rect.x0, rect.y0, rect.x1, bottom);
        painter.with_fill_clip(rect.to_rounded_rect(RADIUS), |painter| painter.fill(band, tm.bg_surface_subtle).draw());
        painter.fill(Rect::new(inner.x0, bottom - size::BORDER_1, inner.x1, bottom), tm.border_subtle).draw();
    }
    let top = rect.y0 + (header.height - header.icon_size) / 2.0;
    if let Some(icon) = header.icon {
        icon.draw(painter, Point::new(rect.x0 + header.pad, top), header.icon_size, STROKE, ink);
    }
    if let Some((icon, hovered, done)) = header.button {
        let (icon, tint) = if done { (icons::CHECK, Some(tm.icon_success)) } else { (icon, None) };
        crate::ui::widgets::paint_icon(painter, button(rect, header.height), icon, hovered, 1.0, tint);
    }
}
