//! Sandboxed Lua plugin packs (ADR-0024).
//!
//! A vault pack is a folder with `manifest.toml` and `main.lua`. The script gets
//! a small `milly` table for registration; commands receive a read-only `ctx`
//! and return a declarative action table. They never receive the host, widgets
//! or raw coordinates.
//!
//! ```lua
//! milly.command("demo.hello", "Demo: hello", function(ctx)
//!   return { message = "Hello from " .. (ctx.note_path or "Lua") }
//! end)
//! ```

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use milly_api::{
    ActivePlugin, BaseViewRequest, BlockNeeds, Brush, Color, CommandMenu, CommandResult,
    CommandSpec, DataviewResult, EditorApi, Error, Event, EventKind, EventReplace, EventResult,
    EventViewUpdate, FieldValue, Glyph, GlyphFont, GlyphRun, HitRegion, Host, LinkDirection,
    LinkEntry, Manifest, NoteEntry, PathSegment, Placement, Plugin, PluginId, Point, Rect,
    RenderRequest, Scene, SceneItem, SettingChoice, SettingCondition, SettingSpec, SettingValue,
    Slot, Stroke, TabId, TabNeeds, TabRenderRequest, TabSpec, TaskEntry, TextSpan, View, ViewBody,
    ViewId,
};
use mlua::{Function, HookTriggers, Lua, RegistryKey, Table, Value, VmState};

/// A pack may take this long to initialise.
const ACTIVATION_BUDGET: Duration = Duration::from_millis(250);
/// A single command callback may take this long.
const COMMAND_BUDGET: Duration = Duration::from_millis(150);
/// How often the hook checks the wall clock. Low values cost more overhead.
const INSTRUCTION_STEP: u32 = 10_000;
/// Keeps the time limit in force where a pack catches errors or Lua runs its
/// code with hooks disabled.
const GUARD: &str = include_str!("lua_guard.lua");
/// Per-pack Lua heap cap; a failure to install it is an activation error.
const MEMORY_LIMIT: usize = 16 * 1024 * 1024;

/// A loaded `.milly/plugins/<id>` pack.
pub struct LuaPlugin {
    manifest: Manifest,
    dir: Arc<PathBuf>,
    lua: Arc<Mutex<Lua>>,
    budget: Arc<Mutex<Option<Instant>>>,
    commands: Vec<LuaCommand>,
    settings: Vec<SettingSpec>,
    views: Vec<View>,
    tabs: Vec<LuaTab>,
    base_views: Vec<LuaBaseView>,
    events: Vec<LuaEvent>,
    blocks: Vec<LuaBlock>,
    logs: Vec<String>,
}

struct LuaCommand {
    id: String,
    title: String,
    handler: RegistryKey,
    ribbon: bool,
    menus: Option<Vec<CommandMenu>>,
    check: Option<RegistryKey>,
}

struct LuaTab {
    spec: TabSpec,
    needs: TabNeeds,
    handler: RegistryKey,
}

struct LuaBaseView {
    kind: String,
    handler: RegistryKey,
}

struct LuaEvent {
    kind: EventKind,
    handler: RegistryKey,
}

struct LuaBlock {
    language: String,
    needs: BlockNeeds,
    handler: RegistryKey,
}

/// Keeps the Lua state alive while its registry key is dropped.
struct Handler {
    key: RegistryKey,
    dir: Arc<PathBuf>,
    lua: Arc<Mutex<Lua>>,
    budget: Arc<Mutex<Option<Instant>>>,
    settings: Vec<String>,
}

impl Handler {
    fn new(
        key: RegistryKey,
        lua: &Arc<Mutex<Lua>>,
        dir: &Arc<PathBuf>,
        budget: &Arc<Mutex<Option<Instant>>>,
        settings: &[String],
    ) -> Self {
        Handler {
            key,
            lua: Arc::clone(lua),
            dir: Arc::clone(dir),
            budget: Arc::clone(budget),
            settings: settings.to_vec(),
        }
    }
}

impl LuaPlugin {
    /// Load and compile a pack from its folder.
    pub fn load(dir: &Path) -> Result<Self, Error> {
        let dir = dir
            .canonicalize()
            .unwrap_or_else(|_| dir.to_path_buf());
        let manifest = read_manifest(&dir)?;
        let entry = if manifest.entry.ends_with(".lua") {
            manifest.entry.as_str()
        } else {
            "main.lua"
        };
        let relative = Path::new(entry);
        if relative.as_os_str().is_empty()
            || relative
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(Error::Activation(format!(
                "invalid manifest entry `{}`",
                manifest.entry
            )));
        }
        let path = aquilum_core::search::paths::resolve_inside(&dir, relative).map_err(|error| {
            Error::Activation(format!("manifest entry `{}`: {error}", manifest.entry))
        })?;
        let source = fs::read_to_string(&path).map_err(|error| {
            Error::Activation(format!("{}: {error}", path.display()))
        })?;

        let lua = Lua::new();
        lua.set_memory_limit(MEMORY_LIMIT).map_err(script)?;
        let budget = Arc::new(Mutex::new(None));
        let hook_budget = Arc::clone(&budget);
        // Global, so coroutines are limited too.
        lua.set_global_hook(
            HookTriggers::new().every_nth_instruction(INSTRUCTION_STEP),
            move |_, _| {
                if expired(&hook_budget) {
                    return Err(mlua::Error::runtime("Lua execution budget exceeded"));
                }
                Ok(VmState::Continue)
            },
        )
        .map_err(script)?;
        let registrations = Arc::new(Mutex::new(Registrations::default()));
        let milly = lua.create_table().map_err(script)?;
        let commands = Arc::clone(&registrations);
        milly
            .set(
                "command",
                lua.create_function(
                    move |lua,
                          (id, title, handler, options): (
                        String,
                        String,
                        Function,
                        Option<Table>,
                    )| {
                        let key = lua.create_registry_value(handler)?;
                        let mut ribbon = false;
                        let mut menus = None;
                        let mut check = None;
                        if let Some(options) = options {
                            ribbon = options.get::<Option<bool>>("ribbon")?.unwrap_or(false);
                            if let Some(list) = options.get::<Option<Table>>("menus")? {
                                let mut parsed = Vec::new();
                                for item in list.sequence_values::<String>() {
                                    parsed.push(command_menu(&item?)?);
                                }
                                menus = Some(parsed);
                            }
                            if let Some(predicate) = options.get::<Option<Function>>("check")? {
                                check = Some(lua.create_registry_value(predicate)?);
                            }
                        }
                        if let Ok(mut registered) = commands.lock() {
                            registered.commands.push(LuaCommand {
                                id,
                                title,
                                handler: key,
                                ribbon,
                                menus,
                                check,
                            });
                        }
                        Ok(())
                    },
                )
                .map_err(script)?,
            )
            .map_err(script)?;
        let settings = Arc::clone(&registrations);
        milly
            .set(
                "setting",
                lua.create_function(
                    move |_, (key, title, default, options): (String, String, Value, Option<Table>)| {
                        let default = setting_value(&default)?;
                        let mut spec = SettingSpec::new(key, title, default);
                        if let Some(options) = options {
                            setting_options(&options, &mut spec)?;
                        }
                        if let Ok(mut registered) = settings.lock() {
                            registered.settings.push(spec);
                        }
                        Ok(())
                    },
                )
                .map_err(script)?,
            )
            .map_err(script)?;
        let views = Arc::clone(&registrations);
        milly
            .set(
                "view",
                lua.create_function(
                    move |_, (id, slot, placement, body): (String, String, Option<String>, Table)| {
                        let view = View {
                            id: milly_api::ViewId::from(id),
                            slot: slot_of(&slot)?,
                            placement: placement_of(placement.as_deref())?,
                            body: view_body(&body)?,
                        };
                        if let Ok(mut registered) = views.lock() {
                            registered.views.push(view);
                        }
                        Ok(())
                    },
                )
                .map_err(script)?,
            )
            .map_err(script)?;
        let tabs = Arc::clone(&registrations);
        milly
            .set(
                "tab",
                lua.create_function(
                    move |lua,
                          (id, title, handler, options): (
                        String,
                        String,
                        Function,
                        Option<Table>,
                    )| {
                        let key = lua.create_registry_value(handler)?;
                        let mut needs = TabNeeds::default();
                        let mut omnibox = None;
                        if let Some(options) = options {
                            needs.notes = options.get::<Option<bool>>("notes")?.unwrap_or(false);
                            needs.tasks = options.get::<Option<bool>>("tasks")?.unwrap_or(false);
                            needs.links = options.get::<Option<bool>>("links")?.unwrap_or(false);
                            omnibox = match options.get::<Option<Value>>("omnibox")? {
                                Some(Value::Boolean(true)) => Some("Search".to_owned()),
                                Some(Value::String(text)) => Some(text.to_str()?.to_string()),
                                Some(Value::Boolean(false)) | Some(Value::Nil) | None => None,
                                Some(_) => {
                                    return Err(mlua::Error::runtime(
                                        "tab omnibox must be a string or boolean",
                                    ));
                                }
                            };
                        }
                        if let Ok(mut registered) = tabs.lock() {
                            registered.tabs.push(LuaTab {
                                spec: TabSpec {
                                    id: TabId::from(id),
                                    title,
                                    omnibox,
                                },
                                needs,
                                handler: key,
                            });
                        }
                        Ok(())
                    },
                )
                .map_err(script)?,
            )
            .map_err(script)?;
        let base_views = Arc::clone(&registrations);
        milly
            .set(
                "base_view",
                lua.create_function(move |lua, (kind, handler): (String, Function)| {
                    let key = lua.create_registry_value(handler)?;
                    if let Ok(mut registered) = base_views.lock() {
                        registered.base_views.push(LuaBaseView {
                            kind,
                            handler: key,
                        });
                    }
                    Ok(())
                })
                .map_err(script)?,
            )
            .map_err(script)?;
        let blocks = Arc::clone(&registrations);
        milly
            .set(
                "block",
                lua.create_function(
                    move |lua, (language, handler, options): (String, Function, Option<Table>)| {
                        let key = lua.create_registry_value(handler)?;
                        let needs = if let Some(options) = options {
                            BlockNeeds {
                                notes: options.get::<Option<bool>>("notes")?.unwrap_or(false),
                                dataview: options.get::<Option<bool>>("dataview")?.unwrap_or(false),
                                tasks: options.get::<Option<bool>>("tasks")?.unwrap_or(false),
                                links: options.get::<Option<bool>>("links")?.unwrap_or(false),
                            }
                        } else {
                            BlockNeeds::default()
                        };
                        if let Ok(mut registered) = blocks.lock() {
                            registered.blocks.push(LuaBlock {
                                language,
                                needs,
                                handler: key,
                            });
                        }
                        Ok(())
                    },
                )
                .map_err(script)?,
            )
            .map_err(script)?;
        let events = Arc::clone(&registrations);
        milly
            .set(
                "event",
                lua.create_function(move |lua, (kind, handler): (String, Function)| {
                    let kind = event_kind(&kind)?;
                    let key = lua.create_registry_value(handler)?;
                    if let Ok(mut registered) = events.lock() {
                        registered.events.push(LuaEvent { kind, handler: key });
                    }
                    Ok(())
                })
                .map_err(script)?,
            )
            .map_err(script)?;
        let logs = Arc::clone(&registrations);
        milly
            .set(
                "log",
                lua.create_function(move |_, message: String| {
                    if let Ok(mut registered) = logs.lock() {
                        registered.logs.push(message);
                    }
                    Ok(())
                })
                .map_err(script)?,
            )
            .map_err(script)?;
        lua.globals().set("milly", milly).map_err(script)?;

        // `Lua::new()` already loads the safe subset; drop the remaining entry
        // points that could load external modules from a vault.
        for name in ["dofile", "loadfile", "require", "package", "os", "io", "debug"] {
            lua.globals().set(name, Value::Nil).map_err(script)?;
        }

        let guard_budget = Arc::clone(&budget);
        let expired = lua.create_function(move |_, ()| Ok(expired(&guard_budget))).map_err(script)?;
        lua.load(GUARD).set_name("guard").call::<()>(expired).map_err(script)?;

        with_budget(&budget, ACTIVATION_BUDGET, || {
            lua.load(&source)
                .set_name(entry)
                .exec()
                .map_err(script)
        })?;

        let Registrations {
            commands,
            settings,
            views,
            tabs,
            base_views,
            events,
            blocks,
            logs,
        } = registrations
            .lock()
            .map(|mut registered| std::mem::take(&mut *registered))
            .unwrap_or_default();
        Ok(LuaPlugin {
            manifest,
            dir: Arc::new(dir),
            lua: Arc::new(Mutex::new(lua)),
            budget,
            commands,
            settings,
            views,
            tabs,
            base_views,
            events,
            blocks,
            logs,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}

impl Plugin for LuaPlugin {
    fn id(&self) -> PluginId {
        PluginId::from(self.manifest.id.clone())
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        for message in self.logs.drain(..) {
            host.log().info(&format!("{}: {message}", self.manifest.id));
        }
        let setting_keys: Vec<String> = self
            .settings
            .iter()
            .map(|spec| spec.key.as_str().to_owned())
            .collect();
        if !self.settings.is_empty() {
            let settings = host
                .settings()
                .ok_or_else(|| Error::Activation("host has no settings".into()))?;
            for spec in self.settings.drain(..) {
                settings.register(spec);
            }
        }
        if !self.views.is_empty() {
            let views = host
                .views()
                .ok_or_else(|| Error::Activation("host has no views".into()))?;
            for view in self.views.drain(..) {
                views.register(view);
            }
        }
        if !self.tabs.is_empty() {
            let tabs = host
                .tabs()
                .ok_or_else(|| Error::Activation("host has no tabs".into()))?;
            for tab in self.tabs.drain(..) {
                let handler = Handler::new(tab.handler, &self.lua, &self.dir, &self.budget, &setting_keys);
                tabs.register(
                    tab.spec,
                    tab.needs,
                    Arc::new(move |request| run_tab(&handler, request)),
                );
            }
        }
        if !self.base_views.is_empty() {
            let base_views = host
                .base_views()
                .ok_or_else(|| Error::Activation("host has no base views".into()))?;
            for view in self.base_views.drain(..) {
                let handler = Handler::new(view.handler, &self.lua, &self.dir, &self.budget, &setting_keys);
                base_views.register_base_view(
                    milly_api::BaseViewKind::from(view.kind),
                    Arc::new(move |request| run_base_view(&handler, request)),
                );
            }
        }
        if !self.events.is_empty() {
            let permissions = self.manifest.permissions.clone();
            let events = host
                .events()
                .ok_or_else(|| Error::Activation("host has no events".into()))?;
            for event in self.events.drain(..) {
                let handler = Handler::new(event.handler, &self.lua, &self.dir, &self.budget, &setting_keys);
                events.subscribe_actions(
                    event.kind,
                    permissions.clone(),
                    Box::new(move |event| run_event(&handler, event)),
                );
            }
        }
        if !self.blocks.is_empty() {
            let renderers = host
                .renderers()
                .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
            for block in self.blocks.drain(..) {
                let handler = Handler::new(block.handler, &self.lua, &self.dir, &self.budget, &setting_keys);
                renderers.register_block_with(
                    block.language,
                    block.needs,
                    Arc::new(move |request| run_block(&handler, request)),
                );
            }
        }
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        for command in self.commands.drain(..) {
            let handler = Handler::new(command.handler, &self.lua, &self.dir, &self.budget, &setting_keys);
            let spec = CommandSpec {
                id: milly_api::CommandId::from(command.id),
                title: command.title,
                ribbon: command.ribbon,
                menus: command.menus,
            };
            match command.check {
                Some(key) => {
                    let predicate = Handler::new(key, &self.lua, &self.dir, &self.budget, &setting_keys);
                    commands.register_checked(
                        spec,
                        Box::new(move |host| run_check(&predicate, host)),
                        Box::new(move |host| run(&handler, host)),
                    );
                }
                None => {
                    commands.register(spec, Box::new(move |host| run(&handler, host)));
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Registrations {
    commands: Vec<LuaCommand>,
    settings: Vec<SettingSpec>,
    views: Vec<View>,
    tabs: Vec<LuaTab>,
    base_views: Vec<LuaBaseView>,
    events: Vec<LuaEvent>,
    blocks: Vec<LuaBlock>,
    logs: Vec<String>,
}

fn read_manifest(dir: &Path) -> Result<Manifest, Error> {
    let path = dir.join("manifest.toml");
    let text = fs::read_to_string(&path)
        .map_err(|error| Error::Manifest(format!("{}: {error}", path.display())))?;
    Manifest::parse(&text)
}

fn run(handler: &Handler, host: &mut dyn Host) -> Result<CommandResult, Error> {
    let lua = handler
        .lua
        .lock()
        .map_err(|_| Error::Activation("Lua state is poisoned".into()))?;
    let function: Function = lua.registry_value(&handler.key).map_err(script)?;
    let context = context(&lua, host, &handler_key(handler), &handler.settings)?;
    let value = with_budget(&handler.budget, COMMAND_BUDGET, || {
        function.call::<Option<Table>>(context).map_err(script)
    })?;
    actions(host, &handler.dir, value)
}

fn run_check(handler: &Handler, host: &mut dyn Host) -> bool {
    let Ok(lua) = handler.lua.lock() else {
        return false;
    };
    let Ok(function) = lua.registry_value::<Function>(&handler.key) else {
        return false;
    };
    let Ok(context) = context(&lua, host, &handler_key(handler), &handler.settings) else {
        return false;
    };
    with_budget(&handler.budget, COMMAND_BUDGET, || {
        function.call::<bool>(context).map_err(script)
    })
    .unwrap_or(false)
}

fn handler_key(handler: &Handler) -> String {
    // Only used as a stable context label; the registry key itself stays opaque.
    format!("#{}", handler.key.id())
}

fn context(
    lua: &Lua,
    host: &mut dyn Host,
    key: &str,
    settings: &[String],
) -> Result<Table, Error> {
    let context = lua.create_table().map_err(script)?;
    context.set("command", key).map_err(script)?;
    let argument = host.command_argument().map(str::to_owned);
    let note = host.editor().and_then(|editor| editor.note_path());
    context.set("note_path", note).map_err(script)?;
    let mut setting_values = Vec::new();
    if !settings.is_empty()
        && let Some(api) = host.settings()
    {
        for key in settings {
            if let Some(value) = api.get(key) {
                setting_values.push((key.clone(), value, api.is_secret(key)));
            }
        }
    }
    let secrets = host
        .secrets()
        .map(|api| {
            api.names()
                .into_iter()
                .filter_map(|name| api.get(&name).map(|value| (name, value)))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if !setting_values.is_empty() {
        let table = lua.create_table().map_err(script)?;
        for (key, value, is_secret) in &setting_values {
            if *is_secret {
                if let Some((_, secret)) = secrets.iter().find(|(name, _)| name == key) {
                    let secret = lua.create_string(secret).map_err(script)?;
                    table.set(key.as_str(), Value::String(secret)).map_err(script)?;
                }
            } else {
                table
                    .set(key.as_str(), setting_lua(lua, value).map_err(script)?)
                    .map_err(script)?;
            }
        }
        context.set("settings", table).map_err(script)?;
    }
    let secret_table = lua.create_table().map_err(script)?;
    for (name, value) in &secrets {
        let value = lua.create_string(value).map_err(script)?;
        secret_table
            .set(name.as_str(), Value::String(value))
            .map_err(script)?;
    }
    context.set("secrets", secret_table).map_err(script)?;
    if let Some(document) = host.documents().and_then(|documents| documents.active()) {
        let table = lua.create_table().map_err(script)?;
        table.set("path", document.path).map_err(script)?;
        table.set("title", document.title).map_err(script)?;
        table.set("format", document.format).map_err(script)?;
        table.set("pages", document.pages).map_err(script)?;
        table.set("position", document.position).map_err(script)?;
        context.set("document", table).map_err(script)?;
    }
    let args = lua.create_table().map_err(script)?;
    if let Some(argument) = argument {
        let value = lua.create_string(&argument).map_err(script)?;
        args.set("value", Value::String(value)).map_err(script)?;
    }
    context.set("args", args).map_err(script)?;
    Ok(context)
}

fn actions(
    host: &mut dyn Host,
    pack: &Path,
    value: Option<Table>,
) -> Result<CommandResult, Error> {
    let Some(table) = value else {
        return Ok(CommandResult::default());
    };
    let mut result = CommandResult::default();
    if let Some(message) = table.get::<Option<String>>("message").map_err(script)? {
        result.message = Some(message);
    }
    if let Some(open) = table.get::<Option<String>>("open").map_err(script)? {
        result.open = Some(open);
    }
    if let Some(scene) = table.get::<Option<Table>>("scene").map_err(script)? {
        result.scene = Some(scene_from_table(&scene, pack).map_err(script)?);
    }
    if let Some(tab) = table.get::<Option<Value>>("tab").map_err(script)? {
        let id = match tab {
            Value::String(id) => id.to_str().map_err(script)?.to_string(),
            Value::Table(tab) => tab.get::<String>("id").map_err(script)?,
            _ => {
                return Err(script(mlua::Error::runtime(
                    "command result `tab` must be a tab id or a table with `id`",
                )));
            }
        };
        result.tab = Some(TabId::from(id));
    }
    if let Some(update) = table.get::<Option<Table>>("view_update").map_err(script)? {
        let id = update.get::<String>("id").map_err(script)?;
        let body = update.get::<Table>("body").map_err(script)?;
        let body = view_body(&body).map_err(script)?;
        if let Some(views) = host.views() {
            views.update(&milly_api::ViewId::from(id), body);
        }
    }
    if let Some(insert) = table.get::<Option<String>>("insert").map_err(script)? {
        editor(host)?.insert_text(&insert);
    }
    if let Some(replace) = table.get::<Option<Table>>("replace").map_err(script)? {
        let (start, end, text) = replacement(&replace).map_err(script)?;
        editor(host)?.replace_range(start..end, &text);
    }
    Ok(result)
}

fn editor(host: &mut dyn Host) -> Result<&mut dyn EditorApi, Error> {
    host.editor()
        .ok_or_else(|| Error::Editor("no active editor".into()))
}

fn command_menu(menu: &str) -> mlua::Result<CommandMenu> {
    match menu.to_ascii_lowercase().as_str() {
        "note" => Ok(CommandMenu::Note),
        "file" => Ok(CommandMenu::File),
        other => Err(mlua::Error::runtime(format!("unknown menu: {other}"))),
    }
}

fn event_kind(kind: &str) -> mlua::Result<EventKind> {
    match kind.to_ascii_lowercase().as_str() {
        "note_opened" | "note-opened" => Ok(EventKind::NoteOpened),
        "note_saved" | "note-saved" => Ok(EventKind::NoteSaved),
        "workspace_changed" | "workspace-changed" => Ok(EventKind::WorkspaceChanged),
        "note_created" | "note-created" | "file_created" | "file-created" => {
            Ok(EventKind::NoteCreated)
        }
        "note_renamed" | "note-renamed" | "file_renamed" | "file-renamed" => {
            Ok(EventKind::NoteRenamed)
        }
        "note_deleted" | "note-deleted" | "file_deleted" | "file-deleted" | "note_removed"
        | "file_removed" => Ok(EventKind::NoteDeleted),
        "active_document_changed" | "active-document-changed" | "document_changed"
        | "document-changed" => Ok(EventKind::ActiveDocumentChanged),
        "settings_changed" | "settings-changed" => Ok(EventKind::SettingsChanged),
        other => Err(mlua::Error::runtime(format!("unknown event: {other}"))),
    }
}

fn event_name(kind: EventKind) -> &'static str {
    match kind {
        EventKind::NoteOpened => "note_opened",
        EventKind::NoteSaved => "note_saved",
        EventKind::WorkspaceChanged => "workspace_changed",
        EventKind::NoteCreated => "note_created",
        EventKind::NoteRenamed => "note_renamed",
        EventKind::NoteDeleted => "note_deleted",
        EventKind::ActiveDocumentChanged => "active_document_changed",
        EventKind::SettingsChanged => "settings_changed",
    }
}

fn run_event(handler: &Handler, event: &Event) -> EventResult {
    let Ok(lua) = handler.lua.lock() else {
        return EventResult::default();
    };
    let Ok(function) = lua.registry_value::<Function>(&handler.key) else {
        return EventResult::default();
    };
    let Ok(context) = lua.create_table() else {
        return EventResult::default();
    };
    let _ = context.set("kind", event_name(event.kind));
    let _ = context.set("path", event.path.clone());
    let _ = context.set("from", event.from.clone());
    let value = with_budget(&handler.budget, COMMAND_BUDGET, || {
        function.call::<Option<Table>>(context).map_err(script)
    })
    .ok()
    .flatten();
    value
        .and_then(|table| event_result(&table).ok())
        .unwrap_or_default()
}

fn replacement(table: &Table) -> mlua::Result<(usize, usize, String)> {
    let start = table.get::<usize>("start")?;
    let end = table
        .get::<Option<usize>>("stop")?
        .or(table.get::<Option<usize>>("end")?)
        .ok_or_else(|| mlua::Error::runtime("replace needs `stop`"))?;
    let text = table.get::<String>("text")?;
    Ok((start, end, text))
}

fn event_result(table: &Table) -> mlua::Result<EventResult> {
    let mut result = EventResult {
        message: table.get::<Option<String>>("message")?,
        open: table.get::<Option<String>>("open")?,
        insert: table.get::<Option<String>>("insert")?,
        ..EventResult::default()
    };
    if let Some(replace) = table.get::<Option<Table>>("replace")? {
        let (start, end, text) = replacement(&replace)?;
        result.replace = Some(EventReplace { start, end, text });
    }
    if let Some(update) = table.get::<Option<Table>>("view_update")? {
        let id = update.get::<String>("id")?;
        let body = update.get::<Table>("body")?;
        result.view_update = Some(EventViewUpdate {
            id: ViewId::from(id),
            body: view_body(&body)?,
        });
    }
    Ok(result)
}

fn setting_value(value: &Value) -> mlua::Result<SettingValue> {
    match value {
        Value::Boolean(value) => Ok(SettingValue::Bool(*value)),
        Value::Integer(value) => Ok(SettingValue::Number(*value as f64)),
        Value::Number(value) => Ok(SettingValue::Number(*value)),
        Value::String(value) => Ok(SettingValue::Text(value.to_str()?.to_string())),
        _ => Err(mlua::Error::runtime(
            "setting default must be a string, number or boolean",
        )),
    }
}

fn setting_options(options: &Table, spec: &mut SettingSpec) -> mlua::Result<()> {
    spec.description = options.get::<Option<String>>("description")?;
    spec.group = options.get::<Option<String>>("group")?;
    spec.order = options.get::<Option<i32>>("order")?;
    spec.min = options.get::<Option<f64>>("min")?;
    spec.max = options.get::<Option<f64>>("max")?;
    spec.secret = options.get::<Option<bool>>("secret")?.unwrap_or(false);
    if spec.secret && !matches!(spec.default, SettingValue::Text(_)) {
        return Err(mlua::Error::runtime(
            "secret setting default must be a string",
        ));
    }
    if let Some(choices) = options.get::<Option<Table>>("choices")? {
        for choice in choices.sequence_values::<Value>() {
            let choice = choice?;
            let parsed = match choice {
                Value::String(value) => {
                    let value = value.to_str()?.to_string();
                    SettingChoice { label: value.clone(), value }
                }
                Value::Table(table) => {
                    let value = table
                        .get::<Option<String>>("value")?
                        .ok_or_else(|| mlua::Error::runtime("setting choice needs `value`"))?;
                    let label = table
                        .get::<Option<String>>("label")?
                        .unwrap_or_else(|| value.clone());
                    SettingChoice { value, label }
                }
                _ => {
                    return Err(mlua::Error::runtime(
                        "setting choice must be a string or a table with `value`",
                    ));
                }
            };
            spec.choices.push(parsed);
        }
    }
    if let Some(condition) = options.get::<Option<Table>>("show_if")? {
        let key = condition.get::<String>("key")?;
        let equals = setting_value(&condition.get::<Value>("equals")?)?;
        spec.show_if = Some(SettingCondition {
            key: milly_api::SettingKey::from(key),
            equals,
        });
    }
    Ok(())
}

fn setting_lua(lua: &Lua, value: &SettingValue) -> mlua::Result<Value> {
    Ok(match value {
        SettingValue::Bool(value) => Value::Boolean(*value),
        SettingValue::Text(value) => Value::String(lua.create_string(value)?),
        SettingValue::Number(value) => Value::Number(*value),
    })
}

fn slot_of(slot: &str) -> mlua::Result<Slot> {
    match slot.to_ascii_lowercase().as_str() {
        "overlay" => Ok(Slot::Overlay),
        "toolbar" => Ok(Slot::Toolbar),
        "note_header" | "note-header" => Ok(Slot::NoteHeader),
        "statusbar" => Ok(Slot::Statusbar),
        "panel" => Ok(Slot::Panel),
        other => Err(mlua::Error::runtime(format!("unknown view slot: {other}"))),
    }
}

fn placement_of(placement: Option<&str>) -> mlua::Result<Placement> {
    match placement.map(str::to_ascii_lowercase).as_deref() {
        None | Some("start") => Ok(Placement::Start),
        Some("end") => Ok(Placement::End),
        Some(other) => Err(mlua::Error::runtime(format!(
            "unknown view placement: {other}"
        ))),
    }
}

fn view_body(table: &Table) -> mlua::Result<ViewBody> {
    if let Some(text) = table.get::<Option<String>>("text")? {
        return Ok(ViewBody::Text(text));
    }
    if let Some(button) = table.get::<Option<Table>>("button")? {
        return Ok(ViewBody::Button {
            id: button.get("id")?,
            label: button.get("label")?,
        });
    }
    if let Some(row) = table.get::<Option<Table>>("row")? {
        let mut items = Vec::new();
        for item in row.sequence_values::<Table>() {
            items.push(view_body(&item?)?);
        }
        return Ok(ViewBody::Row(items));
    }
    Err(mlua::Error::runtime(
        "view body needs `text`, `button` or `row`",
    ))
}

/// Convert a declarative Lua scene:
/// `{ { rect = { x, y, w, h, radius, fill, stroke, stroke_width } }, ... }`.
fn scene_from_table(table: &Table, pack: &Path) -> mlua::Result<Scene> {
    let mut scene = Scene::new();
    scene.items = scene_items(table, pack)?;
    if let Some(hits) = table.get::<Option<Table>>("hits")? {
        for hit in hits.sequence_values::<Table>() {
            let hit = hit?;
            let id: String = hit.get("id")?;
            let x: f64 = hit.get("x")?;
            let y: f64 = hit.get("y")?;
            let w: f64 = hit.get("w")?;
            let h: f64 = hit.get("h")?;
            scene.hits.push(HitRegion {
                id,
                rect: Rect::new(x, y, w, h),
            });
        }
    }
    Ok(scene)
}

fn scene_items(table: &Table, pack: &Path) -> mlua::Result<Vec<SceneItem>> {
    let mut items = Vec::new();
    for item in table.sequence_values::<Table>() {
        let item = item?;
        if let Some(group) = item.get::<Option<Table>>("group")? {
            let transform = match group.get::<Option<Table>>("matrix")? {
                Some(matrix) => {
                    let mut values = [0.0; 6];
                    for (index, slot) in values.iter_mut().enumerate() {
                        *slot = matrix.get(index + 1)?;
                    }
                    milly_api::Transform { matrix: values }
                }
                None => {
                    let x = group.get::<Option<f64>>("x")?.unwrap_or(0.0);
                    let y = group.get::<Option<f64>>("y")?.unwrap_or(0.0);
                    let scale = group.get::<Option<f64>>("scale")?.unwrap_or(1.0);
                    milly_api::Transform { matrix: [scale, 0.0, 0.0, scale, x, y] }
                }
            };
            let clip = group.get::<Option<Table>>("clip")?.map(|clip| {
                Ok::<_, mlua::Error>(Rect::new(
                    clip.get::<Option<f64>>("x")?.unwrap_or(0.0),
                    clip.get::<Option<f64>>("y")?.unwrap_or(0.0),
                    clip.get::<Option<f64>>("w")?.unwrap_or(1.0),
                    clip.get::<Option<f64>>("h")?.unwrap_or(1.0),
                ))
            }).transpose()?;
            let Some(items_table) = group.get::<Option<Table>>("items")? else {
                return Err(mlua::Error::runtime("group needs `items`"));
            };
            items.push(SceneItem::Group { transform, clip, items: scene_items(&items_table, pack)? });
            continue;
        }
        if let Some(rect) = item.get::<Option<Table>>("rect")? {
            let x = rect.get::<Option<f64>>("x")?.unwrap_or(0.0);
            let y = rect.get::<Option<f64>>("y")?.unwrap_or(0.0);
            let w = rect.get::<Option<f64>>("w")?.unwrap_or(1.0);
            let h = rect.get::<Option<f64>>("h")?.unwrap_or(1.0);
            let radius = rect.get::<Option<f64>>("radius")?.unwrap_or(0.0);
            let fill = rect.get::<Option<String>>("fill")?.map(brush);
            let stroke_width = rect.get::<Option<f64>>("stroke_width")?.unwrap_or(1.0);
            let stroke = rect
                .get::<Option<String>>("stroke")?
                .map(|color| Stroke::new(stroke_width, brush(color)));
            items.push(SceneItem::Rect {
                rect: Rect::new(x, y, w, h),
                radius,
                fill,
                stroke,
            });
            continue;
        }
        if let Some(text) = item.get::<Option<String>>("text")? {
            let x = item.get::<Option<f64>>("x")?.unwrap_or(0.0);
            let y = item.get::<Option<f64>>("y")?.unwrap_or(0.0);
            let size = item.get::<Option<f32>>("size")?.unwrap_or(14.0);
            let color = item.get::<Option<String>>("color")?.unwrap_or_else(|| "text".into());
            items.push(SceneItem::Text {
                spans: vec![TextSpan::new(text)],
                at: Point::new(x, y),
                size,
                brush: brush(color),
            });
            continue;
        }
        if let Some(line) = item.get::<Option<Table>>("line")? {
            let x1 = line.get::<Option<f64>>("x1")?.unwrap_or(0.0);
            let y1 = line.get::<Option<f64>>("y1")?.unwrap_or(0.0);
            let x2 = line.get::<Option<f64>>("x2")?.unwrap_or(0.0);
            let y2 = line.get::<Option<f64>>("y2")?.unwrap_or(0.0);
            let width = line.get::<Option<f64>>("width")?.unwrap_or(1.0);
            let color = line.get::<Option<String>>("color")?.unwrap_or_else(|| "border".into());
            items.push(SceneItem::Path {
                segments: vec![PathSegment::MoveTo(Point::new(x1, y1)), PathSegment::LineTo(Point::new(x2, y2))],
                fill: None,
                stroke: Some(Stroke::new(width, brush(color))),
            });
            continue;
        }
        if let Some(path) = item.get::<Option<Table>>("path")? {
            let Some(segments) = path.get::<Option<Table>>("segments")? else {
                return Err(mlua::Error::runtime("path needs `segments`"));
            };
            let fill = path.get::<Option<String>>("fill")?.map(brush);
            let stroke_width = path.get::<Option<f64>>("stroke_width")?.unwrap_or(1.0);
            let stroke = path.get::<Option<String>>("stroke")?.map(|color| Stroke::new(stroke_width, brush(color)));
            items.push(SceneItem::Path {
                segments: path_segments(&segments)?,
                fill,
                stroke,
            });
            continue;
        }
        if let Some(image) = item.get::<Option<Table>>("image")? {
            let source = image
                .get::<Option<String>>("src")?
                .or(image.get::<Option<String>>("source")?)
                .or(image.get::<Option<String>>("href")?)
                .ok_or_else(|| mlua::Error::runtime("image needs `src`"))?;
            let source = if source.starts_with("data:") {
                source
            } else {
                asset_path(pack, &source)?.to_string_lossy().into_owned()
            };
            let x = image.get::<Option<f64>>("x")?.unwrap_or(0.0);
            let y = image.get::<Option<f64>>("y")?.unwrap_or(0.0);
            let w = image.get::<Option<f64>>("w")?.unwrap_or(1.0);
            let h = image.get::<Option<f64>>("h")?.unwrap_or(1.0);
            items.push(SceneItem::Image {
                source,
                rect: Rect::new(x, y, w, h),
            });
            continue;
        }
        if let Some(run) = item.get::<Option<Table>>("glyphs")? {
            let font = run
                .get::<Option<String>>("font")?
                .ok_or_else(|| mlua::Error::runtime("glyphs need `font`"))?;
            let data: Arc<[u8]> = Arc::from(fs::read(asset_path(pack, &font)?).map_err(|error| {
                mlua::Error::runtime(format!("cannot read font `{font}`: {error}"))
            })?);
            let index = run.get::<Option<u32>>("font_index")?.unwrap_or(0);
            let size = run.get::<Option<f32>>("size")?.unwrap_or(14.0);
            let color = run
                .get::<Option<String>>("color")?
                .and_then(|color| hex_color(&color))
                .map(|[r, g, b]| Color::rgba(r, g, b, 255));
            let Some(list) = run.get::<Option<Table>>("items")? else {
                return Err(mlua::Error::runtime("glyphs need `items`"));
            };
            let mut glyphs = Vec::new();
            for glyph in list.sequence_values::<Table>() {
                let glyph = glyph?;
                glyphs.push(Glyph {
                    id: glyph.get::<u32>("id")?,
                    x: glyph.get::<Option<f32>>("x")?.unwrap_or(0.0),
                    y: glyph.get::<Option<f32>>("y")?.unwrap_or(0.0),
                });
            }
            items.push(SceneItem::Glyphs(GlyphRun {
                font: GlyphFont { data, index },
                size,
                glyphs,
                color,
            }));
            continue;
        }
        return Err(mlua::Error::runtime(
            "scene item needs `rect`, `text`, `line`, `path`, `image`, `glyphs` or `group`",
        ));
    }
    Ok(items)
}

/// Resolve an asset shipped with the pack. Absolute paths and `..` escapes are
/// rejected so a script can only read files inside its own folder.
fn asset_path(pack: &Path, value: &str) -> mlua::Result<PathBuf> {
    let path = Path::new(value);
    if path.is_absolute() || value.contains("://") {
        return Err(mlua::Error::runtime(
            "pack assets must be relative to the pack folder",
        ));
    }
    let resolved = pack
        .join(path)
        .canonicalize()
        .map_err(|error| mlua::Error::runtime(format!("cannot read `{value}`: {error}")))?;
    if !resolved.starts_with(pack) {
        return Err(mlua::Error::runtime("pack asset escapes the pack folder"));
    }
    Ok(resolved)
}

fn path_segments(table: &Table) -> mlua::Result<Vec<PathSegment>> {
    let mut segments = Vec::new();
    for item in table.sequence_values::<Table>() {
        let item = item?;
        if let Some(point) = item.get::<Option<Table>>("move")? {
            segments.push(PathSegment::MoveTo(point_at(&point, 1)?));
        } else if let Some(point) = item.get::<Option<Table>>("line")? {
            segments.push(PathSegment::LineTo(point_at(&point, 1)?));
        } else if let Some(quad) = item.get::<Option<Table>>("quad")? {
            segments.push(PathSegment::QuadTo(point_at(&quad, 1)?, point_at(&quad, 3)?));
        } else if let Some(cubic) = item.get::<Option<Table>>("cubic")? {
            segments.push(PathSegment::CubicTo(point_at(&cubic, 1)?, point_at(&cubic, 3)?, point_at(&cubic, 5)?));
        } else if item.get::<Option<bool>>("close")?.unwrap_or(false) {
            segments.push(PathSegment::Close);
        }
    }
    Ok(segments)
}

fn point_at(table: &Table, at: usize) -> mlua::Result<Point> {
    Ok(Point::new(table.get(at)?, table.get(at + 1)?))
}

fn brush(color: String) -> Brush {
    if let Some([r, g, b]) = hex_color(&color) {
        Brush::Color(Color::rgba(r, g, b, 255))
    } else {
        Brush::Token(color)
    }
}

fn hex_color(text: &str) -> Option<[u8; 3]> {
    let hex = text.trim().strip_prefix('#')?;
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let byte = |index: usize| u8::from_str_radix(&hex[index..index + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn render_value(
    handler: &Handler,
    make_context: impl FnOnce(&Lua) -> mlua::Result<Table>,
) -> Option<Table> {
    let lua = handler.lua.lock().ok()?;
    let function: Function = lua.registry_value(&handler.key).ok()?;
    let context = make_context(&lua).ok()?;
    with_budget(&handler.budget, COMMAND_BUDGET, || {
        function.call::<Option<Table>>(context).map_err(script)
    })
    .ok()?
}

fn common_context(
    lua: &Lua,
    body: &str,
    width: f64,
    font_size: f32,
    notes_slice: &[NoteEntry],
    plugins_slice: &[ActivePlugin],
    tasks_slice: &[TaskEntry],
    dataview: Option<&DataviewResult>,
    document_path: Option<&str>,
    links_slice: &[LinkEntry],
    today: &str,
    hour: u8,
) -> mlua::Result<Table> {
    let context = lua.create_table()?;
    context.set("body", body)?;
    context.set("width", width)?;
    context.set("font_size", font_size)?;
    context.set("today", today)?;
    context.set("hour", hour)?;
    if let Some(document_path) = document_path {
        context.set("document_path", document_path)?;
    }
    let notes = lua.create_table()?;
    for (index, note) in notes_slice.iter().enumerate() {
        notes.set(index + 1, note_table(lua, note)?)?;
    }
    context.set("notes", notes)?;
    let tasks = lua.create_table()?;
    for (index, task) in tasks_slice.iter().enumerate() {
        let row = lua.create_table()?;
        row.set("path", task.path.as_str())?;
        row.set("title", task.title.as_str())?;
        row.set("line", task.line)?;
        row.set("done", task.done)?;
        row.set("text", task.text.as_str())?;
        tasks.set(index + 1, row)?;
    }
    context.set("tasks", tasks)?;
    let links = lua.create_table()?;
    for (index, link) in links_slice.iter().enumerate() {
        let row = lua.create_table()?;
        row.set(
            "direction",
            match link.direction {
                LinkDirection::Incoming => "incoming",
                LinkDirection::Outgoing => "outgoing",
            },
        )?;
        if let Some(path) = &link.path {
            row.set("path", path.as_str())?;
        }
        row.set("title", link.title.as_str())?;
        row.set("target", link.target.as_str())?;
        links.set(index + 1, row)?;
    }
    context.set("links", links)?;
    if let Some(dataview) = dataview {
        context.set("dataview", dataview_table(lua, dataview)?)?;
    }
    let plugins = lua.create_table()?;
    let versions = lua.create_table()?;
    for (index, plugin) in plugins_slice.iter().enumerate() {
        plugins.set(index + 1, plugin.id.clone())?;
        versions.set(plugin.id.as_str(), plugin.version.as_str())?;
    }
    context.set("plugins", plugins)?;
    context.set("plugin_versions", versions)?;
    Ok(context)
}

fn dataview_table(lua: &Lua, result: &DataviewResult) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    if let Some(title) = &result.title {
        table.set("title", title.as_str())?;
    }
    let columns = lua.create_table()?;
    for (index, column) in result.columns.iter().enumerate() {
        columns.set(index + 1, column.as_str())?;
    }
    table.set("columns", columns)?;
    let rows = lua.create_table()?;
    for (row_index, row) in result.rows.iter().enumerate() {
        let cells = lua.create_table()?;
        for (cell_index, cell) in row.iter().enumerate() {
            cells.set(cell_index + 1, cell.as_str())?;
        }
        rows.set(row_index + 1, cells)?;
    }
    table.set("rows", rows)?;
    table.set("truncated", result.truncated)?;
    Ok(table)
}

fn run_scene(
    handler: &Handler,
    make_context: impl FnOnce(&Lua) -> mlua::Result<Table>,
) -> Option<Scene> {
    let value = render_value(handler, make_context)?;
    let scene = value.get::<Option<Table>>("scene").ok().flatten()?;
    scene_from_table(&scene, &handler.dir).ok()
}

fn run_block(handler: &Handler, request: &RenderRequest<'_>) -> Option<Scene> {
    run_scene(handler, |lua| block_context(lua, request))
}

fn render_context(lua: &Lua, body: &str, context: milly_api::RenderContext<'_>) -> mlua::Result<Table> {
    common_context(
        lua,
        body,
        context.width,
        context.font_size,
        context.notes,
        context.plugins,
        context.tasks,
        context.dataview,
        context.document_path,
        context.links,
        context.today,
        context.hour,
    )
}

fn block_context(lua: &Lua, request: &RenderRequest<'_>) -> mlua::Result<Table> {
    let context = render_context(lua, request.body, request.context)?;
    context.set("language", request.language)?;
    Ok(context)
}

fn run_tab(handler: &Handler, request: &TabRenderRequest<'_>) -> Option<Scene> {
    run_scene(handler, |lua| tab_context(lua, request))
}

fn tab_context(lua: &Lua, request: &TabRenderRequest<'_>) -> mlua::Result<Table> {
    let context = render_context(lua, "", request.context)?;
    context.set("id", request.id)?;
    context.set("title", request.title)?;
    context.set("query", request.query)?;
    Ok(context)
}

fn run_base_view(handler: &Handler, request: &BaseViewRequest<'_>) -> Option<Scene> {
    let value = render_value(handler, |lua| base_context(lua, request));
    base_scene(value, request, &handler.dir)
}

fn base_context(lua: &Lua, request: &BaseViewRequest<'_>) -> mlua::Result<Table> {
    let context = render_context(lua, request.body, request.context)?;
    context.set("kind", request.kind.as_str())?;
    Ok(context)
}

fn note_table(lua: &Lua, note: &NoteEntry) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    table.set("path", note.path.as_str())?;
    table.set("title", note.title.as_str())?;
    table.set("modified_ms", note.modified_ms)?;
    let fields = lua.create_table()?;
    for field in &note.fields {
        fields.set(field.key.as_str(), field_value(lua, &field.value)?)?;
    }
    table.set("fields", fields)?;
    Ok(table)
}

fn field_value(lua: &Lua, value: &FieldValue) -> mlua::Result<Value> {
    Ok(match value {
        FieldValue::Text(text) => Value::String(lua.create_string(text)?),
        FieldValue::Number(number) => Value::Number(*number),
        FieldValue::Bool(value) => Value::Boolean(*value),
        FieldValue::List(items) => {
            let list = lua.create_table()?;
            for (index, item) in items.iter().enumerate() {
                list.set(index + 1, item.as_str())?;
            }
            Value::Table(list)
        }
    })
}

fn base_scene(value: Option<Table>, request: &BaseViewRequest<'_>, pack: &Path) -> Option<Scene> {
    let table = value?;
    if let Some(scene) = table.get::<Option<Table>>("scene").ok().flatten() {
        return scene_from_table(&scene, pack).ok();
    }
    let size = request.font_size().max(12.0);
    let mut scene = Scene::new();
    let mut y = 4.0;
    let mut any = false;
    let mut push = |text: String, size: f32, brush: &str, y: &mut f64| {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(text)],
            at: Point::new(0.0, *y),
            size,
            brush: Brush::Token(brush.into()),
        });
        *y += f64::from(size) * 1.8;
        any = true;
    };
    if let Some(title) = table.get::<Option<String>>("title").ok().flatten() {
        push(title, size + 2.0, "text", &mut y);
    }
    if let Some(text) = table.get::<Option<String>>("text").ok().flatten() {
        push(text, size, "text", &mut y);
    }
    if let Some(lines) = table.get::<Option<Table>>("lines").ok().flatten() {
        for line in lines.sequence_values::<String>().flatten() {
            push(line, size, "text-muted", &mut y);
        }
    }
    if !any {
        return None;
    }
    Some(scene)
}

/// Whether the running call has used up its time.
fn expired(budget: &Mutex<Option<Instant>>) -> bool {
    budget
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .is_some_and(|deadline| Instant::now() >= deadline)
}

fn with_budget<T>(
    budget: &Arc<Mutex<Option<Instant>>>,
    limit: Duration,
    run: impl FnOnce() -> Result<T, Error>,
) -> Result<T, Error> {
    if let Ok(mut slot) = budget.lock() {
        *slot = Some(Instant::now() + limit);
    }
    let result = run();
    if let Ok(mut slot) = budget.lock() {
        *slot = None;
    }
    result
}

fn script(error: mlua::Error) -> Error {
    Error::Activation(format!("lua: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KernelHost;
    use milly_api::{Approximate, BaseViewLookup};

    fn pack_with_manifest(text: &str, manifest: &str) -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("manifest.toml"), manifest).unwrap();
        std::fs::write(directory.path().join("main.lua"), text).unwrap();
        directory
    }

    fn pack(text: &str) -> tempfile::TempDir {
        pack_with_manifest(
            text,
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
        )
    }

    #[test]
    fn a_manifest_entry_cannot_escape_the_pack_folder() {
        let root = tempfile::tempdir().unwrap();
        let pack_dir = root.path().join("pack");
        std::fs::create_dir_all(&pack_dir).unwrap();
        std::fs::write(
            pack_dir.join("manifest.toml"),
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 17\nentry = \"../escape.lua\"\n",
        )
        .unwrap();
        std::fs::write(pack_dir.join("main.lua"), "milly.log('main')").unwrap();
        std::fs::write(root.path().join("escape.lua"), "milly.log('escape')").unwrap();

        let error = LuaPlugin::load(&pack_dir).err().expect("path escape must fail");
        assert!(matches!(error, Error::Activation(_)), "{error}");
        assert!(error.to_string().contains("manifest entry"), "{error}");
    }

    #[test]
    fn a_pack_cannot_exceed_the_lua_memory_limit() {
        let directory = pack("milly.log(string.rep('x', 20 * 1024 * 1024))");
        let error = LuaPlugin::load(directory.path()).err().expect("oversized Lua heap must fail");
        assert!(matches!(error, Error::Activation(_)), "{error}");
    }

    #[test]
    fn a_pack_registers_and_runs_a_command() {
        let directory = pack(
            r#"
            milly.command("demo.ping", "Demo: ping", function(ctx)
              return { message = "pong:" .. (ctx.note_path or "none") }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let result = host.run("demo.ping").expect("registered").unwrap();
        assert_eq!(result.message.as_deref(), Some("pong:none"));
    }

    #[test]
    fn a_pack_declares_ribbon_menus_and_an_availability_check() {
        let directory = pack_with_manifest(
            r#"
            milly.command("demo.ribbon", "Demo: ribbon", function()
              return { message = "ran" }
            end, { ribbon = true, menus = { "note", "file" } })
            milly.command("demo.only_note", "Demo: note only", function()
              return { message = "ran" }
            end, { check = function(ctx) return ctx.note_path ~= nil end })
            "#,
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 5\nentry = \"main.lua\"\n",
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let ribbon = host
            .commands()
            .list()
            .into_iter()
            .find(|spec| spec.id.as_str() == "demo.ribbon")
            .cloned()
            .unwrap();
        assert!(ribbon.ribbon);
        assert!(ribbon.shown_in(milly_api::CommandMenu::Note));
        assert!(ribbon.shown_in(milly_api::CommandMenu::File));
        let note_only = host
            .commands()
            .list()
            .into_iter()
            .find(|spec| spec.id.as_str() == "demo.only_note")
            .cloned()
            .unwrap();
        assert!(!note_only.ribbon);
        assert!(
            note_only.shown_in(milly_api::CommandMenu::Note),
            "menus default to the note menu"
        );
        assert!(!note_only.shown_in(milly_api::CommandMenu::File));

        // Without an active note the check predicate disables the command.
        assert!(!host.available("demo.only_note"));
        assert!(host.run("demo.only_note").unwrap().is_err());
        host.editor_queue().set_note(Some("/vault/a.md".into()));
        assert!(host.available("demo.only_note"));
        assert_eq!(
            host.run("demo.only_note").unwrap().unwrap().message.as_deref(),
            Some("ran")
        );
    }

    #[test]
    fn a_pack_observes_file_rename_settings_and_active_document_events() {
        let directory = pack(
            r#"
            local seen = {}
            milly.event("note_renamed", function(event)
              seen[#seen + 1] = "renamed:" .. event.from .. "->" .. event.path
            end)
            milly.event("note_created", function(event)
              seen[#seen + 1] = "created:" .. event.path
            end)
            milly.event("note_deleted", function(event)
              seen[#seen + 1] = "deleted:" .. event.path
            end)
            milly.event("active_document_changed", function(event)
              seen[#seen + 1] = "active:" .. (event.path or "")
            end)
            milly.event("settings_changed", function()
              seen[#seen + 1] = "settings"
            end)
            milly.command("demo.seen", "Demo: seen", function()
              return { message = table.concat(seen, "|") }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        host.emit_event(Event {
            kind: EventKind::NoteRenamed,
            path: Some("b.md".into()),
            from: Some("a.md".into()),
        });
        host.emit_event(Event {
            kind: EventKind::NoteCreated,
            path: Some("c.md".into()),
            from: None,
        });
        host.emit_event(Event {
            kind: EventKind::NoteDeleted,
            path: Some("d.md".into()),
            from: None,
        });
        host.emit_event(Event {
            kind: EventKind::ActiveDocumentChanged,
            path: Some("b.md".into()),
            from: None,
        });
        host.emit(EventKind::SettingsChanged, None);
        let result = host.run("demo.seen").unwrap().unwrap();
        assert_eq!(
            result.message.as_deref(),
            Some("renamed:a.md->b.md|created:c.md|deleted:d.md|active:b.md|settings")
        );
    }

    #[test]
    fn a_pack_registers_settings_and_views() {
        let directory = pack(
            r#"
            milly.setting("demo.greeting", "Greeting", "hi")
            milly.view("demo.view", "statusbar", "end", {
              row = {
                { text = "Lua" },
                { button = { id = "demo.poke", label = "Poke" } },
              },
            })
            milly.command("demo.show", "Demo: show", function(ctx)
              return { message = ctx.settings["demo.greeting"] }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let result = host.run("demo.show").unwrap().unwrap();
        assert_eq!(result.message.as_deref(), Some("hi"));
        let views: Vec<&milly_api::View> = host
            .view_registry()
            .for_slot(milly_api::Slot::Statusbar)
            .collect();
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].id.as_str(), "demo.view");
    }

    #[test]
    fn a_pack_registers_rich_settings_and_old_calls_still_work() {
        let directory = pack(
            r#"
            milly.setting("demo.greeting", "Greeting", "hi")
            milly.setting("demo.theme", "Theme", "light", {
              description = "Color scheme",
              group = "Appearance",
              order = 2,
              choices = {
                { value = "light", label = "Light" },
                { value = "dark", label = "Dark" },
              },
            })
            milly.setting("demo.count", "Count", 2, {
              group = "Limits",
              min = 1,
              max = 4,
            })
            milly.setting("demo.advanced", "Advanced", false, {
              show_if = { key = "demo.theme", equals = "dark" },
            })
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let settings = host.plugin_settings();
        assert_eq!(settings.len(), 4);
        let theme = settings.iter().find(|setting| setting.key == "demo.theme").unwrap();
        assert_eq!(theme.description.as_deref(), Some("Color scheme"));
        assert_eq!(theme.group.as_deref(), Some("Appearance"));
        assert_eq!(theme.order, Some(2));
        assert_eq!(
            theme.choices.iter().map(|choice| (choice.value.as_str(), choice.label.as_str())).collect::<Vec<_>>(),
            [("light", "Light"), ("dark", "Dark")]
        );
        let count = settings.iter().find(|setting| setting.key == "demo.count").unwrap();
        assert_eq!((count.min, count.max), (Some(1.0), Some(4.0)));
        let advanced = settings.iter().find(|setting| setting.key == "demo.advanced").unwrap();
        let condition = advanced.show_if.as_ref().expect("show_if condition");
        assert_eq!(condition.key.as_str(), "demo.theme");
        assert!(condition.matches(&SettingValue::Text("dark".into())));

        assert!(host.settings().unwrap().set("demo.theme", SettingValue::Text("neon".into())).is_err());
        assert!(host.settings().unwrap().set("demo.count", SettingValue::Number(9.0)).is_err());
        host.settings().unwrap().set("demo.theme", SettingValue::Text("dark".into())).unwrap();
        host.settings().unwrap().set("demo.count", SettingValue::Number(4.0)).unwrap();
        let settings = host.plugin_settings();
        assert_eq!(
            settings.iter().find(|setting| setting.key == "demo.theme").unwrap().value,
            SettingValue::Text("dark".into())
        );
    }

    #[test]
    fn a_pack_reads_app_secrets_by_name_and_missing_or_removed_secrets_are_absent() {
        let directory = pack(
            r#"
            milly.setting("demo.token", "API token", "", { secret = true })
            milly.command("demo.check", "Demo: check", function(ctx)
              local token = ctx.secrets["demo.token"]
              if token == "tok-123" and ctx.settings["demo.token"] == token then
                return { message = "ok" }
              end
              return { message = "missing" }
            end)
            "#,
        );
        let plugin = LuaPlugin::load(directory.path()).unwrap();
        let manifest = plugin.manifest().clone();
        let mut registry = crate::PluginRegistry::new();
        registry.register(manifest, Box::new(plugin)).unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        assert_eq!(host.run("demo.check").unwrap().unwrap().message.as_deref(), Some("missing"));
        host.replace_secrets(std::collections::BTreeMap::from([(
            "demo.token".into(),
            "tok-123".into(),
        )]));
        assert_eq!(host.run("demo.check").unwrap().unwrap().message.as_deref(), Some("ok"));

        let settings = host.plugin_settings();
        let token = settings.iter().find(|setting| setting.key == "demo.token").unwrap();
        assert!(token.secret);
        assert_eq!(token.value, SettingValue::Text("secret:demo.token".into()));
        let persisted = host.plugin_setting_values();
        assert_eq!(persisted[0].value, SettingValue::Text("secret:demo.token".into()));
        assert!(
            host.messages().iter().all(|(_, message)| !message.contains("tok-123")),
            "secrets must not leak into logs"
        );

        host.set_secret("demo.token", None);
        assert_eq!(host.run("demo.check").unwrap().unwrap().message.as_deref(), Some("missing"));
    }

    #[test]
    fn a_pack_reads_only_its_own_secrets_in_commands_and_checks() {
        let a_dir = pack_with_manifest(
            r#"
            milly.setting("demo.a.token", "A token", "", { secret = true })
            milly.command("a.read", "A: read", function(ctx)
              return { message = tostring(ctx.secrets["demo.a.token"])
                .. "|" .. tostring(ctx.secrets["demo.b.token"])
                .. "|" .. tostring(ctx.secrets["milly.github.token"])
                .. "|" .. tostring(ctx.settings["demo.a.token"]) }
            end, {
              check = function(ctx)
                return ctx.secrets["demo.b.token"] == nil and ctx.secrets["milly.github.token"] == nil
              end,
            })
            "#,
            "id = \"demo.a\"\nname = \"A\"\nversion = \"0.1.0\"\napi_version = 16\nentry = \"main.lua\"\n",
        );
        let b_dir = pack_with_manifest(
            r#"
            milly.setting("demo.b.token", "B token", "", { secret = true })
            milly.command("b.read", "B: read", function(ctx)
              return { message = tostring(ctx.secrets["demo.b.token"])
                .. "|" .. tostring(ctx.secrets["demo.a.token"]) }
            end, {
              check = function(ctx)
                return ctx.secrets["demo.a.token"] == nil
              end,
            })
            "#,
            "id = \"demo.b\"\nname = \"B\"\nversion = \"0.1.0\"\napi_version = 16\nentry = \"main.lua\"\n",
        );
        let a_plugin = LuaPlugin::load(a_dir.path()).unwrap();
        let b_plugin = LuaPlugin::load(b_dir.path()).unwrap();
        let mut registry = crate::PluginRegistry::new();
        registry
            .register(a_plugin.manifest().clone(), Box::new(a_plugin))
            .unwrap();
        registry
            .register(b_plugin.manifest().clone(), Box::new(b_plugin))
            .unwrap();
        let mut host = KernelHost::default();
        host.replace_secrets(std::collections::BTreeMap::from([
            ("demo.a.token".into(), "a-secret".into()),
            ("demo.b.token".into(), "b-secret".into()),
            ("milly.github.token".into(), "host-secret".into()),
        ]));
        registry.activate(&mut host);

        assert!(host.available("a.read"));
        assert_eq!(
            host.run("a.read").unwrap().unwrap().message.as_deref(),
            Some("a-secret|nil|nil|a-secret")
        );
        assert!(host.available("b.read"));
        assert_eq!(
            host.run("b.read").unwrap().unwrap().message.as_deref(),
            Some("b-secret|nil")
        );
    }

    #[test]
    fn a_pack_registers_a_base_view() {
        let directory = pack(
            r#"
            milly.base_view("calendar", function(ctx)
              return {
                title = "Calendar",
                text = ctx.kind .. ":" .. #ctx.notes .. ":" .. (ctx.plugin_versions["milly.calendar"] or "?") .. ":" .. tostring(ctx.plugins[1]),
              }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let kind = milly_api::BaseViewKind::from("calendar");
        let plugins = [milly_api::ActivePlugin::new("milly.calendar", "0.2.1")];
        let request = BaseViewRequest {
            kind: &kind,
            body: "views:\n  - type: calendar\n",
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &plugins,
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
        };
        let scene = host
            .base_view_registry()
            .render_base_view(&kind, &request)
            .expect("base view");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. }
                if spans.iter().any(|span| span.text == "calendar:0:0.2.1:milly.calendar")
        )));
    }

    #[test]
    fn a_pack_observes_events() {
        let directory = pack(
            r#"
            local seen = 0
            milly.event("note_opened", function(event) seen = seen + 1 end)
            milly.command("demo.seen", "Demo: seen", function()
              return { message = tostring(seen) }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        host.emit(EventKind::NoteOpened, Some("a.md".into()));
        let result = host.run("demo.seen").unwrap().unwrap();
        assert_eq!(result.message.as_deref(), Some("1"));
    }

    #[test]
    fn a_pack_can_queue_actions_from_an_event() {
        let directory = pack_with_manifest(
            r##"
            milly.view("demo.view", "statusbar", "end", { text = "before" })
            milly.event("note_opened", function(event)
              return {
                message = "opened " .. (event.path or ""),
                insert = "hello",
                replace = { start = 0, stop = 0, text = "!" },
                view_update = { id = "demo.view", body = { text = "after" } },
              }
            end)
            "##,
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n[permissions]\nvault_write = true\n",
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        host.emit(EventKind::NoteOpened, Some("a.md".into()));
        assert_eq!(
            host.editor_queue().take(),
            [
                crate::TextEdit::Insert("hello".into()),
                crate::TextEdit::Replace {
                    range: 0..0,
                    text: "!".into()
                },
            ]
        );
        assert_eq!(host.take_notices(), ["opened a.md"]);
        let view = host
            .view_registry()
            .for_slot(Slot::Statusbar)
            .next()
            .expect("view");
        assert_eq!(view.body, ViewBody::Text("after".into()));
        assert!(host.take_views_changed(), "view update did not mark the shell dirty");
    }

    #[test]
    fn event_edits_require_vault_write() {
        let directory = pack(
            r#"
            milly.event("note_saved", function()
              return { insert = "x", message = "seen" }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        host.emit(EventKind::NoteSaved, None);
        assert!(host.editor_queue().take().is_empty(), "event edit bypassed vault_write");
        assert_eq!(host.take_notices(), ["seen"]);
        assert!(host.messages().iter().any(
            |(level, message)| *level == crate::Level::Warn && message.contains("vault_write")
        ));
    }

    #[test]
    fn command_edits_require_vault_write() {
        let directory = pack(
            r#"
            milly.command("demo.edit", "Demo: edit", function()
              return { insert = "x", replace = { start = 0, stop = 0, text = "!" } }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        host.editor_queue().set_note(Some("/vault/a.md".into()));

        host.run("demo.edit").unwrap().unwrap();
        assert!(
            host.editor_queue().take().is_empty(),
            "command edit bypassed vault_write"
        );
        assert!(host.messages().iter().any(
            |(level, message)| *level == crate::Level::Warn && message.contains("vault_write")
        ));
    }

    #[test]
    fn command_edits_queue_with_vault_write() {
        let directory = pack_with_manifest(
            r#"
            milly.command("demo.edit", "Demo: edit", function()
              return { insert = "hello", replace = { start = 0, stop = 0, text = "!" } }
            end)
            "#,
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n[permissions]\nvault_write = true\n",
        );
        let plugin = LuaPlugin::load(directory.path()).unwrap();
        let manifest = plugin.manifest().clone();
        let mut registry = crate::PluginRegistry::new();
        registry.register(manifest, Box::new(plugin)).unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        host.editor_queue().set_note(Some("/vault/a.md".into()));

        host.run("demo.edit").unwrap().unwrap();
        assert_eq!(
            host.editor_queue().take(),
            [
                crate::TextEdit::Insert("hello".into()),
                crate::TextEdit::Replace {
                    range: 0..0,
                    text: "!".into()
                },
            ]
        );
    }

    #[test]
    fn command_context_receives_the_scene_hit_argument() {
        let directory = pack_with_manifest(
            r#"
            milly.command("demo.insert", "Demo: insert", function(ctx)
              local value = ctx.args.value
              if not value then
                return { message = "none" }
              end
              return { insert = value, message = value }
            end)
            "#,
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 18\nentry = \"main.lua\"\n[permissions]\nvault_write = true\n",
        );
        let plugin = LuaPlugin::load(directory.path()).unwrap();
        let manifest = plugin.manifest().clone();
        let mut registry = crate::PluginRegistry::new();
        registry.register(manifest, Box::new(plugin)).unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        host.editor_queue().set_note(Some("/vault/a.md".into()));

        assert_eq!(
            host.run("demo.insert").unwrap().unwrap().message.as_deref(),
            Some("none")
        );
        assert!(host.editor_queue().take().is_empty());
        assert_eq!(
            host.run_with_argument("demo.insert", Some("😀"))
                .unwrap()
                .unwrap()
                .message
                .as_deref(),
            Some("😀")
        );
        assert_eq!(
            host.editor_queue().take(),
            [crate::TextEdit::Insert("😀".into())]
        );
        assert_eq!(
            host.run("demo.insert").unwrap().unwrap().message.as_deref(),
            Some("none"),
            "the hit argument must not leak into the next command"
        );
    }

    #[test]
    fn a_scene_draws_pack_images_and_raw_glyphs() {
        let directory = pack(
            r##"
            milly.command("demo.assets", "Demo: assets", function()
              return { scene = {
                { image = { src = "assets/pixel.png", x = 1, y = 2, w = 10, h = 20 } },
                { glyphs = {
                    font = "assets/font.ttf",
                    font_index = 0,
                    size = 12,
                    color = "#112233",
                    items = {
                      { id = 36, x = 1, y = 2 },
                      { id = 37, x = 9, y = 2 },
                    },
                } },
              } }
            end)
            "##,
        );
        let assets = directory.path().join("assets");
        std::fs::create_dir(&assets).unwrap();
        std::fs::write(assets.join("pixel.png"), b"png").unwrap();
        std::fs::write(assets.join("font.ttf"), b"font-bytes").unwrap();
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let scene = host.run("demo.assets").unwrap().unwrap().scene.expect("scene");
        let SceneItem::Image { source, rect } = &scene.items[0] else {
            panic!("image missing");
        };
        assert!(source.ends_with("pixel.png"));
        assert_eq!(*rect, Rect::new(1.0, 2.0, 10.0, 20.0));
        let SceneItem::Glyphs(run) = &scene.items[1] else {
            panic!("glyphs missing");
        };
        assert_eq!(&*run.font.data, b"font-bytes");
        assert_eq!(run.size, 12.0);
        assert_eq!(run.glyphs.len(), 2);
        assert_eq!(run.glyphs[1].id, 37);
        assert_eq!(run.color, Some(Color::rgba(0x11, 0x22, 0x33, 255)));
    }

    #[test]
    fn pack_assets_stay_inside_the_pack() {
        let directory = tempfile::tempdir().unwrap();
        let outside = directory.path().join("outside.png");
        std::fs::write(&outside, b"x").unwrap();
        let pack = directory.path().join("pack");
        std::fs::create_dir(&pack).unwrap();
        assert!(asset_path(&pack, "../outside.png").is_err());
        assert!(asset_path(&pack, &outside.to_string_lossy()).is_err());
    }

    #[test]
    fn a_scene_group_carries_transform_clip_and_nested_items() {
        let directory = pack(
            r#"
            milly.command("demo.group", "Demo: group", function()
              return { scene = {
                { group = {
                    x = 10, y = 20, scale = 2,
                    clip = { x = 0, y = 0, w = 100, h = 80 },
                    items = {
                      { rect = { x = 0, y = 0, w = 10, h = 10, fill = "accent" } },
                      { group = { x = 1, y = 2, items = {
                        { text = "nested", x = 0, y = 0 },
                      } } },
                    },
                } },
              } }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        let scene = host.run("demo.group").unwrap().unwrap().scene.expect("scene");
        let Some(SceneItem::Group { transform, clip, items }) = scene.items.first() else {
            panic!("group missing");
        };
        assert_eq!(transform.matrix, [2.0, 0.0, 0.0, 2.0, 10.0, 20.0]);
        assert!(clip.is_some());
        assert_eq!(items.len(), 2);
        assert!(matches!(items[1], SceneItem::Group { items: ref nested, .. } if nested.len() == 1));
    }

    #[test]
    fn a_scene_can_draw_a_filled_and_stroked_path() {
        let directory = pack(
            r#"
            milly.command("demo.path", "Demo: path", function()
              return { scene = {
                { path = {
                    segments = {
                      { move = { 0, 0 } },
                      { line = { 20, 0 } },
                      { quad = { 30, 10, 20, 20 } },
                      { cubic = { 10, 30, 0, 20, 0, 10 } },
                      { close = true },
                    },
                    fill = "accent",
                    stroke = "border",
                    stroke_width = 2,
                } },
              } }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        let scene = host.run("demo.path").unwrap().unwrap().scene.expect("scene");
        let Some(SceneItem::Path { segments, fill, stroke }) = scene.items.first() else {
            panic!("path missing");
        };
        assert_eq!(segments.len(), 5);
        assert!(matches!(segments[0], PathSegment::MoveTo(_)));
        assert!(matches!(segments[2], PathSegment::QuadTo(..)));
        assert!(matches!(segments[3], PathSegment::CubicTo(..)));
        assert!(matches!(segments[4], PathSegment::Close));
        assert!(fill.is_some() && stroke.is_some());
    }

    #[test]
    fn a_command_can_return_a_scene_and_update_a_view() {
        let directory = pack(
            r##"
            milly.view("demo.view", "statusbar", "end", { text = "before" })
            milly.command("demo.scene", "Demo: scene", function()
              return {
                message = "drawn",
                scene = {
                  { rect = { x = 0, y = 0, w = 80, h = 20, fill = "#102030" } },
                  { text = "scene", x = 4, y = 4, size = 12, color = "text" },
                  hits = {
                    { id = "task:Notes/Plan.md|3", x = 4, y = 4, w = 12, h = 12 },
                  },
                },
                view_update = { id = "demo.view", body = { text = "after" } },
              }
            end)
            "##,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let result = host.run("demo.scene").unwrap().unwrap();
        assert_eq!(result.message.as_deref(), Some("drawn"));
        let scene = result.scene.expect("scene");
        assert!(scene.items.iter().any(|item| matches!(item, SceneItem::Rect { .. })));
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "scene")
        )));
        assert_eq!(
            scene.hits,
            vec![HitRegion {
                id: "task:Notes/Plan.md|3".into(),
                rect: Rect::new(4.0, 4.0, 12.0, 12.0),
            }]
        );
        let view = host
            .view_registry()
            .for_slot(milly_api::Slot::Statusbar)
            .next()
            .expect("view");
        assert!(matches!(&view.body, ViewBody::Text(text) if text == "after"));
    }

    #[test]
    fn a_pack_registers_a_block_renderer() {
        let directory = pack(
            r#"
            milly.block("demo", function(ctx)
              return { scene = {
                { text = "block:" .. ctx.language .. ":" .. (ctx.plugin_versions["demo.dep"] or "?"), x = 0, y = 0, size = 12 },
              } }
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        host.set_active_plugins(vec![milly_api::ActivePlugin::new("demo.dep", "1.2.3")]);

        let scene = host
            .block_renderers()
            .render("demo", "body", 400.0, 14.0, &[], None)
            .expect("scene");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "block:demo:1.2.3")
        )));
    }

    #[test]
    fn a_pack_requests_tasks_for_its_block_renderer() {
        let directory = pack_with_manifest(
            r#"
            milly.block("tasks", function(ctx)
              local first = ctx.tasks[1]
              return { scene = {
                { text = first.path .. "|" .. first.title .. "|" .. first.line .. "|" .. tostring(first.done) .. "|" .. first.text, x = 0, y = 0, size = 12 },
                hits = {
                  { id = "task:" .. first.path .. "|" .. first.line, x = 0, y = 0, w = 12, h = 12 },
                },
              } }
            end, { tasks = true })
            "#,
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 10\nentry = \"main.lua\"\n[permissions]\nvault_read = true\n",
        );
        let plugin = LuaPlugin::load(directory.path()).unwrap();
        let manifest = plugin.manifest().clone();
        let mut registry = crate::PluginRegistry::new();
        registry.register(manifest, Box::new(plugin)).unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        assert!(host.block_renderers().needs_tasks("tasks"));

        let tasks = [TaskEntry {
            path: "Notes/Plan.md".into(),
            title: "Plan".into(),
            line: 3,
            done: true,
            text: "Ship it".into(),
        }];
        let scene = host
            .block_renderers()
            .render_with_tasks("tasks", "", 400.0, 14.0, &[], None, &tasks)
            .expect("scene");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. }
                if spans.iter().any(|span| span.text == "Notes/Plan.md|Plan|3|true|Ship it")
        )));
        assert_eq!(
            scene.hits,
            vec![HitRegion {
                id: "task:Notes/Plan.md|3".into(),
                rect: Rect::new(0.0, 0.0, 12.0, 12.0),
            }]
        );
    }

    #[test]
    fn a_pack_without_vault_read_does_not_receive_tasks() {
        let directory = pack(
            r#"
            milly.block("tasks", function(ctx)
              return { scene = { { text = tostring(#ctx.tasks), x = 0, y = 0, size = 12 } } }
            end, { tasks = true })
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        assert!(!host.block_renderers().needs_tasks("tasks"));
    }

    #[test]
    fn a_pack_requests_links_and_the_document_path_for_its_block_renderer() {
        let directory = pack_with_manifest(
            r#"
            milly.block("neighbors", function(ctx)
              local first = ctx.links[1]
              local second = ctx.links[2]
              return { scene = {
                { text = (ctx.document_path or "?") .. "|" .. first.direction .. "|" .. first.path .. "|" .. first.title .. "|" .. tostring(second.path) .. "|" .. second.target, x = 0, y = 0, size = 12 },
                hits = { { id = "open:" .. first.path, x = 0, y = 0, w = 40, h = 16 } },
              } }
            end, { links = true })
            "#,
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 10\nentry = \"main.lua\"\n[permissions]\nvault_read = true\n",
        );
        let plugin = LuaPlugin::load(directory.path()).unwrap();
        let manifest = plugin.manifest().clone();
        let mut registry = crate::PluginRegistry::new();
        registry.register(manifest, Box::new(plugin)).unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);
        assert!(host.block_renderers().needs_links("neighbors"));

        let links = [
            LinkEntry {
                direction: LinkDirection::Incoming,
                path: Some("Notes/Source.md".into()),
                title: "Source".into(),
                target: String::new(),
            },
            LinkEntry {
                direction: LinkDirection::Outgoing,
                path: None,
                title: "Missing".into(),
                target: "Missing".into(),
            },
        ];
        let scene = host
            .block_renderers()
            .render_with_inputs(
                "neighbors",
                "",
                400.0,
                14.0,
                crate::RenderInputs {
                    document_path: Some("Notes/Home.md"),
                    links: &links,
                    ..crate::RenderInputs::default()
                },
            )
            .expect("scene");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. }
                if spans.iter().any(|span| span.text == "Notes/Home.md|incoming|Notes/Source.md|Source|nil|Missing")
        )));
        assert_eq!(
            scene.hits,
            vec![HitRegion {
                id: "open:Notes/Source.md".into(),
                rect: Rect::new(0.0, 0.0, 40.0, 16.0),
            }]
        );
    }

    #[test]
    fn a_pack_reads_dataview_results_when_registered() {
        let directory = pack(
            r#"
            milly.block("table", function(ctx)
              return { scene = {
                { text = (ctx.dataview.title or "") .. "|" .. ctx.dataview.rows[1][1] .. "|" .. tostring(ctx.dataview.truncated), x = 0, y = 0, size = 12 },
              } }
            end, { dataview = true })
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        let result = DataviewResult {
            title: Some("Books".into()),
            columns: vec!["Name".into()],
            rows: vec![vec!["a".into()]],
            truncated: true,
        };
        let scene = host
            .block_renderers()
            .render("table", "TABLE file.name", 400.0, 14.0, &[], Some(&result))
            .expect("scene");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "Books|a|true")
        )));
    }

    #[test]
    fn a_runaway_command_is_stopped() {
        let directory = pack(
            r#"
            milly.command("demo.loop", "Demo: loop", function()
              while true do end
            end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();

        let result = host.run("demo.loop").expect("registered");
        assert!(result.is_err(), "the watchdog must stop the loop");
    }

    /// Runs `body` as a command on another thread: a missing limit fails the
    /// test instead of hanging it.
    fn run_limited(body: &str) -> Result<Option<String>, String> {
        let directory = pack(&format!("milly.command('demo.run', 'Run', function()\n{body}\nend)"));
        let (done, result) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut plugin = LuaPlugin::load(directory.path()).unwrap();
            let mut host = KernelHost::default();
            plugin.activate(&mut host).unwrap();
            let run = host.run("demo.run").expect("registered");
            let _ = done.send(run.map(|done| done.message).map_err(|error| error.to_string()));
        });
        result.recv_timeout(std::time::Duration::from_secs(10)).unwrap_or_else(|_| panic!("outlived its time limit: {body}"))
    }

    #[test]
    fn a_pack_cannot_outlive_its_time_limit() {
        for body in [
            "coroutine.resume(coroutine.create(function() while true do end end))",
            "coroutine.wrap(function() while true do end end)()",
            "while true do pcall(function() while true do end end) end",
            "while true do coroutine.resume(coroutine.create(function() while true do end end)) end",
            "xpcall(function() while true do end end, function() while true do end end)",
            "setmetatable({}, { __gc = function() while true do end end }) collectgarbage()",
        ] {
            assert!(run_limited(body).is_err(), "{body}");
        }
    }

    #[test]
    fn guarded_functions_keep_their_meaning() {
        let message = run_limited(
            r#"
            local out = {}
            local function add(...) for _, v in ipairs({ ... }) do out[#out + 1] = tostring(v) end end
            add(pcall(function(a, b) return a + b, "two" end, 1, 2))
            add(pcall(function() error({ code = 7 }) end))
            out[#out] = select(2, pcall(function() error({ code = 7 }) end)).code
            add(xpcall(function(a) error("bad" .. a, 0) end, function(e) return e .. "!" end, 1))
            add(xpcall(function(a) return a end, print, 5))
            local co = coroutine.create(function(a)
              local ok, b = pcall(function() return coroutine.yield(a + 1) end)
              return b * 2
            end)
            add(coroutine.resume(co, 1))
            add(coroutine.resume(co, 10))
            add(coroutine.status(co), coroutine.close(co))
            local step = coroutine.wrap(function() coroutine.yield("x") return "y" end)
            add(step(), step())
            add(setmetatable({}, { __index = function(_, key) return key end }).field)
            return { message = table.concat(out, ",") }
            "#,
        );
        assert_eq!(
            message.unwrap().as_deref(),
            Some("true,3,two,false,7,false,bad1!,true,5,true,2,true,20,dead,true,x,y,field")
        );
    }

    #[test]
    fn a_pack_registers_a_tab_renders_context_and_opens_it_from_a_command() {
        let directory = pack_with_manifest(
            r#"
            milly.tab("today", "Today", function(ctx)
              local first = ctx.notes[1]
              local task = ctx.tasks[1]
              return { scene = {
                { text = (ctx.id or "") .. "|" .. (ctx.title or "") .. "|" .. (ctx.query or "") .. "|" .. (ctx.today or "") .. "|" .. tostring(ctx.hour or -1) .. "|" .. (first and first.path or "") .. "|" .. (task and task.text or ""), x = 0, y = 0, size = 12 },
                hits = { { id = "open:" .. (first and first.path or ""), x = 0, y = 0, w = 40, h = 16 } },
              } }
            end, { notes = true, tasks = true, omnibox = "Find" })
            milly.command("today.open", "Today: open", function()
              return { tab = "today" }
            end)
            milly.command("today.open_table", "Today: open table", function()
              return { tab = { id = "today" } }
            end)
            "#,
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 15\nentry = \"main.lua\"\n[permissions]\nvault_read = true\n",
        );
        let plugin = LuaPlugin::load(directory.path()).unwrap();
        let manifest = plugin.manifest().clone();
        let mut registry = crate::PluginRegistry::new();
        registry.register(manifest, Box::new(plugin)).unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        let tabs = host.tab_renderers().tabs();
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].id.as_str(), "today");
        assert_eq!(tabs[0].title, "Today");
        assert_eq!(tabs[0].omnibox.as_deref(), Some("Find"));
        let needs = host.tab_renderers().tab_needs("today");
        assert!(needs.notes && needs.tasks && !needs.links);

        let notes = [NoteEntry {
            path: "Notes/Plan.md".into(),
            title: "Plan".into(),
            fields: Vec::new(),
            modified_ms: 1,
        }];
        let tasks = [TaskEntry {
            path: "Notes/Plan.md".into(),
            title: "Plan".into(),
            line: 3,
            done: false,
            text: "Ship tasks".into(),
        }];
        let scene = host
            .tab_renderers()
            .render_tab(
                "today",
                "ship",
                400.0,
                14.0,
                crate::RenderInputs {
                    notes: &notes,
                    tasks: &tasks,
                    today: "2026-12-22",
                    hour: 9,
                    ..crate::RenderInputs::default()
                },
            )
            .expect("tab scene");
        assert!(matches!(
            &scene.items[0],
            SceneItem::Text { spans, .. }
                if spans.iter().any(|span| span.text == "today|Today|ship|2026-12-22|9|Notes/Plan.md|Ship tasks")
        ));
        assert_eq!(scene.hits[0].id, "open:Notes/Plan.md");

        let opened = host.run("today.open").unwrap().unwrap();
        assert_eq!(opened.tab, Some(TabId::from("today")));
        let opened = host.run("today.open_table").unwrap().unwrap();
        assert_eq!(opened.tab, Some(TabId::from("today")));
    }

    #[test]
    fn a_script_cannot_reach_os_or_io() {
        let directory = pack(
            r#"
            assert(os == nil, "os must be nil")
            assert(io == nil, "io must be nil")
            assert(require == nil, "require must be nil")
            milly.command("demo.ok", "Demo: ok", function() return { message = "ok" } end)
            "#,
        );
        let mut plugin = LuaPlugin::load(directory.path()).unwrap();
        let mut host = KernelHost::default();
        plugin.activate(&mut host).unwrap();
        assert_eq!(
            host.run("demo.ok").unwrap().unwrap().message.as_deref(),
            Some("ok")
        );
    }
}
