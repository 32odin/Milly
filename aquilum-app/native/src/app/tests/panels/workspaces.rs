use std::path::{Path, PathBuf};

use super::*;
use crate::app::WindowCommand;
use crate::app::book::Picked;
use crate::app::workspaces::WorkspacesState;
use crate::app::workspaces::manage::{COMMANDS, Command};
use crate::i18n::{t, t_with};
use crate::ui::menu::MenuChoice;
use crate::ui::widgets::Pressed;
use crate::ui::workspaces::RowAction;
use aquilum_core::search::paths::{canonical_path, same_path};
use masonry::core::WidgetId;

pub(super) fn state(h: &Harness) -> &WorkspacesState {
    match &h.app.popup {
        Some(Popup::Workspaces(state)) => state,
        _ => panic!("окно баз не открыто"),
    }
}

pub(super) fn open_dialog(h: &mut Harness) {
    let button = h.app.chrome.as_ref().unwrap().workspaces;
    h.act(button, Pressed);
}

pub(super) fn choice_ids(h: &Harness) -> (WidgetId, WidgetId, WidgetId, WidgetId) {
    match &h.app.popup {
        Some(Popup::OpenVault(state)) => (state.layer, state.ids.cancel(), state.ids.primary(), state.ids.alternate()),
        _ => panic!("окно выбора места для базы не открыто"),
    }
}

pub(super) fn open_here(h: &mut Harness) -> Outcome {
    let (_, _, primary, _) = choice_ids(h);
    h.act(primary, Pressed)
}

pub(super) fn open_new(h: &mut Harness) -> Outcome {
    let (_, _, _, alternate) = choice_ids(h);
    h.act(alternate, Pressed)
}

pub(super) fn cancel_choice(h: &mut Harness) {
    let (_, cancel, _, _) = choice_ids(h);
    h.act(cancel, Pressed);
}

pub(super) fn rows(h: &Harness) -> Vec<(WidgetId, PathBuf, uuid::Uuid)> {
    let state = state(h);
    let rows: Vec<_> = state.rows.ids.iter().zip(&state.vaults).map(|(row, vault)| (*row, PathBuf::from(&vault.path), vault.id)).collect();
    assert!(rows.iter().all(|(id, _, _)| h.root.has_widget(*id)), "строки баз не показаны в окне");
    rows
}

pub(super) fn rename_field(h: &Harness) -> Option<WidgetId> {
    state(h).rows.rename.map(|field| field.id())
}

pub(super) fn row(h: &Harness, path: &Path) -> WidgetId {
    rows(h).into_iter().find(|(_, listed, _)| same_path(listed, path)).unwrap_or_else(|| panic!("нет строки {}", path.display())).0
}

pub(super) fn choose(h: &mut Harness, path: &Path, command: Command) {
    let row = row(h, path);
    h.act(row, RowAction::Menu(masonry::kurbo::Point::new(200.0, 200.0)));
    let menu = menu_layer(h).expect("меню базы не открылось");
    let item = COMMANDS.iter().position(|listed| *listed == command).expect("пункта нет в меню");
    h.act(menu, MenuChoice::Item(item));
}

pub(super) fn menu_layer(h: &Harness) -> Option<WidgetId> {
    let (layer, action) = state(h).cancel();
    action.downcast_ref::<MenuChoice>().is_some().then_some(layer)
}

pub(super) fn remember(h: &Harness, path: &Path) {
    h.app.workspace.core.ui_state.resolve_workspace(&path.to_string_lossy(), 1).unwrap();
}

pub(super) fn places(names: &[&str]) -> (tempfile::TempDir, Vec<PathBuf>) {
    let places = crate::test_dir::tempdir();
    let vaults = names
        .iter()
        .map(|name| {
            let vault = places.path().join(name);
            std::fs::create_dir(&vault).unwrap();
            std::fs::write(vault.join("a.md"), *name).unwrap();
            vault
        })
        .collect();
    (places, vaults)
}

#[test]
fn workspace_row_menu_moves_with_arrows_and_opens_rename() {
    let mut h = Harness::new();
    let first = h.vault.path().to_path_buf();
    open_dialog(&mut h);
    h.act(row(&h, &first), RowAction::Menu(masonry::kurbo::Point::new(200.0, 200.0)));
    assert!(menu_layer(&h).is_some(), "workspace menu did not open");
    h.key(masonry::core::keyboard::Key::Named(masonry::core::keyboard::NamedKey::ArrowDown), Modifiers::empty());
    h.key(masonry::core::keyboard::Key::Named(masonry::core::keyboard::NamedKey::Enter), Modifiers::empty());
    assert!(rename_field(&h).is_some(), "Enter on the first workspace command did not start rename");
}

#[test]
fn workspace_dialog_switches_vaults() {
    let mut h = Harness::new();
    let first = h.vault.path().to_path_buf();
    h.open(first.join("a.md"));
    let second = crate::test_dir::tempdir();
    std::fs::write(second.path().join("b.md"), "второй").unwrap();
    remember(&h, second.path());

    open_dialog(&mut h);
    assert_eq!(rows(&h).len(), 2);
    let outcome = h.act(row(&h, second.path()), RowAction::Open);
    assert!(!outcome.title, "выбор места не переключает базу сразу");
    assert!(same_path(h.app.tree.root().unwrap(), &first), "текущая база осталась открытой");
    choice_ids(&h);
    let outcome = open_here(&mut h);
    assert!(outcome.title);
    assert!(h.app.popup.is_none());
    assert!(same_path(h.app.tree.root().unwrap(), second.path()));
    assert!(h.app.note.is_none());
    assert!(h.app.tabs.active().path().is_none());

    open_dialog(&mut h);
    h.act(row(&h, &first), RowAction::Open);
    choice_ids(&h);
    assert!(open_here(&mut h).title);
    assert!(same_path(h.app.tree.root().unwrap(), &first));
    assert!(h.app.shows(&first.join("a.md")));

    open_dialog(&mut h);
    h.escape();
    assert!(h.app.popup.is_none());
    h.app.switch_workspace(&mut h.root, second.path().join(".").join("..").join(second.path().file_name().unwrap()));
    let reopened = Workspace::open(h._data.path(), None, None, std::sync::Arc::new(|| {})).unwrap();
    assert!(same_path(reopened.root.folder().unwrap(), second.path()));
    let known = h.app.workspace.core.ui_state.list_workspaces().unwrap();
    assert_eq!(known.iter().filter(|w| same_path(Path::new(&w.path), second.path())).count(), 1);
}

#[test]
fn choosing_a_row_asks_here_or_new_window_and_cancel_returns_to_the_list() {
    let (_places, vaults) = places(&["Первая", "Вторая"]);
    let mut h = Harness::with(Some(&vaults[0]), 1.0);
    remember(&h, &vaults[1]);
    open_dialog(&mut h);
    h.act(row(&h, &vaults[1]), RowAction::Open);
    let (layer, _, _, _) = choice_ids(&h);
    let shown = texts(h.root.get_widget(layer).unwrap());
    assert!(shown.iter().any(|line| line == &t("workspaces.openChoiceTitle")), "choice title missing: {shown:?}");
    let description = t_with("workspaces.openChoiceDescription", &[("name", "Вторая")]);
    assert!(shown.iter().any(|line| line == &description), "choice description missing: {shown:?}");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[0]), "opening the prompt must not switch yet");

    h.escape();
    assert!(matches!(h.app.popup, Some(Popup::Workspaces(_))), "Esc must return to the base list");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[0]));

    h.act(row(&h, &vaults[1]), RowAction::Open);
    cancel_choice(&mut h);
    assert!(matches!(h.app.popup, Some(Popup::Workspaces(_))), "Cancel must return to the base list");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[0]));

    h.act(row(&h, &vaults[1]), RowAction::Open);
    let outcome = open_new(&mut h);
    assert_eq!(outcome.new_window, vec![canonical_path(&vaults[1])]);
    assert!(!outcome.title);
    assert!(h.app.popup.is_none(), "the list closes when the new window is requested");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[0]), "the current window keeps its base");
}

#[test]
fn empty_window_opens_the_first_vault_without_asking() {
    let (_places, vaults) = places(&["Первая", "Вторая"]);
    let mut h = Harness::with(Some(&vaults[0]), 1.0);
    remember(&h, &vaults[0]);
    remember(&h, &vaults[1]);
    h.app.load_vault(&mut h.root, None);
    assert!(h.app.tree.root().is_none());
    let outcome = h.app.request_open_vault(&mut h.root, vaults[1].clone(), false);
    assert!(outcome.title);
    assert!(h.app.popup.is_none());
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[1]));
}

#[test]
fn vault_open_in_another_window_is_focused_not_duplicated() {
    let (_places, vaults) = places(&["Первая", "Вторая"]);
    let mut h = Harness::with(Some(&vaults[0]), 1.0);
    remember(&h, &vaults[1]);
    let directory = std::sync::Arc::new(crate::window_directory::WindowDirectory::default());
    directory.set(vec![
        crate::window_directory::WindowEntry { id: "main".into(), label: "Первая".into(), path: Some(canonical_path(&vaults[0])) },
        crate::window_directory::WindowEntry { id: "window-2".into(), label: "Вторая".into(), path: Some(canonical_path(&vaults[1])) },
    ]);
    h.app.attach_window_directory(directory);
    open_dialog(&mut h);
    let outcome = h.act(row(&h, &vaults[1]), RowAction::Open);
    assert_eq!(outcome.window, Some(WindowCommand::Focus("window-2".into())));
    assert!(h.app.popup.is_none(), "the base list closes after focusing the existing window");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[0]), "the vault is not opened twice");
    let notice = t_with("workspaces.alreadyOpen", &[("name", "Вторая")]);
    assert!(
        matches!(h.app.notices.head(), Some(crate::app::notice::NoticeKey::Info(text)) if text == &notice),
        "missing already-open notice: {:?}",
        h.app.notices.head()
    );
}

#[test]
fn folder_picker_and_drag_drop_share_the_same_choice() {
    let (_places, vaults) = places(&["Первая", "Вторая", "Третья"]);
    let mut h = Harness::with(Some(&vaults[0]), 1.0);
    let picked = h.app.on_picked(&mut h.root, Picked::Workspace(vaults[1].clone()));
    assert!(!picked.title);
    choice_ids(&h);
    assert!(open_here(&mut h).title);
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[1]));

    let dropped = h.app.open_dropped_vault(&mut h.root, vaults[2].clone());
    assert!(!dropped.title);
    choice_ids(&h);
    let outcome = open_new(&mut h);
    assert_eq!(outcome.new_window, vec![canonical_path(&vaults[2])]);
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[1]));
    assert!(h.app.popup.is_none());

    h.app.open_dropped_vault(&mut h.root, vaults[2].clone());
    choice_ids(&h);
    cancel_choice(&mut h);
    assert!(h.app.popup.is_none(), "cancelling a drag-and-drop choice leaves no dialog");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[1]), "cancelling leaves the window as it was");
}

#[test]
fn compact_window_switches_in_place_without_the_choice_dialog() {
    let (_places, vaults) = places(&["Первая", "Вторая", "Третья"]);
    let mut h = Harness::with(Some(&vaults[0]), 1.0);
    remember(&h, &vaults[1]);
    super::super::adaptive::resize(&mut h, 500.0);
    assert!(h.app.compact());
    h.app.open_workspaces(&mut h.root);
    let _ = h.root.redraw();
    let outcome = h.act(row(&h, &vaults[1]), RowAction::Open);
    assert!(outcome.title, "compact windows switch without asking");
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[1]));
    assert!(h.app.popup.is_none());

    let outcome = h.app.open_dropped_vault(&mut h.root, vaults[2].clone());
    assert!(outcome.title, "compact drag-and-drop also stays in the current window");
    assert!(outcome.new_window.is_empty());
    assert!(same_path(h.app.tree.root().unwrap(), &vaults[2]));
}

#[test]
fn keyboard_tab_cycles_inside_the_choice_and_cancel_remains_initial_focus() {
    let (_places, vaults) = places(&["Первая", "Вторая"]);
    let mut h = Harness::with(Some(&vaults[0]), 1.0);
    remember(&h, &vaults[1]);
    open_dialog(&mut h);
    h.act(row(&h, &vaults[1]), RowAction::Open);
    let (layer, cancel, primary, alternate) = choice_ids(&h);
    assert_eq!(h.root.focused_widget(), Some(cancel), "Cancel is focused first");
    h.key(masonry::core::keyboard::Key::Named(masonry::core::keyboard::NamedKey::Tab), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), Some(alternate));
    h.key(masonry::core::keyboard::Key::Named(masonry::core::keyboard::NamedKey::Tab), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), Some(primary));
    h.key(masonry::core::keyboard::Key::Named(masonry::core::keyboard::NamedKey::Tab), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), Some(cancel), "Tab wraps inside the dialog");
    assert!(matches!(&h.app.popup, Some(Popup::OpenVault(state)) if state.layer == layer));
    h.escape();
    assert!(matches!(h.app.popup, Some(Popup::Workspaces(_))));
}

#[test]
fn sidebar_collapses_smoothly() {
    let mut h = Harness::new();
    let chrome = h.app.chrome.as_ref().unwrap();
    let (toggle, sidebar) = (chrome.toggle_sidebar, chrome.sidebar.id());
    let width = |h: &mut Harness| {
        let _ = h.root.redraw();
        h.root.get_widget(sidebar).unwrap().ctx().bounding_box().width()
    };
    let full = width(&mut h);
    assert!(full > 100.0);
    h.act(toggle, Pressed);
    h.anim(std::time::Duration::from_millis(100));
    let middle = width(&mut h);
    assert!(middle > 0.0 && middle < full, "{middle}");
    h.anim(std::time::Duration::from_millis(150));
    assert_eq!(width(&mut h), 0.0);
    h.act(toggle, Pressed);
    h.anim(std::time::Duration::from_millis(250));
    assert_eq!(width(&mut h), full);
}
