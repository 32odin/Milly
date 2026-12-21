//! Pure per-vault custom theme format and validation.
//!
//! A vault selects a custom theme by name in `.milly/vault.toml` and stores
//! `.milly/themes/<name>/theme.toml`; missing TOML falls back to a read-only
//! Obsidian `.obsidian/themes/<name>/theme.css` import. This crate owns the
//! TOML model, color/Obsidian parsing, path rules, validation against a base
//! palette and atomic persistence. Applying the palette to native UI tokens
//! stays in `aquilum-native`.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod contrast;
pub mod density;

pub use contrast::{CONTRASTS, Contrast};
pub use density::{DENSITIES, Density};

pub const FOLDER: &str = ".milly";
pub const THEMES: &str = "themes";
pub const SNIPPETS: &str = "snippets";
pub const FILE: &str = "theme.toml";
pub const SNIPPET_EXTENSION: &str = "css";

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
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

/// Base built-in palettes used to resolve omitted custom-theme tokens and
/// contrast checks.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeBases {
    pub light: Colors,
    pub dark: Colors,
}

impl VaultTheme {
    /// Resolve `name` from `<scope>/.milly/themes/<name>/theme.toml`.
    /// Built-in theme names and `None` return no custom theme.
    pub fn load(
        scope: Option<&Path>,
        name: Option<&str>,
        bases: &ThemeBases,
    ) -> (Option<Self>, Option<String>) {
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
            return (
                None,
                Some(format!("theme name is not a single folder: {name}")),
            );
        }
        let path = Self::path(scope, name);
        match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(theme) => {
                    let theme: VaultTheme = theme;
                    let validation = theme.validate(bases);
                    let issue = (!validation.errors.is_empty())
                        .then(|| format!("{}: {}", path.display(), validation.errors.join("; ")));
                    (Some(theme), issue)
                }
                Err(error) => (None, Some(format!("{}: {error}", path.display()))),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => Self::load_obsidian(scope, name),
            Err(error) => (None, Some(format!("{}: {error}", path.display()))),
        }
    }

    /// Read-only Obsidian compatibility: `.obsidian/themes/<name>/theme.css`.
    fn load_obsidian(scope: &Path, name: &str) -> (Option<Self>, Option<String>) {
        let path = scope
            .join(".obsidian")
            .join("themes")
            .join(name)
            .join("theme.css");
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
            Err(error) => (None, Some(format!("{}: {error}", path.display()))),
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

    /// Check a custom theme before it is applied: invalid colours and low
    /// contrast pairs are errors; omitted tokens are warnings because they
    /// inherit the built-in palette.
    pub fn validate(&self, bases: &ThemeBases) -> ThemeValidation {
        let mut validation = ThemeValidation::default();
        let base = if self.dark() {
            &bases.dark
        } else {
            &bases.light
        };
        let mut resolved = base.clone();
        for (name, value) in self.colors.entries() {
            match value {
                None => validation.warnings.push(format!(
                    "colors.{name} is missing; inherits the built-in palette"
                )),
                Some(raw) => match parse_hex(raw) {
                    Some(_) => set_color(&mut resolved, name, Some(raw.to_owned())),
                    None => validation.errors.push(format!(
                        "colors.{name}: invalid color `{raw}` (expected #rrggbb)"
                    )),
                },
            }
        }
        let pairs = [
            (
                "text_primary on bg_canvas",
                resolved.text_primary.as_deref(),
                resolved.bg_canvas.as_deref(),
                4.5,
                self.colors.text_primary.is_some() && self.colors.bg_canvas.is_some(),
            ),
            (
                "editor_text on editor_bg",
                resolved.editor_text.as_deref(),
                resolved.editor_bg.as_deref(),
                4.5,
                self.colors.editor_text.is_some() && self.colors.editor_bg.is_some(),
            ),
            (
                "text_secondary on bg_canvas",
                resolved.text_secondary.as_deref(),
                resolved.bg_canvas.as_deref(),
                3.0,
                self.colors.text_secondary.is_some() && self.colors.bg_canvas.is_some(),
            ),
            (
                "text_link on bg_canvas",
                resolved.text_link.as_deref(),
                resolved.bg_canvas.as_deref(),
                3.0,
                self.colors.text_link.is_some() && self.colors.bg_canvas.is_some(),
            ),
        ];
        for (label, foreground, background, minimum, checked) in pairs {
            if !checked {
                continue;
            }
            let (Some(foreground), Some(background)) = (
                foreground.and_then(parse_hex),
                background.and_then(parse_hex),
            ) else {
                continue;
            };
            let ratio = contrast_rgb(foreground, background);
            if ratio + 0.005 < minimum {
                validation.errors.push(format!(
                    "contrast {label}: {ratio:.2} (minimum {minimum:.1})"
                ));
            }
        }
        validation
    }

    /// Write this theme to `<scope>/.milly/themes/<name>/theme.toml` atomically.
    pub fn save(&self, scope: &Path, name: &str, bases: &ThemeBases) -> Result<PathBuf, String> {
        if !safe_name(name) || is_builtin(name) {
            return Err(format!("theme name must be one custom folder: {name}"));
        }
        let validation = self.validate(bases);
        if !validation.errors.is_empty() {
            return Err(validation.errors.join("; "));
        }
        let path = Self::path(scope, name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        let text = toml::to_string_pretty(self).map_err(|error| error.to_string())?;
        let mut file = atomic_write_file::AtomicWriteFile::open(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        file.write_all(text.as_bytes())
            .map_err(|error| format!("{}: {error}", path.display()))?;
        file.commit()
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(path)
    }
}

fn over(base: &mut Option<String>, value: &Option<String>) {
    if let Some(value) = value {
        *base = Some(value.clone());
    }
}

impl Colors {
    /// Copy every colour present in `other` over `self`; missing values keep
    /// the existing colour.
    pub fn merge(&mut self, other: &Colors) {
        over(&mut self.bg_canvas, &other.bg_canvas);
        over(&mut self.bg_surface, &other.bg_surface);
        over(&mut self.bg_surface_hover, &other.bg_surface_hover);
        over(&mut self.bg_surface_active, &other.bg_surface_active);
        over(&mut self.editor_bg, &other.editor_bg);
        over(&mut self.editor_text, &other.editor_text);
        over(&mut self.text_primary, &other.text_primary);
        over(&mut self.text_secondary, &other.text_secondary);
        over(&mut self.text_link, &other.text_link);
        over(&mut self.border_default, &other.border_default);
        over(&mut self.border_subtle, &other.border_subtle);
        over(&mut self.bg_accent, &other.bg_accent);
        over(&mut self.icon_primary, &other.icon_primary);
        over(&mut self.highlight_default, &other.highlight_default);
        over(&mut self.highlight_red, &other.highlight_red);
        over(&mut self.highlight_orange, &other.highlight_orange);
        over(&mut self.highlight_yellow, &other.highlight_yellow);
        over(&mut self.highlight_blue, &other.highlight_blue);
        over(&mut self.highlight_green, &other.highlight_green);
        over(&mut self.highlight_purple, &other.highlight_purple);
    }

    pub fn entries(&self) -> [(&'static str, Option<&str>); 20] {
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

fn set_color(colors: &mut Colors, name: &str, value: Option<String>) {
    match name {
        "bg_canvas" => colors.bg_canvas = value,
        "bg_surface" => colors.bg_surface = value,
        "bg_surface_hover" => colors.bg_surface_hover = value,
        "bg_surface_active" => colors.bg_surface_active = value,
        "editor_bg" => colors.editor_bg = value,
        "editor_text" => colors.editor_text = value,
        "text_primary" => colors.text_primary = value,
        "text_secondary" => colors.text_secondary = value,
        "text_link" => colors.text_link = value,
        "border_default" => colors.border_default = value,
        "border_subtle" => colors.border_subtle = value,
        "bg_accent" => colors.bg_accent = value,
        "icon_primary" => colors.icon_primary = value,
        "highlight_default" => colors.highlight_default = value,
        "highlight_red" => colors.highlight_red = value,
        "highlight_orange" => colors.highlight_orange = value,
        "highlight_yellow" => colors.highlight_yellow = value,
        "highlight_blue" => colors.highlight_blue = value,
        "highlight_green" => colors.highlight_green = value,
        "highlight_purple" => colors.highlight_purple = value,
        _ => {}
    }
}

/// Parse a `#rrggbb` (or bare `rrggbb`) colour into RGB bytes.
pub fn parse_hex(raw: &str) -> Option<[u8; 3]> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// WCAG contrast ratio for RGBA components; translucent foreground is composited
/// over the background before luminance is measured.
pub fn contrast(foreground: [f32; 4], background: [f32; 4]) -> f64 {
    let alpha = foreground[3];
    let shown = [
        foreground[0] * alpha + background[0] * (1.0 - alpha),
        foreground[1] * alpha + background[1] * (1.0 - alpha),
        foreground[2] * alpha + background[2] * (1.0 - alpha),
        1.0,
    ];
    let luminance = |color: [f32; 4]| {
        let linear = |channel: f32| {
            let channel = f64::from(channel);
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color[0]) + 0.7152 * linear(color[1]) + 0.0722 * linear(color[2])
    };
    let (a, b) = (luminance(shown), luminance(background));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn contrast_rgb(foreground: [u8; 3], background: [u8; 3]) -> f64 {
    let rgba = |[r, g, b]: [u8; 3]| {
        [
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            1.0,
        ]
    };
    contrast(rgba(foreground), rgba(background))
}

fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "light" | "dark" | "night" | "paper" | "dusk" | "system"
    )
}

fn safe_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\'])
}

/// Whether `name` is a valid single CSS snippet file stem.
pub fn safe_snippet_name(name: &str) -> bool {
    safe_name(name)
}

/// Whether `path` is a CSS snippet file inside `.milly/snippets/` or
/// read-only `.obsidian/snippets/`.
pub fn is_snippet_path(path: &Path) -> bool {
    let Some(folder) = path.parent() else {
        return false;
    };
    let Some(scope) = folder.parent() else {
        return false;
    };
    folder.file_name().is_some_and(|name| name == SNIPPETS)
        && scope
            .file_name()
            .is_some_and(|name| name == FOLDER || name == ".obsidian")
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case(SNIPPET_EXTENSION))
}

/// Installed snippet names from `.milly/snippets/*.css` and read-only
/// `.obsidian/snippets/*.css`, sorted case-insensitively and deduplicated.
pub fn installed_snippets(scope: &Path) -> Vec<String> {
    let mut names = Vec::new();
    for root in [
        scope.join(FOLDER).join(SNIPPETS),
        scope.join(".obsidian").join(SNIPPETS),
    ] {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() || !is_snippet_path(&path) {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if safe_snippet_name(stem) {
                names.push(stem.to_owned());
            }
        }
    }
    names.sort_by(|a, b| {
        a.to_lowercase()
            .cmp(&b.to_lowercase())
            .then_with(|| a.cmp(b))
    });
    names.dedup();
    names
}

/// Load one snippet and map only the supported colour variables. Selectors,
/// arbitrary CSS properties, `var(...)`, `@import` and `url(...)` stay ignored.
pub fn load_snippet(scope: &Path, name: &str) -> Result<Colors, String> {
    if !safe_snippet_name(name) {
        return Err(format!("snippet name is not a single file: {name}"));
    }
    let file = format!("{name}.{SNIPPET_EXTENSION}");
    let native = scope.join(FOLDER).join(SNIPPETS).join(&file);
    let obsidian = scope.join(".obsidian").join(SNIPPETS).join(&file);
    let path = if native.is_file() {
        native
    } else if obsidian.is_file() {
        obsidian
    } else {
        return Err(format!("snippet not found: {name}"));
    };
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(obsidian_colors(&text))
}

/// Merge the selected snippets in order; the last snippet wins. Missing or
/// unsafe names are reported without blocking the rest.
pub fn load_snippets(scope: &Path, names: &[String]) -> (Colors, Vec<String>) {
    let mut merged = Colors::default();
    let mut issues = Vec::new();
    for name in names {
        match load_snippet(scope, name) {
            Ok(colors) => merged.merge(&colors),
            Err(error) => issues.push(error),
        }
    }
    (merged, issues)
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
    VaultTheme {
        mode,
        colors: obsidian_colors(css),
    }
}

fn obsidian_colors(css: &str) -> Colors {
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
    colors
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

    fn base_colors(dark: bool) -> Colors {
        let (canvas, surface, text, secondary, link) = if dark {
            ("#1e1e1e", "#252526", "#d4d4d4", "#b0b0b0", "#4daafc")
        } else {
            ("#ffffff", "#f5f5f5", "#111111", "#333333", "#0055aa")
        };
        Colors {
            bg_canvas: Some(canvas.into()),
            bg_surface: Some(surface.into()),
            bg_surface_hover: Some(surface.into()),
            bg_surface_active: Some(surface.into()),
            editor_bg: Some(canvas.into()),
            editor_text: Some(text.into()),
            text_primary: Some(text.into()),
            text_secondary: Some(secondary.into()),
            text_link: Some(link.into()),
            border_default: Some(surface.into()),
            border_subtle: Some(surface.into()),
            bg_accent: Some(link.into()),
            icon_primary: Some(text.into()),
            highlight_default: Some("#ffcc00".into()),
            highlight_red: Some("#cc3333".into()),
            highlight_orange: Some("#dd8833".into()),
            highlight_yellow: Some("#ddaa22".into()),
            highlight_blue: Some("#3377cc".into()),
            highlight_green: Some("#33aa55".into()),
            highlight_purple: Some("#8844cc".into()),
        }
    }

    fn bases() -> ThemeBases {
        ThemeBases {
            light: base_colors(false),
            dark: base_colors(true),
        }
    }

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

        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("work"), &bases());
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
        assert!(!VaultTheme::is_path(Path::new(
            "/vault/themes/work/theme.toml"
        )));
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

        let (theme, error) =
            VaultTheme::load(Some(directory.path()), Some("Obsidian Default"), &bases());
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
        assert!(
            VaultTheme::load(Some(Path::new("/vault")), Some("dark"), &bases())
                .0
                .is_none()
        );
        assert!(VaultTheme::load(None, None, &bases()).0.is_none());
    }

    #[test]
    fn a_complete_theme_round_trips_and_save_rejects_builtin_or_unsafe_names() {
        let theme = VaultTheme {
            mode: ThemeMode::Light,
            colors: base_colors(false),
        };
        let validation = theme.validate(&bases());
        assert!(
            validation.passed(),
            "starter theme errors: {:?}",
            validation.errors
        );
        assert!(
            validation.warnings.is_empty(),
            "starter theme warnings: {:?}",
            validation.warnings
        );
        let directory = tempfile::tempdir().unwrap();
        let path = theme.save(directory.path(), "work", &bases()).unwrap();
        assert!(path.is_file());
        let (loaded, error) = VaultTheme::load(Some(directory.path()), Some("work"), &bases());
        assert_eq!(error, None);
        assert_eq!(loaded, Some(theme));
        assert!(
            VaultTheme {
                mode: ThemeMode::Light,
                colors: base_colors(false)
            }
            .save(directory.path(), "dark", &bases())
            .is_err()
        );
        assert!(
            VaultTheme {
                mode: ThemeMode::Light,
                colors: base_colors(false)
            }
            .save(directory.path(), "../escape", &bases())
            .is_err()
        );
    }

    #[test]
    fn validation_reports_missing_tokens_invalid_colors_and_low_contrast() {
        let partial = VaultTheme {
            mode: ThemeMode::Light,
            colors: Colors {
                bg_canvas: Some("#102030".into()),
                ..Colors::default()
            },
        };
        let validation = partial.validate(&bases());
        assert!(validation.passed());
        assert!(
            validation
                .warnings
                .iter()
                .any(|warning| warning.contains("colors.editor_bg"))
        );

        let bad = VaultTheme {
            mode: ThemeMode::Light,
            colors: Colors {
                bg_canvas: Some("#000000".into()),
                text_primary: Some("#020202".into()),
                text_secondary: Some("not-a-color".into()),
                ..Colors::default()
            },
        };
        let validation = bad.validate(&bases());
        assert!(!validation.passed());
        assert!(
            validation
                .errors
                .iter()
                .any(|error| error.contains("contrast text_primary on bg_canvas"))
        );
        assert!(
            validation
                .errors
                .iter()
                .any(|error| error.contains("colors.text_secondary: invalid color"))
        );

        let directory = tempfile::tempdir().unwrap();
        let path = VaultTheme::path(directory.path(), "broken");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            "mode = \"light\"\n\n[colors]\ntext_secondary = \"bad\"\n",
        )
        .unwrap();
        let (loaded, error) = VaultTheme::load(Some(directory.path()), Some("broken"), &bases());
        assert!(
            loaded.is_some(),
            "a theme with diagnostics is still readable"
        );
        assert!(error.unwrap().contains("invalid color"));
    }

    #[test]
    fn a_missing_or_unsafe_name_falls_back_with_an_error() {
        let directory = tempfile::tempdir().unwrap();
        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("missing"), &bases());
        assert!(theme.is_none());
        assert!(error.unwrap().contains("theme not found"));

        let (theme, error) = VaultTheme::load(Some(directory.path()), Some("../outside"), &bases());
        assert!(theme.is_none());
        assert!(error.unwrap().contains("single folder"));
    }

    #[test]
    fn css_snippets_map_only_colour_variables_and_merge_in_order() {
        let directory = tempfile::tempdir().unwrap();
        let native = directory.path().join(".milly/snippets");
        let obsidian = directory.path().join(".obsidian/snippets");
        std::fs::create_dir_all(&native).unwrap();
        std::fs::create_dir_all(&obsidian).unwrap();
        std::fs::write(
            native.join("accent.css"),
            "/* snippet */\n@import url('https://example.test/x.css');\nbody { color: red; }\n--background-primary: #102030;\n--text-accent: #123456;\n--unknown: #ffffff;\n--background-secondary: var(--accent);\n--text-normal: rgb(1, 2, 3);\n",
        )
        .unwrap();
        std::fs::write(
            obsidian.join("accent.css"),
            "--background-primary: #ffffff;\n",
        )
        .unwrap();
        std::fs::write(
            obsidian.join("second.css"),
            "--background-primary: #223344;\n--text-accent: #abcdef;\n",
        )
        .unwrap();

        let colors = load_snippet(directory.path(), "accent").unwrap();
        assert_eq!(colors.bg_canvas.as_deref(), Some("#102030"));
        assert_eq!(colors.editor_bg.as_deref(), Some("#102030"));
        assert_eq!(colors.text_link.as_deref(), Some("#123456"));
        assert_eq!(colors.text_primary.as_deref(), Some("#010203"));
        assert_eq!(colors.bg_surface, None, "var(...) is ignored");
        assert_eq!(colors.highlight_red, None, "unknown variables are ignored");

        let (merged, issues) = load_snippets(
            directory.path(),
            &["accent".into(), "second".into(), "../escape".into()],
        );
        assert_eq!(merged.bg_canvas.as_deref(), Some("#223344"));
        assert_eq!(merged.editor_bg.as_deref(), Some("#223344"));
        assert_eq!(merged.text_link.as_deref(), Some("#abcdef"));
        assert_eq!(issues.len(), 1);
        assert!(issues[0].contains("single file"), "{issues:?}");

        assert_eq!(installed_snippets(directory.path()), ["accent", "second"]);
        assert!(is_snippet_path(
            &directory.path().join(".milly/snippets/accent.css")
        ));
        assert!(is_snippet_path(
            &directory.path().join(".obsidian/snippets/accent.css")
        ));
        assert!(!is_snippet_path(
            &directory.path().join(".milly/snippets/accent.txt")
        ));
        assert!(!is_snippet_path(
            &directory.path().join(".milly/themes/accent.css")
        ));
        assert!(safe_snippet_name("my-accent"));
        assert!(!safe_snippet_name("../accent"));

        let error = load_snippet(directory.path(), "missing").unwrap_err();
        assert!(error.contains("snippet not found"), "{error}");
    }
}
