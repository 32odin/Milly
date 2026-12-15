//! Persistence for plugin settings in the vault.
//!
//! The file lives next to the plugin packs (`<scope>/.milly/plugin-settings.json`)
//! so it survives installs, rollbacks and Syncthing, but is never overwritten
//! by a package update.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use milly_api::SettingValue;
use milly_kernel::PluginSettingValue;

const FILE: &str = "plugin-settings.json";

pub fn path(scope: &Path) -> PathBuf {
    scope
        .join(crate::vault_profile::FOLDER)
        .join(FILE)
}

/// Whether `path` is the vault plugin-settings file; the watcher delivers it
/// so external changes (sync) reload the host and emit `settings_changed`.
pub fn is_path(path: &Path) -> bool {
    path.file_name().is_some_and(|name| name == FILE)
        && path
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == crate::vault_profile::FOLDER)
}

/// Saved values in the shape the kernel expects before activation.
pub fn load(scope: &Path) -> (Vec<PluginSettingValue>, Option<String>) {
    let path = path(scope);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (Vec::new(), None);
        }
        Err(error) => {
            return (
                Vec::new(),
                Some(format!("Настройки плагинов не прочитаны: {error}")),
            );
        }
    };
    let parsed: BTreeMap<String, BTreeMap<String, serde_json::Value>> =
        match serde_json::from_str(&text) {
            Ok(parsed) => parsed,
            Err(error) => {
                return (
                    Vec::new(),
                    Some(format!("Настройки плагинов — не корректный JSON: {error}")),
                );
            }
        };
    let mut values = Vec::new();
    for (plugin, settings) in parsed {
        for (key, value) in settings {
            if let Some(value) = json_to_value(&value) {
                values.push(PluginSettingValue {
                    plugin: plugin.clone(),
                    key,
                    value,
                });
            }
        }
    }
    (values, None)
}

/// Write the current snapshot after the user or a command changed a setting.
pub fn save(scope: &Path, settings: &[PluginSettingValue]) -> Result<(), String> {
    let mut map: BTreeMap<String, BTreeMap<String, serde_json::Value>> = BTreeMap::new();
    for setting in settings {
        if let Some(value) = value_to_json(&setting.value) {
            map.entry(setting.plugin.clone())
                .or_default()
                .insert(setting.key.clone(), value);
        }
    }
    let text = serde_json::to_string_pretty(&map)
        .map_err(|error| format!("Настройки плагинов не закодированы: {error}"))?;
    let path = path(scope);
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        return Err(format!(
            "Папка настроек плагинов не создана: {error}"
        ));
    }
    aquilum_core::files::document::write_content_atomic(&path, &text, None)
        .map_err(|error| format!("Настройки плагинов не сохранены: {error}"))?;
    Ok(())
}

fn value_to_json(value: &SettingValue) -> Option<serde_json::Value> {
    Some(match value {
        SettingValue::Bool(value) => serde_json::Value::Bool(*value),
        SettingValue::Text(value) => serde_json::Value::String(value.clone()),
        SettingValue::Number(value) => serde_json::Value::Number(
            serde_json::Number::from_f64(*value)?,
        ),
    })
}

fn json_to_value(value: &serde_json::Value) -> Option<SettingValue> {
    Some(match value {
        serde_json::Value::Bool(value) => SettingValue::Bool(*value),
        serde_json::Value::String(value) => SettingValue::Text(value.clone()),
        serde_json::Value::Number(value) => SettingValue::Number(value.as_f64()?),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(plugin: &str, key: &str, value: SettingValue) -> PluginSettingValue {
        PluginSettingValue {
            plugin: plugin.into(),
            key: key.into(),
            value,
        }
    }

    #[test]
    fn text_bool_and_number_settings_round_trip() {
        let vault = tempfile::tempdir().unwrap();
        save(
            vault.path(),
            &[
                setting("demo.lua", "demo.greeting", SettingValue::Text("hi".into())),
                setting("demo.lua", "demo.flag", SettingValue::Bool(true)),
                setting("demo.lua", "demo.count", SettingValue::Number(2.5)),
            ],
        )
        .unwrap();

        let (values, error) = load(vault.path());
        assert!(error.is_none(), "{error:?}");
        assert_eq!(values.len(), 3);
        assert!(values.iter().any(|value| value.key == "demo.greeting"
            && value.value == SettingValue::Text("hi".into())));
        assert!(values.iter().any(|value| value.key == "demo.flag"
            && value.value == SettingValue::Bool(true)));
        assert!(values.iter().any(|value| value.key == "demo.count"
            && value.value == SettingValue::Number(2.5)));
    }

    #[test]
    fn a_missing_file_is_empty_and_broken_json_is_reported() {
        let vault = tempfile::tempdir().unwrap();
        assert_eq!(load(vault.path()), (Vec::new(), None));

        std::fs::create_dir_all(vault.path().join(crate::vault_profile::FOLDER)).unwrap();
        std::fs::write(path(vault.path()), "{").unwrap();
        let (values, error) = load(vault.path());
        assert!(values.is_empty());
        assert!(error.is_some_and(|error| error.contains("JSON")));
    }
}
