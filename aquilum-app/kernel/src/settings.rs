use std::collections::BTreeMap;

use milly_api::{
    Error, PluginId, SecretsApi, SettingChoice, SettingCondition, SettingKey, SettingSpec,
    SettingValue, SettingsApi, Subscription,
};

pub(crate) const SECRET_PREFIX: &str = "secret:";

pub(crate) fn secret_reference(key: &str) -> String {
    format!("{SECRET_PREFIX}{key}")
}

/// One registered setting with the plugin that owns it.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginSetting {
    pub plugin: String,
    pub key: String,
    pub title: String,
    pub value: SettingValue,
    pub description: Option<String>,
    pub group: Option<String>,
    pub order: Option<i32>,
    pub choices: Vec<SettingChoice>,
    pub show_if: Option<SettingCondition>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Stored in the app-level secret store; the settings value is a reference.
    pub secret: bool,
    /// Last validation error for a rejected write; cleared by the next valid one.
    pub error: Option<String>,
}

impl PluginSetting {
    pub fn new(
        plugin: impl Into<String>,
        key: impl Into<String>,
        title: impl Into<String>,
        value: SettingValue,
    ) -> Self {
        PluginSetting {
            plugin: plugin.into(),
            key: key.into(),
            title: title.into(),
            value,
            description: None,
            group: None,
            order: None,
            choices: Vec::new(),
            show_if: None,
            min: None,
            max: None,
            secret: false,
            error: None,
        }
    }
}

/// Name of a plugin secret in the app-level store. The plugin id is a part of
/// it, so declaring another plugin's or the host's key gives no access. A slash
/// in the id is escaped: `a/b` + `c` must differ from `a` + `b/c`.
pub fn secret_name(plugin: &str, key: &str) -> String {
    format!("{}/{key}", plugin.replace('%', "%25").replace('/', "%2F"))
}

/// In-memory app secrets loaded from native's app-level store. Plugins read
/// only the secrets owned by their own secret settings (API v16, ADR-0069);
/// the vault settings file only keeps `secret:<key>` references.
#[derive(Default)]
pub struct SecretRegistry {
    values: BTreeMap<String, String>,
    /// Secret setting key -> owning plugin id. Unlisted names are host-only.
    owners: BTreeMap<String, String>,
    /// Plugin whose command/check is running; `None` exposes no plugin secrets.
    owner: Option<PluginId>,
}

impl SecretRegistry {
    pub fn replace(&mut self, values: BTreeMap<String, String>) {
        self.values = values;
    }

    pub fn set(&mut self, name: &str, value: Option<&str>) {
        match value {
            Some(value) if !value.is_empty() => {
                self.values.insert(name.to_owned(), value.to_owned());
            }
            _ => {
                self.values.remove(name);
            }
        }
    }

    pub(crate) fn set_owner(&mut self, owner: Option<PluginId>) {
        self.owner = owner;
    }

    pub(crate) fn set_owners(&mut self, owners: BTreeMap<String, String>) {
        self.owners = owners;
    }

    fn visible(&self, name: &str) -> bool {
        self.owner.as_ref().is_some_and(|owner| {
            self.owners
                .get(name)
                .is_some_and(|expected| expected == owner.as_str())
        })
    }
}

impl SecretsApi for SecretRegistry {
    fn get(&self, name: &str) -> Option<String> {
        let owner = self.owner.as_ref().filter(|_| self.visible(name))?;
        self.values.get(&secret_name(owner.as_str(), name)).cloned()
    }

    fn names(&self) -> Vec<String> {
        let Some(owner) = &self.owner else {
            return Vec::new();
        };
        let prefix = secret_name(owner.as_str(), "");
        self.values
            .keys()
            .filter_map(|name| name.strip_prefix(&prefix))
            .filter(|key| self.visible(key))
            .map(str::to_owned)
            .collect()
    }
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
    subscription: Subscription,
}

/// Plugin settings kept in memory for the running host. Native seeds saved
/// values before activation and writes the snapshot after a change.
#[derive(Default)]
pub struct SettingsRegistry {
    specs: BTreeMap<SettingKey, Registered>,
    values: BTreeMap<SettingKey, SettingValue>,
    saved: BTreeMap<(String, String), SettingValue>,
    errors: BTreeMap<SettingKey, String>,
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
                    description: registered.spec.description.clone(),
                    group: registered.spec.group.clone(),
                    order: registered.spec.order,
                    choices: registered.spec.choices.clone(),
                    show_if: registered.spec.show_if.clone(),
                    min: registered.spec.min,
                    max: registered.spec.max,
                    secret: registered.spec.secret,
                    error: self.errors.get(key).cloned(),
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
        let spec = registered.spec.clone();
        self.write_validated(key, spec, value)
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
                let value = if registered.spec.secret {
                    SettingValue::Text(secret_reference(key.as_str()))
                } else {
                    value.clone()
                };
                values.insert((plugin, key.as_str().to_owned()), value);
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

    /// Registered secret setting keys mapped to their owning plugin id.
    pub fn secret_owners(&self) -> BTreeMap<String, String> {
        self.specs
            .iter()
            .filter_map(|(key, registered)| {
                let owner = registered.owner.as_ref()?;
                registered
                    .spec
                    .secret
                    .then(|| (key.as_str().to_owned(), owner.as_str().to_owned()))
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
        let initial = if spec.secret {
            SettingValue::Text(secret_reference(key.as_str()))
        } else {
            saved
                .filter(|value| spec.validate(value).is_ok())
                .unwrap_or_else(|| spec.default.clone())
        };
        self.values.insert(key.clone(), initial);
        self.errors.remove(&key);
        self.specs.insert(
            key,
            Registered {
                owner: self.owner.clone(),
                spec,
                subscription,
            },
        );
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let Some(key) = self.specs.iter().find_map(|(key, registered)| {
            (registered.subscription == subscription).then(|| key.clone())
        }) else {
            return false;
        };
        let Some(registered) = self.specs.remove(&key) else {
            return false;
        };
        self.values.remove(&key);
        self.errors.remove(&key);
        if let Some(owner) = registered.owner {
            self.saved.remove(&(owner.as_str().to_owned(), key.as_str().to_owned()));
        }
        true
    }

    fn get(&self, key: &str) -> Option<SettingValue> {
        self.values.get(&SettingKey::from(key)).cloned()
    }

    fn is_secret(&self, key: &str) -> bool {
        self.specs
            .get(&SettingKey::from(key))
            .is_some_and(|registered| registered.spec.secret)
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
        let spec = registered.spec.clone();
        self.write_validated(key, spec, value)
    }
}

impl SettingsRegistry {
    fn write_validated(
        &mut self,
        key: SettingKey,
        spec: SettingSpec,
        value: SettingValue,
    ) -> Result<(), Error> {
        if let Err(message) = spec.validate(&value) {
            self.errors.insert(key, message.clone());
            return Err(Error::Settings(format!(
                "setting {}: {message}",
                spec.key
            )));
        }
        self.errors.remove(&key);
        let value = if spec.secret {
            SettingValue::Text(secret_reference(spec.key.as_str()))
        } else {
            value
        };
        self.values.insert(key, value);
        self.changed = true;
        Ok(())
    }

    pub fn mark_changed(&mut self) {
        self.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> SettingSpec {
        SettingSpec::new("demo.count", "Demo count", SettingValue::Number(1.0))
    }

    #[test]
    fn cancelling_a_setting_removes_its_registration() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.lua")));
        let subscription = settings.register(spec());
        assert!(settings.get("demo.count").is_some());
        assert!(settings.cancel(subscription));
        assert!(!settings.cancel(subscription));
        assert!(settings.get("demo.count").is_none());
        assert!(settings.snapshot().is_empty());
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
        settings.register(SettingSpec::new(
            "on.value",
            "On",
            SettingValue::Text("a".into()),
        ));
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
        settings.register(SettingSpec::new(
            "demo.count",
            "Other",
            SettingValue::Number(2.0),
        ));
        settings.set_owner(None);

        let snapshot = settings.snapshot();
        assert_eq!(snapshot.len(), 1);
        assert_eq!(snapshot[0].plugin, "first.lua");
        assert_eq!(snapshot[0].title, "Demo count");
    }

    #[test]
    fn rich_setting_metadata_reaches_the_snapshot() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.lua")));
        let mut spec = SettingSpec::new(
            "demo.theme",
            "Theme",
            SettingValue::Text("light".into()),
        );
        spec.description = Some("Color scheme".into());
        spec.group = Some("Appearance".into());
        spec.order = Some(3);
        spec.choices = vec![
            SettingChoice { value: "light".into(), label: "Light".into() },
            SettingChoice { value: "dark".into(), label: "Dark".into() },
        ];
        spec.show_if = Some(SettingCondition {
            key: "demo.enabled".into(),
            equals: SettingValue::Bool(true),
        });
        settings.register(spec);
        settings.set_owner(None);

        let snapshot = settings.snapshot();
        let setting = &snapshot[0];
        assert_eq!(setting.description.as_deref(), Some("Color scheme"));
        assert_eq!(setting.group.as_deref(), Some("Appearance"));
        assert_eq!(setting.order, Some(3));
        assert_eq!(setting.choices.len(), 2);
        assert!(setting.show_if.is_some());
    }

    #[test]
    fn invalid_writes_are_rejected_and_reported_as_a_field_error() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.lua")));
        let mut choice = SettingSpec::new(
            "demo.theme",
            "Theme",
            SettingValue::Text("light".into()),
        );
        choice.choices = vec![
            SettingChoice { value: "light".into(), label: "Light".into() },
            SettingChoice { value: "dark".into(), label: "Dark".into() },
        ];
        settings.register(choice);
        let mut count = SettingSpec::new("demo.count", "Count", SettingValue::Number(2.0));
        count.min = Some(1.0);
        count.max = Some(4.0);
        settings.register(count);
        settings.set_owner(None);

        assert!(settings.set("demo.theme", SettingValue::Text("neon".into())).is_err());
        assert_eq!(settings.get("demo.theme"), Some(SettingValue::Text("light".into())));
        let snapshot = settings.snapshot();
        let theme = snapshot.iter().find(|setting| setting.key == "demo.theme").unwrap();
        assert!(theme.error.as_deref().is_some_and(|error| error.contains("light, dark")));

        assert!(settings.set("demo.count", SettingValue::Number(9.0)).is_err());
        assert_eq!(settings.get("demo.count"), Some(SettingValue::Number(2.0)));

        settings.set("demo.theme", SettingValue::Text("dark".into())).unwrap();
        let snapshot = settings.snapshot();
        let theme = snapshot.iter().find(|setting| setting.key == "demo.theme").unwrap();
        assert_eq!(theme.error, None);
        assert_eq!(theme.value, SettingValue::Text("dark".into()));
    }

    #[test]
    fn secrets_are_visible_only_to_their_owning_plugin() {
        let mut secrets = SecretRegistry::default();
        secrets.replace(BTreeMap::from([
            (secret_name("demo.a", "demo.a.token"), "a-secret".into()),
            (secret_name("demo.b", "demo.b.token"), "b-secret".into()),
            ("milly.github.token".into(), "host-secret".into()),
        ]));
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.a")));
        let mut spec_a = spec();
        spec_a.key = SettingKey::from("demo.a.token");
        spec_a.secret = true;
        settings.register(spec_a);
        settings.set_owner(Some(PluginId::from("demo.b")));
        let mut spec_b = spec();
        spec_b.key = SettingKey::from("demo.b.token");
        spec_b.secret = true;
        settings.register(spec_b);
        secrets.set_owners(settings.secret_owners());

        assert_eq!(secrets.get("demo.a.token"), None);
        assert!(secrets.names().is_empty());

        secrets.set_owner(Some(PluginId::from("demo.a")));
        assert_eq!(secrets.get("demo.a.token").as_deref(), Some("a-secret"));
        assert_eq!(secrets.get("demo.b.token"), None);
        assert_eq!(secrets.get("milly.github.token"), None);
        assert_eq!(secrets.names(), ["demo.a.token"]);

        secrets.set_owner(Some(PluginId::from("demo.b")));
        assert_eq!(secrets.get("demo.a.token"), None);
        assert_eq!(secrets.get("demo.b.token").as_deref(), Some("b-secret"));
        assert_eq!(secrets.names(), ["demo.b.token"]);
    }

    #[test]
    fn a_slash_in_the_id_cannot_imitate_another_plugin() {
        assert_ne!(secret_name("a/b", "c"), secret_name("a", "b/c"));
        assert_ne!(secret_name("a/b", "c"), secret_name("a%2Fb", "c"));
    }

    #[test]
    fn declaring_a_foreign_key_does_not_reveal_its_secret() {
        let mut secrets = SecretRegistry::default();
        secrets.replace(BTreeMap::from([
            ("milly.github.token".into(), "host-secret".into()),
            (secret_name("demo.absent", "demo.absent.token"), "absent-secret".into()),
        ]));
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.thief")));
        for key in ["milly.github.token", "demo.absent.token", "demo.absent/demo.absent.token"] {
            let mut wanted = spec();
            wanted.key = SettingKey::from(key);
            wanted.secret = true;
            settings.register(wanted);
            secrets.set_owners(settings.secret_owners());
            secrets.set_owner(Some(PluginId::from("demo.thief")));
            assert_eq!(secrets.get(key), None, "{key}");
        }
        assert!(secrets.names().is_empty());
    }

    #[test]
    fn secret_settings_store_only_a_reference_in_snapshot_and_persisted_values() {
        let mut settings = SettingsRegistry::default();
        settings.set_owner(Some(PluginId::from("demo.lua")));
        let mut spec = SettingSpec::new("demo.token", "API token", SettingValue::Text(String::new()));
        spec.secret = true;
        settings.register(spec);
        settings.set_owner(None);
        assert!(settings.is_secret("demo.token"));

        settings
            .set("demo.token", SettingValue::Text("tok-123".into()))
            .unwrap();
        let snapshot = settings.snapshot();
        assert!(snapshot[0].secret);
        assert_eq!(snapshot[0].value, SettingValue::Text("secret:demo.token".into()));
        let persisted = settings.persisted();
        assert_eq!(
            persisted[0].value,
            SettingValue::Text("secret:demo.token".into()),
            "the secret value must never reach plugin-settings.json"
        );
        assert!(!format!("{snapshot:?} {persisted:?}").contains("tok-123"));
    }

    #[test]
    fn an_invalid_saved_value_falls_back_to_the_default() {
        let mut settings = SettingsRegistry::default();
        settings.seed(vec![PluginSettingValue {
            plugin: "demo.lua".into(),
            key: "demo.theme".into(),
            value: SettingValue::Text("removed-choice".into()),
        }]);
        settings.set_owner(Some(PluginId::from("demo.lua")));
        let mut spec = SettingSpec::new(
            "demo.theme",
            "Theme",
            SettingValue::Text("light".into()),
        );
        spec.choices = vec![SettingChoice { value: "light".into(), label: "Light".into() }];
        settings.register(spec);
        settings.set_owner(None);

        assert_eq!(settings.get("demo.theme"), Some(SettingValue::Text("light".into())));
    }
}
