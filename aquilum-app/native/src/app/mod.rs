mod actions;
mod back;
mod caches;
mod caption;

pub(crate) use caches::Moment;
mod commands;
mod book;
mod capture;
mod confirm;
mod core_events;
mod dictation;
mod embeds;
mod feed_page;
mod file_menu;
mod files;
mod focus;
mod find;
mod editor_requests;
mod fsrs;
mod git_panel;
mod extensions;
mod graph_page;
mod held;
mod history;
mod home;
mod inbox;
mod init;
pub(crate) mod jobs;
mod lifecycle;
mod media;
mod note_page;
mod notice;
mod open_file;
mod palette;
mod panel;
mod plugin_tabs;
mod plugins;
mod preview;
#[cfg(feature = "memory-probe")]
mod probe;
mod quick;
mod reader;
mod replace;
mod root_ui;
mod search;
mod settings;
mod scope;
mod tabs;
mod templates;
mod widths;
mod update;
mod vim;
mod whats_new;
mod windows;
mod workspaces;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, VecDeque};
use crate::ui::editor::TextEditor;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

use aquilum_core::CoreEvent;
use aquilum_core::mcp::bridge::{Disposition, Navigation};
use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, NewWidget, Widget, WidgetId};
use masonry::kurbo::{Point, Size};
use crate::ui::editor::TextAction;

use crate::i18n::{self, t};
use crate::ui::dialog::{DialogAnswer, DialogIds, InfoIds};
use crate::ui::file_tree::{FileTree, TreeAction};
use crate::ui::menu::{Menu, MenuChoice};
use crate::ui::theme::{self, UiFont};
use crate::ui::settings::SettingsDialog;
use crate::ui::handle::Handle;
use crate::ui::titlebar::TitlebarAction;
use crate::ui::widgets::{Pressed, Slot};
use crate::ui::{self, Chrome, ROOT_TAG};
use crate::file_ops;
use crate::interface::{Interface, SCALE_STEP};
use crate::links::Listing;
use crate::ui::backlinks::{Body, GitBody, HistoryBody, VersionView};
use crate::ui::titlebar::WindowButton;
use crate::note::Note;
use crate::session::Session;
use crate::tabs::Tabs;
use crate::workspace::Workspace;
use uuid::Uuid;

pub(in crate::app) enum Popup {
    FileMenu { layer: WidgetId, targets: Vec<PathBuf>, clicked: PathBuf, tab: Option<Uuid>, commands: Vec<file_menu::FileCommand> },
    Settings { dialog: SettingsDialog, menu: Option<settings::OpenMenu> },
    Menu { layer: WidgetId, commands: Vec<MenuCommand> },
    SortMenu { layer: WidgetId, button: WidgetId },
    TabsMenu { layer: WidgetId, button: WidgetId },
    WindowsMenu { layer: WidgetId, button: WidgetId, ids: Vec<String> },
    Viewer { layer: WidgetId },
    PluginView { layer: WidgetId },
    HighlightPicker { layer: WidgetId, editor: WidgetId },
    Caption(caption::CaptionState),
    Search(search::SearchState),
    Files(files::FilesState),
    Palette(palette::PaletteState),
    Replace(replace::ReplaceState),
    Templates(templates::TemplatesState),
    Workspaces(workspaces::WorkspacesState),
    OpenVault(workspaces::OpenVaultChoice),
    Confirm(DialogIds, confirm::Confirmed),
    Info(InfoIds, confirm::Confirmed),
    WhatsNew(crate::ui::whats_new::WhatsNewIds),
    Extensions(crate::ui::settings::ExtensionsIds),
}

pub(in crate::app) enum CatalogEvent {
    Loaded(Result<crate::plugin_catalog::CatalogFetch, String>),
    Confirm {
        id: String,
        manifest: milly_api::Manifest,
        bytes: Vec<u8>,
    },
    Installed {
        id: String,
        result: Result<(), String>,
    },
    RolledBack {
        id: String,
        version: String,
        result: Result<(), String>,
    },
    ThemeInstalled {
        id: String,
        result: Result<crate::vault_theme::VaultTheme, String>,
    },
    ThemePreview {
        id: String,
        result: Result<PathBuf, String>,
    },
    PresetInstalled {
        id: String,
        result: Result<crate::vault_profile::VaultProfile, String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum SemanticTask {
    InstallModel,
    RebuildIndex,
    RemoveIndex,
}

pub(in crate::app) enum GithubEvent {
    Checked {
        target: Option<String>,
        result: Result<crate::plugin_github::ReleaseView, String>,
    },
    Installed {
        id: String,
        version: String,
        result: Result<(), String>,
    },
}

pub(in crate::app) enum GitEvent {
    Finished {
        action: &'static str,
        result: Result<String, String>,
    },
}

#[derive(Clone, Copy, PartialEq)]
pub(in crate::app) enum MenuCommand {
    DictationSource(&'static str),
    Version(usize, history::VersionCommand),
    Table(crate::ui::editor::TableCommand),
    Note(note_page::menu::NoteCommand),
    Plugin(usize),
    TagNote(usize),
    Tab(Uuid, file_menu::FileCommand),
    Cover(crate::ui::book::CoverAction),
    Book(book::BookCommand),
    Slash { editor: WidgetId, slash: usize, index: usize },
    Format { editor: WidgetId, command: editor_requests::FormatCommand },
    PropertyKey(&'static str),
    TransferVault(usize),
    TransferFolder(usize),
}

#[derive(Default)]
pub struct Outcome {
    pub title: bool,
    pub rescale: bool,
    pub window: Option<WindowCommand>,
    /// Folders to open in separate windows (one window = one vault).
    pub new_window: Vec<PathBuf>,
}

impl Outcome {
    pub(crate) fn merge(&mut self, next: Outcome) {
        self.title |= next.title;
        self.rescale |= next.rescale;
        if self.window.is_none() {
            self.window = next.window;
        }
        self.new_window.extend(next.new_window);
    }
}

/// First non-empty body line of a note, excluding YAML frontmatter. Headings
/// are optional so link previews can keep them while feeds show the body text.
pub(super) fn first_body_line(text: &str, skip_headings: bool) -> Option<&str> {
    let body = aquilum_core::search::analyzer::frontmatter_body(text);
    body.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && (!skip_headings || !line.starts_with('#')))
}

/// Request from a regular window to open or refocus the separate Settings
/// desktop window on a particular section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingsWindowRequest {
    pub section: crate::ui::settings::schema::Section,
    pub listing: bool,
    pub search: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WindowCommand {
    Drag,
    ToggleMaximize,
    Minimize,
    Close,
    /// Focus another window by its session id (`main`, `window-2`, ...).
    Focus(String),
}

const HOLD: std::time::Duration = std::time::Duration::from_millis(500);

/// Queued plugin events and the causal chain of the action currently applied.
#[derive(Default)]
struct PluginEventState {
    queue: VecDeque<milly_api::Event>,
    draining: bool,
    /// Event whose handler actions are being applied; follow-up events inherit
    /// its origin/cause.
    active_parent: Option<milly_api::Event>,
    /// Parent of actions queued by an event emitted before the root existed.
    deferred_parent: Option<milly_api::Event>,
    /// Parent of the next `NoteSaved` caused by a plugin edit.
    pending_save_parent: Option<milly_api::Event>,
    /// Parent of the next `NoteOpened`/`ActiveDocumentChanged` when an event
    /// handler opened a document asynchronously.
    pending_open_parent: Option<milly_api::Event>,
}

pub struct App {
    workspace: Workspace,
    /// Stable per-window session key: `main` for the first window, `window-N`
    /// for windows opened later. Stored with tabs/views so windows never collide.
    window_id: String,
    /// Named CLI profile (`--profile`) this process uses, shown in the title,
    /// window menu and MCP snippets; `None` is the default profile.
    profile: Option<String>,
    /// Shared list of open windows, used by the window switcher. Set by the host
    /// after construction; tests without a host leave it empty.
    window_directory: Option<Arc<crate::window_directory::WindowDirectory>>,
    /// Identifies this window's appearance in the shared theme globals; focus
    /// switches re-apply it when another window last painted with its own theme.
    appearance_owner: u64,
    /// This window's resolved theme and dark flag, set whenever it applies its
    /// appearance; the host scopes theme reads with it while handling the window.
    appearance: std::cell::RefCell<crate::ui::theme::ScopedTheme>,
    tree: FileTree,
    chrome: Option<Chrome>,
    interface: Interface,
    /// This OS window contains only the Settings UI (own resizable desktop window).
    settings_only: bool,
    /// Regular desktop windows delegate Settings to a separate OS window; tests
    /// and compact builds can keep the in-window dialog path.
    delegate_settings: bool,
    /// Pending request for the host to open/refocus the Settings window.
    settings_request: Option<SettingsWindowRequest>,
    /// Initial request consumed once the standalone Settings window is ready.
    settings_initial: Option<SettingsWindowRequest>,
    popup: Option<Popup>,
    typing: Option<(crate::ui::settings::schema::Setter, String, usize)>,
    graph: graph_page::GraphState,
    feed_rows: Vec<(WidgetId, PathBuf)>,
    feed_today: Vec<WidgetId>,
    /// Tab to restore when the active feed tab is toggled closed.
    feed_back: Option<Uuid>,
    properties: panel::PropertyPanel,
    reader: Option<Box<reader::ReaderState>>,
    suggest_layer: Option<(WidgetId, crate::ui::editor::resolve::Suggestions)>,
    editor_menu: Option<(WidgetId, WidgetId, &'static [editor_requests::EditorCommand], bool)>,
    editor_menu_spell: Option<(WidgetId, (usize, usize), Vec<String>)>,
    find: Option<crate::ui::find::FindBar>,
    note: Option<Note>,
    /// Notes left behind with edits awaiting a confirmed save.
    held: Vec<held::Held>,
    /// Queued plugin events and their causal metadata. Handler actions are
    /// applied only after dispatch; follow-up events are delivered in order.
    plugin_events: PluginEventState,
    opening: Option<tabs::reading::Opening>,
    text: crop::Rope,
    system_dark: bool,
    tabs: Tabs,
    modes: HashMap<Uuid, crate::ui::editor::Mode>,
    default_mode: crate::ui::editor::Mode,
    vault_profile: crate::vault_profile::VaultProfile,
    vault_theme: Option<crate::vault_theme::VaultTheme>,
    vault_snippets: crate::vault_theme::Colors,
    shortcut_capture: Option<String>,
    shortcut_pending: Option<masonry::core::keyboard::Modifiers>,
    density: crate::ui::theme::Density,
    plugin_registry: milly_kernel::PluginRegistry,
    plugin_host: milly_kernel::KernelHost,
    /// Handles of the active main-area plugin tab page (ADR-0067).
    plugin_tab_page: Option<plugin_tabs::PluginTabPage>,
    /// Loose note folder watched beside this window's vault, if any.
    guest_watch: Option<PathBuf>,
    /// App-level encrypted secrets, never stored in the vault.
    secrets: crate::secrets::SecretStore,
    /// Snapshot for Settings → Plugins, including disabled and broken packs.
    installed_plugins: Vec<crate::plugins::PluginInfo>,
    plugin_page: Option<String>,
    plugin_scope: crate::ui::settings::schema::PluginScope,
    plugin_tab: crate::ui::settings::schema::PluginTab,
    plugin_search: String,
    plugin_menu: Vec<String>,
    view_buttons: Vec<(WidgetId, String, String)>,
    /// Title-bar ribbon buttons of plugin commands: widget id -> command id.
    ribbon_buttons: Vec<(WidgetId, String)>,
    tag_notes: Vec<PathBuf>,
    renaming_tab: Option<Uuid>,
    rename_field: Option<Handle<TextEditor>>,
    session: Option<Session>,
    maximized: bool,
    listing: Option<Listing>,
    panel_key: Option<(PathBuf, crate::links::Mode, crate::links::Method)>,
    panel_generation: u64,
    outline_scan: aquilum_core::text::cancel::Generation,
    panel_tx: Sender<Listing>,
    panel_rx: Receiver<Listing>,
    panel_body: Option<Body>,
    /// True while the panel's listing request is in flight.
    panel_loading: bool,
    retention_done: Arc<std::sync::atomic::AtomicBool>,
    chores: Vec<std::thread::JoinHandle<()>>,
    controls: Option<(WidgetId, Handle<WindowButton>)>,
    window: Size,
    resizing: Option<(crate::interface::Side, f64, f64)>,
    history: Option<history::HistoryState>,
    history_body: Option<HistoryBody>,
    git_panel: Option<git_panel::GitPanelState>,
    git_body: Option<GitBody>,
    opened_versions: HashMap<Uuid, crate::history::Version>,
    version_view: Option<VersionView>,
    version_notice: Option<String>,
    search_tx: Sender<search::Found>,
    search_rx: Receiver<search::Found>,
    vault_error: Option<String>,
    note_ids: Option<crate::ui::note::NoteIds>,
    note_scroll: f64,
    note_chrome_hidden: bool,
    hidden: usize,
    view: Option<(usize, f64)>,
    view_due: Option<Instant>,
    live_due: Option<Instant>,
    plugin_reload_due: Option<Instant>,
    restore: Option<(usize, f64)>,
    embeds: Option<embeds::Embeds>,
    navigation: crate::navigation::Navigation,
    renaming_to: Option<PathBuf>,
    hero_shown: Option<Vec<String>>,
    picked_tx: Sender<book::Picked>,
    failed_renames: (Sender<(PathBuf, PathBuf)>, Receiver<(PathBuf, PathBuf)>),
    files_undo: file_ops::Journal,
    /// Folders offered by the "add/copy to vault" folder menu, and the note
    /// target waiting for a folder choice.
    transfer_folders: Vec<PathBuf>,
    transfer_target: Option<(PathBuf, PathBuf, crate::transfer::TransferMode)>,
    /// Known vaults offered before choosing a target folder when no vault is active.
    transfer_vaults: Vec<PathBuf>,
    transfer_pending: Option<(PathBuf, crate::transfer::TransferMode)>,
    picked_rx: Receiver<book::Picked>,
    home: Option<PathBuf>,
    home_tx: Sender<(u64, Option<PathBuf>)>,
    home_rx: Receiver<(u64, Option<PathBuf>)>,
    home_generation: u64,
    shown: Option<(bool, bool)>,
    titles_tx: Sender<(WidgetId, String, String)>,
    titles_rx: Receiver<(WidgetId, String, String)>,
    catalog: crate::ui::settings::schema::CatalogState,
    catalog_data: Option<crate::plugin_catalog::Catalog>,
    pending_catalog: Option<(String, Vec<u8>, milly_api::Manifest)>,
    catalog_previews: HashMap<String, PathBuf>,
    catalog_tx: Sender<CatalogEvent>,
    catalog_rx: Receiver<CatalogEvent>,
    semantic_job: Option<SemanticTask>,
    github: crate::ui::settings::schema::GithubState,
    github_repo: String,
    github_tx: Sender<GithubEvent>,
    github_rx: Receiver<GithubEvent>,
    git_tx: Sender<GitEvent>,
    git_rx: Receiver<GitEvent>,
    hold: Option<Instant>,
    updater: crate::updater::Updater,
    pending_update: Option<update::PendingUpdate>,
    update: update::UpdateView,
    notices: notice::Notices,
    dictation: crate::dictation::Dictation,
    spoken: dictation::Spoken,
    quick: quick::Quick,
    keyboard: bool,
    keyboard_hide: bool,
    pub open_error: Option<(PathBuf, String)>,
    pub open_error_ids: Option<crate::ui::note::OpenErrorIds>,
    pub save_error_ids: Option<crate::ui::note::SaveErrorIds>,
    pub(in crate::app) conflict_banner_ids: Option<crate::ui::note::SyncthingConflictIds>,
    seen_syncthing_conflicts: std::collections::HashSet<PathBuf>,
    pending_reveal: Option<(PathBuf, tabs::open::Reveal)>,
    pub(in crate::app) pending_mention: Option<crate::links::MentionEdit>,
    /// Dangerous MCP calls waiting for the user's answer.
    mcp_confirmations: std::collections::VecDeque<aquilum_core::mcp::McpConfirmationRequest>,
    /// File whose scene is currently shown in the plugin view modal.
    plugin_view_file: Option<PathBuf>,
    /// Active preview tab and the file currently rendered in the preview page.
    preview_shown: Option<(Uuid, PathBuf)>,
    /// Focusable embedded preview widget (image/video viewer) to restore after popups.
    preview_focus: Option<WidgetId>,
    /// Selected canvas node (`n…`) or edge (`edge:…`).
    canvas_selection: Option<String>,
    canvas_undo: Vec<String>,
    canvas_redo: Vec<String>,
}
