use crate::files::document::write_content_atomic;
use crate::settings::models::AppConfig;
use serde_json::Value;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SettingsManager {
    config_path: PathBuf,
    current_config: RwLock<AppConfig>,
    write_blocked: AtomicBool,
}

impl SettingsManager {
    pub fn new(app_data_dir: &Path) -> Self {
        let config_path = app_data_dir.join("settings.json");
        let (current_config, write_blocked) = Self::load_or_default(&config_path);
        Self {
            config_path,
            current_config: RwLock::new(current_config),
            write_blocked: AtomicBool::new(write_blocked),
        }
    }

    fn load_or_default(path: &Path) -> (AppConfig, bool) {
        match fs::read_to_string(path) {
            Ok(content) => match parse(&content) {
                Ok(config) => return (config, false),
                Err(error) => {
                    set_aside_unreadable(path, &error);
                    return (AppConfig::default(), true);
                }
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                eprintln!("[aquilum:settings] не удалось прочитать {}: {error}", path.display());
                return (AppConfig::default(), true);
            }
        }
        let default_config = AppConfig::default();
        if let Err(error) = write_config(path, &default_config) {
            eprintln!("[aquilum:settings] не удалось записать настройки по умолчанию: {error}");
        }
        (default_config, false)
    }

    pub fn get_config(&self) -> AppConfig {
        self.current_config.read().unwrap().clone()
    }

    pub fn update_config(&self, new_config: AppConfig) -> Result<(), String> {
        if self.write_blocked.load(Ordering::Relaxed) {
            return Err(format!(
                "{}: настройки не прочитаны; запись остановлена до исправления файла",
                self.config_path.display()
            ));
        }
        write_config(&self.config_path, &new_config)?;
        *self.current_config.write().unwrap() = new_config;
        Ok(())
    }
}

fn overlay(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(base), Value::Object(over)) => {
            for (key, value) in over {
                overlay(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, over) => *base = over,
    }
}

fn parse(content: &str) -> Result<AppConfig, serde_json::Error> {
    let mut raw: Value = serde_json::from_str(content)?;
    const LEGACY_TABS: [&str; 9] = ["properties", "outline", "backlinks", "outgoing", "figures", "analysis", "history", "bookmarks", "tags"];
    let legacy_default = raw.pointer("/ui/panelTabs").and_then(Value::as_array).is_some_and(|tabs| {
        tabs.len() == LEGACY_TABS.len()
            && LEGACY_TABS.iter().all(|key| tabs.iter().any(|tab| tab.as_str() == Some(*key)))
    }) && raw.pointer("/ui/panelTabsRev").is_none();
    if legacy_default {
        if let Some(ui) = raw.get_mut("ui").and_then(Value::as_object_mut) {
            let defaults = AppConfig::default();
            ui.insert("panelTabs".into(), serde_json::to_value(defaults.ui.panel_tabs)?);
            ui.insert("panelTabsRev".into(), serde_json::to_value(defaults.ui.panel_tabs_rev)?);
        }
    }
    let mut merged = serde_json::to_value(AppConfig::default())?;
    overlay(&mut merged, raw);
    let mut config: AppConfig = serde_json::from_value(merged)?;
    if config.ui.theme == "red" {
        config.ui.theme = "night".into();
    }
    Ok(config)
}

fn write_config(path: &Path, config: &AppConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    write_content_atomic(path, &json, None)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn set_aside_unreadable(path: &Path, error: &serde_json::Error) {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    let backup = path.with_extension(format!("json.unreadable-{millis}"));
    eprintln!(
        "[aquilum:settings] {} не разобран ({error}), копия сохранена в {}",
        path.display(),
        backup.display()
    );
    if let Err(copy_error) = fs::copy(path, &backup) {
        eprintln!("[aquilum:settings] не удалось сохранить копию: {copy_error}");
    }
}

#[cfg(test)]
mod tests {
    use super::SettingsManager;

    #[test]
    fn a_broken_settings_file_is_kept_and_writes_are_blocked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{broken").unwrap();
        let manager = SettingsManager::new(dir.path());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{broken");
        let error = manager.update_config(manager.get_config()).unwrap_err();
        assert!(error.contains("запись остановлена"), "{error}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{broken");
        let backups = std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().contains("unreadable"))
            .count();
        assert_eq!(backups, 1);
    }

    #[test]
    fn partial_settings_keep_present_values_and_fill_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r#"{"mcp":{"token":"secret"},"editor":{"fontFamily":"iA Writer Quattro","saveDebounceMs":5000}}"#,
        )
        .unwrap();

        let config = SettingsManager::new(dir.path()).get_config();

        assert_eq!(config.mcp.token, "secret");
        assert_eq!(config.mcp.port, 8787);
        assert!(config.mcp.confirm_writes, "confirmations are on by default for old profiles too");
        assert_eq!(config.editor.font.font_family, "iA Writer Quattro");
        assert!(config.analysis.enable_bm25f);
        assert!(config.ui.animations);
    }

    #[test]
    fn old_default_panel_tabs_gain_footnotes_once() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r#"{"ui":{"panelTabs":["properties","outline","backlinks","outgoing","figures","analysis","history","bookmarks","tags"]}}"#,
        )
        .unwrap();
        let manager = SettingsManager::new(dir.path());
        let mut config = manager.get_config();
        assert!(config.ui.panel_tabs.iter().any(|tab| tab == "footnotes"));
        config.ui.panel_tabs.retain(|tab| tab != "footnotes");
        manager.update_config(config).unwrap();

        let reloaded = SettingsManager::new(dir.path()).get_config();
        assert!(!reloaded.ui.panel_tabs.iter().any(|tab| tab == "footnotes"), "an explicit later choice is respected");
    }

    #[test]
    fn wiki_lookup_is_off_in_a_fresh_profile() {
        let dir = tempfile::tempdir().unwrap();
        let config = SettingsManager::new(dir.path()).get_config();
        assert!(!config.analysis.enable_wikixiv, "Wikipedia lookup is opt-in");
        assert!(config.analysis.enable_bm25f && config.analysis.enable_adamic_adar);
    }

    #[test]
    fn shortcut_overrides_persist_and_old_profiles_get_an_empty_map() {
        let dir = tempfile::tempdir().unwrap();
        let manager = SettingsManager::new(dir.path());
        let mut config = manager.get_config();
        assert!(config.ui.shortcuts.is_empty());
        config.ui.shortcuts.insert("global/newNote".into(), "action|alt|char:k".into());
        manager.update_config(config).unwrap();

        let reloaded = SettingsManager::new(dir.path()).get_config();
        assert_eq!(reloaded.ui.shortcuts.get("global/newNote").map(String::as_str), Some("action|alt|char:k"));
    }

    #[test]
    fn the_red_theme_of_0_3_23_opens_as_the_red_night_theme() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), r#"{"ui":{"theme":"red"}}"#).unwrap();

        let config = SettingsManager::new(dir.path()).get_config();

        assert_eq!((config.ui.theme.as_str(), config.ui.night.as_str()), ("night", "red"));
    }

    #[test]
    fn a_fresh_profile_starts_with_small_fonts_and_a_65_character_column() {
        let dir = tempfile::tempdir().unwrap();
        let config = SettingsManager::new(dir.path()).get_config();
        assert_eq!((config.ui.font.font_size_base, config.editor.font.font_size_base, config.editor.max_width_ch), (14, 16, 65));
        assert_eq!((config.editor.font.font_family.as_str(), config.ui.font.font_family.as_str()), ("iA Writer Mono", "Inter"));
    }

    #[test]
    fn the_default_editor_mode_is_live_and_a_profile_can_start_in_source() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(SettingsManager::new(dir.path()).get_config().editor.mode, "live");

        std::fs::write(dir.path().join("settings.json"), r#"{"editor":{"mode":"source"}}"#).unwrap();
        assert_eq!(SettingsManager::new(dir.path()).get_config().editor.mode, "source");
    }

    #[test]
    fn an_editor_section_without_font_keys_keeps_the_editor_font_defaults() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), r#"{"editor":{"maxWidthCh":70}}"#).unwrap();
        let config = SettingsManager::new(dir.path()).get_config();
        assert_eq!(config.editor.max_width_ch, 70);
        assert_eq!((config.editor.font.font_size_base, config.editor.font.font_family.as_str()), (16, "iA Writer Mono"));
    }

    #[test]
    fn settings_with_the_removed_live_tabs_key_still_load() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), r#"{"editor":{"liveTabs":5,"maxWidthCh":70}}"#).unwrap();
        let config = SettingsManager::new(dir.path()).get_config();
        assert_eq!(config.editor.max_width_ch, 70);
        assert!(!dir.path().join("settings.json.unreadable").exists());
    }

    #[test]
    fn unreadable_settings_are_backed_up_and_the_original_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{ broken").unwrap();

        let manager = SettingsManager::new(dir.path());

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken");
        let backup = std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .find(|entry| entry.file_name().to_string_lossy().starts_with("settings.json.unreadable-"))
            .expect("timestamped backup");
        assert_eq!(std::fs::read_to_string(backup.path()).unwrap(), "{ broken");
        assert!(manager.update_config(manager.get_config()).is_err());
    }
}
