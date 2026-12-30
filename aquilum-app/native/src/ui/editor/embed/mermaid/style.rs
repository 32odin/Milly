//! One global diagram style derived from the active Milly theme.
//!
//! Every Mermaid renderer should take typography, spacing, radii and stroke
//! proportions from this module so light/dark themes, custom vault themes and
//! the user's editor font size produce one coherent look across diagram kinds.

use std::sync::{OnceLock, RwLock};

use milly_mermaid::Appearance;

use crate::ui::tokens::size;
use crate::ui::theme;

pub(super) const FONT: f64 = 14.0;
pub(super) const CAPTION: f64 = 10.0;
pub(super) const SMALL: f64 = 11.0;
pub(super) const BODY: f64 = 12.0;
pub(super) const HEAD: f64 = 13.0;
pub(super) const CHIP: f64 = 11.0;
pub(super) const LINE: f64 = FONT * 1.5;
pub(super) const BORDER: f64 = 1.0;
pub(super) const LINK: f64 = 1.5;
pub(super) const BOLD: f64 = 1.08;
pub(super) const MIN_SCALE: f64 = 0.85;
pub(super) const SLACK: f64 = 4.0;
pub(super) const DASH: [f64; 2] = [5.0, 4.0];

pub(super) const NODE_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const GROUP_RADIUS: f64 = size::RADIUS_3XL;
pub(super) const NOTE_RADIUS: f64 = size::RADIUS_XL;
pub(super) const CHIP_RADIUS: f64 = size::RADIUS_LG;

pub(super) const NODE_PAD_X: f64 = size::SPACE_16;
pub(super) const NODE_PAD_Y: f64 = size::SIZE_10;
pub(super) const MIN_NODE_WIDTH: f64 = size::SPACE_112;
pub(super) const NODE_GAP: f64 = size::SPACE_56;
pub(super) const RANK_GAP: f64 = size::SPACE_72;
pub(super) const GROUP_PAD: f64 = size::SPACE_16;
pub(super) const DIAGRAM_MARGIN: f64 = size::SPACE_24;
pub(super) const TREE_INDENT: f64 = size::SPACE_20;
pub(super) const TREE_ROW_PAD_Y: f64 = size::SPACE_6;
pub(super) const TREE_ICON_SIZE: f64 = size::SIZE_16;
pub(super) const TREE_ICON_GAP: f64 = size::SPACE_6;

pub(super) const ARROW_HEAD: f64 = 8.5;
pub(super) const ARROW_MARK: f64 = 5.5;
pub(super) const ARROW_BEND: f64 = 16.0;
pub(super) const ARROW_CORNER: f64 = size::RADIUS_XL;
pub(super) const ARROW_SIDE: f64 = 0.45;
pub(super) const ARROW_SIDE_HOLLOW: f64 = 0.55;
pub(super) const LINK_THICK: f64 = LINK + size::BORDER_1;
pub(super) const MARKER_RADIUS: f64 = size::SPACE_4;
pub(super) const LOOP_REACH: f64 = 40.0;

pub(super) const WARDLEY_MARKER: f64 = size::SPACE_6;
pub(super) const WARDLEY_INERTIA: f64 = size::SIZE_10;
pub(super) const WARDLEY_ANNOTATION: f64 = size::SPACE_8;
pub(super) const WARDLEY_FORCE: f64 = size::SPACE_4;
pub(super) const WARDLEY_FORCE_STEP: f64 = size::SPACE_6;
pub(super) const WARDLEY_FORCE_LIFT: f64 = size::SPACE_6;

pub(super) const CYNEFIN_TITLE: f64 = BODY * 0.9;
pub(super) const CYNEFIN_CENTER_TITLE: f64 = BODY * 1.1;
pub(super) const CYNEFIN_DESCRIPTION: f64 = BODY * 2.15;
pub(super) const CYNEFIN_PRACTICE: f64 = BODY * 3.35;
pub(super) const CYNEFIN_BOUNDARY: f64 = LINK_THICK;
pub(super) const CYNEFIN_CLIFF: f64 = LINK_THICK;
pub(super) const CYNEFIN_TRANSITION: f64 = LINK;

pub(super) const RAILROAD_TERMINAL_RADIUS: f64 = size::RADIUS_LG;
pub(super) const RAILROAD_NONTERMINAL_RADIUS: f64 = size::RADIUS_MD;
pub(super) const RAILROAD_LINE: f64 = LINK;

pub(super) const AGENTFLOW_NODE_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const AGENTFLOW_CONTAINER_RADIUS: f64 = size::RADIUS_3XL;
pub(super) const AGENTFLOW_EDGE: f64 = LINK;
pub(super) const AGENTFLOW_REFERENCE: f64 = LINK;
pub(super) const AGENTFLOW_FAILURE: f64 = LINK;
pub(super) const AGENTFLOW_SHADOW_Y: f64 = size::SPACE_2;
pub(super) const AGENTFLOW_SHADOW_BLUR: f64 = size::SPACE_8;
pub(super) const AGENTFLOW_DOC_FOLD: f64 = size::SPACE_8;

pub(super) const TIMELINE_AXIS: f64 = LINK * 2.0;
pub(super) const TIMELINE_STEM: f64 = LINK;
pub(super) const TIMELINE_DOT: f64 = size::SPACE_6;
pub(super) const TIMELINE_CARD_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const TIMELINE_CHIP_RADIUS: f64 = size::RADIUS_LG;

pub(super) const PACKET_CELL_RADIUS: f64 = size::RADIUS_2XL;

pub(super) const QUADRANT_CELL_RADIUS: f64 = size::RADIUS_3XL;
pub(super) const QUADRANT_POINT_STROKE: f64 = LINK;

pub(super) const RADAR_CURVE_STROKE: f64 = LINK * 4.0 / 3.0;
pub(super) const RADAR_POINT_RADIUS: f64 = 3.0;
pub(super) const RADAR_GRATICULE: f64 = BORDER;

pub(super) const TREEMAP_PARENT_RADIUS: f64 = size::RADIUS_3XL;
pub(super) const TREEMAP_LEAF_RADIUS: f64 = size::RADIUS_2XL;

pub(super) const SEQ_HEAD_RADIUS: f64 = size::RADIUS_XL;
pub(super) const SEQ_LIFELINE: f64 = LINK * 4.0 / 3.0;
pub(super) const SEQ_MESSAGE: f64 = LINK * 4.0 / 3.0;
pub(super) const SEQ_FRAME_RADIUS: f64 = size::RADIUS_XL;
pub(super) const SEQ_TAB_RADIUS: f64 = size::RADIUS_MD;
pub(super) const SEQ_ACTIVATION_RADIUS: f64 = size::RADIUS_SM;

pub(super) const ER_CARD_RADIUS: f64 = size::RADIUS_2XL;

pub(super) const STATE_NODE_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const STATE_RING: f64 = LINK * 4.0 / 3.0;
pub(super) const STATE_BAR_RADIUS: f64 = size::RADIUS_SM;

pub(super) const CLASS_CARD_RADIUS: f64 = size::RADIUS_2XL;

pub(super) const MINDMAP_NODE_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const MINDMAP_EDGE: f64 = LINK * 4.0 / 3.0;

pub(super) const C4_CARD_RADIUS: f64 = size::RADIUS_2XL;

pub(super) const ARCH_GROUP_RADIUS: f64 = size::RADIUS_XL;
pub(super) const ARCH_NODE_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const ARCH_EDGE: f64 = LINK;

pub(super) const BLOCK_GROUP_RADIUS: f64 = size::RADIUS_XL;
pub(super) const BLOCK_EDGE: f64 = LINK;

pub(super) const GIT_BRANCH_LINE: f64 = LINK * 2.0;
pub(super) const GIT_EDGE: f64 = LINK;
pub(super) const GIT_TAG_RADIUS: f64 = size::RADIUS_SM;
pub(super) const GIT_HIGHLIGHT_RADIUS: f64 = size::RADIUS_SM;

pub(super) const SANKEY_NODE_RADIUS: f64 = size::RADIUS_MD;

pub(super) const GANTT_BAR_RADIUS: f64 = size::RADIUS_LG;
pub(super) const GANTT_BAR_RING: f64 = LINK * 4.0 / 3.0;
pub(super) const GANTT_MARKER: f64 = LINK * 4.0 / 3.0;

pub(super) const XY_BAR_RADIUS: f64 = size::RADIUS_LG;
pub(super) const XY_LINE: f64 = LINK * 4.0 / 3.0;
pub(super) const XY_LINE_THICK: f64 = LINK * 2.0;

pub(super) const KANBAN_COLUMN_RADIUS: f64 = size::RADIUS_3XL;
pub(super) const KANBAN_CARD_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const KANBAN_CHIP_RADIUS: f64 = size::RADIUS_SM;
pub(super) const KANBAN_BAR_RADIUS: f64 = size::RADIUS_SM;

pub(super) const PIE_SEAM: f64 = size::BORDER_1 * 2.0;
pub(super) const PIE_SWATCH_RADIUS: f64 = size::RADIUS_SM;
pub(super) const PIE_TOTAL: f64 = BODY * 1.6;

pub(super) const REQUIREMENT_CARD_RADIUS: f64 = size::RADIUS_2XL;
pub(super) const JOURNEY_CARD_RADIUS: f64 = size::RADIUS_MD;
pub(super) const JOURNEY_SECTION_RADIUS: f64 = size::RADIUS_LG;
pub(super) const JOURNEY_AXIS: f64 = LINK;
pub(super) const JOURNEY_FACE_STROKE: f64 = LINK * 0.9;


fn global_appearance() -> &'static RwLock<Appearance> {
    static APPEARANCE: OnceLock<RwLock<Appearance>> = OnceLock::new();
    APPEARANCE.get_or_init(|| RwLock::new(Appearance::default()))
}

pub(crate) fn appearance() -> Appearance {
    *global_appearance()
        .read()
        .unwrap_or_else(|error| error.into_inner())
}

pub(crate) fn set_appearance(value: Appearance) {
    *global_appearance()
        .write()
        .unwrap_or_else(|error| error.into_inner()) = value;
}

pub(crate) fn appearance_from_settings(settings: &aquilum_core::settings::models::EditorSettings) -> Appearance {
    Appearance::from_presets(
        &settings.mermaid_connectors,
        settings.mermaid_shadows,
        &settings.mermaid_line_width,
        &settings.mermaid_density,
        settings.mermaid_gradients,
        &settings.mermaid_corners,
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DiagramStyle {
    /// Scale of the diagram relative to the default editor font size.
    pub scale: f64,
}

impl DiagramStyle {
    pub(super) fn from_font_size(font_size: f32) -> Self {
        let base = size::EDITOR_FONT_SIZE as f32;
        let scale = if base > 0.0 { f64::from(font_size) / f64::from(base) } else { 1.0 };
        Self { scale: scale.clamp(0.9, 1.25) }
    }

    pub(super) fn current() -> Self {
        Self::from_font_size(theme::editor_font_settings().size)
    }
}

pub(super) fn current() -> DiagramStyle {
    DiagramStyle::current()
}

pub(super) fn radius(base: f64) -> f64 {
    base * appearance().corner_scale
}

pub(super) fn edge_width(base: f64) -> f64 {
    base * appearance().line_scale
}

pub(super) fn connector_radius() -> f64 {
    ARROW_CORNER * appearance().corner_scale
}

pub(super) fn density() -> f64 {
    appearance().density
}

#[cfg(test)]
mod tests {
    use super::{Appearance, DiagramStyle, appearance_from_settings};
    use aquilum_core::settings::models::EditorSettings;

    #[test]
    fn diagram_scale_follows_the_editor_font_size_with_safe_bounds() {
        let base = crate::ui::tokens::size::EDITOR_FONT_SIZE as f32;
        assert!((DiagramStyle::from_font_size(base).scale - 1.0).abs() < 1e-9);
        assert_eq!(DiagramStyle::from_font_size(base + 4.0).scale, 1.25);
        assert_eq!(DiagramStyle::from_font_size(base - 8.0).scale, 0.9);
        assert_eq!(DiagramStyle::from_font_size(base * 2.0).scale, 1.25);
        assert_eq!(DiagramStyle::from_font_size(base * 0.5).scale, 0.9);
    }

    #[test]
    fn appearance_defaults_follow_smooth_theme_style_and_map_presets() {
        let defaults = appearance_from_settings(&EditorSettings::default());
        assert_eq!(defaults, Appearance::default());
        let mut settings = EditorSettings::default();
        settings.mermaid_connectors = "straight".into();
        settings.mermaid_shadows = false;
        settings.mermaid_line_width = "bold".into();
        settings.mermaid_density = "compact".into();
        settings.mermaid_gradients = false;
        settings.mermaid_corners = "soft".into();
        let mapped = appearance_from_settings(&settings);
        assert!(!mapped.smooth_connectors);
        assert!(!mapped.shadows);
        assert!(!mapped.gradients);
        assert!(mapped.line_scale > 1.0);
        assert!(mapped.density < 1.0);
        assert!(mapped.corner_scale > 1.0);
    }
}
