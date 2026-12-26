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
