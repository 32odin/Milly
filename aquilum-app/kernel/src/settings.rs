use std::collections::BTreeMap;

use milly_api::{Error, SettingKey, SettingSpec, SettingValue, SettingsApi, Subscription};

/// In-memory plugin settings. Persistence and the settings UI are host work for
/// a later slice; the contract is stable here.
#[derive(Default)]
pub struct SettingsRegistry {
    values: BTreeMap<SettingKey, SettingValue>,
    next: u64,
}

impl SettingsApi for SettingsRegistry {
    fn register(&mut self, spec: SettingSpec) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        let key = spec.setting_key();
        self.values.insert(key, spec.default);
        subscription
    }

    fn get(&self, key: &str) -> Option<SettingValue> {
        self.values.get(&SettingKey::from(key)).cloned()
    }

    fn set(&mut self, key: &str, value: SettingValue) -> Result<(), Error> {
        let current = self
            .values
            .get_mut(&SettingKey::from(key))
            .ok_or_else(|| Error::Settings(format!("unknown setting {key}")))?;
        *current = value;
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
}
