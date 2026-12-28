use std::sync::Arc;

use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Rect;

use super::*;
use crate::app::WindowCommand;
use crate::ui::keymap::Command;
use crate::ui::menu::MenuChoice;
use crate::window_directory::{WindowDirectory, WindowEntry};

fn directory() -> Arc<WindowDirectory> {
    let directory = Arc::new(WindowDirectory::default());
    directory.set(vec![
        WindowEntry { id: "main".into(), label: "Work".into(), path: None },
        WindowEntry { id: "window-2".into(), label: "Personal".into(), path: None },
        WindowEntry { id: "window-3".into(), label: "Archive".into(), path: None },
    ]);
    directory
}

fn attach(h: &mut Harness) {
    h.app.attach_window_directory(directory());
}

fn rect(h: &Harness, id: WidgetId) -> Rect {
    h.root.get_widget(id).unwrap().ctx().bounding_box()
}

#[test]
fn every_window_keeps_its_vault_registered_for_background_sync() {
    use aquilum_core::search::paths::canonical_path;
    use aquilum_core::settings::models::SyncSettings;

    let h = Harness::new();
    let first = canonical_path(&h.vault_root());
    let second = crate::test_dir::tempdir();
    let second_root = canonical_path(second.path());
    std::fs::write(second_root.join("b.md"), "b").unwrap();
    let core = Arc::clone(&h.app.workspace.core);
    let enabled = SyncSettings { enabled: true, ..SyncSettings::default() };
    core.ui_state.resolve_workspace(&first.to_string_lossy(), 1).unwrap();
    core.ui_state.set_sync(&first.to_string_lossy(), &enabled).unwrap();
    core.ui_state.resolve_workspace(&second_root.to_string_lossy(), 1).unwrap();
    core.ui_state.set_sync(&second_root.to_string_lossy(), &enabled).unwrap();
    h.app.bind_sync();

    let workspace = crate::workspace::Workspace::attach(
        Arc::clone(&core),
        Arc::clone(&h.app.workspace.hub),
        &h.app.workspace.data_dir,
        crate::workspace::Root::Vault(second_root.clone()),
        Arc::new(|| {}),
        false,
    );
    let mut second_app = App::new_secondary(workspace, String::new(), "window-2");
    h.app.bind_sync();
    let service = core.sync.get(aquilum_core::sync::Cloud::Dropbox);
    let roots = service.vault_roots();
    assert!(roots.contains(&first), "first window's vault disappeared: {roots:?}");
    assert!(roots.contains(&second_root), "second window's vault was not registered: {roots:?}");

    second_app.release_index();
    assert_eq!(service.vault_roots(), vec![first], "closing one window must leave the other window syncing");
    drop(second_app);
}

#[test]
fn the_keyboard_cycles_windows_and_wraps() {
    let mut h = Harness::new();
    attach(&mut h);

    let next = h.app.command(&mut h.root, Command::NextWindow).expect("next window");
    assert_eq!(next.window, Some(WindowCommand::Focus("window-2".into())));
    let previous = h.app.command(&mut h.root, Command::PreviousWindow).expect("previous window");
    assert_eq!(previous.window, Some(WindowCommand::Focus("window-3".into())));
}

#[test]
fn a_single_window_has_nothing_to_cycle() {
    let mut h = Harness::new();
    let directory = Arc::new(WindowDirectory::default());
    directory.set(vec![WindowEntry { id: "main".into(), label: "Work".into(), path: None }]);
    h.app.attach_window_directory(directory);

    let outcome = h.app.command(&mut h.root, Command::NextWindow).expect("command handled");
    assert_eq!(outcome.window, None);
}

#[test]
fn named_profile_is_shown_in_the_title_and_window_label() {
    let mut h = Harness::new();
    h.app.set_profile(Some("Бета".into()));
    assert_eq!(h.app.title(), "Milly (Бета)");
    assert!(h.app.workspace_label().ends_with(" (Бета)"), "{}", h.app.workspace_label());
    h.app.set_profile(None);
    assert_eq!(h.app.title(), "Milly");
    assert!(!h.app.workspace_label().contains('('));
}

fn secondary_harness(h: &Harness, root: &std::path::Path, id: &str) -> (App, masonry::app::RenderRoot) {
    let workspace = crate::workspace::Workspace::attach(
        Arc::clone(&h.app.workspace.core),
        Arc::clone(&h.app.workspace.hub),
        &h.app.workspace.data_dir,
        crate::workspace::Root::Vault(root.to_path_buf()),
        Arc::new(|| {}),
        false,
    );
    let mut app = App::new_secondary(workspace, String::new(), id);
    let signals: Rc<RefCell<Vec<RenderRootSignal>>> = Rc::default();
    let sink = signals.clone();
    let widget = app.root_widget(false);
    let options = RenderRootOptions {
        default_properties: Arc::new(crate::ui::theme::default_properties()),
        use_system_fonts: true,
        size_policy: WindowSizePolicy::User,
        size: PhysicalSize::new(W, H),
        scale_factor: 1.0,
        test_font: None,
    };
    let mut root = masonry::app::RenderRoot::new(widget, move |s| sink.borrow_mut().push(s), options);
    crate::ui::theme::register_fonts(&mut root);
    app.attach_window_controls(&mut root, Size::new(f64::from(W), f64::from(H)));
    app.window_resized(&mut root, Size::new(f64::from(W), f64::from(H)));
    let _ = root.redraw();
    (app, root)
}

#[test]
fn two_vault_windows_keep_their_own_themes() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let mut config = h.config();
    config.ui.theme = "light".into();
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.restyle(&mut h.root, false, None);

    let other = crate::test_dir::tempdir();
    std::fs::write(other.path().join("b.md"), "b").unwrap();
    let (mut b_app, mut b_root) = secondary_harness(&h, other.path(), "window-2");
    assert!(matches!(b_app.appearance_scope(), Some((_, false))));

    let effect = h.app.apply(Setter::Theme, Value::Index(2));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("dark"));
    assert!(matches!(h.app.appearance_scope(), Some((_, true))));
    assert_eq!(h.config().ui.theme, "light", "A's vault theme does not rewrite the shared fallback");
    assert_eq!(b_app.vault_profile.appearance.theme, None);
    assert!(matches!(b_app.appearance_scope(), Some((_, false))), "B's resolved theme is untouched");

    let b_scope = b_app.appearance_scope().unwrap();
    crate::ui::theme::with_scope(b_scope.0, b_scope.1, || {
        b_app.activate_appearance(&mut b_root);
    });
    assert!(matches!(b_app.appearance_scope(), Some((_, false))), "focusing B does not adopt A's theme");
    assert_eq!(b_app.vault_profile.appearance.theme, None);

    let effect = b_app.apply(Setter::Theme, Value::Index(4));
    b_app.finish(&mut b_root, effect);
    assert_eq!(b_app.vault_profile.appearance.theme.as_deref(), Some("paper"));
    assert_eq!(h.config().ui.theme, "light");
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("dark"));

    let a_scope = h.app.appearance_scope().unwrap();
    crate::ui::theme::with_scope(a_scope.0, a_scope.1, || {
        h.app.activate_appearance(&mut h.root);
    });
    assert!(matches!(h.app.appearance_scope(), Some((_, true))), "A keeps dark");
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("dark"));
    assert_eq!(b_app.vault_profile.appearance.theme.as_deref(), Some("paper"));

    b_app.release_index();
}

#[test]
fn the_titlebar_menu_lists_each_window_and_focuses_the_chosen_one() {
    let mut h = Harness::new();
    attach(&mut h);
    let button = h.app.chrome.as_ref().unwrap().windows;
    let center = rect(&h, button).center();
    h.click(center.x, center.y);

    let (layer, ids) = match &h.app.popup {
        Some(Popup::WindowsMenu { layer, ids, .. }) => (*layer, ids.clone()),
        _ => panic!("window menu did not open"),
    };
    assert_eq!(
        ids.iter().map(String::as_str).collect::<Vec<_>>(),
        ["main", "window-2", "window-3"],
        "window menu lost a window"
    );

    let choice = ErasedAction::from(Box::new(MenuChoice::Item(1)));
    let outcome = h.app.on_action(&mut h.root, layer, choice);
    assert_eq!(outcome.window, Some(WindowCommand::Focus("window-2".into())));
    assert!(h.app.popup.is_none(), "window menu stayed open after a choice");
}
