use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use masonry::core::DefaultProperties;
use masonry::peniko::Color;
use milly_content::highlight::HighlightColor;
use masonry::properties::{Collapsible, Gap};
use masonry::widgets::{Flex, ScrollBar};

use aquilum_core::recent::Recent;

use super::Contrast;
use crate::ui::tokens::{self, Theme, number};

static CURRENT: RwLock<Option<Arc<Theme>>> = RwLock::new(None);
static DARK: AtomicBool = AtomicBool::new(false);
static PRIMARY: Mutex<[u8; 3]> = Mutex::new(DEFAULT_PRIMARY);
static GENERATION: AtomicUsize = AtomicUsize::new(0);
static RECOLORED: Mutex<Recent<(bool, [u8; 3]), Arc<Theme>>> = Mutex::new(Recent::new(4, usize::MAX));
pub(super) const DEFAULT_PRIMARY: [u8; 3] = [0x14, 0x71, 0xeb];

/// A resolved window appearance: theme plus its dark/light flag.
pub type ScopedTheme = Option<(Arc<Theme>, bool)>;

thread_local! {
    static PAPER: std::cell::RefCell<Option<Arc<Theme>>> = const { std::cell::RefCell::new(None) };
    /// Per-window appearance while the host dispatches that window's events.
    static SCOPED: std::cell::RefCell<ScopedTheme> = const { std::cell::RefCell::new(None) };
}

fn printing_now() -> bool {
    PAPER.with_borrow(Option::is_some)
}

fn scoped() -> ScopedTheme {
    SCOPED.with(|cell| cell.borrow().clone())
}

/// Run `body` with this window's theme and dark/light flag as the current ones.
///
/// Theme state is process-global (widgets read `current()` everywhere); scoping
/// keeps two windows on different vault themes from recolouring each other while
/// their events, layout and paint run.
pub fn with_scope<R>(theme: Arc<Theme>, dark: bool, body: impl FnOnce() -> R) -> R {
    struct Restore(Option<(Arc<Theme>, bool)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPED.with(|cell| *cell.borrow_mut() = self.0.take());
        }
    }
    let previous = SCOPED.with(|cell| cell.replace(Some((theme, dark))));
    let _restore = Restore(previous);
    body()
}

pub fn is_dark() -> bool {
    if let Some((_, dark)) = scoped() {
        return !printing_now() && dark;
    }
    !printing_now() && DARK.load(Ordering::Relaxed)
}

pub fn printing<T>(print: impl FnOnce() -> T) -> T {
    let paper = themed(false, *PRIMARY.lock().unwrap_or_else(|e| e.into_inner()));
    PAPER.with_borrow_mut(|current| *current = Some(paper));
    let printed = print();
    PAPER.with_borrow_mut(|current| *current = None);
    printed
}

fn base(dark: bool) -> Arc<Theme> {
    static BASE: OnceLock<(Arc<Theme>, Arc<Theme>)> = OnceLock::new();
    let (light, dark_theme) = BASE.get_or_init(|| (Arc::new(tokens::LIGHT), Arc::new(tokens::DARK)));
    Arc::clone(if dark { dark_theme } else { light })
}

pub fn palette() -> Arc<Theme> {
    base(is_dark())
}

pub fn generation() -> usize {
    GENERATION.load(Ordering::Relaxed)
}

pub fn current() -> Arc<Theme> {
    if let Some(paper) = PAPER.with_borrow(Clone::clone) {
        return paper;
    }
    if let Some((theme, _)) = scoped() {
        return theme;
    }
    CURRENT.read().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_else(|| base(false))
}

/// Resolved token colour for a Markdown highlight tone in the active theme.
///
/// The editor paints it as a soft background tint; menus use the same value
/// for their swatches so the chosen option matches what the theme will show.
pub fn highlight(color: HighlightColor) -> Color {
    let tm = current();
    match color {
        HighlightColor::Default => tm.list_callout_highlight,
        HighlightColor::Red => tm.highlight_red,
        HighlightColor::Orange => tm.highlight_orange,
        HighlightColor::Yellow => tm.highlight_yellow,
        HighlightColor::Blue => tm.highlight_blue,
        HighlightColor::Green => tm.highlight_green,
        HighlightColor::Purple => tm.highlight_purple,
        HighlightColor::Custom([r, g, b]) => Color::new([f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0, 1.0]),
    }
}

pub use milly_theme::parse_hex;

fn recolored(dark: bool, rgb: [u8; 3]) -> Arc<Theme> {
    let mut cache = RECOLORED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(theme) = cache.get(&(dark, rgb)) {
        return Arc::clone(theme);
    }
    let [r, g, b] = rgb.map(|c| f32::from(c) / 255.0);
    let main = [r, g, b, 1.0];
    let darker = [r * 0.78, g * 0.78, b * 0.78, 1.0];
    let mut theme = if dark { tokens::DARK } else { tokens::LIGHT };
    tokens::recolor(&mut theme, dark, [main, main, darker]);
    if contrast(theme.text_on_accent, theme.bg_accent) < 4.5 {
        (theme.text_on_accent, theme.icon_on_accent) = (tokens::LIGHT.text_primary, tokens::LIGHT.icon_primary);
    }
    let theme = Arc::new(theme);
    cache.put((dark, rgb), Arc::clone(&theme), 0);
    theme
}

pub(crate) fn contrast(text: Color, background: Color) -> f64 {
    milly_theme::contrast(text.components, background.components)
}

fn opaque(color: Color, over: Color) -> Color {
    let a = color.components[3];
    let channel = |i: usize| color.components[i] * a + over.components[i] * (1.0 - a);
    Color::new([channel(0), channel(1), channel(2), 1.0])
}

fn readable(color: Color, backgrounds: &[Color], minimum: f64, dark: bool) -> Color {
    let worst = |candidate: Color| backgrounds.iter().map(|&bg| contrast(candidate, bg)).fold(f64::MAX, f64::min);
    if worst(color) >= minimum {
        return color;
    }
    let target = if dark { [1.0, 1.0, 1.0, 1.0] } else { [0.0, 0.0, 0.0, 1.0] };
    for step in 1..=20 {
        let t = step as f32 / 20.0;
        let c = color.components;
        let candidate = Color::new([
            c[0] + (target[0] - c[0]) * t,
            c[1] + (target[1] - c[1]) * t,
            c[2] + (target[2] - c[2]) * t,
            1.0,
        ]);
        if worst(candidate) >= minimum {
            return candidate;
        }
    }
    Color::new(target)
}

fn subtle_backgrounds(base: &[Color; 3], subtle: Color, canvas: Color) -> [Color; 4] {
    [base[0], base[1], base[2], opaque(subtle, canvas)]
}

/// Keep semantic text and icon roles readable on their surfaces without
/// touching decorative quiet tokens such as editor lists and graph heat.
fn ensure_readable(theme: &mut Theme, dark: bool) {
    let base = [theme.bg_canvas, theme.bg_surface, theme.dialog_bg];
    let accent = subtle_backgrounds(&base, theme.bg_accent_subtle, theme.bg_canvas);
    let danger = subtle_backgrounds(&base, theme.bg_danger_subtle, theme.bg_canvas);
    let success = subtle_backgrounds(&base, theme.bg_success_subtle, theme.bg_canvas);
    let warning = subtle_backgrounds(&base, theme.bg_warning_subtle, theme.bg_canvas);
    theme.text_primary = readable(theme.text_primary, &base, 4.5, dark);
    theme.text_secondary = readable(theme.text_secondary, &base, 4.5, dark);
    theme.text_tertiary = readable(theme.text_tertiary, &base, 4.5, dark);
    theme.text_accent = readable(theme.text_accent, &accent, 4.5, dark);
    theme.text_link = readable(theme.text_link, &accent, 4.5, dark);
    theme.text_danger = readable(theme.text_danger, &danger, 4.5, dark);
    theme.text_success = readable(theme.text_success, &success, 4.5, dark);
    theme.text_warning = readable(theme.text_warning, &warning, 4.5, dark);
    theme.icon_primary = readable(theme.icon_primary, &base, 3.0, dark);
    theme.icon_secondary = readable(theme.icon_secondary, &base, 3.0, dark);
    theme.icon_muted = readable(theme.icon_muted, &base, 3.0, dark);
    theme.icon_accent = readable(theme.icon_accent, &accent, 3.0, dark);
    theme.icon_danger = readable(theme.icon_danger, &danger, 3.0, dark);
    theme.icon_success = readable(theme.icon_success, &success, 3.0, dark);
    theme.icon_warning = readable(theme.icon_warning, &warning, 3.0, dark);
}

pub(super) fn themed(dark: bool, rgb: [u8; 3]) -> Arc<Theme> {
    if rgb != DEFAULT_PRIMARY { recolored(dark, rgb) } else { base(dark) }
}

#[cfg(test)]
pub fn apply_setting(setting: &str, system_dark: bool, primary: &str) {
    apply_setting_with_contrast(setting, system_dark, primary, Contrast::Standard.key());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Calm {
    Paper,
    Dusk,
}

#[cfg(test)]
pub fn apply_setting_with_contrast(setting: &str, system_dark: bool, primary: &str, contrast: &str) {
    apply_setting_with_contrast_and(setting, system_dark, primary, contrast, |_| {});
}

/// Like `apply_setting_with_contrast`, then lets the caller patch individual
/// tokens (used for vault CSS snippets applied over the built-in palette).
pub fn apply_setting_with_contrast_and(
    setting: &str,
    system_dark: bool,
    primary: &str,
    contrast: &str,
    customize: impl FnOnce(&mut Theme),
) {
    let (dark, calm) = match setting {
        "dark" | "night" => (true, None),
        "dusk" => (true, Some(Calm::Dusk)),
        "light" => (false, None),
        "paper" => (false, Some(Calm::Paper)),
        _ => (system_dark, None),
    };
    let rgb = parse_hex(primary).unwrap_or(DEFAULT_PRIMARY);
    *PRIMARY.lock().unwrap_or_else(|e| e.into_inner()) = rgb;
    let mut theme = *resolved(dark, rgb, Contrast::from_setting(contrast), calm);
    customize(&mut theme);
    publish(Arc::new(theme), dark);
}

fn resolved(dark: bool, rgb: [u8; 3], contrast: Contrast, calm: Option<Calm>) -> Arc<Theme> {
    let mut custom = *themed(dark, rgb);
    if let Some(calm) = calm {
        apply_calm(&mut custom, calm);
    }
    if contrast == Contrast::High {
        apply_high_contrast(&mut custom, dark);
    }
    ensure_readable(&mut custom, dark);
    Arc::new(custom)
}

fn apply_calm(theme: &mut Theme, calm: Calm) {
    let p = tokens::LIGHT;
    let (canvas, surface, raised, sidebar, tabs, dialog, block, panel, code, settings, border) = match calm {
        Calm::Paper => (
            p.calm_paper_canvas,
            p.calm_paper_surface,
            p.calm_paper_raised,
            p.calm_paper_sidebar,
            p.calm_paper_tabs,
            p.calm_paper_dialog,
            p.calm_paper_block,
            p.calm_paper_panel,
            p.calm_paper_code,
            p.calm_paper_settings,
            p.calm_paper_border,
        ),
        Calm::Dusk => (
            p.calm_dusk_canvas,
            p.calm_dusk_surface,
            p.calm_dusk_raised,
            p.calm_dusk_sidebar,
            p.calm_dusk_tabs,
            p.calm_dusk_dialog,
            p.calm_dusk_block,
            p.calm_dusk_panel,
            p.calm_dusk_code,
            p.calm_dusk_settings,
            p.calm_dusk_border,
        ),
    };
    theme.bg_canvas = canvas;
    theme.bg_surface = surface;
    theme.bg_surface_raised = raised;
    theme.bg_sunken = theme.bg_surface;
    theme.editor_bg = canvas;
    theme.graph_backdrop = canvas;
    theme.sidebar_bg = sidebar;
    theme.tabs_bg = tabs;
    theme.tab_bg_active = canvas;
    apply_floating_surfaces(theme, dialog, canvas, raised, number::MATTE_OPACITY);
    theme.block_bg = block;
    theme.panel_bg = panel;
    theme.graph_settings_bg = settings;
    theme.editor_code_bg = code;
    theme.border_solid = border;
    theme.editor_table_border = border;
}

/// Shared floating-surface contract for calm/custom palettes and high contrast:
/// dialogs stay solid; menus, capsule and dictation take `opacity` (1.0 for
/// reduced transparency).
pub fn apply_floating_surfaces(theme: &mut Theme, dialog: Color, menu: Color, raised: Color, opacity: f64) {
    let surface = |color: Color| if opacity >= 1.0 { color } else { color.multiply_alpha(opacity as f32) };
    theme.dialog_bg = dialog;
    theme.menu_bg = surface(menu);
    theme.capsule_bg = surface(raised);
    theme.dictation_bg = theme.capsule_bg;
}

fn apply_high_contrast(theme: &mut Theme, dark: bool) {
    let palette = if dark { &tokens::DARK } else { &tokens::LIGHT };
    theme.text_primary = palette.contrast_text_primary;
    theme.text_secondary = palette.contrast_text_secondary;
    theme.text_tertiary = palette.contrast_text_muted;
    theme.text_muted = palette.contrast_text_muted;
    theme.editor_text = palette.contrast_editor_text;
    theme.icon_primary = palette.contrast_icon_primary;
    theme.icon_secondary = palette.contrast_icon_secondary;
    theme.icon_tertiary = palette.contrast_icon_muted;
    theme.icon_muted = palette.contrast_icon_muted;
    theme.border_default = palette.contrast_border_default;
    theme.border_subtle = palette.contrast_border_subtle;
    theme.border_emphasis = palette.contrast_border_emphasis;
    theme.sidebar_text = palette.contrast_text_secondary;
    theme.sidebar_icon = palette.contrast_icon_muted;
    theme.sidebar_border = palette.contrast_border_default;
    theme.sidebar_tree_guide = palette.contrast_border_emphasis;
    theme.tab_text = palette.contrast_text_muted;
    theme.tab_text_active = palette.contrast_text_primary;
    theme.button_secondary_text = palette.contrast_text_secondary;
    theme.search_key_hint_color = palette.contrast_text_secondary;
    theme.search_result_border = palette.contrast_border_default;
    theme.dialog_border = palette.contrast_border_default;
    theme.workspace_row_border = palette.contrast_border_default;
    theme.block_border = palette.contrast_border_default;
    // Reduced-transparency contract: high contrast uses solid floating surfaces.
    apply_floating_surfaces(theme, palette.bg_canvas, palette.bg_canvas, palette.bg_surface_raised, 1.0);
    theme.plugin_view_backdrop = palette.viewer_bg;
}

/// Apply a vault theme: start from the light/dark base + accent, then let the
/// caller patch individual tokens. Used by `.milly/themes/<name>/theme.toml`.
pub fn apply_custom_with_contrast(dark: bool, primary: &str, contrast: &str, customize: impl FnOnce(&mut Theme)) {
    let rgb = parse_hex(primary).unwrap_or(DEFAULT_PRIMARY);
    *PRIMARY.lock().unwrap_or_else(|e| e.into_inner()) = rgb;
    let mut theme = *themed(dark, rgb);
    customize(&mut theme);
    if Contrast::from_setting(contrast) == Contrast::High {
        apply_high_contrast(&mut theme, dark);
    }
    ensure_readable(&mut theme, dark);
    publish(Arc::new(theme), dark);
}

fn publish(theme: Arc<Theme>, dark: bool) {
    let mut current = CURRENT.write().unwrap_or_else(|e| e.into_inner());
    if current.as_ref().is_none_or(|old| !Arc::ptr_eq(old, &theme)) {
        GENERATION.fetch_add(1, Ordering::Relaxed);
    }
    *current = Some(theme.clone());
    DARK.store(dark, Ordering::Relaxed);
    SCOPED.with(|cell| {
        if let Some((scoped, scoped_dark)) = cell.borrow_mut().as_mut() {
            *scoped = theme;
            *scoped_dark = dark;
        }
    });
    crate::system::set_dark_theme(dark);
}

pub fn default_properties() -> DefaultProperties {
    let mut properties = masonry::theme::default_property_set();
    properties.insert::<Flex, _>(Gap::ZERO);
    properties.insert::<ScrollBar, _>(Collapsible(true));
    crate::ui::style::install(&mut properties, &current());
    properties
}

pub fn background() -> Color {
    current().bg_canvas
}
