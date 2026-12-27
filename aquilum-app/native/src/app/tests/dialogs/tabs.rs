use super::*;
use crate::app::file_menu::FileCommand;
use crate::ui::titlebar::TabButton;
use crate::ui::titlebar::TitlebarAction;

fn tab_centers(h: &Harness) -> Vec<masonry::kurbo::Point> {
    let strip = h.app.chrome.as_ref().unwrap().tab_strip.id();
    h.root
        .get_widget(strip)
        .unwrap()
        .children()
        .iter()
        .map(|child| (child.ctx().border_box() + child.ctx().window_transform().translation()).center())
        .collect()
}

fn selected_tabs(h: &Harness) -> Vec<bool> {
    let strip = h.app.chrome.as_ref().unwrap().tab_strip.id();
    let widget = h.root.get_widget(strip).unwrap();
    widget
        .children()
        .iter()
        .map(|child| {
            h.root
                .get_widget(child.id())
                .unwrap()
                .downcast::<TabButton>()
                .unwrap()
                .inner()
                .is_selected()
        })
        .collect()
}

fn four_tabs(h: &mut Harness) -> Vec<std::path::PathBuf> {
    let vault = h.vault.path().to_path_buf();
    let paths: Vec<_> = (0..4)
        .map(|index| {
            let path = vault.join(format!("tab {index}.md"));
            std::fs::write(&path, "текст").unwrap();
            path
        })
        .collect();
    h.open(paths[0].clone());
    for path in &paths[1..] {
        h.app.open_in(&mut h.root, path.clone(), true);
    }
    h.settle();
    paths
}

#[test]
fn tabs_open_new_select_and_close() {
    let mut h = Harness::new();
    let note = h.vault.path().join("a.md");
    h.open(note.clone());
    assert_eq!(h.app.tabs.tabs().len(), 1);
    assert!(h.app.note.is_some());

    let plus = h.root.get_widget(h.app.chrome.as_ref().unwrap().new_tab).unwrap().ctx().bounding_box().center();
    let outcome = h.click(plus.x, plus.y);
    assert!(outcome.title);
    assert_eq!(h.app.tabs.tabs().len(), 2);
    assert!(h.app.tabs.active().path().is_none());
    assert!(h.app.note.is_none());

    let first = h.app.tabs.tabs()[0].id;
    let strip = h.app.chrome.as_ref().unwrap().tab_strip.id();
    h.send(strip, TitlebarAction::Select(first));
    assert_eq!(h.app.tabs.active_id(), first);
    assert!(h.app.shows(&note));

    let second = h.app.tabs.tabs()[1].id;
    h.send(strip, TitlebarAction::Close(second));
    assert_eq!(h.app.tabs.tabs().len(), 1);

    let outcome = h.send(strip, TitlebarAction::CloseWindow);
    assert_eq!(outcome.window, Some(crate::app::WindowCommand::Close));
}

#[test]
fn closing_a_tab_clears_its_open_marker_in_the_file_tree() {
    let mut h = Harness::new();
    let a = h.vault.path().join("a.md");
    let b = h.write_note("b.md", "text");
    h.app.tree.paths_changed(&mut h.root, &[a.clone(), b.clone()]);
    h.open(a);
    h.app.open_in(&mut h.root, b, true);
    h.parked();
    h.settle();
    assert_eq!(h.app.tree.open_names().len(), 2);

    let id = h.app.tabs.active_id();
    let strip = h.app.chrome.as_ref().unwrap().tab_strip.id();
    h.send(strip, TitlebarAction::Close(id));
    assert_eq!(h.app.tree.open_names(), ["a"]);
}

#[test]
fn ctrl_shift_click_opens_note_in_new_tab_and_tabs_reorder_by_drag() {
    let mut h = Harness::new();
    h.write_note("b.md", "");
    let vault = h.vault.path().to_path_buf();
    h.app.tree.paths_changed(&mut h.root, &[vault.join("b.md")]);
    let center = |h: &Harness, name: &str| h.root.get_widget(h.app.tree.row_id(name).unwrap()).unwrap().ctx().bounding_box().center();
    let a = center(&h, "a");
    h.click(a.x, a.y);
    assert_eq!(h.tab_paths(), [Some("a".to_owned())]);
    let b = center(&h, "b");
    h.click_with(b.x, b.y, crate::test_dir::command() | Modifiers::SHIFT);
    assert_eq!(h.tab_paths(), [Some("a".to_owned()), Some("b".to_owned())]);
    assert_eq!(h.app.tabs.active().path(), Some(vault.join("b.md").as_path()));

    let first = 266.0 + 40.0;
    h.drag((first, 20.0), (first + 200.0, 20.0));
    assert_eq!(h.tab_paths(), [Some("b".to_owned()), Some("a".to_owned())]);
}

#[test]
fn middle_click_on_a_tree_note_opens_it_in_a_new_tab() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    let b = h.write_note("b.md", "text");
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&b));
    h.open(vault.join("a.md"));
    let center = |h: &Harness, name: &str| h.root.get_widget(h.app.tree.row_id(name).unwrap()).unwrap().ctx().bounding_box().center();
    let b = center(&h, "b");
    let state = crate::test_dir::pointer_at(b.x, b.y, 1.0);
    h.press(state, masonry::core::PointerButton::Auxiliary, crate::test_dir::MOUSE);
    assert_eq!(h.tab_paths(), [Some("a".to_owned()), Some("b".to_owned())]);
}

#[test]
fn double_clicking_the_empty_tab_strip_opens_a_new_tab() {
    let mut h = Harness::new();
    h.open(h.vault.path().join("a.md"));
    h.settle();
    let before = h.app.tabs.tabs().len();
    let strip = h.root.get_widget(h.app.chrome.as_ref().unwrap().tab_strip.id()).unwrap().ctx().bounding_box();
    let at = masonry::kurbo::Point::new(strip.x1 - 12.0, strip.center().y);
    let state = masonry::core::PointerState { count: 2, ..crate::test_dir::pointer_at(at.x, at.y, 1.0) };
    h.press(state, masonry::core::PointerButton::Primary, crate::test_dir::MOUSE);
    assert_eq!(h.app.tabs.tabs().len(), before + 1);
}

#[test]
fn tab_menu_renames_note_in_tab() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    h.open(vault.join("a.md"));
    let id = h.app.tabs.active_id();
    let strip = h.app.chrome.as_ref().unwrap().tab_strip.id();
    h.send(strip, TitlebarAction::Menu(id, masonry::kurbo::Point::new(300.0, 20.0)));
    let layer = match &h.app.popup {
        Some(Popup::FileMenu { layer, tab: Some(_), .. }) => *layer,
        _ => panic!("меню вкладки"),
    };
    h.send(layer, crate::ui::menu::MenuChoice::Item(0));
    let field = h.app.rename_field.expect("поле переименования во вкладке");
    assert_eq!(h.root.focused_widget(), Some(field.id()));
    h.send(field.id(), crate::ui::editor::TextAction::Entered("Новое имя".into()));
    assert!(h.app.rename_field.is_none());
    let renamed = vault.join("Новое имя.md");
    wait_until(250, 20, || renamed.exists() && !vault.join("a.md").exists());
    assert!(renamed.exists());
    assert!(!vault.join("a.md").exists());
}

#[test]
fn a_note_in_a_renamed_folder_keeps_its_document_in_the_session() {
    let mut h = Harness::new();
    std::fs::create_dir(h.vault.path().join("Встречи")).unwrap();
    let note = h.write_note("Встречи/c.md", "текст");
    h.open(note.clone());
    let session = |h: &Harness, path: &std::path::Path| h.app.session.as_ref().expect("сессия базы").document(&h.app.workspace.core, path);
    let before = session(&h, &note);
    let folder = h.vault.path().join("Созвоны");
    h.app.rename_file(&mut h.root, h.vault.path().join("Встречи"), folder.clone());
    crate::disk::wait();
    h.deliver();
    assert_eq!(h.app.tabs.active().path(), Some(folder.join("c.md").as_path()));
    assert_eq!(session(&h, &folder.join("c.md")), before, "заметка потеряла бы место прокрутки после переноса папки");
}

#[test]
fn ctrl_and_shift_click_select_tabs() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    let first = vault.join("first.md");
    let second = vault.join("second.md");
    std::fs::write(&first, "текст").unwrap();
    std::fs::write(&second, "текст").unwrap();
    h.open(first);
    h.app.open_in(&mut h.root, second, true);
    h.settle();
    let ids: Vec<_> = h.app.tabs.tabs().iter().map(|tab| tab.id).collect();
    let command = crate::test_dir::command();
    let center = tab_centers(&h)[0];
    h.click_with(center.x, center.y, command);
    h.settle();
    assert_eq!(h.app.tabs.selected(), [ids[0]]);
    assert_eq!(h.app.tabs.active_id(), ids[1], "modified clicks keep the active tab");
    assert_eq!(selected_tabs(&h), [true, false]);
    let center = tab_centers(&h)[1];
    h.click_with(center.x, center.y, Modifiers::SHIFT);
    h.settle();
    assert_eq!(h.app.tabs.selected(), [ids[0], ids[1]]);
    assert_eq!(h.app.tabs.active_id(), ids[1], "modified clicks keep the active tab");
    assert_eq!(selected_tabs(&h), [true, true]);

    let center = tab_centers(&h)[0];
    h.click_with(center.x, center.y, Modifiers::empty());
    h.settle();
    assert!(h.app.tabs.selected().is_empty(), "plain click clears the selection");
    assert_eq!(h.app.tabs.active_id(), ids[0]);
}

#[test]
fn close_selected_tabs_from_the_menu_closes_the_selection() {
    let mut h = Harness::new();
    four_tabs(&mut h);
    let ids: Vec<_> = h.app.tabs.tabs().iter().map(|tab| tab.id).collect();
    for id in &ids[..3] {
        h.app.on_titlebar(&mut h.root, &TitlebarAction::Toggle(*id));
    }
    h.settle();
    assert_eq!(h.app.tabs.selected(), [ids[0], ids[1], ids[2]]);

    h.app
        .on_titlebar(&mut h.root, &TitlebarAction::Menu(ids[1], masonry::kurbo::Point::new(300.0, 20.0)));
    let action = h.app.menu_item(FileCommand::CloseSelected);
    let Some(Popup::FileMenu { layer, .. }) = &h.app.popup else {
        panic!("меню вкладки не открыто")
    };
    let layer = *layer;
    h.send(layer, crate::ui::menu::MenuChoice::Item(action));
    h.settle();

    assert_eq!(h.tab_paths(), [Some("tab 3".to_owned())]);
    assert!(h.app.tabs.selected().is_empty());
}

#[test]
fn close_others_keeps_selected_tabs_and_activates_a_survivor() {
    let mut h = Harness::new();
    four_tabs(&mut h);
    let ids: Vec<_> = h.app.tabs.tabs().iter().map(|tab| tab.id).collect();
    h.app.on_titlebar(&mut h.root, &TitlebarAction::Toggle(ids[1]));
    h.app.on_titlebar(&mut h.root, &TitlebarAction::Toggle(ids[2]));
    h.settle();
    assert_eq!(h.app.tabs.selected(), [ids[1], ids[2]]);

    h.app
        .on_titlebar(&mut h.root, &TitlebarAction::Menu(ids[2], masonry::kurbo::Point::new(300.0, 20.0)));
    let action = h.app.menu_item(FileCommand::CloseOthers);
    let Some(Popup::FileMenu { layer, .. }) = &h.app.popup else {
        panic!("меню вкладки не открыто")
    };
    let layer = *layer;
    h.send(layer, crate::ui::menu::MenuChoice::Item(action));
    h.settle();

    assert_eq!(h.tab_paths(), [Some("tab 1".to_owned()), Some("tab 2".to_owned())]);
    assert_eq!(h.app.tabs.active_id(), ids[2]);
    assert!(h.app.tabs.selected().is_empty());
}

#[test]
fn reopening_closed_tabs_restores_notes_and_graph_and_skips_deleted_files() {
    use crate::ui::keymap::Command;

    let mut h = Harness::new();
    let a = h.vault.path().join("a.md");
    let b = h.write_note("b.md", "b");
    h.open(a.clone());
    h.app.open_in(&mut h.root, b.clone(), true);
    h.settle();
    h.app.open_graph(&mut h.root);
    h.settle();
    assert!(h.app.tabs.active().is_graph());

    h.app.close_active_tab(&mut h.root);
    h.settle();
    assert_eq!(h.app.tabs.active().path().and_then(|path| path.file_name()), b.file_name());
    h.app.close_active_tab(&mut h.root);
    h.settle();
    assert_eq!(h.app.tabs.active().path().and_then(|path| path.file_name()), a.file_name());
    h.app.close_active_tab(&mut h.root);
    h.settle();
    assert!(h.app.tabs.tabs().iter().all(|tab| !tab.is_graph() && tab.path().is_none()));

    for expected in [Some("a.md"), Some("b.md")] {
        let outcome = h.app.command(&mut h.root, Command::ReopenTab).expect("reopen command");
        assert!(outcome.title);
        h.parked();
        assert_eq!(
            h.app.tabs.active().path().and_then(|path| path.file_name()).and_then(|name| name.to_str()),
            expected
        );
    }
    let outcome = h.app.command(&mut h.root, Command::ReopenTab).expect("reopen graph");
    assert!(outcome.title);
    h.settle();
    assert!(h.app.tabs.active().is_graph());
    let before = h.app.tabs.tabs().len();
    let outcome = h.app.command(&mut h.root, Command::ReopenTab).expect("empty history is a no-op");
    assert!(!outcome.title);
    assert_eq!(h.app.tabs.tabs().len(), before);

    // A closed note deleted while closed is skipped.
    let gone = h.write_note("gone.md", "gone");
    h.open(gone.clone());
    h.app.close_active_tab(&mut h.root);
    h.settle();
    assert!(h.app.can_reopen_last_closed_tab(), "closed note is reopenable while it exists");
    std::fs::remove_file(&gone).unwrap();
    assert!(!h.app.can_reopen_last_closed_tab(), "deleted closed note must disable Reopen closed tab");
    let before = h.app.tabs.active_id();
    let outcome = h.app.command(&mut h.root, Command::ReopenTab).expect("missing note skipped");
    assert!(!outcome.title);
    assert_eq!(h.app.tabs.active_id(), before);
}

#[test]
fn note_and_non_note_tab_menus_offer_reopen_closed_tab() {
    let mut h = Harness::new();
    let a = h.vault.path().join("a.md");
    let b = h.write_note("b.md", "b");
    h.open(a.clone());
    h.app.open_in(&mut h.root, b.clone(), true);
    h.settle();
    h.app.close_active_tab(&mut h.root);
    h.settle();
    assert_eq!(
        h.app.tabs.active().path().and_then(|path| path.file_name()),
        a.file_name()
    );

    // Note tab context menu: Reopen closed tab restores the closed note.
    let tab = h.app.tabs.active_id();
    h.app
        .on_titlebar(&mut h.root, &TitlebarAction::Menu(tab, masonry::kurbo::Point::new(300.0, 20.0)));
    let index = h.app.menu_item(FileCommand::ReopenTab);
    assert!(index < usize::MAX, "the note tab menu lists Reopen closed tab");
    let Some(Popup::FileMenu { layer, .. }) = &h.app.popup else {
        panic!("note tab menu did not open");
    };
    let layer = *layer;
    h.send(layer, crate::ui::menu::MenuChoice::Item(index));
    h.settle();
    assert_eq!(
        h.app.tabs.active().path().and_then(|path| path.file_name()),
        b.file_name()
    );

    // Non-note tab context menu: Reopen closed tab reopens the latest note.
    h.app.close_active_tab(&mut h.root);
    h.settle();
    h.app.open_feed(&mut h.root);
    h.settle();
    let feed = h.app.tabs.active_id();
    h.app
        .on_titlebar(&mut h.root, &TitlebarAction::Menu(feed, masonry::kurbo::Point::new(300.0, 20.0)));
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("non-note tab menu did not open");
    };
    let index = commands
        .iter()
        .position(|command| {
            matches!(
                command,
                crate::app::MenuCommand::Tab(_, crate::app::file_menu::FileCommand::ReopenTab)
            )
        })
        .expect("non-note tab menu lists Reopen closed tab");
    let layer = *layer;
    h.send(layer, crate::ui::menu::MenuChoice::Item(index));
    h.settle();
    assert_eq!(
        h.app.tabs.active().path().and_then(|path| path.file_name()),
        b.file_name()
    );
    assert!(h.app.tabs.has_feed(), "the feed tab stays open");
}

#[test]
fn a_non_note_tab_has_a_tab_menu() {
    let mut h = Harness::new();
    h.app.open_graph(&mut h.root);
    h.settle();
    let graph = h.app.tabs.active_id();
    let index = h.app.tabs.tabs().iter().position(|tab| tab.id == graph).unwrap();
    let center = tab_centers(&h)[index];
    h.press(pointer_at(center.x, center.y, 1.0), PointerButton::Secondary, MOUSE);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("меню вкладки графа не открыто")
    };
    assert!(commands.contains(&crate::app::MenuCommand::Tab(graph, crate::app::file_menu::FileCommand::Close)));
    let layer = *layer;
    h.send(layer, crate::ui::menu::MenuChoice::Item(0));
    h.settle();
    assert!(h.app.tabs.tabs().iter().all(|tab| tab.id != graph));
}
