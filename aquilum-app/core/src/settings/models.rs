use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Bm25fParams {
    pub k1: f32,
    pub k3: f32,
    pub b_title: f32,
    pub b_body: f32,
    pub title_weight: f32,
}

impl Default for Bm25fParams {
    fn default() -> Self {
        Self {
            k1: 1.2,
            k3: 8.0,
            b_title: 0.3,
            b_body: 0.75,
            title_weight: 2.5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AnalysisSettings {
    pub enable_bm25f: bool,
    pub enable_adamic_adar: bool,
    pub enable_wikixiv: bool,
    pub bm25f_params: Bm25fParams,
}

impl Default for AnalysisSettings {
    fn default() -> Self {
        Self {
            enable_bm25f: true,
            enable_adamic_adar: true,
            enable_wikixiv: false,
            bm25f_params: Bm25fParams::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchIndexSettings {
    pub candidate_pool_size: usize,
    pub max_query_terms: usize,
}

impl Default for SearchIndexSettings {
    fn default() -> Self {
        Self {
            candidate_pool_size: 256,
            max_query_terms: 64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FontSettings {
    pub font_family: String,
    pub font_weight: u32,
    pub font_size_base: u32,
}

impl Default for FontSettings {
    fn default() -> Self {
        UiSettings::default().font
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EditorSettings {
    pub line_height: f32,
    pub max_width_ch: u32,
    pub smart_dashes: bool,
    pub list_callouts: bool,
    pub colored_tags: bool,
    pub selection_matches: bool,
    pub auto_link_title: bool,
    pub paste_formatting: bool,
    pub link_suggest: bool,
    pub link_suggest_min_chars: u32,
    /// Show line numbers in the editor gutter.
    pub line_numbers: bool,
    /// Show the inline note title above the body.
    pub inline_title: bool,
    /// Show the word and character counter in the bottom-right corner.
    pub show_counter: bool,
    /// Show an estimated reading time next to the word counter.
    pub show_reading_time: bool,
    /// How YAML frontmatter is shown in live preview: `visible`, `hidden` or `source`.
    pub yaml_properties: String,
    /// Keep empty lines between paragraphs as vertical spacing.
    pub double_line_break: bool,
    /// Auto-close and wrap brackets and quotes.
    pub auto_pairs: bool,
    /// Enable system spellchecking for the editor.
    pub spellcheck: bool,
    /// User words excluded from spellchecking (case-insensitive).
    #[serde(default)]
    pub spellcheck_exceptions: Vec<String>,
    /// Show vertical indent guides for nested lists.
    pub indent_guides: bool,
    /// Show row numbers and column letters around tables.
    pub table_coordinates: bool,
    /// Default editor mode for a new note tab: `live`, `source` or `reading`.
    pub mode: String,
    /// Mermaid renderer engine: `classic` (default) or `next` preview.
    pub mermaid_engine: String,
    /// Mermaid connector style: `smooth` (default) or `straight`.
    pub mermaid_connectors: String,
    /// Draw theme shadows on Mermaid cards, containers and nodes that support them.
    pub mermaid_shadows: bool,
    /// Mermaid connector width preset: `thin`, `normal` (default) or `bold`.
    pub mermaid_line_width: String,
    /// Mermaid element spacing preset: `compact`, `normal` (default) or `spacious`.
    pub mermaid_density: String,
    /// Use theme colour gradients for Mermaid connectors and fills.
    pub mermaid_gradients: bool,
    /// Mermaid corner roundness: `square`, `normal` (default) or `soft`.
    pub mermaid_corners: String,
    #[serde(flatten)]
    pub font: FontSettings,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            line_height: 1.65,
            max_width_ch: 65,
            smart_dashes: true,
            list_callouts: true,
            colored_tags: true,
            selection_matches: false,
            auto_link_title: true,
            paste_formatting: true,
            link_suggest: true,
            link_suggest_min_chars: 2,
            line_numbers: false,
            inline_title: true,
            show_counter: true,
            show_reading_time: false,
            yaml_properties: "visible".to_string(),
            double_line_break: true,
            auto_pairs: true,
            spellcheck: true,
            spellcheck_exceptions: Vec::new(),
            indent_guides: true,
            table_coordinates: true,
            mode: "live".to_string(),
            mermaid_engine: "classic".to_string(),
            mermaid_connectors: "smooth".to_string(),
            mermaid_shadows: true,
            mermaid_line_width: "normal".to_string(),
            mermaid_density: "normal".to_string(),
            mermaid_gradients: true,
            mermaid_corners: "normal".to_string(),
            font: FontSettings {
                font_family: "iA Writer Mono".to_string(),
                font_weight: 400,
                font_size_base: 16,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReaderSettings {
    pub line_height: f32,
    pub max_width_ch: u32,
    pub margin_px: u32,
    pub justify: bool,
    pub hyphenate: bool,
    pub flow: String,
    #[serde(flatten)]
    pub font: FontSettings,
}

impl Default for ReaderSettings {
    fn default() -> Self {
        Self {
            line_height: 1.6,
            max_width_ch: 65,
            margin_px: 48,
            justify: true,
            hyphenate: true,
            flow: "paginated".to_string(),
            font: FontSettings {
                font_family: "iA Writer Quattro".to_string(),
                font_weight: 400,
                font_size_base: 18,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReadingSettings {
    pub line_height: f32,
    pub max_width_ch: u32,
    pub show_progress: bool,
    #[serde(flatten)]
    pub font: FontSettings,
}

impl Default for ReadingSettings {
    fn default() -> Self {
        Self {
            line_height: 1.9,
            max_width_ch: 65,
            show_progress: true,
            font: FontSettings {
                font_family: "iA Writer Quattro".to_string(),
                font_weight: 400,
                font_size_base: 18,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UiSettings {
    pub theme: String,
    pub night: String,
    pub language: String,
    pub primary_color: String,
    pub animations: bool,
    /// Motion character while animations are on: `swift`, `balanced` (default) or `gentle`.
    pub motion: String,
    /// Named density profile: `comfortable` (default) or `compact`.
    pub density: String,
    /// Contrast profile: `standard` (default) or `high`.
    pub contrast: String,
    /// Right-sidebar tabs visible in the panel, in any order; keys match
    /// `links::Mode::key`. Empty or unknown keys fall back to all tabs.
    #[serde(default = "default_panel_tabs")]
    pub panel_tabs: Vec<String>,
    /// Schema revision for one-time panel-tab migrations.
    #[serde(default = "default_panel_tabs_rev")]
    pub panel_tabs_rev: u8,
    /// User shortcut overrides: binding key (`scope/label`) -> chord storage.
    #[serde(default)]
    pub shortcuts: BTreeMap<String, String>,
    #[serde(flatten)]
    pub font: FontSettings,
}

fn default_panel_tabs() -> Vec<String> {
    [
        "properties",
        "outline",
        "footnotes",
        "backlinks",
        "outgoing",
        "analysis",
        "history",
        "bookmarks",
        "tags",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn default_panel_tabs_rev() -> u8 {
    3
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            night: "red".to_string(),
            language: String::new(),
            primary_color: "#1471eb".to_string(),
            animations: true,
            motion: "balanced".to_string(),
            density: "comfortable".to_string(),
            contrast: "standard".to_string(),
            panel_tabs: default_panel_tabs(),
            panel_tabs_rev: default_panel_tabs_rev(),
            shortcuts: BTreeMap::new(),
            font: FontSettings {
                font_family: "Inter".to_string(),
                font_weight: 400,
                font_size_base: 14,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TrashSettings {
    pub retention_days: u32,
}

impl Default for TrashSettings {
    fn default() -> Self {
        Self {
            retention_days: 30,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HistorySettings {
    pub retention_days: u32,
}

impl Default for HistorySettings {
    fn default() -> Self {
        Self { retention_days: 90 }
    }
}

/// Built-in minisign public key for the Milly plugin catalog: the base64 of
/// the minisign public key file. It verifies catalog packages (`source =
/// "server"`) when `PluginsSettings::trust_key` is empty, so a fresh install
/// accepts signed catalog packages without manual setup. GitHub releases are
/// a separate trust domain and only use an explicitly configured key.
pub const PRODUCTION_TRUST_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXkgN0IzNUU1OEJGQzRFQ0FERQpSV1RleWs3OGkrVTFlMDlFOTBUSFJDWDlsaitBT0Z5MXhUeDh3ZXBZLzQ5c09reXQxSHhJTmJHTAo=";

/// Official signed plugin catalog published by the `milly-extras` repository.
/// A fresh install uses it when `PluginsSettings::catalog_url` is empty.
pub const PRODUCTION_CATALOG_URL: &str =
    "https://32odin.github.io/milly-extras/catalog.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PluginsSettings {
    pub catalog_url: String,
    pub trust_key: String,
    pub require_signature: bool,
    /// Local developer folder: either one Lua pack (`manifest.toml` inside) or
    /// a folder of packs. Loaded as `PluginSource::Dev`; empty disables it.
    pub dev_folder: String,
}

impl PluginsSettings {
    /// The key used to verify catalog packages: the operator-supplied key, or
    /// the built-in production key when the field is empty.
    pub fn effective_trust_key(&self) -> &str {
        let key = self.trust_key.trim();
        if key.is_empty() {
            PRODUCTION_TRUST_KEY
        } else {
            key
        }
    }

    /// The catalog endpoint: the operator-supplied URL, or the official
    /// `milly-extras` catalog when the field is empty.
    pub fn effective_catalog_url(&self) -> &str {
        let url = self.catalog_url.trim();
        if url.is_empty() {
            PRODUCTION_CATALOG_URL
        } else {
            url
        }
    }
}

impl Default for PluginsSettings {
    fn default() -> Self {
        Self {
            catalog_url: String::new(),
            trust_key: String::new(),
            require_signature: true,
            dev_folder: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct McpSettings {
    pub enabled: bool,
    pub port: u16,
    pub token: String,
    pub allow_write: bool,
    /// Ask the app user before an agent creates, edits, moves or deletes notes.
    pub confirm_writes: bool,
    pub apps: bool,
}

impl Default for McpSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 8787,
            token: String::new(),
            allow_write: true,
            confirm_writes: true,
            apps: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub analysis: AnalysisSettings,
    pub plugins: PluginsSettings,
    pub mcp: McpSettings,
    pub trash: TrashSettings,
    pub history: HistorySettings,
    pub search: SearchIndexSettings,
    pub editor: EditorSettings,
    pub reading: ReadingSettings,
    pub reader: ReaderSettings,
    pub ui: UiSettings,
    pub templates: TemplateSettings,
    pub files: FilesSettings,
    pub updates: UpdateSettings,
    pub dictation: super::dictation::DictationSettings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TemplateSettings {
    pub folder: String,
}

impl Default for TemplateSettings {
    fn default() -> Self {
        Self { folder: "Templates".to_string() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilesSettings {
    pub folder: String,
    pub notes: String,
}

impl Default for FilesSettings {
    fn default() -> Self {
        Self { folder: "Files".to_string(), notes: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateSettings {
    pub auto: bool,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self { auto: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncSettings {
    pub enabled: bool,
    pub trash: bool,
    pub history: bool,
}

impl Default for SyncSettings {
    fn default() -> Self {
        Self { enabled: false, trash: true, history: true }
    }
}

#[cfg(test)]
mod tests {
    use super::{EditorSettings, PRODUCTION_CATALOG_URL, PluginsSettings};

    #[test]
    fn editor_defaults_to_the_comfortable_leading() {
        assert_eq!(EditorSettings::default().line_height, 1.65);
    }

    #[test]
    fn mermaid_engine_defaults_to_classic_for_older_configs() {
        assert_eq!(EditorSettings::default().mermaid_engine, "classic");
        let legacy: EditorSettings = serde_json::from_str("{}").expect("legacy editor settings");
        assert_eq!(legacy.mermaid_engine, "classic");
        assert_eq!(legacy.mermaid_connectors, "smooth");
        assert!(legacy.mermaid_shadows);
        assert_eq!(legacy.mermaid_line_width, "normal");
        assert_eq!(legacy.mermaid_density, "normal");
        assert!(legacy.mermaid_gradients);
        assert_eq!(legacy.mermaid_corners, "normal");
    }

    #[test]
    fn empty_catalog_url_falls_back_to_the_official_catalog() {
        let mut plugins = PluginsSettings::default();
        assert_eq!(plugins.effective_catalog_url(), PRODUCTION_CATALOG_URL);
        plugins.catalog_url = "   ".into();
        assert_eq!(plugins.effective_catalog_url(), PRODUCTION_CATALOG_URL);
    }

    #[test]
    fn a_configured_catalog_url_overrides_the_official_catalog() {
        let plugins = PluginsSettings {
            catalog_url: " https://plugins.example/catalog.json ".into(),
            ..PluginsSettings::default()
        };
        assert_eq!(plugins.effective_catalog_url(), "https://plugins.example/catalog.json");
    }
}
