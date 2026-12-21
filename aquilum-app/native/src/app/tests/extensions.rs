use super::*;
use crate::app::CatalogEvent;
use crate::plugin_catalog::{Catalog, CatalogEntry, PresetCatalogEntry, ThemeCatalogEntry};
use crate::ui::settings::schema::{Action, CatalogStatus, CatalogThemeRow, Section};
use crate::ui::settings::Binding;
use crate::ui::widgets::Pressed;

fn test_catalog() -> Catalog {
    Catalog {
        plugins: vec![CatalogEntry {
            id: "callout.insert".into(),
            name: "Callout templates".into(),
            version: "0.1.0".into(),
            download: "https://example.test/callout.insert-0.1.0.millypack".into(),
            sha256: "a".repeat(64),
            description: Some("Insert callouts".into()),
            signature: None,
        }],
        themes: vec![ThemeCatalogEntry {
            id: "minimal-light".into(),
            name: "Minimal Light".into(),
            description: Some("A calm palette".into()),
            mode: Some("light".into()),
            download: "https://example.test/themes/minimal-light/theme.toml".into(),
            preview: Some("https://example.test/themes/minimal-light/preview.png".into()),
            license: Some("MIT".into()),
        }],
        presets: vec![PresetCatalogEntry {
            id: "focus".into(),
            name: "Focused writing".into(),
            description: Some("A calm dark profile".into()),
            download: "https://example.test/presets/focus/vault.toml".into(),
        }],
    }
}

#[test]
fn settings_open_the_extensions_window_with_plugins_and_themes() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Plugins);
    h.app.catalog.status = CatalogStatus::Loading;
    let open = h.binding("the Open extension catalog button", |binding| {
        matches!(binding, Binding::Button(Action::OpenExtensions))
    });
    h.send(open, Pressed);
    h.settle();
    assert!(matches!(h.app.popup, Some(Popup::Extensions(_))));

    h.app.catalog_data = Some(test_catalog());
    h.app.catalog.status = CatalogStatus::Ready;
    h.app.refresh_catalog_views(&mut h.root);
    h.settle();
    let Popup::Extensions(ids) = h.app.popup.as_ref().expect("extensions window") else {
        panic!("extensions window closed");
    };
    assert!(ids.bindings.values().any(|binding| matches!(
        binding,
        Binding::Button(Action::CatalogInstall(id)) if id == "callout.insert"
    )));
    assert!(ids.bindings.values().any(|binding| matches!(
        binding,
        Binding::Button(Action::ThemeInstall(id)) if id == "minimal-light"
    )));
    assert!(ids.bindings.values().any(|binding| matches!(
        binding,
        Binding::Button(Action::PresetInstall(id)) if id == "focus"
    )));
    assert!(ids.bindings.values().any(|binding| matches!(
        binding,
        Binding::Button(Action::CatalogRefresh)
    )));

    h.escape();
    assert!(h.app.popup.is_none(), "Escape closes the extensions window");
}

#[test]
fn an_installed_theme_is_applied_from_the_extensions_window() {
    let mut h = Harness::new();
    let theme = crate::vault_theme::starter(false, &crate::ui::tokens::LIGHT);
    crate::vault_theme::save(&theme, &h.vault_root(), "minimal-light").unwrap();
    h.app.catalog_data = Some(test_catalog());
    h.app.catalog.status = CatalogStatus::Loading;
    h.app.open_extensions(&mut h.root);
    h.app.catalog.status = CatalogStatus::Ready;
    h.app.refresh_catalog_views(&mut h.root);
    h.settle();

    let Popup::Extensions(ids) = h.app.popup.as_ref().expect("extensions window") else {
        panic!("extensions window did not open");
    };
    let apply = ids
        .bindings
        .iter()
        .find_map(|(id, binding)| match binding {
            Binding::Button(Action::ThemeInstall(theme))
                if theme.as_str() == "minimal-light" =>
            {
                Some(*id)
            }
            _ => None,
        })
        .expect("apply theme button");
    h.send(apply, Pressed);
    h.settle();

    assert_eq!(
        h.app.vault_profile.appearance.theme.as_deref(),
        Some("minimal-light")
    );
    let (profile, error) = crate::vault_profile::VaultProfile::load(Some(&h.vault_root()));
    assert_eq!(error, None);
    assert_eq!(profile.appearance.theme.as_deref(), Some("minimal-light"));
    assert!(h.app.catalog.themes.iter().any(|row: &CatalogThemeRow| {
        row.id == "minimal-light" && row.installed && row.active
    }));
    assert!(matches!(h.app.popup, Some(Popup::Extensions(_))));
}

#[test]
fn a_preset_installed_from_the_catalog_replaces_the_vault_profile() {
    use crate::vault_profile::{Appearance, Plugins, VaultProfile};

    let mut h = Harness::new();
    h.app.catalog_data = Some(test_catalog());
    h.app.catalog.status = CatalogStatus::Loading;
    h.app.open_extensions(&mut h.root);
    h.settle();
    let profile = VaultProfile {
        appearance: Appearance {
            theme: Some("dark".into()),
            accent: Some("#587382".into()),
            snippets: Vec::new(),
        },
        plugins: Plugins {
            enabled: vec!["milly.core".into(), "milly.math".into()],
            disabled: Vec::new(),
            ..Plugins::default()
        },
    };
    h.app
        .catalog_tx
        .send(CatalogEvent::PresetInstalled {
            id: "focus".into(),
            result: Ok(profile.clone()),
        })
        .unwrap();
    h.app.poll_catalog(&mut h.root);
    h.settle();
    let (saved, error) = VaultProfile::load(Some(&h.vault_root()));
    assert_eq!(error, None);
    assert_eq!(saved, profile);
    assert_eq!(h.app.vault_profile, profile);
    assert!(h
        .app
        .catalog
        .presets
        .iter()
        .any(|row| row.id == "focus" && row.name == "Focused writing"));
    assert!(matches!(h.app.popup, Some(Popup::Extensions(_))));
}

#[test]
fn extensions_window_shows_catalog_error_reason_with_retry() {
    let mut h = Harness::new();
    h.app.catalog_data = Some(test_catalog());
    h.app.catalog.status = CatalogStatus::Loading;
    h.app.open_extensions(&mut h.root);
    h.settle();
    h.app.catalog.status = CatalogStatus::Idle;
    h.app.catalog.error = Some("minimal-light: invalid theme.toml".into());
    h.app.refresh_catalog_views(&mut h.root);
    h.settle();
    let Popup::Extensions(ids) = h.app.popup.as_ref().expect("extensions window") else {
        panic!("extensions window closed");
    };
    let refresh = ids
        .bindings
        .values()
        .filter(|binding| matches!(binding, Binding::Button(Action::CatalogRefresh)))
        .count();
    assert_eq!(refresh, 2, "catalog error row offers Retry in addition to the footer Refresh button");
    assert!(ids.bindings.values().any(|binding| matches!(
        binding,
        Binding::Button(Action::ThemeInstall(id)) if id == "minimal-light"
    )), "the failed theme row keeps its retry action");
}

#[test]
fn theme_rows_expose_downloaded_preview_images() {
    let mut h = Harness::new();
    let preview = h.vault.path().join("minimal-light-preview.png");
    std::fs::write(&preview, include_bytes!("../../../assets/icon-64.png")).unwrap();
    h.app.catalog_previews.insert("minimal-light".into(), preview.clone());
    h.app.catalog_data = Some(test_catalog());
    h.app.catalog.status = CatalogStatus::Loading;
    h.app.open_extensions(&mut h.root);
    h.app.refresh_catalog_views(&mut h.root);
    h.settle();
    let row = h
        .app
        .catalog
        .themes
        .iter()
        .find(|row| row.id == "minimal-light")
        .expect("theme row");
    assert_eq!(row.preview.as_ref(), Some(&preview));
    assert!(matches!(h.app.popup, Some(Popup::Extensions(_))));
    h.snapshot("extensions-preview.png");

    let cached = crate::plugin_catalog::preview_path(
        &crate::plugin_catalog::preview_cache_dir(&h.app.workspace.data_dir),
        "minimal-light",
    )
    .unwrap();
    std::fs::create_dir_all(cached.parent().unwrap()).unwrap();
    std::fs::write(&cached, include_bytes!("../../../assets/icon-64.png")).unwrap();
    h.app.clear_catalog_cache();
    assert!(h.app.catalog_previews.is_empty());
    assert!(h
        .app
        .catalog
        .themes
        .iter()
        .all(|row| row.preview.is_none()));
    assert!(!cached.exists());
}

#[test]
fn a_catalog_install_with_dangerous_permissions_asks_once_and_then_activates_the_pack() {
    use crate::ui::dialog::DialogAnswer;
    use crate::ui::settings::schema::ConfirmKind;
    use crate::plugin_catalog::{Catalog, CatalogEntry};

    let mut h = Harness::new();
    let root = h.vault_root();
    crate::vault_profile::VaultProfile::for_new_vault().save(&root).unwrap();
    h.app.reload_vault_profile(&mut h.root);
    let manifest_text = format!(
        "id = \"demo.pack\"\nname = \"Demo pack\"\nversion = \"1.0.0\"\napi_version = {}\nentry = \"main.lua\"\n\n[permissions]\nnetwork = true\n",
        milly_api::API_VERSION
    );
    let bytes = serde_json::json!({
        "manifest": manifest_text,
        "main_lua": "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n",
    })
    .to_string()
    .into_bytes();
    let sha256 = crate::plugin_cache::sha256(&bytes);
    h.app.catalog_data = Some(Catalog {
        plugins: vec![CatalogEntry {
            id: "demo.pack".into(),
            name: "Demo pack".into(),
            version: "1.0.0".into(),
            download: "https://example.test/demo.pack-1.0.0.millypack".into(),
            sha256,
            description: None,
            signature: None,
        }],
        themes: Vec::new(),
        presets: Vec::new(),
    });
    let mut config = h.config();
    config.plugins.require_signature = false;
    h.app.workspace.core.settings.update_config(config).unwrap();
    let manifest = milly_api::Manifest::parse(&manifest_text).unwrap();

    h.app.show_settings(&mut h.root, Section::Plugins);
    h.settle();
    let send_confirm = |h: &mut Harness| {
        h.app
            .catalog_tx
            .send(CatalogEvent::Confirm {
                id: "demo.pack".into(),
                manifest: manifest.clone(),
                bytes: bytes.clone(),
            })
            .unwrap();
        h.app.poll_catalog(&mut h.root);
        h.settle();
    };
    send_confirm(&mut h);
    let (layer, kind) = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .confirm
            .as_ref()
            .map(|(confirm, kind)| (confirm.layer, kind.clone()))
            .expect("catalog permissions confirmation"),
        _ => panic!("settings closed"),
    };
    assert_eq!(kind, ConfirmKind::CatalogInstallConfirm { id: "demo.pack".into() });
    h.act(layer, DialogAnswer::Cancel);
    assert!(h.app.pending_catalog.is_none());
    assert!(!root.join(".milly/plugins/demo.pack/manifest.toml").exists());

    send_confirm(&mut h);
    let layer = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.confirm.as_ref().expect("confirmation again").0.layer,
        _ => panic!("settings closed"),
    };
    h.act(layer, DialogAnswer::Confirm);
    assert!(
        h.wait_for(|_| root.join(".milly/plugins/demo.pack/manifest.toml").is_file()),
        "confirmed package was not installed"
    );
    h.wait_for(|h| {
        h.app
            .plugin_host
            .commands()
            .list()
            .iter()
            .any(|command| command.id.as_str() == "demo.ping")
    });
    let saved = crate::vault_profile::VaultProfile::load(Some(&root)).0;
    assert!(saved.plugins.has_grant("demo.pack", "network"));
    assert!(saved.plugins.allows("demo.pack"));
    let journal = crate::plugins::PluginJournal::open(&h.app.workspace.data_dir).entries();
    assert!(
        journal
            .iter()
            .any(|entry| entry.plugin == "demo.pack" && entry.event == crate::plugins::PluginJournalEvent::Installed),
        "{journal:?}"
    );
}
