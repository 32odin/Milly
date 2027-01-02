//! Headless plugin host: manifests, registry, commands, events and settings.
//!
//! The kernel knows nothing about Masonry/vello or concrete features. It checks
//! the declared `api_version`, keeps one plugin per id and activates them in id
//! order, so one broken plugin cannot stop the others. Manifest permissions are
//! captured per plugin and applied while its commands run.

mod base_views;
mod command;
mod dataview;
mod documents;
mod editor;
mod event;
mod links;
mod lua;
mod notes;
mod renderer;
mod settings;
mod speech;
mod tasks;
mod vault;
mod views;

pub use base_views::BaseViewRegistry;
pub use command::CommandRegistry;
pub use dataview::result as dataview_result;
pub use documents::DocumentQueue;
pub use editor::{EditorQueue, TextEdit};
pub use event::EventRegistry;
pub use links::neighbor_links;
pub use lua::LuaPlugin;
pub use notes::scan as scan_notes;
pub use renderer::{RenderInputs, RendererRegistry};
pub use settings::{PluginSetting, PluginSettingValue, SecretRegistry, SettingsRegistry};
pub use speech::SpeechQueue;
pub use tasks::task_entries;
pub use vault::KernelVault;
pub use views::ViewRegistry;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use milly_api::{
    API_VERSION, Approximate, CommandRegistrar, CommandResult, DataviewResult, DocumentApi,
    EditorApi, Error, Event, EventBus, EventKind, EventOrigin, EventResult, Host, Log, Manifest,
    Permissions, Plugin, PluginId, RendererRegistrar, SecretsApi, SettingsApi, SettingValue,
    TextMeasure, TextMetrics, VaultApi, ViewRegistrar,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// How many host messages are kept; events keep arriving, so the log is bounded.
const RECENT: usize = 256;

/// Maximum depth of plugin-caused follow-up events before the host drops them.
const MAX_EVENT_CASCADE_DEPTH: u8 = 8;

/// Host implementation used at startup. It records plugin logs and events,
/// owns the command/event/settings registries and exposes the current vault
/// scope.
pub struct KernelHost {
    messages: Mutex<Vec<(Level, String)>>,
    notices: Vec<String>,
    views_changed: bool,
    commands: CommandRegistry,
    events: EventRegistry,
    settings: SettingsRegistry,
    secrets: SecretRegistry,
    renderers: RendererRegistry,
    base_views: BaseViewRegistry,
    editor: EditorQueue,
    speech: SpeechQueue,
    documents: DocumentQueue,
    views: ViewRegistry,
    measure: std::sync::Arc<dyn TextMeasure>,
    command_argument: Option<String>,
    emitting: bool,
    vault: Option<KernelVault>,
}

impl Default for KernelHost {
    fn default() -> Self {
        KernelHost::new(None)
    }
}

impl KernelHost {
    pub fn new(vault: Option<KernelVault>) -> Self {
        let base_views = BaseViewRegistry::new();
        let mut renderers = RendererRegistry::new();
        renderers.set_base_views(base_views.clone());
        KernelHost {
            messages: Mutex::new(Vec::new()),
            notices: Vec::new(),
            views_changed: false,
            commands: CommandRegistry::new(),
            events: EventRegistry::default(),
            settings: SettingsRegistry::default(),
            secrets: SecretRegistry::default(),
            renderers,
            base_views,
            editor: EditorQueue::new(),
            speech: SpeechQueue::new(),
            documents: DocumentQueue::new(),
            views: ViewRegistry::new(),
            measure: std::sync::Arc::new(Approximate),
            command_argument: None,
            emitting: false,
            vault,
        }
    }

    pub fn messages(&self) -> Vec<(Level, String)> {
        self.messages
            .lock()
            .map(|messages| messages.clone())
            .unwrap_or_default()
    }

    pub fn commands(&self) -> &CommandRegistry {
        &self.commands
    }

    /// Shared block-renderer registry; the app hands a clone to its editor
    /// resolver so fenced plugin blocks can draw.
    pub fn block_renderers(&self) -> &RendererRegistry {
        &self.renderers
    }

    /// Shared plugin tab registry (ADR-0067). Native reads tab specs and renders
    /// their scenes into main-area tabs.
    pub fn tab_renderers(&self) -> &RendererRegistry {
        &self.renderers
    }

    /// Tell renderers which plugins are active in this vault, with versions
    /// (ADR-0023, ADR-0036).
    pub fn set_active_plugins(&self, plugins: Vec<milly_api::ActivePlugin>) {
        self.renderers.set_active_plugins(plugins);
    }

    /// Shared editor queue: native sets the active note before a command and
    /// applies pending insertions afterwards.
    pub fn editor_queue(&self) -> EditorQueue {
        self.editor.clone()
    }

    /// Shared dictation queue; native sets `active` before a command and
    /// applies a requested toggle afterwards.
    pub fn speech_queue(&self) -> SpeechQueue {
        self.speech.clone()
    }

    /// Seed saved plugin settings before activation.
    pub fn seed_plugin_settings(&mut self, values: Vec<PluginSettingValue>) {
        self.settings.seed(values);
    }

    /// The setting rows for the settings UI.
    pub fn plugin_settings(&self) -> Vec<PluginSetting> {
        self.settings.snapshot()
    }

    /// Values to write to disk, including disabled plugins' saved entries.
    pub fn plugin_setting_values(&self) -> Vec<PluginSettingValue> {
        self.settings.persisted()
    }

    /// Change a setting from the UI after checking its owner.
    pub fn set_plugin_setting(
        &mut self,
        plugin: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), Error> {
        self.settings.set_owned(plugin, key, value)
    }

    /// Replace the app-level secret snapshot before plugin activation.
    pub fn replace_secrets(&mut self, values: BTreeMap<String, String>) {
        self.secrets.replace(values);
    }

    /// Update one app-level secret without rebuilding the plugin host.
    pub fn set_secret(&mut self, name: &str, value: Option<&str>) {
        self.secrets.set(name, value);
    }

    /// Native writes the settings file only after a real change and clears the
    /// flag once the write succeeds.
    pub fn settings_changed(&self) -> bool {
        self.settings.changed()
    }

    pub fn clear_settings_changed(&mut self) {
        self.settings.clear_changed();
    }

    /// Ask native to persist the settings snapshot even if only a secret
    /// reference changed.
    pub fn mark_settings_changed(&mut self) {
        self.settings.mark_changed();
    }

    /// Called by [`PluginRegistry::activate`] while a plugin registers its specs.
    pub(crate) fn set_settings_owner(&mut self, owner: Option<PluginId>) {
        self.set_current_owner(owner);
    }

    fn set_current_owner(&mut self, owner: Option<PluginId>) {
        self.commands.set_owner(owner.clone());
        self.settings.set_owner(owner.clone());
        let secret_owners = self.settings.secret_owners();
        self.secrets.set_owners(secret_owners);
        self.secrets.set_owner(owner);
    }

    /// Plugin-provided `.base` view types (ADR-0023), for renderer tests.
    #[cfg(test)]
    pub fn base_view_registry(&self) -> &BaseViewRegistry {
        &self.base_views
    }

    /// Shared document state; native publishes the active tab before a command
    /// and opens paths a plugin queued afterwards (ADR-0021).
    pub fn document_queue(&self) -> DocumentQueue {
        self.documents.clone()
    }

    /// Declarative plugin views; the native layer renders these in their slots.
    pub fn view_registry(&self) -> &ViewRegistry {
        &self.views
    }

    /// Route a click on a plugin view button to the plugins that subscribed.
    pub fn emit_view(&mut self, event: &milly_api::ViewEvent) {
        self.views.emit(event);
    }

    /// Install a font-backed measurer for plugin commands, blocks and tabs.
    pub fn set_text_measure(&mut self, measure: std::sync::Arc<dyn TextMeasure>) {
        self.renderers.set_measure(std::sync::Arc::clone(&measure));
        self.measure = measure;
    }

    pub fn vault_root(&self) -> Option<PathBuf> {
        self.vault.as_ref().map(KernelVault::root_path)
    }

    pub fn set_vault_root(&self, root: PathBuf) {
        if let Some(vault) = &self.vault {
            vault.set_root(root);
        }
    }

    /// Record and dispatch an app event. Emitted events are logged so the app
    /// log shows what plugins observe.
    pub fn emit(&mut self, kind: EventKind, path: Option<String>) {
        let mut event = Event::new(kind);
        if let Some(path) = path {
            event = event.with_path(path);
        }
        self.emit_event(event);
    }

    /// Record and dispatch an event envelope. A re-entrant emit during dispatch
    /// and any follow-up that repeats a cause already in its chain (or exceeds
    /// the cascade depth) are dropped with a warning instead of looping.
    pub fn emit_event(&mut self, event: Event) {
        let kind = event.kind;
        if self.emitting {
            self.push(
                Level::Warn,
                &format!("event {kind:?} ignored: re-entrant emit during dispatch"),
            );
            return;
        }
        if let Some(cause) = &event.cause {
            if cause.contains(kind, event.path.as_deref()) {
                self.push(
                    Level::Warn,
                    &format!(
                        "event {kind:?} dropped: cascade cycle ({:?} already in cause chain)",
                        kind
                    ),
                );
                return;
            }
            if cause.depth >= MAX_EVENT_CASCADE_DEPTH {
                self.push(
                    Level::Warn,
                    &format!("event {kind:?} dropped: cascade depth limit reached"),
                );
                return;
            }
        }
        let mut label = match (&event.path, &event.from) {
            (Some(path), Some(from)) => format!("event {kind:?}: {from} -> {path}"),
            (Some(path), None) => format!("event {kind:?}: {path}"),
            (None, _) => format!("event {kind:?}"),
        };
        if event.origin != EventOrigin::App || event.cause.is_some() {
            label.push_str(&format!(" [origin={}", event.origin.as_str()));
            if let Some(cause) = &event.cause {
                label.push_str(&format!("; cause={:?}@{}", cause.kind, cause.depth));
            }
            label.push(']');
        }
        self.push(Level::Info, &label);

        self.emitting = true;
        self.events.emit(&event);
        let mut actions = self.events.take_actions(kind);
        let mut results = Vec::with_capacity(actions.len());
        let mut panicked = false;
        for (_, permissions, handler) in &mut actions {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                handler(&event)
            }));
            match result {
                Ok(result) => results.push((permissions.clone(), result)),
                Err(_) => panicked = true,
            }
        }
        self.events.restore_actions(kind, actions);
        if panicked {
            self.push(Level::Error, "plugin event handler panicked");
        }
        // Apply handler results only after every callback has returned, so no
        // plugin observes another handler's mutation during dispatch.
        for (permissions, result) in results {
            self.apply_event_result(&permissions, result);
        }
        self.emitting = false;
    }

    /// Messages an event handler wants the app to show. The native layer drains
    /// them after `emit`; the log keeps the full history.
    pub fn take_notices(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notices)
    }

    /// Whether an event updated a registered view; native rebuilds the UI once
    /// at a safe point instead of inside the event callback.
    pub fn take_views_changed(&mut self) -> bool {
        std::mem::take(&mut self.views_changed)
    }

    fn apply_event_result(&mut self, permissions: &Permissions, result: EventResult) {
        if let Some(message) = result.message {
            self.push(Level::Info, &message);
            self.notices.push(message);
            if self.notices.len() > 64 {
                self.notices.drain(..self.notices.len() - 64);
            }
        }
        if let Some(open) = result.open {
            let _ = self.documents.open(&open);
        }
        if let Some(update) = result.view_update {
            if self.views.update(&update.id, update.body) {
                self.views_changed = true;
            }
        }
        if result.insert.is_none() && result.replace.is_none() {
            return;
        }
        if !permissions.vault_write {
            self.push(
                Level::Warn,
                "event edit ignored: the plugin does not declare vault_write",
            );
            return;
        }
        let previous = self.editor.set_allowed(permissions.vault_write);
        if let Some(text) = result.insert {
            self.editor.insert_text(&text);
        }
        if let Some(replace) = result.replace {
            self.editor
                .replace_range(replace.start..replace.end, &replace.text);
        }
        self.editor.set_allowed(previous);
    }

    /// Run a registered command. The entry is taken out of the map while it
    /// runs, so the callback can borrow the host (commands/vault/log) safely.
    /// The owning plugin's manifest permissions apply for the duration and are
    /// withdrawn afterwards.
    pub fn run(&mut self, id: &str) -> Option<Result<CommandResult, Error>> {
        self.run_with_argument(id, None)
    }

    /// Run a command with the argument carried by a `command:<id>|<arg>` scene
    /// hit (ADR-0075). The argument is visible through [`Host::command_argument`]
    /// while availability checks and the command callback run.
    pub fn run_with_argument(
        &mut self,
        id: &str,
        argument: Option<&str>,
    ) -> Option<Result<CommandResult, Error>> {
        let mut entry = self.commands.take(id)?;
        self.command_argument = argument.map(str::to_owned);
        if !self.check_entry(&mut entry) {
            self.command_argument = None;
            self.commands.put(entry.spec.id.clone(), entry);
            return Some(Err(Error::Activation(
                "command is not available in this context".into(),
            )));
        }
        self.apply_permissions(entry.permissions.clone());
        self.set_current_owner(entry.owner.clone());
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            (entry.run)(self)
        }));
        let denied = self.editor.take_denied();
        self.command_argument = None;
        self.set_current_owner(None);
        self.apply_permissions(Permissions::default());
        self.commands.put(entry.spec.id.clone(), entry);
        if denied > 0 {
            self.push(
                Level::Warn,
                "command edit ignored: the plugin does not declare vault_write",
            );
        }
        match outcome {
            Ok(result) => Some(result),
            Err(_) => {
                self.push(Level::Error, "plugin command panicked");
                Some(Err(Error::Activation("plugin command panicked".into())))
            }
        }
    }

    /// Whether a registered command can run in the current context: commands
    /// without a predicate are always available, otherwise the owning plugin's
    /// predicate is evaluated with its permissions and owner applied.
    pub fn available(&mut self, id: &str) -> bool {
        let Some(mut entry) = self.commands.take(id) else {
            return false;
        };
        let available = self.check_entry(&mut entry);
        self.commands.put(entry.spec.id.clone(), entry);
        available
    }

    fn check_entry(&mut self, entry: &mut crate::command::CommandEntry) -> bool {
        self.apply_permissions(entry.permissions.clone());
        self.set_current_owner(entry.owner.clone());
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            match &mut entry.check {
                Some(check) => check(self),
                None => true,
            }
        }));
        self.set_current_owner(None);
        self.apply_permissions(Permissions::default());
        match outcome {
            Ok(available) => available,
            Err(_) => {
                self.push(Level::Error, "plugin command check panicked");
                false
            }
        }
    }

    fn apply_permissions(&mut self, permissions: Permissions) {
        if let Some(vault) = &self.vault {
            vault.set_permissions(permissions.clone());
        }
        self.commands.set_permissions(permissions.clone());
        self.renderers.set_permissions(permissions.clone());
        self.speech.set_allowed(permissions.microphone);
        self.editor.set_allowed(permissions.vault_write);
    }

    fn push(&self, level: Level, message: &str) {
        if let Ok(mut messages) = self.messages.lock() {
            messages.push((level, message.to_owned()));
            if messages.len() > RECENT {
                let excess = messages.len() - RECENT;
                messages.drain(..excess);
            }
        }
    }
}

impl Log for KernelHost {
    fn info(&self, message: &str) {
        self.push(Level::Info, message);
    }

    fn warn(&self, message: &str) {
        self.push(Level::Warn, message);
    }

    fn error(&self, message: &str) {
        self.push(Level::Error, message);
    }
}

impl Host for KernelHost {
    fn log(&self) -> &dyn Log {
        self
    }

    fn commands(&mut self) -> Option<&mut dyn CommandRegistrar> {
        Some(&mut self.commands)
    }

    fn vault(&mut self) -> Option<&mut dyn VaultApi> {
        self.vault.as_mut().map(|vault| vault as &mut dyn VaultApi)
    }

    fn events(&mut self) -> Option<&mut dyn EventBus> {
        Some(&mut self.events)
    }

    fn settings(&mut self) -> Option<&mut dyn SettingsApi> {
        Some(&mut self.settings)
    }

    fn secrets(&mut self) -> Option<&mut dyn SecretsApi> {
        let secret_owners = self.settings.secret_owners();
        self.secrets.set_owners(secret_owners);
        Some(&mut self.secrets)
    }

    fn renderers(&mut self) -> Option<&mut dyn RendererRegistrar> {
        Some(&mut self.renderers)
    }

    fn base_views(&mut self) -> Option<&mut dyn milly_api::BaseViewRegistrar> {
        Some(&mut self.base_views)
    }

    fn editor(&mut self) -> Option<&mut dyn milly_api::EditorApi> {
        Some(&mut self.editor)
    }

    fn git(&mut self) -> Option<&mut dyn milly_api::GitApi> {
        self.vault.as_mut().map(|vault| vault as &mut dyn milly_api::GitApi)
    }

    fn speech(&mut self) -> Option<&mut dyn milly_api::SpeechApi> {
        Some(&mut self.speech)
    }

    fn documents(&mut self) -> Option<&mut dyn milly_api::DocumentApi> {
        Some(&mut self.documents)
    }

    fn views(&mut self) -> Option<&mut dyn milly_api::ViewRegistrar> {
        Some(&mut self.views)
    }

    fn tabs(&mut self) -> Option<&mut dyn milly_api::TabRegistrar> {
        Some(&mut self.renderers)
    }

    fn command_argument(&self) -> Option<&str> {
        self.command_argument.as_deref()
    }

    fn measure_text(&self, text: &str, size: f32, max_width: Option<f64>) -> TextMetrics {
        self.measure.measure_text(text, size, max_width)
    }

    fn dataview(&mut self, query: &str) -> Result<DataviewResult, Error> {
        self.vault
            .as_ref()
            .ok_or_else(|| Error::Query("no vault is open".into()))?
            .dataview(query)
    }
}

struct Registered {
    manifest: Manifest,
    plugin: Box<dyn Plugin>,
}

#[derive(Default)]
pub struct PluginRegistry {
    plugins: BTreeMap<PluginId, Registered>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        PluginRegistry::default()
    }

    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// Ids of the registered plugins, in activation order.
    pub fn ids(&self) -> impl Iterator<Item = &PluginId> {
        self.plugins.keys()
    }

    /// Manifests of the registered plugins, for lock/version checks.
    pub fn manifests(&self) -> impl Iterator<Item = &Manifest> {
        self.plugins.values().map(|registered| &registered.manifest)
    }

    /// Register a plugin for this API version. The manifest id must match the
    /// plugin id and ids must be unique.
    pub fn register(&mut self, manifest: Manifest, plugin: Box<dyn Plugin>) -> Result<(), Error> {
        manifest.check(API_VERSION)?;
        let id = plugin.id();
        if id.as_str() != manifest.id {
            return Err(Error::Manifest(format!(
                "plugin id {id} does not match manifest id {}",
                manifest.id
            )));
        }
        if self.plugins.contains_key(&id) {
            return Err(Error::Manifest(format!("duplicate plugin {id}")));
        }
        self.plugins.insert(id, Registered { manifest, plugin });
        Ok(())
    }

    /// Activate every registered plugin in id order. Each plugin sees only the
    /// permissions from its own manifest. Errors are returned per plugin;
    /// activation continues after a failure.
    /// Let plugins release host-owned state before the registry/host is dropped.
    pub fn deactivate(&mut self, host: &mut KernelHost) {
        for (id, registered) in self.plugins.iter_mut() {
            host.apply_permissions(registered.manifest.permissions.clone());
            host.set_settings_owner(Some(id.clone()));
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                registered.plugin.deactivate(host);
            }));
            host.set_settings_owner(None);
            if outcome.is_err() {
                host.log().error(&format!("plugin {id} panicked during deactivation"));
            }
        }
        host.apply_permissions(Permissions::default());
    }

    pub fn activate(&mut self, host: &mut KernelHost) -> Vec<(PluginId, Result<(), Error>)> {
        self.plugins
            .iter_mut()
            .map(|(id, registered)| {
                host.apply_permissions(registered.manifest.permissions.clone());
                host.set_settings_owner(Some(id.clone()));
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    registered.plugin.activate(host)
                }))
                .unwrap_or_else(|_| {
                    Err(Error::Activation(format!(
                        "plugin {id} panicked during activation"
                    )))
                });
                host.set_settings_owner(None);
                host.apply_permissions(Permissions::default());
                (id.clone(), result)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    use milly_api::{CommandSpec, SettingSpec, SettingValue, Subscription};

    struct TestPlugin {
        id: &'static str,
        fail: bool,
    }

    impl Plugin for TestPlugin {
        fn id(&self) -> PluginId {
            PluginId::from(self.id)
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            host.log().info(&format!("{} active", self.id));
            if self.fail {
                Err(Error::Activation(format!("{} failed", self.id)))
            } else {
                Ok(())
            }
        }
    }

    struct CommandPlugin;

    impl Plugin for CommandPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("cmd.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            let run = Box::new(|host: &mut dyn Host| {
                host.log().info("command ran");
                Ok(CommandResult::message("done"))
            });
            let subscription: Subscription = commands.register(
                CommandSpec::new("cmd.run", "Run"),
                run,
            );
            assert!(subscription.id() > 0);
            Ok(())
        }
    }

    struct WritePlugin;

    impl Plugin for WritePlugin {
        fn id(&self) -> PluginId {
            PluginId::from("write.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            commands.register(
                CommandSpec::new("write.note", "Write"),
                Box::new(|host| {
                    let vault = host
                        .vault()
                        .ok_or_else(|| Error::Vault("no vault".into()))?;
                    let path = vault.create_note("Заметка", "текст")?;
                    Ok(CommandResult::open(path))
                }),
            );
            Ok(())
        }
    }

    struct SettingsPlugin;
    impl Plugin for SettingsPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("settings.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let settings = host
                .settings()
                .ok_or_else(|| Error::Activation("no settings".into()))?;
            settings.register(SettingSpec::new(
                "demo.value",
                "Demo value",
                SettingValue::Text("zero".into()),
            ));
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            commands.register(
                CommandSpec::new("settings.write", "Write setting"),
                Box::new(|host| {
                    host.settings()
                        .ok_or_else(|| Error::Settings("no settings".into()))?
                        .set("demo.value", SettingValue::Text("one".into()))?;
                    Ok(CommandResult::message("setting written"))
                }),
            );
            Ok(())
        }
    }

    struct IntruderPlugin;

    impl Plugin for IntruderPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("intruder.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            commands.register(
                CommandSpec::new("intruder.write", "Write another setting"),
                Box::new(|host| {
                    host.settings()
                        .ok_or_else(|| Error::Settings("no settings".into()))?
                        .set("demo.value", SettingValue::Text("hacked".into()))?;
                    Ok(CommandResult::message("written"))
                }),
            );
            Ok(())
        }
    }

    struct RenderPlugin;

    impl Plugin for RenderPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("render.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let renderers = host
                .renderers()
                .ok_or_else(|| Error::Activation("no renderers".into()))?;
            renderers.register_block(
                "demo".into(),
                Arc::new(|request| {
                    let mut scene = milly_api::Scene::new();
                    scene.push(milly_api::SceneItem::Rect {
                        rect: milly_api::Rect::new(
                            0.0,
                            0.0,
                            request.width(),
                            f64::from(request.font_size()),
                        ),
                        radius: 0.0,
                        fill: None,
                        stroke: None,
                    });
                    Some(scene)
                }),
            );
            Ok(())
        }
    }

    struct NotesPlugin;

    impl Plugin for NotesPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("notes.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let renderers = host
                .renderers()
                .ok_or_else(|| Error::Activation("no renderers".into()))?;
            renderers.register_block_with(
                "base".into(),
                milly_api::BlockNeeds {
                    notes: true,
                    dataview: false,
                    tasks: false,
                    links: false,
                },
                Arc::new(|request| {
                    request.notes().first()?;
                    Some(milly_api::Scene::new())
                }),
            );
            Ok(())
        }
    }

    struct EditorPlugin;

    impl Plugin for EditorPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("editor.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            commands.register(
                CommandSpec::new("editor.insert", "Insert"),
                Box::new(|host| {
                    host.editor()
                        .ok_or_else(|| Error::Editor("no editor".into()))?
                        .insert_text("from a plugin");
                    Ok(CommandResult::message("inserted"))
                }),
            );
            Ok(())
        }
    }

    struct PanicOncePlugin {
        fired: Arc<AtomicBool>,
    }

    impl Plugin for PanicOncePlugin {
        fn id(&self) -> PluginId {
            PluginId::from("panic.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            let fired = Arc::clone(&self.fired);
            commands.register(
                CommandSpec::new("panic.once", "Panic once"),
                Box::new(move |_| {
                    if !fired.swap(true, Ordering::SeqCst) {
                        panic!("plugin callback boom");
                    }
                    Ok(CommandResult::message("recovered"))
                }),
            );
            Ok(())
        }
    }

    struct SpeechPlugin;

    impl Plugin for SpeechPlugin {
        fn id(&self) -> PluginId {
            PluginId::from("speech.plugin")
        }

        fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
            let commands = host
                .commands()
                .ok_or_else(|| Error::Activation("no commands".into()))?;
            commands.register(
                CommandSpec::new("speech.toggle", "Toggle"),
                Box::new(|host| {
                    if host
                        .speech()
                        .ok_or_else(|| Error::Speech("no speech".into()))?
                        .control(milly_api::SpeechAction::Toggle)
                    {
                        Ok(CommandResult::message("toggled"))
                    } else {
                        Err(Error::Speech("microphone permission is missing".into()))
                    }
                }),
            );
            Ok(())
        }
    }

    fn manifest(id: &str) -> Manifest {
        manifest_with(id, "")
    }

    fn manifest_with(id: &str, extra: &str) -> Manifest {
        Manifest::parse(&format!(
            "id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1\"\napi_version = {API_VERSION}\n{extra}"
        ))
        .unwrap()
    }

    fn plugin(id: &'static str) -> Box<dyn Plugin> {
        Box::new(TestPlugin { id, fail: false })
    }

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    fn test_vault() -> (PathBuf, Arc<aquilum_core::Core>, KernelVault) {
        let directory = std::env::temp_dir().join(format!(
            "milly-kernel-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&directory);
        let root = directory.join("vault");
        let data = directory.join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        let core = aquilum_core::Core::open(&data, Arc::new(|_| {}));
        (directory, Arc::clone(&core), KernelVault::new(core, root))
    }

    #[test]
    fn plugins_activate_in_id_order_and_log_through_the_host() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("b.plugin"), plugin("b.plugin"))
            .unwrap();
        registry
            .register(manifest("a.plugin"), plugin("a.plugin"))
            .unwrap();
        let mut host = KernelHost::default();

        let activated = registry.activate(&mut host);

        assert_eq!(
            activated
                .iter()
                .map(|(id, _)| id.as_str())
                .collect::<Vec<_>>(),
            ["a.plugin", "b.plugin"]
        );
        assert!(activated.iter().all(|(_, result)| result.is_ok()));
        assert_eq!(registry.len(), 2);
        assert!(
            host.messages()
                .iter()
                .any(|(level, message)| *level == Level::Info && message == "a.plugin active")
        );
    }

    #[test]
    fn one_failing_plugin_does_not_stop_the_others() {
        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest("a.fail"),
                Box::new(TestPlugin {
                    id: "a.fail",
                    fail: true,
                }),
            )
            .unwrap();
        registry.register(manifest("b.ok"), plugin("b.ok")).unwrap();
        let mut host = KernelHost::default();

        let activated = registry.activate(&mut host);

        assert!(
            matches!(&activated[0].1, Err(Error::Activation(message)) if message == "a.fail failed")
        );
        assert!(activated[1].1.is_ok());
        assert!(
            host.messages()
                .iter()
                .any(|(level, message)| *level == Level::Info && message == "b.ok active")
        );
    }

    #[test]
    fn a_foreign_api_version_is_rejected_before_registration() {
        let mut registry = PluginRegistry::new();
        let mut foreign = manifest("x.plugin");
        foreign.api_version = API_VERSION + 1;
        assert!(matches!(
            registry.register(foreign, plugin("x.plugin")),
            Err(Error::ApiVersion { found, .. }) if found == API_VERSION + 1
        ));
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn the_manifest_id_must_match_and_ids_are_unique() {
        let mut registry = PluginRegistry::new();
        assert!(matches!(
            registry.register(manifest("a.one"), plugin("b.one")),
            Err(Error::Manifest(_))
        ));
        registry
            .register(manifest("a.one"), plugin("a.one"))
            .unwrap();
        assert!(matches!(
            registry.register(manifest("a.one"), plugin("a.one")),
            Err(Error::Manifest(_))
        ));
    }

    #[test]
    fn vault_exists_requires_vault_read_permission() {
        let (directory, core, vault) = test_vault();
        let root = vault.root_path();
        std::fs::write(root.join("note.md"), "x").unwrap();

        assert!(
            !milly_api::VaultApi::exists(&vault, "note.md"),
            "exists leaked metadata without vault_read"
        );
        vault.set_permissions(Permissions {
            vault_read: true,
            ..Permissions::default()
        });
        assert!(milly_api::VaultApi::exists(&vault, "note.md"));

        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(unix)]
    fn make_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
        std::os::unix::fs::symlink(target, link).is_ok()
    }

    #[cfg(windows)]
    fn make_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
        std::os::windows::fs::symlink_file(target, link).is_ok()
    }

    #[cfg(not(any(unix, windows)))]
    fn make_file_symlink(_target: &std::path::Path, _link: &std::path::Path) -> bool {
        false
    }

    #[test]
    fn vault_paths_do_not_follow_symlinks_outside_the_scope() {
        let (directory, core, mut vault) = test_vault();
        let root = vault.root_path();
        let outside = directory.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret.md"), "outside-secret").unwrap();
        std::fs::write(root.join("inside.md"), "inside").unwrap();
        let escape = root.join("escape.md");
        if !make_file_symlink(&outside.join("secret.md"), &escape) {
            core.shutdown();
            let _ = std::fs::remove_dir_all(&directory);
            return;
        }
        let good = root.join("good.md");
        let _ = make_file_symlink(&root.join("inside.md"), &good);
        let dangling = root.join("dangling.md");
        let dangling_made = make_file_symlink(&outside.join("new.md"), &dangling);

        vault.set_permissions(Permissions {
            vault_read: true,
            vault_write: true,
            ..Permissions::default()
        });
        assert!(
            milly_api::VaultApi::read(&vault, "escape.md").is_err(),
            "read followed a symlink outside the scope"
        );
        assert!(!milly_api::VaultApi::exists(&vault, "escape.md"));
        assert!(
            milly_api::VaultApi::write(&mut vault, "escape.md", "changed", None).is_err(),
            "write followed a symlink outside the scope"
        );
        assert_eq!(
            std::fs::read_to_string(outside.join("secret.md")).unwrap(),
            "outside-secret"
        );
        assert_eq!(
            milly_api::VaultApi::read(&vault, "inside.md").unwrap(),
            "inside"
        );
        if good.exists() {
            assert_eq!(
                milly_api::VaultApi::read(&vault, "good.md").unwrap(),
                "inside"
            );
        }
        if dangling_made {
            assert!(milly_api::VaultApi::write(&mut vault, "dangling.md", "x", None).is_err());
            assert!(!outside.join("new.md").exists());
        }

        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_plugin_command_is_registered_and_runs_through_the_host() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("cmd.plugin"), Box::new(CommandPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        assert_eq!(host.commands().list()[0].id.as_str(), "cmd.run");
        let result = host.run("cmd.run").unwrap().unwrap();
        assert_eq!(result.message.as_deref(), Some("done"));
        assert!(
            host.messages()
                .iter()
                .any(|(_, message)| message == "command ran")
        );
        assert_eq!(
            host.commands().len(),
            1,
            "команда возвращена в реестр после запуска"
        );
    }

    #[test]
    fn stale_plugin_writes_are_rejected_and_can_be_forced() {
        let (directory, core, mut vault) = test_vault();
        let root = vault.root_path();
        vault.set_permissions(Permissions {
            vault_read: true,
            vault_write: true,
            ..Permissions::default()
        });
        let relative = vault.create_note("Versioned", "A").unwrap();
        let base = vault.read_versioned(&relative).unwrap();
        assert_eq!(base.text, "A");

        std::fs::write(root.join(&relative), "B").unwrap();
        assert!(
            vault.write(&relative, "C", Some(&base.hash)).is_err(),
            "stale hash must not overwrite a newer revision"
        );
        assert_eq!(std::fs::read_to_string(root.join(&relative)).unwrap(), "B");

        assert!(
            vault.write(&relative, "C", None).is_err(),
            "existing files require the current hash"
        );
        let current = vault.read_versioned(&relative).unwrap();
        assert_eq!(current.text, "B");
        vault
            .write(&relative, "C", Some(&current.hash))
            .unwrap();
        assert_eq!(vault.read(&relative).unwrap(), "C");

        vault.write_force(&relative, "D").unwrap();
        assert_eq!(vault.read(&relative).unwrap(), "D");
        vault.write("new.md", "N", None).unwrap();
        assert_eq!(vault.read("new.md").unwrap(), "N");

        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn the_kernel_vault_creates_reads_writes_and_numbers_names() {
        let (directory, core, mut vault) = test_vault();
        let root = vault.root_path();
        vault.set_permissions(Permissions {
            vault_read: true,
            vault_write: true,
            ..Permissions::default()
        });

        let first = vault.create_note("День", "# День\n").unwrap();
        assert_eq!(first, "День.md");
        let version = vault.read_versioned("День.md").unwrap();
        vault
            .write("День.md", "изменено", Some(&version.hash))
            .unwrap();
        assert_eq!(vault.read("День.md").unwrap(), "изменено");
        let second = vault.create_note("День", "x").unwrap();
        assert_eq!(second, "День (1).md");
        assert!(vault.read("../escape.md").is_err());
        assert!(vault.write(".milly/vault.toml", "x", None).is_err());
        assert!(vault.write("sub/.milly/plugins.lock", "x", None).is_err());
        assert!(vault.read(".milly/plugin-settings.json").is_err());
        assert!(!root.join(".milly/vault.toml").exists());
        assert!(root.join("День.md").is_file());
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_plugin_without_vault_write_cannot_create_a_note() {
        let (directory, core, vault) = test_vault();
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("write.plugin"), Box::new(WritePlugin))
            .unwrap();
        let mut host = KernelHost::new(Some(vault));
        registry.activate(&mut host);

        let error = host.run("write.note").unwrap().unwrap_err();

        assert!(
            matches!(&error, Error::Vault(message) if message.contains("vault_write")),
            "{error}"
        );
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_manifest_permission_lasts_only_for_the_command_it_belongs_to() {
        let (directory, core, vault) = test_vault();
        let root = vault.root_path();
        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest_with("write.plugin", "[permissions]\nvault_write = true\n"),
                Box::new(WritePlugin),
            )
            .unwrap();
        let mut host = KernelHost::new(Some(vault));
        registry.activate(&mut host);

        let result = host.run("write.note").unwrap().unwrap();

        assert_eq!(result.open.as_deref(), Some("Заметка.md"));
        assert!(root.join("Заметка.md").is_file());
        let after =
            milly_api::VaultApi::create_note(host.vault.as_mut().unwrap(), "После", "текст");
        assert!(after.is_err(), "права не должны оставаться после команды");
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn emitted_events_reach_the_log() {
        let mut host = KernelHost::default();
        host.emit(EventKind::NoteOpened, Some("a.md".into()));
        assert!(
            host.messages().iter().any(
                |(level, message)| *level == Level::Info && message == "event NoteOpened: a.md"
            )
        );
    }

    #[test]
    fn plugin_settings_start_at_the_default_and_change_through_a_command() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("settings.plugin"), Box::new(SettingsPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        assert_eq!(
            milly_api::SettingsApi::get(&host.settings, "demo.value"),
            Some(SettingValue::Text("zero".into()))
        );
        host.run("settings.write").unwrap().unwrap();
        assert_eq!(
            milly_api::SettingsApi::get(&host.settings, "demo.value"),
            Some(SettingValue::Text("one".into()))
        );
    }

    #[test]
    fn a_command_cannot_change_another_plugins_setting() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("settings.plugin"), Box::new(SettingsPlugin))
            .unwrap();
        registry
            .register(manifest("intruder.plugin"), Box::new(IntruderPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        let result = host.run("intruder.write").unwrap();
        assert!(
            result.is_err(),
            "a command must not change another plugin's setting"
        );
        assert_eq!(
            milly_api::SettingsApi::get(&host.settings, "demo.value"),
            Some(SettingValue::Text("zero".into()))
        );
    }

    #[test]
    fn a_plugin_can_subscribe_to_events_through_the_host() {
        let mut host = KernelHost::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        host.events().unwrap().subscribe(
            EventKind::WorkspaceChanged,
            Box::new(move |event| sink.lock().unwrap().push(event.path.clone())),
        );

        host.emit(EventKind::NoteOpened, Some("ignored.md".into()));
        host.emit(EventKind::WorkspaceChanged, Some("vault".into()));

        assert_eq!(*seen.lock().unwrap(), [Some("vault".to_owned())]);
    }

    #[test]
    fn event_actions_queue_edits_and_open_documents() {
        let mut host = KernelHost::default();
        host.events().unwrap().subscribe_actions(
            EventKind::NoteOpened,
            Permissions {
                vault_write: true,
                ..Permissions::default()
            },
            Box::new(|_| EventResult {
                message: Some("from event".into()),
                open: Some("b.md".into()),
                insert: Some("hello".into()),
                replace: Some(milly_api::EventReplace {
                    start: 0,
                    end: 0,
                    text: "!".into(),
                }),
                ..EventResult::default()
            }),
        );

        host.emit(EventKind::NoteOpened, Some("a.md".into()));

        assert_eq!(
            host.editor_queue().take(),
            [
                TextEdit::Insert("hello".into()),
                TextEdit::Replace {
                    range: 0..0,
                    text: "!".into()
                },
            ]
        );
        assert_eq!(host.document_queue().take_open(), ["b.md"]);
        assert_eq!(host.take_notices(), ["from event"]);
        assert!(host.messages().iter().any(|(_, message)| message == "from event"));
    }

    #[test]
    fn event_origin_and_cause_reach_observers_and_cycles_are_dropped() {
        let mut host = KernelHost::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        host.events().unwrap().subscribe(
            EventKind::NoteOpened,
            Box::new(move |event| {
                sink.lock().unwrap().push((
                    event.path.clone(),
                    event.origin,
                    event.cause.as_ref().map(|cause| (cause.kind, cause.depth)),
                ));
            }),
        );
        let sink = Arc::clone(&seen);
        host.events().unwrap().subscribe(
            EventKind::NoteSaved,
            Box::new(move |event| {
                sink.lock().unwrap().push((
                    event.path.clone(),
                    event.origin,
                    event.cause.as_ref().map(|cause| (cause.kind, cause.depth)),
                ));
            }),
        );

        let parent = Event::new(EventKind::NoteOpened).with_path("a.md");
        host.emit_event(parent.clone());
        host.emit_event(
            Event::new(EventKind::NoteSaved)
                .with_path("a.md")
                .caused_by(&parent),
        );
        assert_eq!(
            *seen.lock().unwrap(),
            [
                (Some("a.md".to_owned()), EventOrigin::App, None),
                (
                    Some("a.md".to_owned()),
                    EventOrigin::Plugin,
                    Some((EventKind::NoteOpened, 1))
                ),
            ]
        );

        host.emit_event(
            Event::new(EventKind::NoteOpened)
                .with_path("a.md")
                .caused_by(&parent),
        );
        assert_eq!(seen.lock().unwrap().len(), 2, "a repeated cause stops the cascade");
        assert!(host.messages().iter().any(
            |(level, message)| *level == Level::Warn && message.contains("cascade cycle")
        ));
    }

    #[test]
    fn event_cascade_depth_and_reentrant_emit_are_stopped() {
        let mut host = KernelHost::default();
        let mut last = Event::new(EventKind::WorkspaceChanged).with_path("root");
        for index in 0..MAX_EVENT_CASCADE_DEPTH {
            last = Event::new(EventKind::SettingsChanged)
                .with_path(format!("step-{index}.md"))
                .caused_by(&last);
        }
        host.emit_event(last);
        assert!(host.messages().iter().any(
            |(level, message)| *level == Level::Warn && message.contains("cascade depth limit")
        ));

        host.emitting = true;
        host.emit(EventKind::NoteOpened, Some("nest.md".into()));
        host.emitting = false;
        assert!(host.messages().iter().any(
            |(level, message)| *level == Level::Warn && message.contains("re-entrant emit")
        ));
        assert!(
            !host
                .messages()
                .iter()
                .any(|(_, message)| message == "event NoteOpened: nest.md")
        );
    }

    #[test]
    fn event_edits_are_rejected_without_vault_write() {
        let mut host = KernelHost::default();
        host.events().unwrap().subscribe_actions(
            EventKind::NoteSaved,
            Permissions::default(),
            Box::new(|_| EventResult {
                message: Some("seen".into()),
                insert: Some("nope".into()),
                ..EventResult::default()
            }),
        );

        host.emit(EventKind::NoteSaved, None);

        assert!(host.editor_queue().take().is_empty(), "event edit bypassed vault_write");
        assert_eq!(host.take_notices(), ["seen"]);
        assert!(host.messages().iter().any(
            |(level, message)| *level == Level::Warn && message.contains("vault_write")
        ));
    }

    #[test]
    fn a_plugin_block_renderer_receives_the_fence_and_draws() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("render.plugin"), Box::new(RenderPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        let renderers = host.block_renderers();
        assert!(renderers.can_render("DEMO"));
        let scene = renderers
            .render("demo", "body", 120.0, 14.0, &[], None)
            .unwrap();
        assert!(matches!(
            &scene.items[0],
            milly_api::SceneItem::Rect { rect, .. } if rect.width == 120.0 && rect.height == 14.0
        ));
        assert!(
            renderers
                .render("missing", "", 10.0, 10.0, &[], None)
                .is_none()
        );
    }

    struct FixedMeasure;

    impl TextMeasure for FixedMeasure {
        fn measure_text(&self, _text: &str, _size: f32, _max_width: Option<f64>) -> TextMetrics {
            TextMetrics {
                width: 42.0,
                height: 7.0,
            }
        }
    }

    #[test]
    fn the_host_measures_text_and_accepts_a_font_backed_measurer() {
        let mut host = KernelHost::default();
        let fallback = host.measure_text("ab", 10.0, None);
        assert!((fallback.width - 12.0).abs() < f64::EPSILON);

        host.set_text_measure(Arc::new(FixedMeasure));
        assert_eq!(
            host.measure_text("anything", 10.0, None),
            TextMetrics {
                width: 42.0,
                height: 7.0
            }
        );
    }

    #[test]
    fn the_vault_lists_markdown_notes_with_frontmatter_fields() {
        let (directory, core, vault) = test_vault();
        let root = vault.root_path();
        std::fs::create_dir_all(root.join("Books")).unwrap();
        std::fs::write(
            root.join("Books/a.md"),
            "---\ntype: book\ntags:\n  - fiction\nrating: 4.5\n---\nbody",
        )
        .unwrap();
        std::fs::write(root.join("b.md"), "no frontmatter").unwrap();
        std::fs::write(root.join("skip.txt"), "not a note").unwrap();
        vault.set_permissions(Permissions {
            vault_read: true,
            ..Permissions::default()
        });

        let notes = vault.notes().unwrap();

        assert_eq!(notes.len(), 2);
        let book = notes.iter().find(|note| note.path == "Books/a.md").unwrap();
        assert_eq!(book.title, "a");
        let value = |key: &str| {
            book.fields
                .iter()
                .find(|field| field.key == key)
                .map(|field| field.value.clone())
        };
        assert_eq!(
            value("type"),
            Some(milly_api::FieldValue::Text("book".into()))
        );
        assert_eq!(
            value("tags"),
            Some(milly_api::FieldValue::List(vec!["fiction".into()]))
        );
        assert_eq!(value("rating"), Some(milly_api::FieldValue::Number(4.5)));
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn listing_notes_requires_vault_read() {
        let (directory, core, vault) = test_vault();
        assert!(
            matches!(vault.notes(), Err(Error::Vault(message)) if message.contains("vault_read"))
        );
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn git_operations_require_git_permission_and_record_a_journal() {
        use milly_api::GitApi;
        let (directory, core, mut vault) = test_vault();
        assert!(matches!(
            vault.status(),
            Err(Error::Vault(message)) if message.contains("git permission")
        ));
        vault.set_permissions(milly_api::Permissions {
            git: true,
            ..Default::default()
        });
        let result = vault.status();
        assert!(result.is_err(), "a plain temp folder is not a git repository");
        let journal = core.data_dir().join("git-journal.jsonl");
        let text = std::fs::read_to_string(&journal).expect("git audit journal");
        assert!(text.contains("\"op\":\"status\""));
        assert!(text.contains("\"ok\":false"));
        assert!(KernelHost::new(Some(vault)).git().is_some());
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_plugin_command_can_insert_text_into_the_queue() {
        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest_with("editor.plugin", "[permissions]\nvault_write = true\n"),
                Box::new(EditorPlugin),
            )
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        host.editor_queue().set_note(Some("C:/vault/a.md".into()));

        let result = host.run("editor.insert").unwrap().unwrap();

        assert_eq!(result.message.as_deref(), Some("inserted"));
        assert_eq!(
            host.editor_queue().take(),
            [crate::TextEdit::Insert("from a plugin".into())]
        );
    }

    #[test]
    fn a_plugin_command_without_vault_write_cannot_insert_text() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("editor.plugin"), Box::new(EditorPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        host.editor_queue().set_note(Some("C:/vault/a.md".into()));

        let result = host.run("editor.insert").unwrap().unwrap();

        assert_eq!(result.message.as_deref(), Some("inserted"));
        assert!(
            host.editor_queue().take().is_empty(),
            "command edit bypassed vault_write"
        );
        assert!(host.messages().iter().any(
            |(level, message)| *level == Level::Warn && message.contains("vault_write")
        ));
    }

    #[test]
    fn a_panicking_command_restores_owner_and_permissions() {
        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest_with("panic.plugin", "[permissions]\nvault_write = true\n"),
                Box::new(PanicOncePlugin {
                    fired: Arc::new(AtomicBool::new(false)),
                }),
            )
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        let error = host.run("panic.once").unwrap().unwrap_err();
        assert!(
            matches!(&error, Error::Activation(message) if message.contains("panicked")),
            "{error}"
        );
        assert!(host
            .messages()
            .iter()
            .any(|(level, message)| *level == Level::Error && message.contains("panicked")));

        milly_api::EditorApi::insert_text(
            host.editor().expect("host editor"),
            "denied after panic",
        );
        assert!(
            host.editor_queue().take().is_empty(),
            "vault_write permission leaked after panic"
        );
        assert_eq!(
            host.run("panic.once")
                .unwrap()
                .unwrap()
                .message
                .as_deref(),
            Some("recovered"),
            "command must return to the registry after panic"
        );
    }

    #[test]
    fn speech_toggles_require_the_microphone_permission() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("speech.plugin"), Box::new(SpeechPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        assert!(matches!(
            host.run("speech.toggle").unwrap(),
            Err(Error::Speech(_))
        ));
        assert!(host.speech_queue().take_actions().is_empty());

        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest_with("speech.plugin", "[permissions]\nmicrophone = true\n"),
                Box::new(SpeechPlugin),
            )
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        assert!(host.run("speech.toggle").unwrap().is_ok());
        assert_eq!(
            host.speech_queue().take_actions(),
            [milly_api::SpeechAction::Toggle]
        );
    }

    #[test]
    fn block_renderers_receive_notes_only_with_vault_read() {
        let entry = milly_api::NoteEntry {
            path: "a.md".into(),
            title: "a".into(),
            fields: Vec::new(),
            modified_ms: 0,
        };
        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest_with("notes.plugin", "[permissions]\nvault_read = true\n"),
                Box::new(NotesPlugin),
            )
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        assert!(host.block_renderers().needs_notes("base"));
        assert!(
            host.block_renderers()
                .render("base", "", 100.0, 14.0, std::slice::from_ref(&entry), None)
                .is_some()
        );

        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("notes.plugin"), Box::new(NotesPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        assert!(
            !host.block_renderers().needs_notes("base"),
            "без vault_read заметки не выдаются"
        );
    }

    struct DeactivatePlugin(Arc<std::sync::atomic::AtomicBool>);

    impl Plugin for DeactivatePlugin {
        fn id(&self) -> PluginId {
            PluginId::from("deactivate.plugin")
        }

        fn activate(&mut self, _host: &mut dyn Host) -> Result<(), Error> {
            Ok(())
        }

        fn deactivate(&mut self, _host: &mut dyn Host) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    #[test]
    fn deactivation_reaches_plugins_before_the_host_is_replaced() {
        let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut registry = PluginRegistry::new();
        registry
            .register(
                manifest("deactivate.plugin"),
                Box::new(DeactivatePlugin(Arc::clone(&stopped))),
            )
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        registry.deactivate(&mut host);
        assert!(stopped.load(Ordering::Relaxed));
    }
}
