//! Однострочный текст интерфейса: шрифт из настроек, высота строки, многоточие при нехватке
//! места (как `white-space: nowrap; text-overflow: ellipsis`).

use masonry::core::{BrushIndex, PaintCtx};
use masonry::imaging::Painter;
use masonry::kurbo::{Point, Rect, RoundedRect};
use masonry::parley::style::StyleProperty;
use masonry::parley::{Affinity, Cursor, FontContext, FontFamily, FontWeight, Layout, LayoutContext, LineHeight, RangedBuilder, Selection};
use masonry::peniko::Color;

use super::theme;
use super::tokens::{Theme, number, size};
use super::widgets::{Label, Leading, Scale};

/// Explicit UI typography levels. Each level owns its colour role, weight,
/// scale and line-height ratio so panels, settings and dialogs read alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
    Title,
    Section,
    Label,
    Description,
    Caption,
    Error,
}

impl TextRole {
    pub fn paint(self) -> fn(&Theme) -> Color {
        match self {
            TextRole::Title | TextRole::Label => |t| t.text_primary,
            TextRole::Section => |t| t.text_secondary,
            TextRole::Description => |t| t.text_tertiary,
            TextRole::Caption => |t| t.text_tertiary,
            TextRole::Error => |t| t.text_danger,
        }
    }

    pub fn weight(self) -> Option<f32> {
        match self {
            TextRole::Title | TextRole::Section => Some(number::FONT_WEIGHT_UI_STRONG as f32),
            _ => None,
        }
    }

    pub fn scale(self) -> Scale {
        match self {
            TextRole::Title => Scale::Large,
            TextRole::Section | TextRole::Caption => Scale::Small,
            _ => Scale::Base,
        }
    }

    pub fn leading(self) -> Leading {
        let ratio = match self {
            TextRole::Title => number::FONT_LINE_HEIGHT_TIGHT,
            TextRole::Label | TextRole::Section | TextRole::Caption => number::FONT_LINE_HEIGHT_SNUG,
            TextRole::Description | TextRole::Error => number::FONT_LINE_HEIGHT_NORMAL,
        };
        Leading::Times(ratio as f32)
    }
}

pub fn line_height(size: f32, ratio: f64) -> f64 {
    (f64::from(size) * ratio).round()
}

/// Minimum line height for a single-line control: fixed-height rows keep
/// their token height until the configured UI font outgrows it.
pub fn control_line_height(minimum: f64) -> f64 {
    minimum.max(line_height(theme::ui_font_settings().size, number::FONT_LINE_HEIGHT_TIGHT))
}

/// Начертание строки: кегль и вес (по умолчанию — из настроек шрифта интерфейса), высота строки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub size: f32,
    pub weight: f32,
    pub line_height: f64,
}

impl Style {
    /// Шрифт интерфейса из настроек с заданной минимальной высотой строки.
    pub fn ui(line_height: f64) -> Self {
        let font = theme::ui_font_settings();
        Style { size: font.size, weight: font.weight, line_height: control_line_height(line_height) }
    }

    pub fn small() -> Self {
        let font = theme::ui_font_settings();
        let size = small(font.size);
        Style { size, weight: font.weight, line_height: line_height(size, number::FONT_LINE_HEIGHT_NORMAL) }
    }
}

/// Shared caption typography used by small metadata labels and the note counter.
pub fn caption_style() -> Style {
    let font = theme::ui_font_settings();
    let size = small(font.size);
    Style { size, weight: font.weight, line_height: line_height(size, number::FONT_LINE_HEIGHT_SNUG) }
}

pub fn small(base: f32) -> f32 {
    (base * 12.0 / 14.0).round()
}

pub fn large(base: f32) -> f32 {
    (base * 16.0 / 14.0).round()
}

#[derive(Default)]
pub struct Line {
    full: Option<(Layout<BrushIndex>, String, Style)>,
    ellipsis: Option<f64>,
    cut: Option<(Layout<BrushIndex>, usize)>,
    tabular: bool,
}

impl Line {
    pub fn refresh(&mut self, ctx: &mut masonry::core::UpdateCtx<'_>, event: &masonry::core::Update) {
        match event {
            masonry::core::Update::HoveredChanged(_) | masonry::core::Update::FocusChanged(_) => ctx.request_paint_only(),
            masonry::core::Update::FontsChanged => {
                self.clear();
                ctx.request_layout();
            }
            _ => {}
        }
    }

    pub fn tabular() -> Self {
        Line { tabular: true, ..Line::default() }
    }

    pub fn clear(&mut self) {
        *self = Line { tabular: self.tabular, ..Line::default() };
    }

    pub fn width(&mut self, font_cx: &mut FontContext, layout_cx: &mut LayoutContext<BrushIndex>, text: &str, style: Style) -> f64 {
        if self.full.as_ref().is_none_or(|(_, t, s)| t != text || *s != style) {
            *self = Line { full: Some((shape(font_cx, layout_cx, text, style, self.tabular), text.to_owned(), style)), tabular: self.tabular, ..Line::default() };
        }
        f64::from(self.full.as_ref().expect("раскладка построена выше").0.width())
    }

    pub fn truncated(&self, width: f64) -> bool {
        self.full.as_ref().is_some_and(|(layout, ..)| f64::from(layout.width()) > width)
    }

    pub fn layout(&mut self, ctx: &mut PaintCtx<'_>, text: &str, width: f64, style: Style) -> &Layout<BrushIndex> {
        let (font_cx, layout_cx) = ctx.text_contexts();
        let fits = self.width(font_cx, layout_cx, text, style) <= width;
        let full = &self.full.as_ref().expect("раскладка построена выше").0;
        if fits {
            return full;
        }
        let ellipsis = *self.ellipsis.get_or_insert_with(|| f64::from(shape(font_cx, layout_cx, "…", style, false).width()));
        let end = cut(full, width - ellipsis).unwrap_or(text.len());
        if self.cut.as_ref().is_none_or(|(_, at)| *at != end) {
            let shown = text[..end].trim_end().to_owned() + "…";
            self.cut = Some((shape(font_cx, layout_cx, &shown, style, self.tabular), end));
        }
        &self.cut.as_ref().expect("обрезка построена выше").0
    }
}

pub(crate) fn cut(layout: &Layout<BrushIndex>, room: f64) -> Option<usize> {
    let mut x = 0.0;
    for cluster in layout.lines().flat_map(|line| line.runs()).flat_map(|run| run.clusters()) {
        x += f64::from(cluster.advance());
        if x > room {
            return Some(cluster.text_range().start);
        }
    }
    None
}

pub fn font_builder<'a>(
    font_cx: &'a mut FontContext,
    layout_cx: &'a mut LayoutContext<BrushIndex>,
    text: &'a str,
    family: FontFamily<'_>,
    size: f32,
    weight: f32,
) -> RangedBuilder<'a, BrushIndex> {
    let mut builder = layout_cx.ranged_builder(font_cx, text, 1.0, true);
    builder.push_default(StyleProperty::FontFamily(family));
    builder.push_default(StyleProperty::FontSize(size));
    builder.push_default(StyleProperty::FontWeight(FontWeight::new(weight)));
    builder
}

pub fn builder<'a>(
    font_cx: &'a mut FontContext,
    layout_cx: &'a mut LayoutContext<BrushIndex>,
    text: &'a str,
    family: FontFamily<'_>,
    style: Style,
) -> RangedBuilder<'a, BrushIndex> {
    let mut builder = font_builder(font_cx, layout_cx, text, family, style.size, style.weight);
    builder.push_default(StyleProperty::LineHeight(LineHeight::Absolute(style.line_height as f32)));
    builder
}

fn shape(font_cx: &mut FontContext, layout_cx: &mut LayoutContext<BrushIndex>, text: &str, style: Style, tabular: bool) -> Layout<BrushIndex> {
    let family = theme::ui_font_settings().family.clone();
    let mut builder = builder(font_cx, layout_cx, text, theme::ui_font(&family), style);
    if tabular {
        builder.push_default(StyleProperty::FontFeatures("\"tnum\" 1".into()));
    }
    let mut layout = builder.build(text);
    layout.break_all_lines(None);
    layout
}

fn plain(text: &str, paint: super::widgets::Paint, weight: Option<f32>, leading: super::widgets::Leading) -> super::widgets::Label {
    let label = super::widgets::Label::new(text, paint).leading(leading);
    match weight {
        Some(weight) => label.weight(weight),
        None => label,
    }
}

/// One heading primitive for dialog, settings, panel and workspace sections.
pub fn heading(text: &str) -> Label {
    Label::role(text, TextRole::Title)
}

pub fn section(text: &str) -> Label {
    Label::role(text, TextRole::Section)
}

/// Short heading-level badge label (`H1`..`H6`) used by outline lists.
pub fn heading_level(level: u8) -> &'static str {
    const LABELS: [&str; 6] = ["H1", "H2", "H3", "H4", "H5", "H6"];
    LABELS[usize::from(level.clamp(1, 6) - 1)]
}

/// Shared typography for heading-level badges in outlines.
pub fn heading_level_style() -> Style {
    Style {
        size: size::SIZE_12 as f32,
        weight: number::FONT_WEIGHT_UI_MEDIUM as f32,
        line_height: size::SIZE_16,
    }
}

pub fn label(text: &str, paint: super::widgets::Paint, weight: Option<f32>, leading: super::widgets::Leading) -> masonry::core::NewWidget<super::widgets::Label> {
    masonry::core::NewWidget::new(plain(text, paint, weight, leading))
}

pub fn selectable(text: &str, paint: super::widgets::Paint, weight: Option<f32>, leading: super::widgets::Leading) -> masonry::core::NewWidget<super::widgets::Label> {
    masonry::core::NewWidget::new(plain(text, paint, weight, leading).selectable())
}

pub fn paint_marks(painter: &mut Painter<'_>, layout: &Layout<BrushIndex>, marks: &[(usize, usize)], origin: Point) {
    let color = theme::current().search_match_bg;
    for &(start, end) in marks {
        let selection = Selection::new(Cursor::from_byte_index(layout, start, Affinity::Downstream), Cursor::from_byte_index(layout, end, Affinity::Upstream));
        for (rect, _) in selection.geometry(layout) {
            let rect = Rect::new(rect.x0, rect.y0, rect.x1, rect.y1) + origin.to_vec2();
            painter.fill(RoundedRect::from_rect(rect, size::RADIUS_SM), color).draw();
        }
    }
}
