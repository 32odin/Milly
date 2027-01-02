//! Milly plugin contracts, API version 19.
//!
//! This crate is the only dependency a plugin needs. It deliberately depends on
//! nothing but `std`, `serde`, `toml` and `thiserror`: no core, no native UI, no
//! Masonry/vello. The host side (command registry, event bus, vault access) is
//! implemented outside this crate and passed in as [`Host`].

pub mod manifest;
pub mod scene;
pub mod table;

pub use manifest::{CommandMenu, CommandSpec, KeybindingSpec, Manifest, Permissions, ViewSpec};
pub use scene::{
    Approximate, Brush, Color, Glyph, GlyphFont, GlyphRun, HitRegion, PathSegment, Point, Rect,
    Scene, SceneItem, Stroke, TextMeasure, TextMetrics, TextSpan, Transform,
};
use std::fmt;
use std::sync::Arc;
pub use table::table_scene;

/// Version of the plugin contract. A plugin built for another version refuses
/// to activate with a clear error instead of failing in a strange way later.
pub const API_VERSION: u32 = 19;

/// An active plugin in the current vault: its manifest id and version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivePlugin {
    pub id: String,
    pub version: String,
}

impl ActivePlugin {
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        ActivePlugin {
            id: id.into(),
            version: version.into(),
        }
    }
}

/// A plugin identifier (`Arc<str>`, not `&'static str`, so Lua plugins can use it).
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginId(Arc<str>);

impl PluginId {
    pub fn new(id: impl Into<Arc<str>>) -> Self {
        PluginId(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PluginId").field(&self.0).finish()
    }
}

impl fmt::Display for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for PluginId {
    fn from(id: &str) -> Self {
        PluginId::new(id)
    }
}

impl From<String> for PluginId {
    fn from(id: String) -> Self {
        PluginId::new(id)
    }
}

impl AsRef<str> for PluginId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

macro_rules! typed_id {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(Arc<str>);

        impl $name {
            pub fn new(id: impl Into<Arc<str>>) -> Self {
                $name(id.into())
            }
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl From<&str> for $name {
            fn from(id: &str) -> Self {
                $name::new(id)
            }
        }

        impl From<String> for $name {
            fn from(id: String) -> Self {
                $name::new(id)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0)
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = <String as serde::Deserialize>::deserialize(deserializer)?;
                Ok($name::new(text))
            }
        }
    };
}

typed_id!(CommandId);
typed_id!(ViewId);
typed_id!(SettingKey);
typed_id!(BaseViewKind);
typed_id!(TabId);

/// One entry point: the host hands over its registries and the plugin wires
/// itself in. Each registration returns a [`Subscription`] token identifying it;
/// the token itself carries no drop hook and is released through the owning
/// registrar's `cancel` method.
pub trait Plugin: Send + 'static {
    fn id(&self) -> PluginId;
    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error>;
    /// Release state before the host is replaced. Default is a no-op, so
    /// existing plugins keep compiling.
    fn deactivate(&mut self, _host: &mut dyn Host) {}
}

/// Host-side services exposed to a plugin. New groups are added with default
/// methods so a plugin built for v0 keeps compiling.
pub trait Host {
    fn log(&self) -> &dyn Log;

    fn commands(&mut self) -> Option<&mut dyn CommandRegistrar> {
        None
    }

    fn vault(&mut self) -> Option<&mut dyn VaultApi> {
        None
    }

    fn events(&mut self) -> Option<&mut dyn EventBus> {
        None
    }

    fn settings(&mut self) -> Option<&mut dyn SettingsApi> {
        None
    }

    /// App-level secrets (never vault-synced). Since API v16 the host exposes
    /// only secret settings owned by the running plugin (ADR-0069).
    fn secrets(&mut self) -> Option<&mut dyn SecretsApi> {
        None
    }

    fn renderers(&mut self) -> Option<&mut dyn RendererRegistrar> {
        None
    }

    /// Plugin-provided `.base` view types (ADR-0023).
    fn base_views(&mut self) -> Option<&mut dyn BaseViewRegistrar> {
        None
    }

    /// Declarative plugin views shown in fixed slots (ADR-0020).
    fn views(&mut self) -> Option<&mut dyn ViewRegistrar> {
        None
    }

    /// Renderable main-area plugin tabs (ADR-0067).
    fn tabs(&mut self) -> Option<&mut dyn TabRegistrar> {
        None
    }

    /// Text-insertion services for the active editor.
    fn editor(&mut self) -> Option<&mut dyn EditorApi> {
        None
    }

    /// Local Git operations for the active vault (ADR-0065). Implementations
    /// must require the `git` permission and audit every operation.
    fn git(&mut self) -> Option<&mut dyn GitApi> {
        None
    }

    /// The document in the active tab (ADR-0021).
    fn documents(&mut self) -> Option<&mut dyn DocumentApi> {
        None
    }

    /// Dictation (microphone) services; manifests must declare `microphone`.
    fn speech(&mut self) -> Option<&mut dyn SpeechApi> {
        None
    }

    /// Argument attached to the running command by a plugin scene hit
    /// (`command:<id>|<argument>`, API v18, ADR-0075). Returns `None` when the
    /// command was invoked from a ribbon button, menu or palette.
    fn command_argument(&self) -> Option<&str> {
        None
    }

    /// Measure text with the host font. Hosts without fonts keep the neutral
    /// approximation, so plugins always get a usable answer.
    fn measure_text(&self, text: &str, size: f32, max_width: Option<f64>) -> TextMetrics {
        Approximate.measure_text(text, size, max_width)
    }

    /// Run a Dataview query over the active scope. Hosts without a query
    /// engine return an error.
    fn dataview(&mut self, _query: &str) -> Result<DataviewResult, Error> {
        Err(Error::Query("dataview is not available".into()))
    }
}

pub trait CommandRegistrar {
    fn register(&mut self, spec: CommandSpec, run: CommandRun) -> Subscription;

    /// Cancel a command registration by token. Tokens are scoped to this
    /// registrar; returns false when the token is unknown or already cancelled.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }

    /// Like [`register`], and the host asks `check` before listing or running
    /// the command: it is available only when the predicate returns true
    /// (checkCallback-style). The predicate gets the same context as the
    /// command and runs under the owning plugin's permissions.
    fn register_checked(
        &mut self,
        spec: CommandSpec,
        _check: CommandCheck,
        run: CommandRun,
    ) -> Subscription {
        self.register(spec, run)
    }
}

pub type CommandRun = Box<dyn FnMut(&mut dyn Host) -> Result<CommandResult, Error> + Send>;

/// Availability predicate for a command (checkCallback-style).
pub type CommandCheck = Box<dyn FnMut(&mut dyn Host) -> bool + Send>;

/// What a command asks the host to do after it returns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandResult {
    /// A vault-relative note to open.
    pub open: Option<String>,
    /// A message to show in the app log or a toast.
    pub message: Option<String>,
    /// A scene the host renders in a plugin view or fenced block.
    pub scene: Option<Scene>,
    /// A registered plugin tab to open or focus (ADR-0067).
    pub tab: Option<TabId>,
}

impl CommandResult {
    pub fn open(path: impl Into<String>) -> Self {
        CommandResult {
            open: Some(path.into()),
            message: None,
            scene: None,
            tab: None,
        }
    }

    pub fn message(message: impl Into<String>) -> Self {
        CommandResult {
            open: None,
            message: Some(message.into()),
            scene: None,
            tab: None,
        }
    }

    pub fn scene(scene: Scene) -> Self {
        CommandResult {
            open: None,
            message: None,
            scene: Some(scene),
            tab: None,
        }
    }

    pub fn tab(id: impl Into<TabId>) -> Self {
        CommandResult {
            open: None,
            message: None,
            scene: None,
            tab: Some(id.into()),
        }
    }
}

/// Text content plus the content hash needed for optimistic writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionedText {
    pub text: String,
    /// BLAKE3 hash of the raw file bytes (API v17, ADR-0070).
    pub hash: String,
}

/// Note access available to plugins. Paths are relative to the active scope
/// (a vault root or a loose note's folder).
pub trait VaultApi {
    fn root(&self) -> std::path::PathBuf;
    fn exists(&self, relative: &str) -> bool;
    fn read(&self, relative: &str) -> Result<String, Error>;
    /// Read text together with the content hash for `write`.
    fn read_versioned(&self, relative: &str) -> Result<VersionedText, Error>;
    /// Write `text` with optimistic concurrency (API v17, ADR-0070).
    ///
    /// For an existing file `expected_hash` must be `Some` and match the
    /// current content hash; a mismatch returns an error and leaves the file
    /// untouched. `None` is accepted only when creating a new file. Use
    /// [`write_force`](Self::write_force) for a deliberate overwrite.
    fn write(&mut self, relative: &str, text: &str, expected_hash: Option<&str>)
    -> Result<(), Error>;
    /// Deliberately overwrite a file without checking its current version.
    fn write_force(&mut self, relative: &str, text: &str) -> Result<(), Error>;
    /// Create a new note, numbering the name when it is taken. Returns the
    /// vault-relative path.
    fn create_note(&mut self, title: &str, text: &str) -> Result<String, Error>;
    /// Markdown notes in the scope with their frontmatter fields. Requires
    /// `vault_read`; hosts without a scope return an error.
    fn notes(&self) -> Result<Vec<NoteEntry>, Error> {
        Err(Error::Vault("note listing is not available".into()))
    }
}

/// One note returned by [`VaultApi::notes`].
#[derive(Clone, Debug, PartialEq)]
pub struct NoteEntry {
    /// Vault-relative path with `/` separators.
    pub path: String,
    /// File stem, without the extension.
    pub title: String,
    pub fields: Vec<NoteField>,
    /// Last modification time in Unix epoch milliseconds; `0` when unknown.
    pub modified_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NoteField {
    pub key: String,
    pub value: FieldValue,
}

/// One Markdown task (`- [ ]` / `- [x]`) returned to renderers that ask for
/// tasks (ADR-0060). `line` is 1-based in the source note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskEntry {
    /// Vault-relative path with `/` separators.
    pub path: String,
    /// File stem, without the extension.
    pub title: String,
    pub line: usize,
    pub done: bool,
    pub text: String,
}

/// Whether a neighbor links to the active note or is linked from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkDirection {
    Incoming,
    Outgoing,
}

/// One link around the active note (ADR-0061). `path` is vault-relative with
/// `/` separators when the link resolves; unresolved outgoing targets keep
/// `path: None` and their raw `target`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkEntry {
    pub direction: LinkDirection,
    pub path: Option<String>,
    pub title: String,
    /// Raw wiki target for outgoing links; empty for incoming backlinks.
    pub target: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue {
    Text(String),
    Number(f64),
    Bool(bool),
    List(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    NoteOpened,
    NoteSaved,
    WorkspaceChanged,
    /// A note appeared in the vault.
    NoteCreated,
    /// A note moved; `Event::path` is the new path, `Event::from` the old one.
    NoteRenamed,
    /// A note was removed or moved to the trash.
    NoteDeleted,
    /// The active note or document changed.
    ActiveDocumentChanged,
    /// Plugin settings changed on disk outside the app (for example by sync).
    SettingsChanged,
}

/// Who emitted an event. Follow-up events raised while applying a plugin
/// handler's actions are marked [`EventOrigin::Plugin`] with a [`EventCause`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventOrigin {
    /// A direct user/app action.
    App,
    /// A file watcher observed the change on disk.
    Watcher,
    /// A plugin handler action caused a follow-up mutation/event.
    Plugin,
}

impl EventOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            EventOrigin::App => "app",
            EventOrigin::Watcher => "watcher",
            EventOrigin::Plugin => "plugin",
        }
    }
}

/// One link in an event's causal chain. The immediate parent is first; nested
/// follow-ups keep the earlier links so hosts can stop cascade cycles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventCause {
    pub kind: EventKind,
    pub path: Option<String>,
    /// Cascade depth of the causing event: 1 for a direct handler action.
    pub depth: u8,
    /// Earlier event in the chain, nearest first.
    pub parent: Option<Box<EventCause>>,
}

impl EventCause {
    /// Build the cause link for a follow-up of `event`.
    pub fn for_event(event: &Event) -> Self {
        let depth = event
            .cause
            .as_ref()
            .map_or(1, |cause| cause.depth.saturating_add(1));
        EventCause {
            kind: event.kind,
            path: event.path.clone(),
            depth,
            parent: event.cause.clone().map(Box::new),
        }
    }

    /// Whether this chain already contains `kind` at `path`.
    pub fn contains(&self, kind: EventKind, path: Option<&str>) -> bool {
        (self.kind == kind && self.path.as_deref() == path)
            || self
                .parent
                .as_deref()
                .is_some_and(|parent| parent.contains(kind, path))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: EventKind,
    /// A vault-relative or absolute path when the event has one.
    pub path: Option<String>,
    /// The previous path for [`EventKind::NoteRenamed`].
    pub from: Option<String>,
    /// Who emitted this event.
    pub origin: EventOrigin,
    /// The event whose plugin handler action caused this one, if any.
    pub cause: Option<EventCause>,
}

impl Event {
    pub fn new(kind: EventKind) -> Self {
        Event {
            kind,
            path: None,
            from: None,
            origin: EventOrigin::App,
            cause: None,
        }
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn with_from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    pub fn with_origin(mut self, origin: EventOrigin) -> Self {
        self.origin = origin;
        self
    }

    /// Mark this event as a plugin-caused follow-up of `parent`.
    pub fn caused_by(mut self, parent: &Event) -> Self {
        self.origin = EventOrigin::Plugin;
        self.cause = Some(EventCause::for_event(parent));
        self
    }
}

pub type EventHandler = Box<dyn FnMut(&Event) + Send>;

/// One editor change requested by an event handler. Offsets are UTF-8 byte
/// positions; the host clamps them to the active note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventReplace {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// A plugin view update requested by an event handler.
#[derive(Clone, Debug, PartialEq)]
pub struct EventViewUpdate {
    pub id: ViewId,
    pub body: ViewBody,
}

/// What an event handler asks the host to do after it returns. All fields are
/// optional, so a handler that only observes returns `Default::default()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventResult {
    pub message: Option<String>,
    /// A scope-relative document to open.
    pub open: Option<String>,
    /// Insert at the active selection (requires `vault_write`).
    pub insert: Option<String>,
    /// Replace a byte range in the active note (requires `vault_write`).
    pub replace: Option<EventReplace>,
    /// Update a static view registered by the same plugin.
    pub view_update: Option<EventViewUpdate>,
}

pub type EventActionHandler = Box<dyn FnMut(&Event) -> EventResult + Send>;

/// Subscriptions are cancelled by dropping the returned handle (host side).
pub trait EventBus {
    fn subscribe(&mut self, kind: EventKind, handler: EventHandler) -> Subscription;

    /// Cancel an event handler or action subscription by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }

    /// Like [`subscribe`], but the handler can return [`EventResult`] actions
    /// that the host applies after it returns. `permissions` lets the host
    /// reject note edits from a plugin that did not declare `vault_write`.
    /// Hosts that only observe fall back to dropping the result.
    fn subscribe_actions(
        &mut self,
        kind: EventKind,
        _permissions: Permissions,
        mut handler: EventActionHandler,
    ) -> Subscription {
        self.subscribe(
            kind,
            Box::new(move |event| {
                let _ = handler(event);
            }),
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Bool(bool),
    Text(String),
    Number(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingChoice {
    pub value: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingCondition {
    pub key: SettingKey,
    pub equals: SettingValue,
}

impl SettingCondition {
    pub fn matches(&self, value: &SettingValue) -> bool {
        self.equals == *value
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingSpec {
    pub key: SettingKey,
    pub title: String,
    pub default: SettingValue,
    pub description: Option<String>,
    pub group: Option<String>,
    pub order: Option<i32>,
    pub choices: Vec<SettingChoice>,
    pub show_if: Option<SettingCondition>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Secret settings are stored in the app-level encrypted store, keyed by
    /// the setting key. The vault settings file only keeps a reference.
    pub secret: bool,
}

impl SettingSpec {
    pub fn new(key: impl Into<SettingKey>, title: impl Into<String>, default: SettingValue) -> Self {
        SettingSpec {
            key: key.into(),
            title: title.into(),
            default,
            description: None,
            group: None,
            order: None,
            choices: Vec::new(),
            show_if: None,
            min: None,
            max: None,
            secret: false,
        }
    }

    pub fn setting_key(&self) -> SettingKey {
        self.key.clone()
    }

    /// Validate a value against the declared type, choices and numeric range.
    /// Values stay typed as text, number or bool.
    pub fn validate(&self, value: &SettingValue) -> Result<(), String> {
        match (&self.default, value) {
            (SettingValue::Bool(_), SettingValue::Bool(_)) => Ok(()),
            (SettingValue::Text(_), SettingValue::Text(text)) => {
                if !self.choices.is_empty()
                    && !self.choices.iter().any(|choice| &choice.value == text)
                {
                    let choices = self
                        .choices
                        .iter()
                        .map(|choice| choice.value.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    return Err(format!("expected one of: {choices}"));
                }
                Ok(())
            }
            (SettingValue::Number(_), SettingValue::Number(number)) => {
                if !number.is_finite() {
                    return Err("expected a finite number".into());
                }
                if let Some(min) = self.min
                    && *number < min
                {
                    return Err(format!("must be at least {min}"));
                }
                if let Some(max) = self.max
                    && *number > max
                {
                    return Err(format!("must be at most {max}"));
                }
                Ok(())
            }
            (SettingValue::Bool(_), _) => Err("expected true or false".into()),
            (SettingValue::Text(_), _) => Err("expected text".into()),
            (SettingValue::Number(_), _) => Err("expected a number".into()),
        }
    }
}

/// Plugin settings. Registration stores specs; hosts own persistence and the UI.
pub trait SettingsApi {
    fn register(&mut self, spec: SettingSpec) -> Subscription;
    /// Cancel a setting registration by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }
    fn get(&self, key: &str) -> Option<SettingValue>;
    fn set(&mut self, key: &str, value: SettingValue) -> Result<(), Error>;
    /// True for a registered `secret` setting (its value is a reference).
    fn is_secret(&self, _key: &str) -> bool {
        false
    }
}

/// App-level secret store exposed to plugins by stable name. Secrets are not
/// stored in the vault and are never returned to the settings UI in plain text.
pub trait SecretsApi {
    /// A secret owned by the running plugin (API v16, ADR-0069); other
    /// plugins' secrets and host-only secrets return `None`.
    fn get(&self, name: &str) -> Option<String>;
    fn contains(&self, name: &str) -> bool {
        self.get(name).is_some()
    }
    /// Secret names owned by the running plugin. Values are fetched one by
    /// one with [`get`](Self::get).
    fn names(&self) -> Vec<String> {
        Vec::new()
    }
}

/// Shared renderer services (ADR-0025). New renderer kinds should take this
/// instead of duplicating width/measure/notes/plugins fields.
#[derive(Clone, Copy)]
pub struct RenderContext<'a> {
    pub width: f64,
    pub font_size: f32,
    pub measure: &'a dyn TextMeasure,
    pub notes: &'a [NoteEntry],
    pub plugins: &'a [ActivePlugin],
    pub dataview: Option<&'a DataviewResult>,
    /// Markdown tasks from the active scope, supplied only to renderers whose
    /// plugin declares `vault_read` and asks for tasks (ADR-0060).
    pub tasks: &'a [TaskEntry],
    /// Vault-relative path of the active note/document, when saved.
    pub document_path: Option<&'a str>,
    /// Incoming and outgoing links of the active note, supplied only to
    /// renderers that declare `vault_read` and ask for links (ADR-0061).
    pub links: &'a [LinkEntry],
    /// Local date in `YYYY-MM-DD` form for dashboard renderers (ADR-0062).
    pub today: &'a str,
    /// Local hour in `0..=23` for greeting/dashboard renderers (ADR-0062).
    pub hour: u8,
}

impl<'a> RenderContext<'a> {
    /// Find an active plugin by id.
    pub fn plugin(&self, id: &str) -> Option<&'a ActivePlugin> {
        self.plugins.iter().find(|plugin| plugin.id == id)
    }
}

/// What a block renderer receives: the fenced code body, the shared render
/// context (ADR-0025, ADR-0042) and plugin-provided `.base` views.
pub struct RenderRequest<'a> {
    pub language: &'a str,
    pub body: &'a str,
    pub context: RenderContext<'a>,
    /// Plugin-provided `.base` views; `None` falls back to the built-in table.
    pub base_views: &'a dyn BaseViewLookup,
}

impl<'a> RenderRequest<'a> {
    pub fn context(&self) -> RenderContext<'a> {
        self.context
    }

    pub fn width(&self) -> f64 {
        self.context.width
    }

    pub fn font_size(&self) -> f32 {
        self.context.font_size
    }

    pub fn measure(&self) -> &'a dyn TextMeasure {
        self.context.measure
    }

    pub fn notes(&self) -> &'a [NoteEntry] {
        self.context.notes
    }

    pub fn plugins(&self) -> &'a [ActivePlugin] {
        self.context.plugins
    }

    /// Find an active plugin by id.
    pub fn plugin(&self, id: &str) -> Option<&'a ActivePlugin> {
        self.context.plugin(id)
    }

    pub fn dataview(&self) -> Option<&'a DataviewResult> {
        self.context.dataview
    }

    pub fn tasks(&self) -> &'a [TaskEntry] {
        self.context.tasks
    }

    pub fn document_path(&self) -> Option<&'a str> {
        self.context.document_path
    }

    pub fn links(&self) -> &'a [LinkEntry] {
        self.context.links
    }

    pub fn today(&self) -> &'a str {
        self.context.today
    }

    pub fn hour(&self) -> u8 {
        self.context.hour
    }

    pub fn base_views(&self) -> &'a dyn BaseViewLookup {
        self.base_views
    }
}

/// What a plugin-provided `.base` view receives. The raw YAML is passed through
/// so the plugin can read its own options; the host supplies the render context.
pub struct BaseViewRequest<'a> {
    pub kind: &'a BaseViewKind,
    pub body: &'a str,
    pub context: RenderContext<'a>,
}

impl<'a> BaseViewRequest<'a> {
    pub fn context(&self) -> RenderContext<'a> {
        self.context
    }

    pub fn width(&self) -> f64 {
        self.context.width
    }

    pub fn font_size(&self) -> f32 {
        self.context.font_size
    }

    pub fn measure(&self) -> &'a dyn TextMeasure {
        self.context.measure
    }

    pub fn notes(&self) -> &'a [NoteEntry] {
        self.context.notes
    }

    pub fn plugins(&self) -> &'a [ActivePlugin] {
        self.context.plugins
    }

    /// Find an active plugin by id.
    pub fn plugin(&self, id: &str) -> Option<&'a ActivePlugin> {
        self.context.plugin(id)
    }

    pub fn dataview(&self) -> Option<&'a DataviewResult> {
        self.context.dataview
    }

    pub fn tasks(&self) -> &'a [TaskEntry] {
        self.context.tasks
    }

    pub fn document_path(&self) -> Option<&'a str> {
        self.context.document_path
    }

    pub fn links(&self) -> &'a [LinkEntry] {
        self.context.links
    }

    pub fn today(&self) -> &'a str {
        self.context.today
    }

    pub fn hour(&self) -> u8 {
        self.context.hour
    }
}

impl<'a> BaseViewRequest<'a> {
    pub fn kind_id(&self) -> BaseViewKind {
        self.kind.clone()
    }
}

pub type BaseViewRender =
    Arc<dyn for<'a> Fn(&BaseViewRequest<'a>) -> Option<Scene> + Send + Sync>;

/// Registers a `.base` view type (`views[].type`). A base view is a UI plugin:
/// it returns a neutral [`Scene`] and never touches the reader or Masonry.
pub trait BaseViewRegistrar {
    fn register_base_view(&mut self, kind: BaseViewKind, render: BaseViewRender) -> Subscription;
    /// Cancel a `.base` view registration by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }
}

/// Host-side lookup used by the Bases dispatcher.
pub trait BaseViewLookup {
    fn render_base_view(&self, kind: &BaseViewKind, request: &BaseViewRequest<'_>) -> Option<Scene>;
}

/// Neutral fallback for hosts/tests without a base-view registry.
pub struct NoBaseViews;

impl BaseViewLookup for NoBaseViews {
    fn render_base_view(&self, _kind: &BaseViewKind, _request: &BaseViewRequest<'_>) -> Option<Scene> {
        None
    }
}

/// Extra host data a block renderer needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockNeeds {
    /// Provide [`RenderRequest::notes`] (requires the `vault_read` permission).
    pub notes: bool,
    /// Run the fence body as a Dataview query (requires `vault_read`).
    pub dataview: bool,
    /// Provide [`RenderRequest::tasks`] (requires the `vault_read` permission).
    pub tasks: bool,
    /// Provide [`RenderRequest::links`] (requires the `vault_read` permission).
    pub links: bool,
}

/// Metadata of a renderable main-area plugin tab (ADR-0067).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabSpec {
    pub id: TabId,
    pub title: String,
    /// When set, the host shows an omnibox with this placeholder above the
    /// scene and passes its text to the renderer as `query`.
    pub omnibox: Option<String>,
}

/// Host data a plugin tab renderer may request. Data is provided only when the
/// manifest declares `vault_read` and the tab asks for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabNeeds {
    pub notes: bool,
    pub tasks: bool,
    pub links: bool,
}

/// What a plugin tab renderer receives: the shared render context, the optional
/// omnibox query and the tab identity.
pub struct TabRenderRequest<'a> {
    pub context: RenderContext<'a>,
    pub id: &'a str,
    pub title: &'a str,
    pub query: &'a str,
}

impl<'a> TabRenderRequest<'a> {
    pub fn context(&self) -> RenderContext<'a> {
        self.context
    }

    pub fn width(&self) -> f64 {
        self.context.width
    }

    pub fn font_size(&self) -> f32 {
        self.context.font_size
    }

    pub fn measure(&self) -> &'a dyn TextMeasure {
        self.context.measure
    }

    pub fn notes(&self) -> &'a [NoteEntry] {
        self.context.notes
    }

    pub fn plugins(&self) -> &'a [ActivePlugin] {
        self.context.plugins
    }

    pub fn tasks(&self) -> &'a [TaskEntry] {
        self.context.tasks
    }

    pub fn links(&self) -> &'a [LinkEntry] {
        self.context.links
    }

    pub fn today(&self) -> &'a str {
        self.context.today
    }

    pub fn hour(&self) -> u8 {
        self.context.hour
    }

    pub fn id(&self) -> &'a str {
        self.id
    }

    pub fn title(&self) -> &'a str {
        self.title
    }

    pub fn query(&self) -> &'a str {
        self.query
    }
}

pub type TabRender =
    Arc<dyn for<'a> Fn(&TabRenderRequest<'a>) -> Option<Scene> + Send + Sync>;

/// Registers main-area plugin tabs (ADR-0067). The host owns the tab chrome,
/// scrolling, omnibox and hit routing; a tab only returns a neutral scene.
pub trait TabRegistrar {
    fn register(&mut self, spec: TabSpec, needs: TabNeeds, render: TabRender) -> Subscription;
    /// Cancel a tab registration by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }
}

/// Plain result of a Dataview query: headers and text cells.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataviewResult {
    pub title: Option<String>,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub truncated: bool,
}

/// Draws a fenced code block. `None` leaves the block as plain source.
pub type BlockRender = Arc<dyn for<'a> Fn(&RenderRequest<'a>) -> Option<Scene> + Send + Sync>;

/// Block renderers registered by plugins, keyed by fence language.
pub trait RendererRegistrar {
    fn register_block(&mut self, language: String, render: BlockRender) -> Subscription;
    fn register_block_with(
        &mut self,
        language: String,
        needs: BlockNeeds,
        render: BlockRender,
    ) -> Subscription;
    /// Cancel a block renderer registration by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }
}

/// The active note as the host sees it. Insertions replace the selection and
/// are applied after the command returns, so plugins never borrow editor
/// widgets.
pub trait EditorApi {
    /// Absolute path of the active note, if any.
    fn note_path(&self) -> Option<String>;
    /// Replace the current selection with `text`.
    fn insert_text(&mut self, text: &str);
    /// Replace the byte range `range` with `text` (ADR-0019). Offsets are UTF-8
    /// byte positions; the host clamps them to the note length. Edits apply after
    /// the command returns, in queue order, so a plugin must account for earlier
    /// edits when it queues several.
    fn replace_range(&mut self, range: std::ops::Range<usize>, text: &str);
}

/// Explicit local Git operations on the active vault (ADR-0065). Every call
/// runs the user's `git` executable outside a shell and is recorded in a
/// device-local audit journal. `commit` only commits already staged paths.
pub trait GitApi {
    fn status(&mut self) -> Result<String, Error>;
    fn diff(&mut self, path: Option<&str>) -> Result<String, Error>;
    fn history(&mut self, path: Option<&str>) -> Result<String, Error>;
    fn conflicts(&mut self) -> Result<String, Error>;
    fn stage(&mut self, paths: &[String]) -> Result<String, Error>;
    fn stage_all(&mut self) -> Result<String, Error>;
    fn commit(&mut self, message: &str) -> Result<String, Error>;
    fn pull(&mut self) -> Result<String, Error>;
    fn push(&mut self) -> Result<String, Error>;
}

/// The document in the active tab (ADR-0021). A note and a book share this
/// shape; `format` tells them apart (`md`, `pdf`, `epub`, ...).
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentInfo {
    /// Scope-relative path with `/` separators.
    pub path: String,
    /// Display title (file stem or book title).
    pub title: String,
    /// Lowercase extension, or an empty string when the path has none.
    pub format: String,
    /// Pages/sections when the reader knows them; `0` otherwise.
    pub pages: u32,
    /// Reading position in `0..=1`.
    pub position: f64,
}

/// Read and open documents without touching the reader or the file tree.
/// The host validates paths and owns navigation; a plugin only asks.
pub trait DocumentApi {
    /// The document shown in the active tab, if any.
    fn active(&self) -> Option<DocumentInfo>;
    /// Queue a scope-relative document to open. The host resolves it inside the
    /// active scope after the command returns and ignores a missing path.
    fn open(&mut self, path: &str) -> Result<(), Error>;
}

/// Dictation state exposed to plugins. v0 controls the host dictation and
/// reports readiness/source; streaming partial results come later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechAction {
    Toggle,
    Pause,
    Resume,
}

/// A partial or final dictation result delivered to observers (ADR-0018).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechEvent {
    /// Recognised text for this update.
    pub text: String,
    /// `true` for a final (committed) result, `false` for an interim one.
    pub is_final: bool,
}

/// A dictation observer. Observation only: it must not write text, because the
/// host still applies the dictation to the editor; writing here would duplicate.
pub type SpeechHandler = Box<dyn FnMut(&SpeechEvent) + Send>;

pub trait SpeechApi {
    fn active(&self) -> bool;
    fn paused(&self) -> bool;
    fn ready(&self) -> bool;
    /// Current source key (`"microphone"`, `"system"`).
    fn source(&self) -> String;
    /// Returns false when the plugin lacks the `microphone` permission.
    fn control(&mut self, action: SpeechAction) -> bool;
    /// Observe partial/final dictation results (ADR-0018). Observation only:
    /// subscribers must not insert text; the host owns insertion.
    fn subscribe(&mut self, handler: SpeechHandler) -> Subscription;
    /// Cancel a speech observer subscription by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }
}

/// A fixed place a plugin view can live in (ADR-0020).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// A floating overlay over the workspace.
    Overlay,
    /// A row in the workspace toolbar.
    Toolbar,
    /// A header above the active note.
    NoteHeader,
    /// The status bar.
    Statusbar,
    /// A side panel.
    Panel,
}

/// Where a view sits inside its slot: the near (`Start`) or far (`End`) side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    Start,
    End,
}

/// Declarative content a plugin view shows. The host renders it; plugins never
/// get widgets or coordinates. A button click becomes a [`ViewEvent`], not a
/// pointer position.
#[derive(Clone, Debug, PartialEq)]
pub enum ViewBody {
    /// A line of text.
    Text(String),
    /// A button with a stable id, sent back as [`ViewEvent::hit`].
    Button { id: String, label: String },
    /// A horizontal group.
    Row(Vec<ViewBody>),
}

/// A registered plugin view.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub id: ViewId,
    pub slot: Slot,
    pub placement: Placement,
    pub body: ViewBody,
}

impl View {
    pub fn view_id(&self) -> ViewId {
        self.id.clone()
    }
}

/// A structured interaction with a view — never a coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewEventKind {
    Click,
}

/// A hit inside a view: which view, which button id, and what happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewEvent {
    pub view: ViewId,
    pub hit: String,
    pub kind: ViewEventKind,
}

impl ViewEvent {
    pub fn view_id(&self) -> ViewId {
        self.view.clone()
    }
}

pub type ViewHandler = Box<dyn FnMut(&ViewEvent) + Send>;

/// Plugins register views; the host renders them in their slot and routes hits
/// back as [`ViewEvent`]s. The plugin owns the state and pushes it with `update`.
pub trait ViewRegistrar {
    /// Register or replace a view by id.
    fn register(&mut self, spec: View) -> Subscription;
    /// Replace an existing view's body. Returns false when the id is unknown.
    fn update(&mut self, id: &ViewId, body: ViewBody) -> bool;
    /// Observe hits in this plugin's views.
    fn subscribe(&mut self, handler: ViewHandler) -> Subscription;
    /// Cancel a view or view-hit handler registration by token.
    fn cancel(&mut self, _subscription: Subscription) -> bool {
        false
    }
}

pub trait Log {
    fn info(&self, message: &str);
    fn warn(&self, message: &str);
    fn error(&self, message: &str);
}

/// Opaque registration handle token. The host decides what it points at. The
/// token is plain data (no drop hook), so keeping or dropping it has no
/// host-side effect by itself; pass it to the matching registrar's `cancel`
/// method to release the registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subscription(u64);

impl Subscription {
    pub fn new(id: u64) -> Self {
        Subscription(id)
    }

    pub fn id(self) -> u64 {
        self.0
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("plugin API version {found} does not match the host version {expected}")]
    ApiVersion { found: u32, expected: u32 },
    #[error("plugin manifest: {0}")]
    Manifest(String),
    #[error("plugin activation: {0}")]
    Activation(String),
    #[error("vault: {0}")]
    Vault(String),
    #[error("settings: {0}")]
    Settings(String),
    #[error("query: {0}")]
    Query(String),
    #[error("editor: {0}")]
    Editor(String),
    #[error("speech: {0}")]
    Speech(String),
    #[error("document: {0}")]
    Document(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_id_is_shared_and_prints_itself() {
        let id = PluginId::from("milly.bases");
        assert_eq!(id.as_str(), "milly.bases");
        assert_eq!(id.to_string(), "milly.bases");
        assert_eq!(id, PluginId::new("milly.bases"));
    }

    #[test]
    fn a_subscription_keeps_its_token() {
        assert_eq!(Subscription::new(7).id(), 7);
    }

    #[test]
    fn a_command_result_can_request_a_note_or_a_message() {
        assert_eq!(CommandResult::open("a.md").open.as_deref(), Some("a.md"));
        assert_eq!(
            CommandResult::message("done").message.as_deref(),
            Some("done")
        );
    }

    #[test]
    fn a_command_result_can_carry_a_scene() {
        let mut scene = Scene::new();
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new("hi")],
            at: Point::new(1.0, 2.0),
            size: 14.0,
            brush: Brush::Color(Color::rgb(1, 2, 3)),
        });
        assert_eq!(CommandResult::scene(scene).scene.unwrap().items.len(), 1);
    }

    #[test]
    fn a_command_result_can_open_a_plugin_tab() {
        assert_eq!(
            CommandResult::tab("today").tab.as_ref().map(TabId::as_str),
            Some("today")
        );
        assert!(CommandResult::default().tab.is_none());
    }

    #[test]
    fn a_tab_request_exposes_query_and_today_clock() {
        let spec = TabSpec {
            id: TabId::from("today"),
            title: "Today".into(),
            omnibox: Some("Search".into()),
        };
        let request = TabRenderRequest {
            context: RenderContext {
                width: 640.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "2026-12-22",
                hour: 9,
            },
            id: spec.id.as_str(),
            title: &spec.title,
            query: "plan",
        };
        assert_eq!((request.id(), request.title(), request.query()), ("today", "Today", "plan"));
        assert_eq!((request.today(), request.hour()), ("2026-12-22", 9));
        assert_eq!(spec.omnibox.as_deref(), Some("Search"));
    }

    #[test]
    fn a_block_renderer_gets_the_fence_body_and_the_room() {
        let render: BlockRender = Arc::new(|request: &RenderRequest<'_>| {
            assert_eq!(request.language, "demo");
            assert_eq!(request.body, "x");
            assert_eq!(request.width(), 100.0);
            assert_eq!(request.font_size(), 14.0);
            assert_eq!(request.measure().measure_text("x", 10.0, None).width, 6.0);
            assert!(request.notes().is_empty() && request.plugins().is_empty() && request.dataview().is_none() && request.tasks().is_empty() && request.links().is_empty() && request.document_path().is_none());
            assert!(request.today().is_empty() && request.hour() == 0);
            let context = request.context();
            assert_eq!((context.width, context.font_size), (100.0, 14.0));
            Some(Scene::new())
        });
        let request = RenderRequest {
            language: "demo",
            body: "x",
            context: RenderContext {
                width: 100.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &NoBaseViews,
        };
        assert!(render(&request).is_some());
    }

    #[test]
    fn active_plugins_expose_their_versions_to_renderers() {
        let plugins = [ActivePlugin::new("milly.calendar", "0.2.1")];
        let tasks = [TaskEntry {
            path: "Notes/Plan.md".into(),
            title: "Plan".into(),
            line: 3,
            done: false,
            text: "Ship tasks".into(),
        }];
        let links = [LinkEntry {
            direction: LinkDirection::Incoming,
            path: Some("Notes/Plan.md".into()),
            title: "Plan".into(),
            target: String::new(),
        }];
        let kind = BaseViewKind::from("demo");
        let base = BaseViewRequest {
            kind: &kind,
            body: "views:\n  - type: demo\n",
            context: RenderContext {
                width: 100.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &plugins,
                dataview: None,
                tasks: &tasks,
                document_path: Some("Notes/Home.md"),
                links: &links,
                today: "2026-12-21",
                hour: 9,
            },
        };
        assert_eq!(base.tasks(), tasks);
        assert_eq!(base.document_path(), Some("Notes/Home.md"));
        assert_eq!(base.links(), links);
        assert_eq!(base.today(), "2026-12-21");
        assert_eq!(base.hour(), 9);
        assert_eq!(
            base.plugin("milly.calendar").map(|plugin| plugin.version.as_str()),
            Some("0.2.1")
        );
        assert_eq!(
            base.context().plugin("milly.calendar").map(|plugin| plugin.id.as_str()),
            Some("milly.calendar")
        );
        let request = RenderRequest {
            language: "demo",
            body: "x",
            context: RenderContext {
                width: 100.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &plugins,
                dataview: None,
                tasks: &tasks,
                document_path: Some("Notes/Home.md"),
                links: &links,
                today: "2026-12-21",
                hour: 9,
            },
            base_views: &NoBaseViews,
        };
        assert_eq!(
            request.plugins(),
            [ActivePlugin::new("milly.calendar", "0.2.1")]
        );
        assert_eq!(request.tasks(), tasks);
        assert_eq!(request.document_path(), Some("Notes/Home.md"));
        assert_eq!(request.links(), links);
        assert_eq!(request.today(), "2026-12-21");
        assert_eq!(request.hour(), 9);
        assert!(request.plugin("missing").is_none());
    }

    #[test]
    fn typed_ids_are_shared_and_print_their_name() {
        let id = ViewId::from("demo.view");
        assert_eq!(id.as_str(), "demo.view");
        assert_eq!(id.to_string(), "demo.view");
        assert_eq!(id, ViewId::new("demo.view"));
        assert_eq!(CommandId::from(String::from("demo.run")).as_ref(), "demo.run");
    }

    #[test]
    fn specs_expose_typed_ids_without_changing_their_fields() {
        let command = CommandSpec::new("demo.run", "Run");
        assert_eq!(command.command_id().as_str(), "demo.run");
        let keybinding = KeybindingSpec { command: "demo.run".into(), key: "Ctrl+R".into(), when: None };
        assert_eq!(keybinding.command_id().as_str(), "demo.run");
        let view_spec = ViewSpec { id: "demo.view".into(), kind: "Table".into() };
        assert_eq!((view_spec.view_id().as_str(), view_spec.kind_id().as_str()), ("demo.view", "Table"));
        let setting = SettingSpec::new("demo.count", "Count", SettingValue::Number(1.0));
        assert_eq!(setting.setting_key().as_str(), "demo.count");
        let view = View { id: "demo.view".into(), slot: Slot::Statusbar, placement: Placement::End, body: ViewBody::Text("x".into()) };
        assert_eq!(view.view_id().as_str(), "demo.view");
        let event = ViewEvent { view: "demo.view".into(), hit: "go".into(), kind: ViewEventKind::Click };
        assert_eq!(event.view_id().as_str(), "demo.view");
    }

    #[test]
    fn setting_specs_validate_types_choices_and_ranges() {
        let mut choice = SettingSpec::new("demo.theme", "Theme", SettingValue::Text("light".into()));
        choice.choices = vec![
            SettingChoice { value: "light".into(), label: "Light".into() },
            SettingChoice { value: "dark".into(), label: "Dark".into() },
        ];
        choice.validate(&SettingValue::Text("dark".into())).unwrap();
        assert!(choice.validate(&SettingValue::Text("neon".into())).unwrap_err().contains("light, dark"));
        assert!(choice.validate(&SettingValue::Bool(true)).unwrap_err().contains("text"));

        let mut count = SettingSpec::new("demo.count", "Count", SettingValue::Number(2.0));
        count.min = Some(1.0);
        count.max = Some(5.0);
        count.validate(&SettingValue::Number(5.0)).unwrap();
        assert!(count.validate(&SettingValue::Number(0.5)).unwrap_err().contains("at least 1"));
        assert!(count.validate(&SettingValue::Number(6.0)).unwrap_err().contains("at most 5"));
        assert!(count.validate(&SettingValue::Text("2".into())).unwrap_err().contains("number"));

        let flag = SettingSpec::new("demo.flag", "Flag", SettingValue::Bool(false));
        flag.validate(&SettingValue::Bool(true)).unwrap();
        assert!(flag.validate(&SettingValue::Number(1.0)).unwrap_err().contains("true or false"));
    }

    #[test]
    fn show_if_matches_the_exact_typed_value() {
        let condition = SettingCondition {
            key: "demo.mode".into(),
            equals: SettingValue::Text("advanced".into()),
        };
        assert!(condition.matches(&SettingValue::Text("advanced".into())));
        assert!(!condition.matches(&SettingValue::Text("simple".into())));
        assert!(!condition.matches(&SettingValue::Bool(true)));
    }
}
