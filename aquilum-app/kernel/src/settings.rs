use std::collections::BTreeMap;

use milly_api::{
    Error, PluginId, SettingKey, SettingSpec, SettingValue, SettingsApi, Subscription,
};

/// One registered setting with the plugin that owns it.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginSetting {
    pub plugin: String,
    pub key: String,
    pub title: String,
    pub value: SettingValue,
}

/// Saved value loaded before plugins activate.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginSettingValue {
    pub plugin: String,
    pub key: String,
    pub value: SettingValue,
}

struct Registered {
    owner: Option<PluginId>,
    spec: SettingSpec,
}

/// Plugin settings kept in memory for the running host. Native seeds saved
/// values before activation and writes the snapshot after a change.
#[derive(Default)]
pub struct SettingsRegistry {
    specs: BTreeMap<SettingKey, Registered>,
    values: BTreeMap<SettingKey, SettingValue>,
    saved: BTreeMap<(String, String), SettingValue>,
    owner: Option<PluginId>,
    changed: bool,
    next: u64,
}

impl SettingsRegistry {
    /// Load values from disk before plugins register their defaults.
    pub fn seed(&mut self, values: Vec<PluginSettingValue>) {
        self.saved = values
            .into_iter()
            .map(|value| ((value.plugin, value.key), value.value))
            .collect();
    }

    /// The plugin whose `activate` is running; its registrations get this owner.
    pub fn set_owner(&mut self, owner: Option<PluginId>) {
        self.owner = owner;
    }

    /// Values and metadata for the settings UI, grouped by plugin id.
    pub fn snapshot(&self) -> Vec<PluginSetting> {
        let mut out: Vec<PluginSetting> = self
            .specs
            .iter()
            .filter_map(|(key, registered)| {
                let value = self.values.get(key)?.clone();
                Some(PluginSetting {
                    plugin: registered
                        .owner
                        .as_ref()
                        .map(|owner| owner.as_str().to_owned())
                        .unwrap_or_default(),
                    key: key.as_str().to_owned(),
                    title: registered.spec.title.clone(),
                    value,
                })
            })
            .collect();
        out.sort_by(|left, right| {
            left.plugin
                .cmp(&right.plugin)
                .then_with(|| left.key.cmp(&right.key))
        });
        out
    }

    /// Set a value only when `plugin` owns the setting. Used by the settings UI
    /// so one plugin cannot edit another plugin's options.
    pub fn set_owned(
        &mut self,
        plugin: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), Error> {
        let key = SettingKey::from(key);
        let registered = self
            .specs
            .get(&key)
            .ok_or_else(|| Error::Settings(format!("unknown setting {key}")))?;
        let owner = registered
            .owner
            .as_ref()
            .map(|owner| owner.as_str())
            .unwrap_or_default();
        if owner != plugin {
            return Err(Error::Settings(format!(
                "setting {key} does not belong to {plugin}"
            )));
        }
        self.values.insert(key, value);
        self.changed = true;
        Ok(())
    }

    /// Values to persist: active settings plus entries for plugins that are
    /// currently disabled so re-enabling them restores their options.
    pub fn persisted(&self) -> Vec<PluginSettingValue> {
        let mut values = self.saved.clone();
        for (key, registered) in &self.specs {
            if let Some(value) = self.values.get(key) {
                let plugin = registered
                    .owner
                    .as_ref()
                    .map(|owner| owner.as_str().to_owned())
                    .unwrap_or_default();
                values.insert((plugin, key.as_str().to_owned()), value.clone());
            }
        }
        values
            .into_iter()
            .map(|((plugin, key), value)| PluginSettingValue {
                plugin,
                key,
                value,
            })
            .collect()
    }

    /// True when a value changed since the last successful save.
    pub fn changed(&self) -> bool {
        self.changed
    }

    pub fn clear_changed(&mut self) {
        self.changed = false;
    }
}

impl SettingsApi for SettingsRegistry {
    fn register(&mut self, spec: SettingSpec) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        let key = spec.setting_key();
        // Setting keys are global across plugins: a second plugin cannot take
        // over an existing key, so the first registration keeps its owner.
        if self.specs.get(&key).is_some_and(|existing| existing.owner != self.owner) {
            return subscription;
        }
        let saved = self.owner.as_ref().and_then(|owner| {
            self.saved
                .get(&(owner.as_str().to_owned(), key.as_str().to_owned()))
                .cloned()
        });
        self.values
            .insert(key.clone(), saved.unwrap_or_else(|| spec.default.clone()));
        self.specs.insert(
            key,
            Registered {
                owner: self.owner.clone(),
                spec,
            },
        );
        subscription
    }

    fn get(&self, key: &str) -> Option<SettingValue> {
        self.values.get(&SettingKey::from(key)).cloned()
    }

    fn set(&mut self, key: &str, value: SettingValue) -> Result<(), Error> {
        let key = SettingKey::from(key);
        let registered = self
            .specs
            .get(&key)
            .ok_or_else(|| Error::Settings(format!("unknown setting {key}")))?;
        if let Some(owner) = &self.owner {
            let setting_owner = registered.owner.as_ref().map_or("", |owner| owner.as_str());
            if setting_owner != owner.as_str() {
                return Err(Error::Settings(format!(
                    "setting {key} does not belong to {owner}"
                )));
            }
        }
        self.values.insert(key, value);
        self.changed = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> SettingSpec {
        SettingSpec {
            key: "demo.count".into(),
            title: "Demo count".into(),
            default: SettingValue::Number(1.0),
        }
    }

    #[test]
    fn settings_start_at_their_default_and_can_change() {
        let mut settings = SettingsRegistry::default();
        settings.register(spec());

        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(1.0)));
        settings
            .set("demo.count", SettingValue::Number(2.0))
            .unwrap();
        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(2.0)));
    }

    #[test]
    fn an_unknown_setting_is_an_error() {
        let mut settings = SettingsRegistry::default();
        assert!(matches!(
            settings.set("absent", SettingValue::Bool(true)),
            Err(Error::Settings(message)) if message.contains("absent")
        ));
    }

    #[test]
    fn saved_values_win_over_defaults_and_snapshots_name_the_owner() {
        let mut settings = SettingsRegistry::default();
        settings.seed(vec![PluginSettingValue {
            plugin: "demo.lua".into(),
            key: "demo.count".into(),
            value: SettingValue::Number(9.0),
        }]);
        settings.set_owner(Some(PluginId::from("demo.lua")));
        settings.register(spec());
        settings.set_owner(None);

        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(9.0)));
        let snapshot = settings.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].plugin, "demo.lua");
        assert_eq!(snapshot[0].title, "Demo count");
        assert_eq!(snapshot[0].value, SettingValue::Number(9.0));
    }

    #[test]
    fn the_ui_can_only_change_the_owning_plugins_setting() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.lua")));
        settings.register(spec());
        settings.set_owner(None);

        settings
            .set_owned("demo.lua", "demo.count", SettingValue::Number(3.0))
            .unwrap();
        assert!(matches!(
            settings.set_owned("other.lua", "demo.count", SettingValue::Number(4.0)),
            Err(Error::Settings(message)) if message.contains("does not belong")
        ));
        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(3.0)));
    }

    #[test]
    fn persisted_values_keep_settings_of_disabled_plugins() {
        let mut settings = SettingsRegistry::default();
        settings.seed(vec![PluginSettingValue {
            plugin: "off.lua".into(),
            key: "off.value".into(),
            value: SettingValue::Bool(true),
        }]);
        settings.set_owner(Some(PluginId::from("on.lua")));
        settings.register(SettingSpec {
            key: "on.value".into(),
            title: "On".into(),
            default: SettingValue::Text("a".into()),
        });
        settings.set_owner(None);
        settings
            .set("on.value", SettingValue::Text("b".into()))
            .unwrap();

        let persisted = settings.persisted();
        assert!(persisted.iter().any(|value| value.plugin == "off.lua"
            && value.key == "off.value"
            && value.value == SettingValue::Bool(true)));
        assert!(persisted.iter().any(|value| value.plugin == "on.lua"
            && value.key == "on.value"
            && value.value == SettingValue::Text("b".into())));
    }

    #[test]
    fn a_plugin_cannot_change_another_plugins_setting() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.lua")));
        settings.register(spec());
        settings.set_owner(Some(PluginId::from("other.lua")));

        assert!(matches!(
            settings.set("demo.count", SettingValue::Number(5.0)),
            Err(Error::Settings(message)) if message.contains("does not belong")
        ));
        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(1.0)));

        settings.set_owner(Some(PluginId::from("demo.lua")));
        settings.set("demo.count", SettingValue::Number(5.0)).unwrap();
        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(5.0)));
    }

    #[test]
    fn a_duplicate_key_stays_owned_by_the_first_plugin() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("first.lua")));
        settings.register(spec());
        settings.set_owner(Some(PluginId::from("second.lua")));
        settings.register(SettingSpec {
            key: "demo.count".into(),
            title: "Other".into(),
            default: SettingValue::Number(2.0),
        });
        settings.set_owner(None);

        let snapshot = settings.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].plugin, "first.lua");
        assert_eq!(snapshot[0].title, "Demo count");
    }
}
