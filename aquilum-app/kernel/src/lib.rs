//! Headless plugin host: manifests, registry, commands and activation.
//!
//! The kernel knows nothing about Masonry/vello or concrete features. It checks
//! the declared `api_version`, keeps one plugin per id and activates them in id
//! order, so one broken plugin cannot stop the others.

mod command;
mod vault;

pub use command::CommandRegistry;
pub use vault::KernelVault;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use milly_api::{
    API_VERSION, CommandRegistrar, CommandResult, Error, Host, Log, Manifest, Plugin, PluginId,
    VaultApi,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// Host implementation used at startup. It records plugin logs, owns the
/// command registry and exposes the current vault scope.
#[derive(Default)]
pub struct KernelHost {
    messages: Mutex<Vec<(Level, String)>>,
    commands: CommandRegistry,
    vault: Option<KernelVault>,
}

impl KernelHost {
    pub fn new(vault: Option<KernelVault>) -> Self {
        KernelHost {
            messages: Mutex::new(Vec::new()),
            commands: CommandRegistry::new(),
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

    pub fn vault_root(&self) -> Option<PathBuf> {
        self.vault.as_ref().map(KernelVault::root_path)
    }

    pub fn set_vault_root(&self, root: PathBuf) {
        if let Some(vault) = &self.vault {
            vault.set_root(root);
        }
    }

    /// Run a registered command. The entry is taken out of the map while it
    /// runs, so the callback can borrow the host (commands/vault/log) safely.
    pub fn run(&mut self, id: &str) -> Option<Result<CommandResult, Error>> {
        let mut entry = self.commands.take(id)?;
        let result = (entry.run)(self);
        self.commands.put(entry.spec.id.clone(), entry);
        Some(result)
    }

    fn push(&self, level: Level, message: &str) {
        if let Ok(mut messages) = self.messages.lock() {
            messages.push((level, message.to_owned()));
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
}

struct Registered {
    _manifest: Manifest,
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
        self.plugins.insert(
            id,
            Registered {
                _manifest: manifest,
                plugin,
            },
        );
        Ok(())
    }

    /// Activate every registered plugin in id order. Errors are returned per
    /// plugin; activation continues after a failure.
    pub fn activate(&mut self, host: &mut dyn Host) -> Vec<(PluginId, Result<(), Error>)> {
        self.plugins
            .iter_mut()
            .map(|(id, registered)| (id.clone(), registered.plugin.activate(host)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{CommandSpec, Subscription};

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
                CommandSpec {
                    id: "cmd.run".into(),
                    title: "Run".into(),
                },
                run,
            );
            assert!(subscription.id() > 0);
            Ok(())
        }
    }

    fn manifest(id: &str) -> Manifest {
        Manifest::parse(&format!(
            "id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1\"\napi_version = {API_VERSION}\n"
        ))
        .unwrap()
    }

    fn plugin(id: &'static str) -> Box<dyn Plugin> {
        Box::new(TestPlugin { id, fail: false })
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
        foreign.api_version = 9;
        assert!(matches!(
            registry.register(foreign, plugin("x.plugin")),
            Err(Error::ApiVersion { found: 9, .. })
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
    fn a_plugin_command_is_registered_and_runs_through_the_host() {
        let mut registry = PluginRegistry::new();
        registry
            .register(manifest("cmd.plugin"), Box::new(CommandPlugin))
            .unwrap();
        let mut host = KernelHost::default();
        registry.activate(&mut host);

        assert_eq!(host.commands().list()[0].id, "cmd.run");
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
    fn the_kernel_vault_creates_reads_writes_and_numbers_names() {
        use std::sync::Arc;

        let directory =
            std::env::temp_dir().join(format!("milly-kernel-vault-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let root = directory.join("vault");
        let data = directory.join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        let core = Arc::new(aquilum_core::Core::open(&data, Arc::new(|_| {})));
        let mut vault = KernelVault::new(Arc::clone(&core), root);

        let first = vault.create_note("День", "# День\n").unwrap();
        assert_eq!(first, "День.md");
        vault.write("День.md", "изменено").unwrap();
        assert_eq!(vault.read("День.md").unwrap(), "изменено");
        let second = vault.create_note("День", "x").unwrap();
        assert_eq!(second, "День (1).md");
        assert!(vault.read("../escape.md").is_err());
        core.shutdown();
        let _ = std::fs::remove_dir_all(&directory);
    }
}
