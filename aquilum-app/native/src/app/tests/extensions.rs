use super::*;
use crate::plugin_catalog::{Catalog, CatalogEntry, ThemeCatalogEntry};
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
