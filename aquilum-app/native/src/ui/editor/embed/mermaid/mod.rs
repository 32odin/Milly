mod canvas;
mod next;
mod shape;
mod style;
#[cfg(test)]
mod tests;

use masonry::core::BrushIndex;
use masonry::parley::Layout;

use super::panel::Tone as Hue;
use super::{Drawing, Spec};

/// Mermaid palettes are semantic hue slots; concrete colors come from the theme.
pub(super) const PALETTE: [Hue; 5] = [Hue::Accent, Hue::Info, Hue::Warning, Hue::Success, Hue::Idea];

pub(super) fn hue(i: usize) -> Hue {
    PALETTE[i % PALETTE.len()]
}

pub(super) fn number(value: f64) -> String {
    format!("{value:.2}").trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub(crate) fn appearance_from_settings(settings: &aquilum_core::settings::models::EditorSettings) -> milly_mermaid::Appearance {
    style::appearance_from_settings(settings)
}

pub(crate) fn set_appearance_from_settings(settings: &aquilum_core::settings::models::EditorSettings) {
    style::set_appearance(appearance_from_settings(settings));
}

pub(crate) fn appearance() -> milly_mermaid::Appearance {
    style::appearance()
}

/// Renders a Mermaid diagram through the shared parser/model/layout layer and
/// the native Next painter. Unknown or invalid sources stay plain code blocks.
pub fn mermaid(source: &str, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    next::render(source, available, print, make)
}
