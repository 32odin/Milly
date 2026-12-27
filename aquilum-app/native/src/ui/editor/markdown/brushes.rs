use masonry::core::BrushIndex;
use masonry::peniko::{Brush, Color};

use super::super::highlight::Token;
use crate::ui::palette;
use crate::ui::tokens::{self, Theme};

pub const TEXT: BrushIndex = BrushIndex(0);
pub const HIDDEN: BrushIndex = BrushIndex(1);
pub const SYNTAX: BrushIndex = BrushIndex(2);
pub const LINK: BrushIndex = BrushIndex(3);
pub const MARKER: BrushIndex = BrushIndex(4);
pub const ACCENT: BrushIndex = BrushIndex(5);
pub(super) const TOKENS: usize = 6;
const TONES: usize = TOKENS + 7;
const EXTRA: usize = TONES + 7;
pub const SECONDARY: BrushIndex = BrushIndex(EXTRA);
pub const DANGER: BrushIndex = BrushIndex(EXTRA + 1);
pub const ON_ACCENT: BrushIndex = BrushIndex(EXTRA + 2);
pub const MUTED: BrushIndex = BrushIndex(EXTRA + 3);
pub const SUCCESS: BrushIndex = BrushIndex(EXTRA + 4);
pub const LINK_MISSING: BrushIndex = BrushIndex(EXTRA + 5);
pub const WARNING: BrushIndex = BrushIndex(EXTRA + 6);
pub const INFO: BrushIndex = BrushIndex(EXTRA + 7);
pub const IDEA: BrushIndex = BrushIndex(TOKENS + 3);
const TAGS: usize = EXTRA + 8;
const DIAGRAM: usize = TAGS + palette::TAG_COLORS;
pub const DIAGRAM_MUTED: BrushIndex = BrushIndex(DIAGRAM);
const HUES: usize = 7;

pub fn hue_ink(slot: usize, deep: bool) -> BrushIndex {
    BrushIndex(DIAGRAM + 1 + slot + if deep { 0 } else { HUES })
}

/// Text placed on a hue solid/header fill. These fills stay dark in the dark
/// theme and saturated in the light theme independently of the accent, so the
/// ink must stay light even when the accent is bright enough to flip
/// `text_on_accent` to dark.
pub const ON_FILL: BrushIndex = BrushIndex(DIAGRAM + 1 + HUES * 2);

fn diagram(tm: &Theme) -> [Color; 2 + HUES * 2] {
    let pick = |light: Color, dark: Color| if crate::ui::theme::is_dark() { dark } else { light };
    let muted = tm.diagram_muted;
    let hues = crate::ui::theme::palette();
    let mut colors = [muted; 2 + HUES * 2];
    for (slot, (light, dark)) in [
        (hues.blue_700, hues.blue_200),
        (hues.teal_700, hues.teal_200),
        (hues.green_800, hues.green_200),
        (hues.amber_800, hues.amber_200),
        (hues.red_700, hues.red_200),
        (hues.purple_700, hues.purple_200),
        (hues.gray_700, hues.gray_200),
        (hues.blue_600, hues.blue_300),
        (hues.teal_600, hues.teal_300),
        (hues.green_700, hues.green_300),
        (hues.amber_700, hues.amber_300),
        (hues.red_600, hues.red_300),
        (hues.purple_600, hues.purple_300),
        (hues.gray_600, hues.gray_300),
    ]
    .into_iter()
    .enumerate()
    {
        colors[1 + slot] = pick(light, dark);
    }
    colors[1 + HUES * 2] = tokens::LIGHT.text_on_accent;
    colors
}

use super::LIST_CALLOUT_SYMBOLS;

pub(super) const LIST_CALLOUTS: [(char, fn(&Theme) -> Color); 7] = [
    (LIST_CALLOUT_SYMBOLS[0], |t| t.list_callout_important),
    (LIST_CALLOUT_SYMBOLS[1], |t| t.list_callout_question),
    (LIST_CALLOUT_SYMBOLS[2], |t| t.list_callout_highlight),
    (LIST_CALLOUT_SYMBOLS[3], |t| t.list_callout_idea),
    (LIST_CALLOUT_SYMBOLS[4], |t| t.list_callout_info),
    (LIST_CALLOUT_SYMBOLS[5], |t| t.list_callout_success),
    (LIST_CALLOUT_SYMBOLS[6], |t| t.list_callout_muted),
];

pub fn palette(tm: &Theme, text: Color) -> Vec<Brush> {
    let tones = LIST_CALLOUTS.iter().map(|(_, color)| color(tm));
    let code = [tm.editor_code_keyword, tm.editor_code_string, tm.editor_code_number, tm.editor_code_comment, tm.editor_code_function, tm.editor_code_type, tm.editor_code_property];
    let extra = [tm.text_secondary, tm.text_danger, tm.text_on_accent, tm.text_muted, tm.text_success, tm.text_link.multiply_alpha(0.6), tm.text_warning, tm.text_info];
    let tags = palette::NAMES[..palette::TAG_COLORS].iter().filter_map(|name| palette::color(name, tm)).map(|color| palette::blend(color, text, 0.3));
    [text, Color::TRANSPARENT, tm.text_tertiary, tm.text_link, tm.editor_list_marker_color, tm.text_accent].into_iter().chain(tones).chain(code).chain(extra).chain(tags).chain(diagram(tm)).map(Brush::from).collect()
}

pub(super) fn tag_brush(slot: usize) -> BrushIndex {
    BrushIndex(TAGS + slot)
}

pub fn tone(theme: &Theme, index: u8) -> Color {
    (LIST_CALLOUTS[usize::from(index)].1)(theme)
}

pub(super) fn token_brush(token: Token) -> BrushIndex {
    BrushIndex(TONES + token as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagram_fill_ink_stays_light_when_a_light_accent_turns_accent_ink_dark() {
        let mut theme = crate::ui::tokens::DARK;
        theme.text_on_accent = crate::ui::tokens::LIGHT.text_primary;
        let brushes = palette(&theme, Color::BLACK);
        let color = |index: BrushIndex| match &brushes[index.0] {
            Brush::Solid(color) => *color,
            _ => panic!("expected a solid brush"),
        };
        let on_accent = color(ON_ACCENT);
        let on_fill = color(ON_FILL);
        assert!(on_accent.components[0] < 0.2, "the light accent flips accent ink dark");
        assert!(
            on_fill.components[0] > 0.9 && on_fill.components[1] > 0.9 && on_fill.components[2] > 0.9,
            "diagram fill ink must stay light: {on_fill:?}"
        );
    }
}

