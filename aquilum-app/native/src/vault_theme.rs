//! Per-vault custom themes (ADR-0022).
//!
//! A vault selects a custom theme by name in `.milly/vault.toml`:
//!
//! ```toml
//! [appearance]
//! theme = "work"
//! accent = "#e05a2b"
//! ```
//!
//! and stores `.milly/themes/work/theme.toml`:
//!
//! ```toml
//! mode = "dark"   # light | dark
//!
//! [colors]
//! bg_canvas = "#1e1e1e"
//! editor_bg = "#1e1e1e"
//! text_primary = "#d4d4d4"
//! ```
//!
//! Unknown/missing files fall back to the built-in light/dark theme.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use masonry::peniko::Color;
use serde::{Deserialize, Serialize};

use crate::ui::theme;

pub const FOLDER: &str = ".milly";
pub const THEMES: &str = "themes";
pub const FILE: &str = "theme.toml";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Light
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct VaultTheme {
    #[serde(default)]
    pub mode: ThemeMode,
    #[serde(default)]
    pub colors: Colors,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Colors {
    #[serde(default)]
    pub bg_canvas: Option<String>,
    #[serde(default)]
    pub bg_surface: Option<String>,
    #[serde(default)]
    pub bg_surface_hover: Option<String>,
    #[serde(default)]
    pub bg_surface_active: Option<String>,
    #[serde(default)]
    pub editor_bg: Option<String>,
    #[serde(default)]
    pub editor_text: Option<String>,
    #[serde(default)]
    pub text_primary: Option<String>,
    #[serde(default)]
    pub text_secondary: Option<String>,
    #[serde(default)]
    pub text_link: Option<String>,
    #[serde(default)]
    pub border_default: Option<String>,
    #[serde(default)]
    pub border_subtle: Option<String>,
    #[serde(default)]
    pub bg_accent: Option<String>,
    #[serde(default)]
    pub icon_primary: Option<String>,
}

impl VaultTheme {
    /// Resolve `name` from `<scope>/.milly/themes/<name>/theme.toml`.
    /// Built-in theme names and `None` return no custom theme.
    pub fn load(scope: Option<&Path>, name: Option<&str>) -> (Option<Self>, Option<String>) {
        let Some(name) = name else {
            return (None, None);
        };
        if is_builtin(name) {
            return (None, None);
        }
        let Some(scope) = scope else {
            return (None, None);
        };
        if !safe_name(name) {
            return (None, Some(format!("theme name is not a single folder: {name}")));
        }
        let path = Self::path(scope, name);
        match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(theme) => (Some(theme), None),
                Err(error) => (
                    None,
                    Some(format!("{}: {error}", path.display())),
                ),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {
                Self::load_obsidian(scope, name)
            }
            Err(error) => (
                None,
                Some(format!("{}: {error}", path.display())),
            ),
        }
    }

    /// Read-only Obsidian compatibility: `.obsidian/themes/<name>/theme.css`.
    fn load_obsidian(scope: &Path, name: &str) -> (Option<Self>, Option<String>) {
        let path = scope.join(".obsidian").join("themes").join(name).join("theme.css");
        match fs::read_to_string(&path) {
            Ok(text) => (Some(from_obsidian(&text)), None),
            Err(error) if error.kind() == ErrorKind::NotFound => (
                None,
                Some(format!(
                    "theme not found: {} (also no {})",
                    Self::path(scope, name).display(),
                    path.display()
                )),
            ),
            Err(error) => (
                None,
                Some(format!("{}: {error}", path.display())),
            ),
        }
    }

    pub fn path(scope: &Path, name: &str) -> PathBuf {
        scope.join(FOLDER).join(THEMES).join(name).join(FILE)
    }

    /// `.../.milly/themes/<name>/theme.toml`.
    pub fn is_path(path: &Path) -> bool {
        if !path.file_name().is_some_and(|name| name == FILE) {
            return false;
        }
        let Some(themes) = path.parent().and_then(Path::parent) else {
            return false;
        };
        themes.file_name().is_some_and(|name| name == THEMES)
            && themes
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == FOLDER)
    }

    pub fn dark(&self) -> bool {
        self.mode == ThemeMode::Dark
    }

    /// Apply this custom theme; `accent` is the profile/app accent.
    pub fn apply(&self, accent: &str) {
        theme::apply_custom(self.dark(), accent, |theme| {
            if let Some(color) = parse(self.colors.bg_canvas.as_deref()) {
                theme.bg_canvas = color;
            }
            if let Some(color) = parse(self.colors.bg_surface.as_deref()) {
                theme.bg_surface = color;
            }
            if let Some(color) = parse(self.colors.bg_surface_hover.as_deref()) {
                theme.bg_surface_hover = color;
            }
            if let Some(color) = parse(self.colors.bg_surface_active.as_deref()) {
                theme.bg_surface_active = color;
            }
            if let Some(color) = parse(self.colors.editor_bg.as_deref()) {
                theme.editor_bg = color;
            }
            if let Some(color) = parse(self.colors.editor_text.as_deref()) {
                theme.editor_text = color;
            }
            if let Some(color) = parse(self.colors.text_primary.as_deref()) {
                theme.text_primary = color;
            }
            if let Some(color) = parse(self.colors.text_secondary.as_deref()) {
                theme.text_secondary = color;
            }
            if let Some(color) = parse(self.colors.text_link.as_deref()) {
                theme.text_link = color;
            }
            if let Some(color) = parse(self.colors.border_default.as_deref()) {
                theme.border_default = color;
            }
            if let Some(color) = parse(self.colors.border_subtle.as_deref()) {
                theme.border_subtle = color;
            }
            if let Some(color) = parse(self.colors.bg_accent.as_deref()) {
                theme.bg_accent = color;
            }
            if let Some(color) = parse(self.colors.icon_primary.as_deref()) {
                theme.icon_primary = color;
            }
        });
    }
}

fn parse(raw: Option<&str>) -> Option<Color> {
    let [r, g, b] = theme::parse_hex(raw?)?;
    Some(Color::from_rgba8(r, g, b, 255))
}

fn is_builtin(name: &str) -> bool {
    matches!(name, "light" | "dark" | "night" | "system")
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\'])
}

/// Read the common Obsidian CSS variables. This is intentionally a small,
/// one-way mapping: unsupported variables are ignored, not guessed.
fn from_obsidian(css: &str) -> VaultTheme {
    let lower = css.to_ascii_lowercase();
    let mode = if lower.contains(".theme-light") && !lower.contains(".theme-dark") {
        ThemeMode::Light
    } else if lower.contains(".theme-dark") {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let mut colors = Colors::default();
    for line in css.lines() {
        let line = line.trim();
        if !line.starts_with("--") {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value
            .trim()
            .trim_end_matches(';')
            .trim_end_matches('}')
            .trim();
        if value.starts_with("var(") {
            continue;
        }
        let Some(color) = css_color(value) else {
            continue;
        };
        match key.trim() {
            "--background-primary" => {
                colors.bg_canvas = Some(color.clone());
                colors.editor_bg = Some(color);
            }
            "--background-primary-alt" => colors.editor_bg = Some(color),
            "--background-secondary" => colors.bg_surface = Some(color),
            "--background-secondary-alt" => colors.bg_surface_hover = Some(color),
            "--background-modifier-hover" => colors.bg_surface_hover = Some(color),
            "--background-modifier-active-hover" => colors.bg_surface_active = Some(color),
            "--background-modifier-border" | "--background-modifier-border-hover" => {
                colors.border_default = Some(color)
            }
            "--background-modifier-border-focus" => colors.border_subtle = Some(color),
            "--text-normal" => {
                colors.text_primary = Some(color.clone());
                colors.editor_text = Some(color);
            }
            "--text-muted" | "--text-faint" => colors.text_secondary = Some(color),
            "--text-accent" => colors.text_link = Some(color),
            "--interactive-accent" => colors.bg_accent = Some(color),
            "--icon-color" => colors.icon_primary = Some(color),
            _ => {}
        }
    }
    VaultTheme { mode, colors }
}

fn css_color(value: &str) -> Option<String> {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        let hex = hex.trim();
        if hex.len() == 3 {
            let mut expanded = String::with_capacity(6);
            for ch in hex.chars() {
                expanded.push(ch);
                expanded.push(ch);
            }
            return Some(format!("#{expanded}"));
        }
        if hex.len() >= 6 && hex[..6].chars().all(|ch| ch.is_ascii_hexdigit()) {
            return Some(format!("#{}", &hex[..6]));
        }
        return None;
    }
    if value.starts_with("rgb(") || value.starts_with("rgba(") {
        let inside = value.split_once('(')?.1.trim_end_matches(')');
        let mut parts = inside.split(',').map(str::trim);
        let r = parts.next()?.parse::<u8>().ok()?;
        let g = parts.next()?.parse::<u8>().ok()?;
        let b = parts.next()?.parse::<u8>().ok()?;
        return Some(format!("#{r:02x}{g:02x}{b:02x}"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_custom_theme_loads_mode_and_colors() {
        let directory = tempfile::tempdir().unwrap();
        let path = VaultTheme::path(directory.path(), "work");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            "mode = \"dark\"\n\n[colors]\nbg_canvas = \"#1e1e1e\"\ntext_primary = \"#d4d4d4\"\n",
        )
        .unwrap();

        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("work"));
        let theme = theme.expect("theme");
        assert_eq!(error, None);
        assert!(theme.dark());
        assert_eq!(theme.colors.bg_canvas.as_deref(), Some("#1e1e1e"));
    }

    #[test]
    fn only_theme_files_are_recognised() {
        assert!(VaultTheme::is_path(Path::new(
            "/vault/.milly/themes/work/theme.toml"
        )));
        assert!(!VaultTheme::is_path(Path::new("/vault/.milly/vault.toml")));
        assert!(!VaultTheme::is_path(Path::new("/vault/themes/work/theme.toml")));
    }

    #[test]
    fn an_obsidian_theme_css_is_imported_read_only() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory
            .path()
            .join(".obsidian/themes/Obsidian Default/theme.css");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            ".theme-dark {\n  --background-primary: #1e1e1e;\n  --background-secondary: rgb(37, 37, 38);\n  --text-normal: #d4d4d4;\n  --text-accent: #4daafc;\n  --interactive-accent: var(--blue);\n}\n",
        )
        .unwrap();

        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("Obsidian Default"));
        let theme = theme.expect("theme");
        assert_eq!(error, None);
        assert!(theme.dark());
        assert_eq!(theme.colors.bg_canvas.as_deref(), Some("#1e1e1e"));
        assert_eq!(theme.colors.bg_surface.as_deref(), Some("#252526"));
        assert_eq!(theme.colors.text_primary.as_deref(), Some("#d4d4d4"));
        assert_eq!(theme.colors.text_link.as_deref(), Some("#4daafc"));
    }

    #[test]
    fn built_in_names_are_not_treated_as_custom_themes() {
        assert!(VaultTheme::load(Some(Path::new("/vault")), Some("dark")).0.is_none());
        assert!(VaultTheme::load(None, None).0.is_none());
    }

    #[test]
    fn a_missing_or_unsafe_name_falls_back_with_an_error() {
        let directory = tempfile::tempdir().unwrap();
        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("missing"));
        assert!(theme.is_none());
        assert!(error.unwrap().contains("theme not found"));

        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("../outside"));
        assert!(theme.is_none());
        assert!(error.unwrap().contains("single folder"));
    }
}
