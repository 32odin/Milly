//! Native theme adapter: the pure per-vault theme model, file format,
//! Obsidian import and validation live in `milly-theme`.
//!
//! This module binds the pure model to the generated light/dark token palettes
//! and applies a validated custom theme to the native UI tokens.

use std::path::{Path, PathBuf};

use masonry::peniko::Color;

use crate::ui::theme;
use crate::ui::tokens::{self, Theme, number};

pub use milly_theme::{Colors, ThemeBases, ThemeMode, VaultTheme, FILE};

fn hex(color: Color) -> String {
    let [r, g, b, _] = color.to_rgba8().to_u8_array();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn palette_colors(palette: &Theme) -> Colors {
    Colors {
        bg_canvas: Some(hex(palette.bg_canvas)),
        bg_surface: Some(hex(palette.bg_surface)),
        bg_surface_hover: Some(hex(palette.bg_surface_hover)),
        bg_surface_active: Some(hex(palette.bg_surface_active)),
        editor_bg: Some(hex(palette.editor_bg)),
        editor_text: Some(hex(palette.editor_text)),
        text_primary: Some(hex(palette.text_primary)),
        text_secondary: Some(hex(palette.text_secondary)),
        text_link: Some(hex(palette.text_link)),
        border_default: Some(hex(palette.border_default)),
        border_subtle: Some(hex(palette.border_subtle)),
        bg_accent: Some(hex(palette.bg_accent)),
        icon_primary: Some(hex(palette.icon_primary)),
        highlight_default: Some(hex(palette.list_callout_highlight)),
        highlight_red: Some(hex(palette.highlight_red)),
        highlight_orange: Some(hex(palette.highlight_orange)),
        highlight_yellow: Some(hex(palette.highlight_yellow)),
        highlight_blue: Some(hex(palette.highlight_blue)),
        highlight_green: Some(hex(palette.highlight_green)),
        highlight_purple: Some(hex(palette.highlight_purple)),
    }
}

fn bases() -> ThemeBases {
    ThemeBases {
        light: palette_colors(&tokens::LIGHT),
        dark: palette_colors(&tokens::DARK),
    }
}

/// Build a complete starter theme from a resolved palette (current light or
/// dark tokens, including accent recolouring). Every supported colour is
/// filled in so the file can be edited and validated without hidden
/// inheritance.
pub fn starter(dark: bool, palette: &Theme) -> VaultTheme {
    VaultTheme {
        mode: if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        colors: palette_colors(palette),
    }
}

pub fn load(scope: Option<&Path>, name: Option<&str>) -> (Option<VaultTheme>, Option<String>) {
    VaultTheme::load(scope, name, &bases())
}

/// Load the vault theme together with the selected CSS snippets.
pub fn load_with_snippets(
    scope: Option<&Path>,
    appearance: &crate::vault_profile::Appearance,
) -> (Option<VaultTheme>, Colors, Option<String>) {
    let (theme, theme_error) = load(scope, appearance.theme.as_deref());
    let (snippets, mut issues) = load_snippets(scope, &appearance.snippets);
    if let Some(error) = theme_error {
        issues.insert(0, error);
    }
    let error = issues.into_iter().reduce(|left, right| format!("{left}; {right}"));
    (theme, snippets, error)
}

pub fn installed_snippets(scope: Option<&Path>) -> Vec<String> {
    scope
        .map(milly_theme::installed_snippets)
        .unwrap_or_default()
}

pub fn load_snippets(scope: Option<&Path>, names: &[String]) -> (Colors, Vec<String>) {
    match scope {
        Some(scope) => milly_theme::load_snippets(scope, names),
        None if names.is_empty() => (Colors::default(), Vec::new()),
        None => (
            Colors::default(),
            vec!["CSS snippets are only available inside a vault".to_owned()],
        ),
    }
}

pub fn is_snippet_path(path: &Path) -> bool {
    milly_theme::is_snippet_path(path)
}

fn apply_colors(target: &mut Theme, colors: &Colors) {
    for (name, value) in colors.entries() {
        if let Some(color) = parse(value) {
            set_color(target, name, color);
        }
    }
    derive_colors(target);
}

/// Apply either a custom vault theme or the built-in setting, then layer
/// selected CSS snippet colors over the resolved palette. Returns the built-in
/// theme key so night variants keep following `ui.night`.
pub fn apply_theme<'a>(
    custom: Option<&VaultTheme>,
    setting_theme: &'a str,
    system_dark: bool,
    accent: &str,
    contrast: &str,
    snippets: &Colors,
) -> &'a str {
    if let Some(custom) = custom {
        let mut colors = custom.colors.clone();
        colors.merge(snippets);
        let primary = colors.bg_accent.as_deref().unwrap_or(accent);
        theme::apply_custom_with_contrast(custom.dark(), primary, contrast, |target| {
            apply_colors(target, &colors);
        });
        if custom.dark() { "dark" } else { "light" }
    } else {
        let primary = snippets.bg_accent.as_deref().unwrap_or(accent);
        let has_snippets = snippets
            .entries()
            .iter()
            .any(|(_, value)| value.is_some());
        theme::apply_setting_with_contrast_and(
            setting_theme,
            system_dark,
            primary,
            contrast,
            |target| {
                if has_snippets {
                    apply_colors(target, snippets);
                }
            },
        );
        setting_theme
    }
}

#[cfg(test)]
pub fn validate(theme: &VaultTheme) -> milly_theme::ThemeValidation {
    theme.validate(&bases())
}

pub fn save(theme: &VaultTheme, scope: &Path, name: &str) -> Result<PathBuf, String> {
    theme.save(scope, name, &bases())
}

/// Names of custom themes installed in this vault, sorted and deduplicated.
/// Both Milly `theme.toml` themes and read-only Obsidian `theme.css` themes
/// are listed; built-in names are excluded.
pub fn installed(scope: Option<&Path>) -> Vec<String> {
    let Some(scope) = scope else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let collect = |root: PathBuf, file: &str, names: &mut Vec<String>| {
        let Ok(entries) = std::fs::read_dir(root) else {
            return;
        };
        for entry in entries.flatten() {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if name != "." && name != ".." && !name.contains(['/', '\\']) && entry.path().join(file).is_file() {
                names.push(name);
            }
        }
    };
    collect(scope.join(crate::vault_profile::FOLDER).join(milly_theme::THEMES), FILE, &mut names);
    collect(scope.join(".obsidian").join("themes"), "theme.css", &mut names);
    names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
    names.dedup();
    names.retain(|name| !matches!(name.as_str(), "light" | "dark" | "night" | "paper" | "dusk" | "system"));
    names
}



fn mix(a: Color, b: Color, share: f32) -> Color {
    let [ar, ag, ab, aa] = a.components;
    let [br, bg, bb, ba] = b.components;
    Color::new([ar + (br - ar) * share, ag + (bg - ag) * share, ab + (bb - ab) * share, aa + (ba - aa) * share])
}

/// Fill component tokens derived from the semantic palette so panels, tabs,
/// dialogs and pills follow a custom theme instead of keeping built-in colors.
fn derive_colors(theme: &mut Theme) {
    let (canvas, surface, hover, active) = (theme.bg_canvas, theme.bg_surface, theme.bg_surface_hover, theme.bg_surface_active);
    let editor_bg = theme.editor_bg;
    let (text_primary, text_secondary) = (theme.text_primary, theme.text_secondary);
    let (border_default, border_subtle) = (theme.border_default, theme.border_subtle);
    let icon_primary = theme.icon_primary;
    let subtle = mix(surface, canvas, 0.5);
    let overlay = mix(surface, text_primary, 0.08);

    theme.bg_surface_raised = surface;
    theme.bg_surface_subtle = subtle;
    theme.bg_surface_overlay = overlay;
    theme.bg_sunken = surface;
    theme.sidebar_bg = surface;
    theme.tabs_bg = surface;
    theme.block_bg = surface;
    theme.panel_bg = surface;
    theme.graph_settings_bg = surface;
    theme.graph_status_bg = surface;
    let matte = |color: Color| color.multiply_alpha(number::MATTE_OPACITY as f32);
    theme.dialog_bg = canvas;
    theme.menu_bg = matte(canvas);
    theme.tab_bg_active = editor_bg;
    theme.tab_bg_hover = hover;
    theme.graph_backdrop = editor_bg;
    theme.graph_node_rim = canvas;
    theme.graph_label_halo = canvas;
    theme.capsule_bg = matte(surface);
    theme.dictation_bg = theme.capsule_bg;
    theme.editor_code_bg = subtle;
    theme.editor_table_header_bg = subtle;
    theme.editor_table_add_bg = surface;
    theme.search_result_bg = subtle;
    theme.search_result_bg_hover = hover;
    theme.plugin_tile_neutral = subtle;
    theme.workspace_row_bg_hover = hover;
    theme.sidebar_item_active_bg = mix(surface, text_primary, 0.12);
    theme.button_secondary_bg = overlay;
    theme.button_secondary_bg_hover = active;

    let muted = mix(text_secondary, canvas, 0.4);
    theme.text_tertiary = muted;
    theme.text_muted = mix(text_secondary, canvas, 0.55);
    theme.editor_line_number_color = muted;
    theme.editor_placeholder_color = muted;
    theme.editor_list_marker_color = mix(text_secondary, canvas, 0.3);
    theme.editor_list_guide_color = mix(border_default, surface, 0.5);
    theme.sidebar_text = text_secondary;
    theme.tab_text = text_secondary;
    theme.tab_text_active = text_primary;
    theme.search_key_hint_color = text_secondary;
    theme.button_secondary_text = text_secondary;

    theme.icon_secondary = icon_primary;
    theme.icon_tertiary = mix(icon_primary, surface, 0.35);
    theme.icon_muted = mix(icon_primary, surface, 0.45);
    theme.icon_button_icon = icon_primary;
    theme.icon_button_icon_hover = icon_primary;
    theme.sidebar_icon = mix(icon_primary, surface, 0.25);
    theme.sidebar_icon_hover = icon_primary;

    theme.border_solid = border_default;
    theme.border_emphasis = mix(border_default, canvas, 0.25);
    theme.sidebar_border = border_subtle;
    theme.sidebar_tree_guide = border_default;
    theme.dialog_border = border_subtle;
    theme.block_border = border_subtle;
    theme.search_result_border = border_subtle;
    theme.workspace_row_border = border_subtle;
    theme.capsule_divider = border_default;
    theme.menu_divider = mix(border_default, surface, 0.3);
    theme.editor_table_border = border_default;
    theme.editor_table_add_border = border_default;
    theme.editor_table_add_bg = surface;
}

fn set_color(theme: &mut Theme, name: &str, color: Color) {
    match name {
        "bg_canvas" => theme.bg_canvas = color,
        "bg_surface" => theme.bg_surface = color,
        "bg_surface_hover" => theme.bg_surface_hover = color,
        "bg_surface_active" => theme.bg_surface_active = color,
        "editor_bg" => theme.editor_bg = color,
        "editor_text" => theme.editor_text = color,
        "text_primary" => theme.text_primary = color,
        "text_secondary" => theme.text_secondary = color,
        "text_link" => theme.text_link = color,
        "border_default" => theme.border_default = color,
        "border_subtle" => theme.border_subtle = color,
        "bg_accent" => theme.bg_accent = color,
        "icon_primary" => theme.icon_primary = color,
        "highlight_default" => theme.list_callout_highlight = color,
        "highlight_red" => theme.highlight_red = color,
        "highlight_orange" => theme.highlight_orange = color,
        "highlight_yellow" => theme.highlight_yellow = color,
        "highlight_blue" => theme.highlight_blue = color,
        "highlight_green" => theme.highlight_green = color,
        "highlight_purple" => theme.highlight_purple = color,
        _ => {}
    }
}

fn parse(raw: Option<&str>) -> Option<Color> {
    let [r, g, b] = theme::parse_hex(raw?)?;
    Some(Color::from_rgba8(r, g, b, 255))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_starter_theme_covers_the_whole_palette_and_round_trips() {
        for dark in [false, true] {
            let palette = if dark { tokens::DARK } else { tokens::LIGHT };
            let theme = starter(dark, &palette);
            assert_eq!(theme.dark(), dark);
            assert!(theme.colors.entries().iter().all(|(_, value)| value.is_some()));
            let validation = validate(&theme);
            assert!(validation.passed(), "starter theme errors: {:?}", validation.errors);
            assert!(validation.warnings.is_empty(), "starter theme warnings: {:?}", validation.warnings);

            let directory = tempfile::tempdir().unwrap();
            let path = save(&theme, directory.path(), "work").unwrap();
            assert!(path.is_file());
            let (loaded, error) = load(Some(directory.path()), Some("work"));
            assert_eq!(error, None);
            assert_eq!(loaded, Some(theme));
        }
        let directory = tempfile::tempdir().unwrap();
        assert!(save(&starter(false, &tokens::LIGHT), directory.path(), "dark").is_err());
        assert!(save(&starter(false, &tokens::LIGHT), directory.path(), "../escape").is_err());
    }

    #[test]
    fn custom_themes_can_override_each_highlight_color() {
        let _lock = theme::test_lock();
        let before = theme::is_dark();
        let mut colors = Colors::default();
        colors.highlight_red = Some("#aa1122".into());
        colors.highlight_blue = Some("#123456".into());
        let theme = VaultTheme { mode: ThemeMode::Light, colors };
        apply_theme(Some(&theme), "", false, "#1471eb", "standard", &Colors::default());
        let resolved = theme::current();
        assert_eq!(resolved.highlight_red.to_rgba8().to_u8_array(), [0xaa, 0x11, 0x22, 0xff]);
        assert_eq!(resolved.highlight_blue.to_rgba8().to_u8_array(), [0x12, 0x34, 0x56, 0xff]);
        theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
    }

    #[test]
    fn custom_themes_recolor_derived_panels_and_controls() {
        let _lock = theme::test_lock();
        let before = theme::is_dark();
        let mut colors = Colors::default();
        colors.bg_canvas = Some("#282828".into());
        colors.bg_surface = Some("#1d2021".into());
        colors.bg_surface_hover = Some("#3c3836".into());
        colors.bg_surface_active = Some("#504945".into());
        colors.editor_bg = Some("#282828".into());
        colors.editor_text = Some("#ebdbb2".into());
        colors.text_primary = Some("#ebdbb2".into());
        colors.text_secondary = Some("#bdae93".into());
        colors.text_link = Some("#83a598".into());
        colors.border_default = Some("#504945".into());
        colors.border_subtle = Some("#3c3836".into());
        colors.bg_accent = Some("#af3a03".into());
        colors.icon_primary = Some("#d5c4a1".into());
        let theme = VaultTheme { mode: ThemeMode::Dark, colors };
        apply_theme(Some(&theme), "", false, "#1471eb", "standard", &Colors::default());
        let t = theme::current();
        for (name, actual, expected) in [
            ("sidebar_bg", t.sidebar_bg, [0x1d, 0x20, 0x21]),
            ("tabs_bg", t.tabs_bg, [0x1d, 0x20, 0x21]),
            ("block_bg", t.block_bg, [0x1d, 0x20, 0x21]),
            ("capsule_bg", t.capsule_bg, [0x1d, 0x20, 0x21]),
            ("dialog_bg", t.dialog_bg, [0x28, 0x28, 0x28]),
            ("graph_backdrop", t.graph_backdrop, [0x28, 0x28, 0x28]),
            ("sidebar_text", t.sidebar_text, [0xbd, 0xae, 0x93]),
            ("sidebar_border", t.sidebar_border, [0x3c, 0x38, 0x36]),
            ("bg_accent", t.bg_accent, [0xaf, 0x3a, 0x03]),
        ] {
            assert_eq!(&actual.to_rgba8().to_u8_array()[..3], &expected, "{name} kept the built-in palette");
        }
        let matte = crate::ui::tokens::number::MATTE_OPACITY as f32;
        for (name, color, expected) in [
            ("capsule_bg", t.capsule_bg, matte),
            ("dictation_bg", t.dictation_bg, matte),
            ("menu_bg", t.menu_bg, matte),
            ("dialog_bg", t.dialog_bg, 1.0),
        ] {
            assert!((color.components[3] - expected).abs() < 0.01, "{name} keeps its surface opacity in custom themes: {}", color.components[3]);
        }
        theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
    }

    #[test]
    fn installed_lists_custom_theme_folders_only() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        std::fs::create_dir_all(root.join(".milly/themes/gruvbox-dark")).unwrap();
        std::fs::write(root.join(".milly/themes/gruvbox-dark/theme.toml"), "mode = \"dark\"\n").unwrap();
        std::fs::create_dir_all(root.join(".milly/themes/empty")).unwrap();
        std::fs::create_dir_all(root.join(".obsidian/themes/Obsidian Default")).unwrap();
        std::fs::write(root.join(".obsidian/themes/Obsidian Default/theme.css"), ".theme-dark {}\n").unwrap();
        assert_eq!(
            installed(Some(root)),
            vec!["gruvbox-dark".to_owned(), "Obsidian Default".to_owned()]
        );
        assert!(installed(None).is_empty());
    }

    #[test]
    fn snippets_layer_over_builtin_and_custom_themes() {
        let _lock = theme::test_lock();
        let before = theme::is_dark();
        let mut colors = Colors::default();
        colors.bg_canvas = Some("#102030".into());
        colors.editor_bg = Some("#102030".into());
        colors.text_link = Some("#123456".into());
        let night = apply_theme(
            None,
            "light",
            false,
            "#1471eb",
            "standard",
            &colors,
        );
        assert_eq!(night, "light");
        assert_eq!(
            theme::current().bg_canvas.to_rgba8().to_u8_array()[..3],
            [0x10, 0x20, 0x30]
        );

        let custom = VaultTheme {
            mode: ThemeMode::Dark,
            colors: Colors {
                bg_canvas: Some("#000000".into()),
                text_link: Some("#ffffff".into()),
                ..Colors::default()
            },
        };
        let night = apply_theme(
            Some(&custom),
            "light",
            false,
            "#1471eb",
            "standard",
            &colors,
        );
        assert_eq!(night, "dark", "the custom dark mode wins over the setting");
        let resolved = theme::current();
        assert_eq!(resolved.bg_canvas.to_rgba8().to_u8_array()[..3], [0x10, 0x20, 0x30]);
        assert_eq!(resolved.editor_bg.to_rgba8().to_u8_array()[..3], [0x10, 0x20, 0x30]);
        assert_eq!(resolved.text_link.to_rgba8().to_u8_array()[..3], [0x12, 0x34, 0x56]);
        theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
    }

    #[test]
    fn high_contrast_profile_strengthens_custom_themes_too() {
        let _lock = theme::test_lock();
        let before = theme::is_dark();
        let mut colors = Colors::default();
        colors.text_primary = Some("#777777".into());
        colors.border_default = Some("#eeeeee".into());
        let theme = VaultTheme { mode: ThemeMode::Light, colors };
        apply_theme(Some(&theme), "", false, "#1471eb", "high", &Colors::default());
        let resolved = theme::current();
        assert_eq!(resolved.text_primary.to_rgba8().to_u8_array(), [0, 0, 0, 255]);
        assert_eq!(resolved.border_default.to_rgba8().to_u8_array()[3], 102);
        theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
    }
}
