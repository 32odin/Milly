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
use crate::ui::tokens::{self, Theme};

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
    #[serde(default)]
    pub highlight_default: Option<String>,
    #[serde(default)]
    pub highlight_red: Option<String>,
    #[serde(default)]
    pub highlight_orange: Option<String>,
    #[serde(default)]
    pub highlight_yellow: Option<String>,
    #[serde(default)]
    pub highlight_blue: Option<String>,
    #[serde(default)]
    pub highlight_green: Option<String>,
    #[serde(default)]
    pub highlight_purple: Option<String>,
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
                Ok(theme) => {
                    let theme: VaultTheme = theme;
                    let validation = theme.validate();
                    let issue = (!validation.errors.is_empty())
                        .then(|| format!("{}: {}", path.display(), validation.errors.join("; ")));
                    (Some(theme), issue)
                }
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

    /// Build a complete starter theme from a resolved palette (current light or
    /// dark tokens, including accent recolouring). Every supported colour is
    /// filled in so the file can be edited and validated without hidden
    /// inheritance.
    pub fn starter(dark: bool, palette: &Theme) -> Self {
        let colors = Colors {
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
        };
        VaultTheme {
            mode: if dark { ThemeMode::Dark } else { ThemeMode::Light },
            colors,
        }
    }

    /// Check a custom theme before it is applied: invalid colours and low
    /// contrast pairs are errors; omitted tokens are warnings because they
    /// inherit the built-in palette.
    pub fn validate(&self) -> ThemeValidation {
        let mut validation = ThemeValidation::default();
        let mut resolved = if self.dark() { tokens::DARK } else { tokens::LIGHT };
        for (name, value) in self.colors.entries() {
            match value {
                None => validation
                    .warnings
                    .push(format!("colors.{name} is missing; inherits the built-in palette")),
                Some(raw) => match parse_hex(raw) {
                    Some([r, g, b]) => set_color(&mut resolved, name, Color::from_rgba8(r, g, b, 255)),
                    None => validation
                        .errors
                        .push(format!("colors.{name}: invalid color `{raw}` (expected #rrggbb)")),
                },
            }
        }
        let pairs = [
            ("text_primary on bg_canvas", resolved.text_primary, resolved.bg_canvas, 4.5, self.colors.text_primary.is_some() && self.colors.bg_canvas.is_some()),
            ("editor_text on editor_bg", resolved.editor_text, resolved.editor_bg, 4.5, self.colors.editor_text.is_some() && self.colors.editor_bg.is_some()),
            ("text_secondary on bg_canvas", resolved.text_secondary, resolved.bg_canvas, 3.0, self.colors.text_secondary.is_some() && self.colors.bg_canvas.is_some()),
            ("text_link on bg_canvas", resolved.text_link, resolved.bg_canvas, 3.0, self.colors.text_link.is_some() && self.colors.bg_canvas.is_some()),
        ];
        for (label, foreground, background, minimum, checked) in pairs {
            if !checked {
                continue;
            }
            let ratio = theme::contrast(foreground, background);
            if ratio + 0.005 < minimum {
                validation
                    .errors
                    .push(format!("contrast {label}: {ratio:.2} (minimum {minimum:.1})"));
            }
        }
        validation
    }

    /// Write this theme to `<scope>/.milly/themes/<name>/theme.toml` atomically.
    pub fn save(&self, scope: &Path, name: &str) -> Result<PathBuf, String> {
        if !safe_name(name) || is_builtin(name) {
            return Err(format!("theme name must be one custom folder: {name}"));
        }
        let validation = self.validate();
        if !validation.errors.is_empty() {
            return Err(validation.errors.join("; "));
        }
        let path = Self::path(scope, name);
        crate::vault_toml::save(&path, self)?;
        Ok(path)
    }

    /// Apply this custom theme; `accent` is the profile/app accent.
    pub fn apply(&self, accent: &str) {
        self.apply_with_contrast(accent, "standard");
    }

    /// Apply this custom theme with the selected contrast profile.
    pub fn apply_with_contrast(&self, accent: &str, contrast: &str) {
        theme::apply_custom_with_contrast(self.dark(), accent, contrast, |theme| {
            for (name, value) in self.colors.entries() {
                if let Some(color) = parse(value) {
                    set_color(theme, name, color);
                }
            }
        });
    }
}

impl Colors {
    fn entries(&self) -> [(&'static str, Option<&str>); 20] {
        [
            ("bg_canvas", self.bg_canvas.as_deref()),
            ("bg_surface", self.bg_surface.as_deref()),
            ("bg_surface_hover", self.bg_surface_hover.as_deref()),
            ("bg_surface_active", self.bg_surface_active.as_deref()),
            ("editor_bg", self.editor_bg.as_deref()),
            ("editor_text", self.editor_text.as_deref()),
            ("text_primary", self.text_primary.as_deref()),
            ("text_secondary", self.text_secondary.as_deref()),
            ("text_link", self.text_link.as_deref()),
            ("border_default", self.border_default.as_deref()),
            ("border_subtle", self.border_subtle.as_deref()),
            ("bg_accent", self.bg_accent.as_deref()),
            ("icon_primary", self.icon_primary.as_deref()),
            ("highlight_default", self.highlight_default.as_deref()),
            ("highlight_red", self.highlight_red.as_deref()),
            ("highlight_orange", self.highlight_orange.as_deref()),
            ("highlight_yellow", self.highlight_yellow.as_deref()),
            ("highlight_blue", self.highlight_blue.as_deref()),
            ("highlight_green", self.highlight_green.as_deref()),
            ("highlight_purple", self.highlight_purple.as_deref()),
        ]
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThemeValidation {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl ThemeValidation {
    pub fn passed(&self) -> bool {
        self.errors.is_empty()
    }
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

fn hex(color: Color) -> String {
    let [r, g, b, _] = color.to_rgba8().to_u8_array();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn parse_hex(raw: &str) -> Option<[u8; 3]> {
    theme::parse_hex(raw)
}

fn parse(raw: Option<&str>) -> Option<Color> {
    let [r, g, b] = theme::parse_hex(raw?)?;
    Some(Color::from_rgba8(r, g, b, 255))
}

fn is_builtin(name: &str) -> bool {
    matches!(name, "light" | "dark" | "night" | "paper" | "dusk" | "system")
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
    fn a_starter_theme_covers_the_whole_palette_and_round_trips() {
        for dark in [false, true] {
            let palette = if dark { tokens::DARK } else { tokens::LIGHT };
            let theme = VaultTheme::starter(dark, &palette);
            assert_eq!(theme.dark(), dark);
            assert!(theme.colors.entries().iter().all(|(_, value)| value.is_some()));
            let validation = theme.validate();
            assert!(validation.passed(), "starter theme errors: {:?}", validation.errors);
            assert!(validation.warnings.is_empty(), "starter theme warnings: {:?}", validation.warnings);

            let directory = tempfile::tempdir().unwrap();
            let path = theme.save(directory.path(), "work").unwrap();
            assert!(path.is_file());
            let (loaded, error) = VaultTheme::load(Some(directory.path()), Some("work"));
            assert_eq!(error, None);
            assert_eq!(loaded, Some(theme));
        }
        let directory = tempfile::tempdir().unwrap();
        assert!(VaultTheme::starter(false, &tokens::LIGHT).save(directory.path(), "dark").is_err());
        assert!(VaultTheme::starter(false, &tokens::LIGHT).save(directory.path(), "../escape").is_err());
    }

    #[test]
    fn custom_themes_can_override_each_highlight_color() {
        let _lock = theme::test_lock();
        let before = theme::is_dark();
        let mut colors = Colors::default();
        colors.highlight_red = Some("#aa1122".into());
        colors.highlight_blue = Some("#123456".into());
        let theme = VaultTheme { mode: ThemeMode::Light, colors };
        theme.apply("#1471eb");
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
        theme.apply_with_contrast("#1471eb", "high");
        let resolved = theme::current();
        assert_eq!(resolved.text_primary.to_rgba8().to_u8_array(), [0, 0, 0, 255]);
        assert_eq!(resolved.border_default.to_rgba8().to_u8_array()[3], 102);
        theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
    }

    #[test]
    fn validation_reports_missing_tokens_invalid_colors_and_low_contrast() {
        let partial = VaultTheme {
            mode: ThemeMode::Light,
            colors: Colors { bg_canvas: Some("#102030".into()), ..Colors::default() },
        };
        let validation = partial.validate();
        assert!(validation.passed());
        assert!(validation.warnings.iter().any(|warning| warning.contains("colors.editor_bg")));

        let bad = VaultTheme {
            mode: ThemeMode::Light,
            colors: Colors {
                bg_canvas: Some("#000000".into()),
                text_primary: Some("#020202".into()),
                text_secondary: Some("not-a-color".into()),
                ..Colors::default()
            },
        };
        let validation = bad.validate();
        assert!(!validation.passed());
        assert!(validation.errors.iter().any(|error| error.contains("contrast text_primary on bg_canvas")));
        assert!(validation.errors.iter().any(|error| error.contains("colors.text_secondary: invalid color")));

        let directory = tempfile::tempdir().unwrap();
        let path = VaultTheme::path(directory.path(), "broken");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "mode = \"light\"\n\n[colors]\ntext_secondary = \"bad\"\n").unwrap();
        let (loaded, error) = VaultTheme::load(Some(directory.path()), Some("broken"));
        assert!(loaded.is_some(), "a theme with diagnostics is still readable");
        assert!(error.unwrap().contains("invalid color"));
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
