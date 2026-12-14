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

use milly_api::{
    CommandResult, CommandSpec, EditorApi, Error, Host, Manifest, Plugin, PluginId,
};
use mlua::{Function, Lua, RegistryKey, Table, Value};

/// A loaded `.milly/plugins/<id>` pack.
pub struct LuaPlugin {
    manifest: Manifest,
    lua: Arc<Mutex<Lua>>,
    commands: Vec<LuaCommand>,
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

        lua.load(&source)
            .set_name(&entry)
            .exec()
            .map_err(script)?;

        let Registrations { commands, logs } = registrations
            .lock()
            .map(|mut registered| std::mem::take(&mut *registered))
            .unwrap_or_default();
        Ok(LuaPlugin {
            manifest,
            lua: Arc::new(Mutex::new(lua)),
            commands,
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
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        for command in self.commands.drain(..) {
            let handler = Handler {
                key: command.handler,
                lua: Arc::clone(&self.lua),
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
    let context = context(&lua, host, &handler_key(handler))?;
    let value: Option<Table> = function.call(context).map_err(script)?;
    actions(host, value)
}

fn handler_key(handler: &Handler) -> String {
    // Only used as a stable context label; the registry key itself stays opaque.
    format!("#{}", handler.key.id())
}

fn context(lua: &Lua, host: &mut dyn Host, key: &str) -> Result<Table, Error> {
    let context = lua.create_table().map_err(script)?;
    context.set("command", key).map_err(script)?;
    let note = host.editor().and_then(|editor| editor.note_path());
    context.set("note_path", note).map_err(script)?;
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
