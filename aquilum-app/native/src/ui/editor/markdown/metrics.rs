use masonry::core::BrushIndex;
use masonry::parley::{FontFamily, Layout};

use crate::ui::tokens::size;

pub const LIST_START: f64 = size::SPACE_12;
pub const LIST_LEVEL: f64 = size::SPACE_24;
pub const QUOTE_BAR: f64 = size::SPACE_3;
pub const QUOTE_INSET: f64 = size::SPACE_2;
pub const BULLET: f64 = size::SPACE_5;
pub(super) const INLINE_CODE_PADDING: f32 = size::SPACE_4 as f32;
pub(super) const TAG_PADDING: f32 = size::SPACE_6 as f32;
pub(super) const COLLAPSED: f32 = 0.001;
pub const CHECKBOX: f32 = size::SIZE_20 as f32;
pub(super) const CHECKBOX_RADIUS: f64 = size::RADIUS_LG;
pub(super) const BOX_CHARS: usize = 3;
pub(super) const TAB_SIZE: f32 = 4.0;
pub(super) const SCRIPT: f32 = 0.75;
pub(super) const WARNING_ICON: f32 = 0.875;
pub(super) const WARNING_GAP: f32 = 0.25;
pub(super) const WARNING_BASELINE: f32 = 0.8;
pub(super) const WARNING_STROKE: f64 = size::BORDER_2;
pub(super) const H1: f32 = (size::FONT_SIZE_24 / size::FONT_SIZE_14) as f32;
pub(super) const H2: f32 = (size::FONT_SIZE_16 / size::FONT_SIZE_14) as f32;

#[derive(Clone)]
pub struct Fonts {
    pub size: f32,
    pub mono: FontFamily<'static>,
    pub ch: f32,
    pub mark: f32,
    pub space: f32,
    pub line: f32,
    pub digits: std::sync::Arc<Vec<Layout<BrushIndex>>>,
    pub callouts: bool,
    pub tags: bool,
}

impl Fonts {
    pub fn new(size: f32, callouts: bool, tags: bool) -> Fonts {
        Fonts { size, mono: crate::ui::theme::editor_font("iA Writer Mono"), ch: 0.0, mark: 0.0, space: 0.0, line: 0.0, digits: Default::default(), callouts, tags }
    }
}
