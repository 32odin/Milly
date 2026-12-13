//! Headless plugin host: manifests, registry and activation.
//!
//! The kernel knows nothing about Masonry/vello or concrete features. It checks
//! the declared `api_version`, keeps one plugin per id and activates them in id
//! order, so one broken plugin cannot stop the others.

use std::collections::BTreeMap;

use milly_api::{API_VERSION, Error, Host, Log, Manifest, Plugin, PluginId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    Warn,
    Error,
}

/// Host implementation used at startup. It records what plugins log so the UI
/// can surface it; command/event registries arrive in a later slice.
#[derive(Default)]
pub struct KernelHost {
    messages: std::sync::Mutex<Vec<(Level, String)>>,
}

impl KernelHost {
    pub fn messages(&self) -> Vec<(Level, String)> {
        self.messages
            .lock()
            .map(|messages| messages.clone())
            .unwrap_or_default()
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
}
