use super::*;
use crate::app::book::Picked;
use crate::ui::keymap::Command;
use crate::workspace::Root;

#[test]
fn a_loose_note_opens_from_the_picked_path() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Свободная.md");
    std::fs::write(&path, "# Снаружи\n\nтекст\n").unwrap();

    let titled = h.app.on_picked(&mut h.root, Picked::OpenFile(path.clone())).title;
    h.parked();

    assert!(titled);
    assert_eq!(
        h.app.note.as_ref().map(|note| note.path.clone()),
        Some(path.clone())
    );
    assert_eq!(h.app.tabs.active().path(), Some(path.as_path()));
    assert_eq!(h.body_text(), "# Снаружи\n\nтекст\n");
}

#[test]
fn opening_a_loose_note_without_a_vault_adopts_its_folder() {
    let mut h = Harness::new();
    h.app.workspace.root = Root::Empty;
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Один.md");
    std::fs::write(&path, "один\n").unwrap();

    let opened = h.app.on_picked(&mut h.root, Picked::OpenFile(path.clone())).title;
    h.parked();

    assert!(opened);
    assert!(matches!(&h.app.workspace.root, Root::SingleFile(open) if open == &path));
    assert_eq!(h.app.tree.root(), path.parent());
    assert_eq!(h.body_text(), "один\n");
}

#[test]
fn loose_notes_are_remembered_and_open_from_the_recent_picker() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Свободная.md");
    std::fs::write(&path, "текст\n").unwrap();
    h.open(path.clone());
    assert!(
        h.app
            .interface
            .recent_loose()
            .iter()
            .any(|known| known == &path)
    );

    let _ = h.app.new_tab(&mut h.root);
    h.app.command(&mut h.root, Command::RecentFiles);
    h.deliver();
    let Some(Popup::Files(state)) = &h.app.popup else {
        panic!("недавние файлы не открылись")
    };
    assert_eq!(state.result_count(), 1);
    assert_eq!(state.selected_path(), path);

    h.app.files_key(
        &mut h.root,
        &Key::Named(NamedKey::Enter),
        Modifiers::empty(),
    );
    h.parked();
    assert_eq!(h.app.tabs.active().path(), Some(path.as_path()));
}

#[test]
fn recent_loose_files_survive_a_restart() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Свободная.md");
    std::fs::write(&path, "текст\n").unwrap();
    h.open(path.clone());

    let h = h.restarted(1.0);

    assert!(
        h.app
            .interface
            .recent_loose()
            .iter()
            .any(|known| known == &path)
    );
}

#[test]
fn a_file_the_editor_cannot_open_is_not_reported_as_opened() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("картинка.png");
    std::fs::write(&path, b"\x89PNG").unwrap();

    let titled = h.app.on_picked(&mut h.root, Picked::OpenFile(path.clone())).title;
    h.parked();

    assert!(!titled);
    assert_ne!(h.app.tabs.active().path(), Some(path.as_path()));
}
