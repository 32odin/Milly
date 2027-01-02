use std::path::PathBuf;
use std::time::Instant;

use aquilum_core::mcp::{McpJournalEntry, McpStatus};
use milly_plugin_system::plugin_journal::PluginJournalEntry;
use aquilum_core::settings::models::{AppConfig, SyncSettings};
use aquilum_core::sync::{Cloud, Large, Size, SyncStatus};
use crate::ui::icons::Icon;
use crate::ui::icons::logos::Logo;
use crate::ui::widgets::PluginTone;

pub const FONT_SIZES: std::ops::RangeInclusive<u32> = 12..=32;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Index(usize),
    Number(f64),
    Text(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PluginTab {
    #[default]
    Available,
    Advanced,
}

/// Which plugin list the unified Plugins section shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PluginScope {
    Builtin,
    #[default]
    ThirdParty,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogState {
    pub status: CatalogStatus,
    pub error: Option<String>,
    pub entries: Vec<CatalogRow>,
    pub themes: Vec<CatalogThemeRow>,
    pub presets: Vec<CatalogPresetRow>,
    pub cache_count: usize,
    pub cache_bytes: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogThemeRow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub mode: String,
    pub preview: Option<PathBuf>,
    pub installed: bool,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogPresetRow {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum CatalogStatus {
    #[default]
    Idle,
    Loading,
    Ready,
    UpToDate,
    Installing(String),
    Installed(String),
    RollingBack(String),
    RolledBack { id: String, version: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogRow {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub installed: Option<String>,
    pub cached: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GithubState {
    pub status: GithubStatus,
    pub error: Option<String>,
    /// `Some(plugin id)` when checking an update for an installed plugin.
    pub target: Option<String>,
    pub release: Option<crate::plugin_github::ReleaseView>,
    pub selected: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum GithubStatus {
    #[default]
    Idle,
    Checking,
    Ready,
    Installing,
    Installed,
    UpToDate,
}

#[derive(Clone, Copy)]
pub enum Setter {
    Config(fn(&mut AppConfig, &Value)),
    VaultSync(fn(&mut SyncSettings, &Value)),
    Plugin(usize),
    PluginEnabled(usize),
    PluginSafeMode,
    PluginSearch,
    PluginTab,
    GithubRepo,
    GithubToken,
    Scale,
    Theme,
    Snippet(usize),
    PanelTab(&'static str),
    HomePage,
    Autostart,
    Microphone,
    Playback,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticState {
    pub status: aquilum_core::semantic::Status,
    pub model_path: PathBuf,
    pub busy: bool,
    pub mismatch: bool,
}

#[derive(Clone)]
pub struct CloudState {
    pub cloud: Cloud,
    pub status: SyncStatus,
    pub due: Option<std::time::Instant>,
    pub last: Option<u64>,
    pub backup: bool,
}

pub struct Context {
    pub workspace: Option<PathBuf>,
    pub scale: f64,
    pub home_page: String,
    /// Accent forced by the vault profile (`appearance.accent`), if any.
    pub vault_accent: Option<String>,
    /// Custom theme names installed in the open vault.
    pub vault_themes: Vec<String>,
    /// Theme selected by the vault profile (`appearance.theme`), if any.
    pub vault_theme: Option<String>,
    /// Installed CSS snippets in the open vault.
    pub vault_snippets: Vec<String>,
    /// CSS snippets selected in `appearance.snippets`.
    pub vault_snippet_selection: Vec<String>,
    /// Binding key currently waiting for a new chord in Settings -> Shortcuts.
    pub shortcut_capture: Option<String>,
    /// Modifiers currently held while capturing a shortcut, e.g. `Ctrl + Alt`.
    pub shortcut_pending: Option<String>,
    /// Named CLI profile of this process, used in MCP stdio snippets.
    pub profile: Option<String>,
    pub mcp: Option<McpStatus>,
    /// Recent local MCP actions, newest first.
    pub mcp_journal: Vec<McpJournalEntry>,
    /// Whether the open vault runs third-party packs in safe mode.
    pub vault_safe_mode: bool,
    /// Recent plugin launches and permission decisions, newest first.
    pub plugin_journal: Vec<PluginJournalEntry>,
    pub copied: Option<usize>,
    pub trash_page: usize,
    pub autostart: Option<bool>,
    pub update: Option<crate::updater::Status>,
    pub semantic: Option<SemanticState>,
    pub clouds: Vec<CloudState>,
    pub vault_sync: Option<SyncSettings>,
    pub sync_large: Vec<Large>,
    pub sync_size: Size,
    pub dictation: Option<super::DictationState>,
    pub catalog: CatalogState,
    pub github: GithubState,
    pub github_repo: String,
    pub plugin_settings: Vec<milly_kernel::PluginSetting>,
    /// All discovered plugins (built-in and vault, enabled and disabled).
    pub installed_plugins: Vec<crate::plugins::PluginInfo>,
    /// Non-empty when the settings detail pane shows one plugin's page.
    pub plugin_page: Option<String>,
    /// True when the plugin page was pushed inside its plugin list section
    /// instead of being selected from the sidebar plugin group.
    pub plugin_inline: bool,
    /// Built-in or third-party list shown inside the unified Plugins section.
    pub plugin_scope: PluginScope,
    /// Active tab inside the Plugins section.
    pub plugin_tab: PluginTab,
    /// Live query for the available plugins and plugin settings search.
    pub plugin_query: String,
    /// Secret names present in the app-level store (never their values).
    pub secret_names: Vec<String>,
    /// Warning when no secure secret backend is available.
    pub secrets_warning: Option<String>,
}

impl Context {
    #[cfg(test)]
    pub fn new(scale: f64) -> Self {
        Context { workspace: None, scale, home_page: String::new(), vault_accent: None, vault_themes: Vec::new(), vault_theme: None, vault_snippets: Vec::new(), vault_snippet_selection: Vec::new(), shortcut_capture: None, shortcut_pending: None, profile: None, mcp: None, mcp_journal: Vec::new(), vault_safe_mode: false, plugin_journal: Vec::new(), copied: None, trash_page: 0, autostart: None, update: None, semantic: None, clouds: Cloud::ALL.iter().map(|&cloud| CloudState { cloud, status: SyncStatus::Off(None), due: None, last: None, backup: false }).collect(), vault_sync: None, sync_large: Vec::new(), sync_size: Size::default(), dictation: None, catalog: CatalogState::default(), github: GithubState::default(), github_repo: String::new(), plugin_settings: Vec::new(), installed_plugins: Vec::new(), plugin_page: None, plugin_inline: false, plugin_scope: PluginScope::default(), plugin_tab: PluginTab::Available, plugin_query: String::new(), secret_names: Vec::new(), secrets_warning: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    OpenTrash,
    OpenVaultFolder,
    Wipe(Wipe),
    SyncConnect(Cloud, bool),
    SyncDisconnect(Cloud),
    SyncAllowDeletions(Cloud),
    SyncMakeMain(Cloud),
    Menu(Vec<Button>),
    Reveal(String),
    SyncSend(Vec<String>),
    Trash(String),
    Restore(String),
    TrashPage(usize),
    CreateTemplates,
    SemanticChooseModel,
    SemanticRebuild,
    SemanticRemoveIndex,
    NewToken,
    McpJournalClear,
    McpRollback(u64),
    Copy(usize, String),
    OpenUrl(String),
    AppSettings(String),
    CheckUpdates,
    InstallUpdate,
    WhatsNew,
    OpenExtensions,
    CatalogRefresh,
    CatalogInstall(String),
    CatalogRollback(String, String),
    CatalogClearCache,
    ThemeInstall(String),
    PresetInstall(String),
    PluginReload,
    GithubCheck,
    GithubCheckUpdate(String),
    GithubSelectAsset(usize),
    GithubInstall,
    GithubInstallConfirm,
    GithubCancel,
    GithubTokenSave,
    GithubTokenClear,
    PluginOpen(String),
    PluginGrant(usize),
    PluginJournalClear,
    PluginBack,
    PluginSecretSave(usize),
    PluginSecretClear(usize),
    DictationDownload,
    DictationCancel,
    DictationRemove,
    ShortcutCapture(String),
    ResetShortcut(String),
    ResetShortcuts,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wipe {
    History,
    Trash,
}

impl Wipe {
    pub fn key(self, name: &str) -> String {
        let section = if self == Wipe::History { "history" } else { "trash" };
        format!("settings.{section}.{name}")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConfirmKind {
    Wipe(Wipe),
    Rollback { id: String, version: String },
    ClearCache,
    GithubUpdateConfirm { id: String },
    McpConfirmation(crate::ui::dialog::McpReview),
    PluginPermissions { index: usize, enable: bool },
    CatalogInstallConfirm { id: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub label: String,
    pub action: Action,
    pub enabled: bool,
    pub icon: Option<ButtonIcon>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ButtonIcon {
    Folder,
    Trash,
    Upload,
    Copy,
    Copied,
    More,
    Undo,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Indicator {
    Syncing,
    Failed,
}

impl Button {
    pub(super) fn new(label: String, action: Action) -> Self {
        Button { label, action, enabled: true, icon: None }
    }

    pub(super) fn icon(mut self, icon: ButtonIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub(super) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tone {
    Muted,
    Secondary,
    Danger,
    Success,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub stepper: bool,
    pub commit: bool,
    pub blank: bool,
}

impl Number {
    pub(super) fn new(value: f64, min: f64, max: f64, step: f64) -> Self {
        Number { value, min, max, step, stepper: false, commit: true, blank: false }
    }

    pub(super) fn font_size(value: u32) -> Self {
        Number { blank: true, ..Number::new(f64::from(value), f64::from(*FONT_SIZES.start()), f64::from(*FONT_SIZES.end()), 1.0) }
    }

    pub fn parse(&self, text: &str) -> Option<f64> {
        let text = text.trim();
        if text.is_empty() {
            return self.blank.then_some(0.0);
        }
        text.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(self.min, self.max))
    }

    pub fn step_from(&self, value: f64, direction: f64) -> f64 {
        round2(value + direction * self.step).clamp(self.min, self.max)
    }
}

pub fn format_number(value: f64) -> String {
    let text = format!("{:.2}", round2(value));
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub(super) fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Switch(bool),
    Locked(bool),
    Segmented { options: Vec<String>, selected: usize },
    Dropdown { options: Vec<String>, selected: usize },
    Number(Number),
    Text { value: String, commit: bool },
    Secret { saved: bool, available: bool },
    Color(String),
    Shortcut { keys: String, binding: String, capturing: bool },
    Buttons(Vec<Button>),
    Indicated(Vec<Button>, Indicator),
    Status { text: String, tone: Tone },
    Note,
}

#[derive(Clone, Copy)]
pub struct RowIcon {
    pub icon: Icon,
    pub tone: PluginTone,
    pub large: bool,
}

impl RowIcon {
    pub fn new(icon: Icon, tone: PluginTone) -> Self {
        Self { icon, tone, large: false }
    }

    pub fn large(self) -> Self {
        Self { large: true, ..self }
    }
}

pub struct Row {
    pub label: String,
    pub description: Option<String>,
    pub error: Option<String>,
    pub control: Control,
    pub setter: Option<Setter>,
    pub code: Option<String>,
    pub countdown: Option<(Instant, fn(u64) -> String)>,
    pub icon: Option<RowIcon>,
    pub logo: Option<&'static Logo>,
    pub preview: Option<PathBuf>,
    pub tag: Option<(String, Tone)>,
    /// Optional buttons rendered next to the main control (for example a
    /// switch plus a link into the plugin detail page).
    pub extra: Vec<Button>,
}

pub struct Block {
    pub title: String,
    pub rows: Vec<Row>,
}

#[derive(Clone)]
pub struct Tabs {
    pub options: Vec<String>,
    pub selected: usize,
    pub setter: Setter,
}
