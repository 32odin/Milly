use super::*;
use crate::app::file_menu::FileCommand;

fn focus_row(h: &mut Harness, name: &str) -> masonry::core::WidgetId {
    let row = h.app.tree.row_id(name).unwrap_or_else(|| panic!("no tree row for {name}"));
    h.root.focus_on(Some(row));
    let _ = h.root.redraw();
    row
}

#[test]
fn arrow_keys_move_focus_and_selection_through_visible_rows() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let second = root.join("b.md");
    std::fs::write(&second, "b").unwrap();
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&second));
    let _ = h.root.redraw();
    assert_eq!(h.app.tree.names(), ["a", "b"]);

    focus_row(&mut h, "a");
    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), h.app.tree.row_id("b"), "ArrowDown focuses the next row");
    assert_eq!(h.app.tree.selection(), [second.clone()], "navigation selects the focused row");

    h.key(Key::Named(NamedKey::ArrowUp), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), h.app.tree.row_id("a"), "ArrowUp returns to the previous row");
    assert_eq!(h.app.tree.selection(), [root.join("a.md")]);

    h.key(Key::Named(NamedKey::ArrowUp), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), h.app.tree.row_id("a"), "ArrowUp at the top keeps focus");
    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), h.app.tree.row_id("b"), "ArrowDown at the bottom keeps focus");
}

#[test]
fn enter_expands_a_folder_without_losing_focus_then_enter_opens_a_child() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let folder = root.join("Папка");
    std::fs::create_dir(&folder).unwrap();
    let child = folder.join("child.md");
    std::fs::write(&child, "child").unwrap();
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&folder));
    let _ = h.root.redraw();
    assert_eq!(h.app.tree.names(), ["Папка", "a"]);

    let before = focus_row(&mut h, "Папка");
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    let expanded = h.app.tree.row_id("Папка").expect("folder row after expand");
    assert_ne!(expanded, before, "expanding rebuilds the row widget");
    assert_eq!(h.root.focused_widget(), Some(expanded), "keyboard focus stays on the toggled folder");
    assert_eq!(h.app.tree.names(), ["Папка", "child", "a"]);

    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), h.app.tree.row_id("child"));
    assert_eq!(h.app.tree.selection(), [child.clone()]);
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    assert_eq!(h.app.note.as_ref().map(|note| note.path.clone()), Some(child.clone()));
    assert_eq!(h.app.tabs.active().path(), Some(child.as_path()));
}

#[test]
fn space_opens_the_focused_note_row() {
    let mut h = Harness::new();
    focus_row(&mut h, "a");
    h.key(Key::Character(" ".into()), Modifiers::empty());
    assert_eq!(h.app.note.as_ref().map(|note| note.path.clone()), Some(h.vault_root().join("a.md")));
}

#[test]
fn context_menu_and_shift_f10_open_the_file_menu_for_the_focused_row() {
    let mut h = Harness::new();
    let note = h.vault_root().join("a.md");
    for (key, modifiers) in [
        (Key::Named(NamedKey::ContextMenu), Modifiers::empty()),
        (Key::Named(NamedKey::F10), Modifiers::SHIFT),
    ] {
        focus_row(&mut h, "a");
        h.key(key.clone(), modifiers);
        let Some(Popup::FileMenu { targets, clicked, commands, .. }) = &h.app.popup else {
            panic!("{key:?} did not open the file menu");
        };
        assert_eq!(targets, &vec![note.clone()], "{key:?} targets the focused row");
        assert_eq!(clicked, &note);
        assert!(commands.contains(&FileCommand::Rename) && commands.contains(&FileCommand::Delete), "{key:?}: {commands:?}");
        h.escape();
        assert!(h.app.popup.is_none(), "Escape closes the keyboard-opened menu");
    }
}
