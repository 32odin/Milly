use super::*;
use crate::app::book::Picked;
use crate::workspace::Root;

#[test]
fn a_loose_note_opens_from_the_picked_path() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Свободная.md");
    std::fs::write(&path, "# Снаружи\n\nтекст\n").unwrap();

    let titled = h.app.on_picked(&mut h.root, Picked::OpenFile(path.clone()));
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

    let opened = h.app.on_picked(&mut h.root, Picked::OpenFile(path.clone()));
    h.parked();

    assert!(opened);
    assert!(matches!(&h.app.workspace.root, Root::SingleFile(open) if open == &path));
    assert_eq!(h.app.tree.root(), path.parent());
    assert_eq!(h.body_text(), "один\n");
}

#[test]
fn a_file_the_editor_cannot_open_is_not_reported_as_opened() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("картинка.png");
    std::fs::write(&path, b"\x89PNG").unwrap();

    let titled = h.app.on_picked(&mut h.root, Picked::OpenFile(path.clone()));
    h.parked();

    assert!(!titled);
    assert_ne!(h.app.tabs.active().path(), Some(path.as_path()));
}
