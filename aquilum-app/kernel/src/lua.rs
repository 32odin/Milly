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
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use milly_api::{
    CommandResult, CommandSpec, EditorApi, Error, Host, Manifest, Placement, Plugin, PluginId,
    SettingSpec, SettingValue, Slot, View, ViewBody,
};
use mlua::{Function, HookTriggers, Lua, RegistryKey, Table, Value, VmState};

/// A pack may take this long to initialise.
const ACTIVATION_BUDGET: Duration = Duration::from_millis(250);
/// A single command callback may take this long.
const COMMAND_BUDGET: Duration = Duration::from_millis(150);
/// How often the hook checks the wall clock. Low values cost more overhead.
const INSTRUCTION_STEP: u32 = 100_000;

/// A loaded `.milly/plugins/<id>` pack.
pub struct LuaPlugin {
    manifest: Manifest,
    lua: Arc<Mutex<Lua>>,
    budget: Arc<Mutex<Option<Instant>>>,
    commands: Vec<LuaCommand>,
    settings: Vec<SettingSpec>,
    views: Vec<View>,
    logs: Vec<String>,
}

struct LuaCommand {
    id: String,
    title: String,
    handler: RegistryKey,
}

/// Keeps the Lua state alive while its registry key is dropped.
struct Handler {
    key: RegistryKey,
    lua: Arc<Mutex<Lua>>,
    budget: Arc<Mutex<Option<Instant>>>,
    settings: Vec<String>,
}

impl LuaPlugin {
    /// Load and compile a pack from its folder.
    pub fn load(dir: &Path) -> Result<Self, Error> {
        let manifest = read_manifest(dir)?;
        let entry = if manifest.entry.ends_with(".lua") {
            manifest.entry.clone()
        } else {
            "main.lua".to_owned()
        };
        let source = fs::read_to_string(dir.join(&entry)).map_err(|error| {
            Error::Activation(format!("{}: {error}", dir.join(&entry).display()))
        })?;

        let lua = Lua::new();
        let _ = lua.set_memory_limit(16 * 1024 * 1024);
        let budget = Arc::new(Mutex::new(None));
        let hook_budget = Arc::clone(&budget);
        lua.set_hook(
            HookTriggers::new().every_nth_instruction(INSTRUCTION_STEP),
            move |_, _| {
                if hook_budget
                    .lock()
                    .ok()
                    .and_then(|slot| *slot)
                    .is_some_and(|deadline| Instant::now() >= deadline)
                {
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
                lua.create_function(move |lua, (id, title, handler): (String, String, Function)| {
                    let key = lua.create_registry_value(handler)?;
                    if let Ok(mut registered) = commands.lock() {
                        registered.commands.push(LuaCommand {
                            id,
                            title,
                            handler: key,
                        });
                    }
                    Ok(())
                })
                .map_err(script)?,
            )
            .map_err(script)?;
        let settings = Arc::clone(&registrations);
        milly
            .set(
                "setting",
                lua.create_function(
                    move |_, (key, title, default): (String, String, Value)| {
                        let default = setting_value(&default)?;
                        if let Ok(mut registered) = settings.lock() {
                            registered.settings.push(SettingSpec {
                                key,
                                title,
                                default,
                            });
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
                            id,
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

        with_budget(&budget, ACTIVATION_BUDGET, || {
            lua.load(&source)
                .set_name(&entry)
                .exec()
                .map_err(script)
        })?;

        let Registrations {
            commands,
            settings,
            views,
            logs,
        } = registrations
            .lock()
            .map(|mut registered| std::mem::take(&mut *registered))
            .unwrap_or_default();
        Ok(LuaPlugin {
            manifest,
            lua: Arc::new(Mutex::new(lua)),
            budget,
            commands,
            settings,
            views,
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
            .map(|spec| spec.key.clone())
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
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        for command in self.commands.drain(..) {
            let handler = Handler {
                key: command.handler,
                lua: Arc::clone(&self.lua),
                budget: Arc::clone(&self.budget),
                settings: setting_keys.clone(),
            };
            commands.register(
                CommandSpec {
                    id: command.id,
                    title: command.title,
                },
                Box::new(move |host| run(&handler, host)),
            );
        }
        Ok(())
    }
}

#[derive(Default)]
struct Registrations {
    commands: Vec<LuaCommand>,
    settings: Vec<SettingSpec>,
    views: Vec<View>,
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
    actions(host, value)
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
    let note = host.editor().and_then(|editor| editor.note_path());
    context.set("note_path", note).map_err(script)?;
    if !settings.is_empty()
        && let Some(api) = host.settings()
    {
        let table = lua.create_table().map_err(script)?;
        for key in settings {
            if let Some(value) = api.get(key) {
                table
                    .set(key.as_str(), setting_lua(lua, &value).map_err(script)?)
                    .map_err(script)?;
            }
        }
        context.set("settings", table).map_err(script)?;
    }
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
    context.set("args", args).map_err(script)?;
    Ok(context)
}

fn actions(host: &mut dyn Host, value: Option<Table>) -> Result<CommandResult, Error> {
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
    if let Some(insert) = table.get::<Option<String>>("insert").map_err(script)? {
        editor(host)?.insert_text(&insert);
    }
    if let Some(replace) = table.get::<Option<Table>>("replace").map_err(script)? {
        let start = replace.get::<usize>("start").map_err(script)?;
        let end = replace.get::<usize>("end").map_err(script)?;
        let text = replace.get::<String>("text").map_err(script)?;
        editor(host)?.replace_range(start..end, &text);
    }
    Ok(result)
}

fn editor(host: &mut dyn Host) -> Result<&mut dyn EditorApi, Error> {
    host.editor()
        .ok_or_else(|| Error::Editor("no active editor".into()))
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

    fn pack(text: &str) -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(
            directory.path().join("manifest.toml"),
            "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 0\nentry = \"main.lua\"\n",
        )
        .unwrap();
        std::fs::write(directory.path().join("main.lua"), text).unwrap();
        directory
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
        assert_eq!(views[0].id, "demo.view");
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
