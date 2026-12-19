//! Native theme adapter: the pure per-vault theme model, file format,
//! Obsidian import and validation live in `milly-theme`.
//!
//! This module binds the pure model to the generated light/dark token palettes
//! and applies a validated custom theme to the native UI tokens.

use std::path::{Path, PathBuf};

use masonry::peniko::Color;

use crate::ui::theme;
use crate::ui::tokens::{self, Theme};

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

#[cfg(test)]
pub fn validate(theme: &VaultTheme) -> milly_theme::ThemeValidation {
    theme.validate(&bases())
}

pub fn save(theme: &VaultTheme, scope: &Path, name: &str) -> Result<PathBuf, String> {
    theme.save(scope, name, &bases())
}

/// Apply this custom theme with the selected contrast profile.
pub fn apply_with_contrast(theme: &VaultTheme, accent: &str, contrast: &str) {
    theme::apply_custom_with_contrast(theme.dark(), accent, contrast, |target| {
        for (name, value) in theme.colors.entries() {
            if let Some(color) = parse(value) {
                set_color(target, name, color);
            }
        }
    });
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
        apply_with_contrast(&theme, "#1471eb", "standard");
        let resolved = theme::current();
        assert_eq!(resolved.highlight_red.to_rgba8().to_u8_array(), [0xaa, 0x11, 0x22, 0xff]);
        assert_eq!(resolved.highlight_blue.to_rgba8().to_u8_array(), [0x12, 0x34, 0x56, 0xff]);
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
        apply_with_contrast(&theme, "#1471eb", "high");
        let resolved = theme::current();
        assert_eq!(resolved.text_primary.to_rgba8().to_u8_array(), [0, 0, 0, 255]);
        assert_eq!(resolved.border_default.to_rgba8().to_u8_array()[3], 102);
        theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
    }
}
