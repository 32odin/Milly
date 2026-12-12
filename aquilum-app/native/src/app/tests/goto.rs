use masonry::core::ErasedAction;
use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::*;
use crate::app::Popup;
use crate::ui::editor::TextAction;
use crate::ui::keymap::Command;

fn open(h: &mut Harness) {
    h.app.command(&mut h.root, Command::GotoAnything);
    h.deliver();
}

#[test]
fn goto_anything_lists_files_and_opens_the_selected_one() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Папка")).unwrap();
    h.write_note("Альфа.md", "альфа");
    h.write_note("Папка/Бета.md", "бета");

    open(&mut h);

    let Some(Popup::Files(state)) = &h.app.popup else {
        panic!("Goto Anything не открыт")
    };
    assert!(state.result_count() >= 2, "список файлов не пуст");
    let selected = state.selected_path();

    h.app.files_key(
        &mut h.root,
        &Key::Named(NamedKey::Enter),
        Modifiers::empty(),
    );
    h.parked();

    assert!(!matches!(h.app.popup, Some(Popup::Files(_))));
    assert_eq!(h.app.tabs.active().path(), Some(selected.as_path()));
}

#[test]
fn goto_anything_lists_the_loose_notes_folder() {
    let mut h = Harness::new();
    h.write_note("База.md", "база");
    let folder = crate::test_dir::tempdir();
    let loose = folder.path().join("Свободная.md");
    std::fs::write(&loose, "альфа").unwrap();
    h.open(loose.clone());
    h.parked();

    open(&mut h);

    let Some(Popup::Files(state)) = &h.app.popup else {
        panic!("Goto Anything не открыт")
    };
    assert!(
        state
            .result_paths()
            .iter()
            .all(|path| path.starts_with(folder.path())),
        "в список попала заметка базы"
    );
    assert_eq!(state.result_paths(), [loose]);
}

#[test]
fn typing_narrows_the_file_list() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Папка")).unwrap();
    h.write_note("Альфа.md", "альфа");
    let beta = h.write_note("Папка/Бета.md", "бета");

    open(&mut h);

    let field = match &h.app.popup {
        Some(Popup::Files(state)) => state.field.id(),
        _ => unreachable!(),
    };
    let action = ErasedAction::from(Box::new(TextAction::Changed("бета".into())));
    h.app.on_files_action(&mut h.root, field, &action);
    h.deliver();

    let Some(Popup::Files(state)) = &h.app.popup else {
        panic!("Goto Anything не открыт")
    };
    assert_eq!(state.result_count(), 1);
    assert_eq!(state.selected_path(), beta);
}
