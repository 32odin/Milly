use masonry::core::{DefaultProperties, PropertySet, PropertyStack, Selector, StyleProperty};
use masonry::kurbo::{Rect, RoundedRect};
use masonry::layout::Length;
use masonry::parley::{FontWeight, LineHeight};
use masonry::peniko::Color;
use masonry::properties::{Background, BorderColor, BorderWidth, CaretColor, ContentColor, CornerRadius, Gap, Padding, SelectionColor};
use masonry::widgets::{Flex, SizedBox};

use super::editor::TextEditor;
use super::theme;
use super::tokens::{Theme, number, size};

/// A 1px border path sitting just inside `rect`: half-pixel inset, radius
/// reduced by the same half pixel so the stroke covers the edge instead of
/// straddling it.
pub fn inside_border(rect: Rect, radius: f64) -> RoundedRect {
    RoundedRect::from_rect(rect.inflate(-0.5, -0.5), (radius - 0.5).max(0.0))
}

/// A 1px focus or contrast ring sitting just outside `rect`.
pub fn outside_border(rect: Rect, radius: f64) -> RoundedRect {
    RoundedRect::from_rect(rect.inflate(0.5, 0.5), radius + 0.5)
}

pub fn ui_text(line: f32) -> Vec<StyleProperty> {
    let font = theme::ui_font_settings();
    let line = super::text::control_line_height(f64::from(line)) as f32;
    vec![StyleProperty::FontFamily(theme::ui_font(&font.family)), StyleProperty::FontSize(font.size), StyleProperty::LineHeight(LineHeight::Absolute(line))]
}

/// Shared card container chrome: XL radius, SPACE_8 padding and a configurable gap.
pub fn card_props(gap: f64) -> PropertySet {
    PropertySet::new()
        .with(CornerRadius { radius: Length::px(size::RADIUS_XL) })
        .with(Padding::all(Length::px(size::SPACE_8)))
        .with(Gap::new(Length::px(gap)))
}

/// A framed card with a surface fill and optional 1px border.
pub fn framed_card_props(gap: f64, fill: Color, border: Option<Color>) -> PropertySet {
    framed_card_props_padded(gap, size::SPACE_8, fill, border)
}

/// A framed card with custom inner padding, for compact rows.
pub fn framed_card_props_padded(gap: f64, padding: f64, fill: Color, border: Option<Color>) -> PropertySet {
    let mut props = card_props(gap)
        .with(Padding::all(Length::px(padding)))
        .with(Background::Color(fill));
    if let Some(color) = border {
        props = props.with(BorderColor { color }).with(BorderWidth::all(Length::px(size::BORDER_1)));
    }
    props
}

fn editor_font_properties(font: &theme::EditorFont) -> Vec<StyleProperty> {
    vec![
        StyleProperty::FontFamily(theme::editor_font(&font.family)),
        StyleProperty::FontSize(font.size),
        StyleProperty::FontWeight(FontWeight::new(font.weight)),
        StyleProperty::LineHeight(LineHeight::FontSizeRelative(font.line_height)),
    ]
}

pub fn editor_text() -> Vec<StyleProperty> {
    editor_font_properties(&theme::editor_font_settings())
}

pub fn editor_title() -> Vec<StyleProperty> {
    let font = theme::editor_font_settings();
    vec![
        StyleProperty::FontFamily(theme::editor_font(&font.family)),
        StyleProperty::FontSize(size::FONT_SIZE_24 as f32),
        StyleProperty::FontWeight(FontWeight::new(number::EDITOR_HEADING_WEIGHT as f32)),
        StyleProperty::LineHeight(LineHeight::FontSizeRelative(font.line_height)),
    ]
}

/// Reading view uses the editor font and metrics, like the editor itself.
pub fn reading_text() -> Vec<StyleProperty> {
    editor_text()
}

pub fn tab_text() -> Vec<StyleProperty> {
    let font = theme::ui_font_settings();
    vec![
        StyleProperty::FontFamily(theme::ui_font(&font.family)),
        StyleProperty::FontSize(size::TABS_FONT_SIZE as f32),
        StyleProperty::LineHeight(LineHeight::Absolute(size::TAB_CONTENT_HEIGHT as f32)),
    ]
}

pub const EDITOR: &str = "editor";
pub const SIDEBAR: &str = "sidebar";
pub const TABS: &str = "tabs";
pub const CANVAS: &str = "canvas";
pub const ACTIVE_ITEM: &str = "active-item";
pub const DANGER: &str = "danger";
pub const WARNING: &str = "warning";
pub const CARD: &str = "card";
pub const BLOCK: &str = "block";
pub const GRAPH_PANEL: &str = "graph-panel";

pub const FIELD: &str = "field";
pub const SIDEBAR_FIELD: &str = "sidebar-field";
pub const TAB_FIELD: &str = "tab-field";
pub const WORKSPACE_FIELD: &str = "workspace-field";
pub const EDITOR_TEXT: &str = "editor-text";

fn surfaces(t: &Theme) -> [(&'static str, Color, Option<Color>); 10] {
    [
        (EDITOR, t.editor_bg, None),
        (SIDEBAR, t.sidebar_bg, None),
        (TABS, t.tabs_bg, None),
        (CANVAS, t.bg_canvas, None),
        (ACTIVE_ITEM, t.sidebar_item_active_bg, None),
        (DANGER, t.bg_danger_subtle, None),
        (WARNING, t.bg_warning_subtle, None),
        (CARD, t.bg_surface_subtle, None),
        (BLOCK, t.block_bg, Some(t.block_border)),
        (GRAPH_PANEL, t.graph_settings_bg, Some(t.sidebar_border)),
    ]
}

fn fields(t: &Theme) -> [(&'static str, Color, Color); 5] {
    [
        (FIELD, t.text_primary, t.text_primary),
        (SIDEBAR_FIELD, t.sidebar_text, t.text_primary),
        (TAB_FIELD, t.tab_text_active, t.text_primary),
        (WORKSPACE_FIELD, t.text_secondary, t.text_primary),
        (EDITOR_TEXT, t.editor_text, t.editor_text),
    ]
}

pub fn install(properties: &mut DefaultProperties, t: &Theme) {
    let mut boxes = PropertyStack::new();
    for (class, background, border) in surfaces(t) {
        let mut set = PropertySet::new().with(Background::Color(background));
        if let Some(border) = border {
            set = set.with(BorderColor { color: border });
        }
        boxes.push_layer(Selector::classes(&[class]), set);
    }
    properties.insert_stack::<Flex>(boxes.clone());
    properties.insert_stack::<SizedBox>(boxes);
    let mut editors = PropertyStack::new();
    for (class, text, caret) in fields(t) {
        let set = PropertySet::new().with(ContentColor::new(text)).with(CaretColor { color: caret }).with(SelectionColor { color: t.selection_bg });
        editors.push_layer(Selector::classes(&[class]), set);
    }
    properties.insert_stack::<TextEditor>(editors);
}
