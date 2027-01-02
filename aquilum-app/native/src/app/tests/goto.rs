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
fn goto_marks_notes_that_already_have_an_open_tab() {
    let mut h = Harness::new();
    let opened = h.write_note("открытая.md", "текст");
    h.write_note("закрытая.md", "текст");
    h.open(opened);
    h.app.tree.paths_changed(&mut h.root, &[h.vault.path().join("открытая.md"), h.vault.path().join("закрытая.md")]);
    assert_eq!(h.app.tree.open_names(), ["открытая"]);

    open(&mut h);
    let Some(Popup::Files(state)) = &h.app.popup else {
        panic!("Goto Anything не открыт")
    };
    let paths = state.result_paths();
    let flags: Vec<bool> = state
        .card_ids()
        .iter()
        .map(|&id| {
            h.root
                .get_widget(id)
                .unwrap()
                .downcast::<crate::ui::search::ResultCard>()
                .unwrap()
                .inner()
                .is_open()
        })
        .collect();
    let open_index = paths.iter().position(|path| path.ends_with("открытая.md")).unwrap();
    let closed_index = paths.iter().position(|path| path.ends_with("закрытая.md")).unwrap();
    assert!(flags[open_index]);
    assert!(!flags[closed_index]);
}

#[test]
fn goto_anything_lists_viewable_vault_files() {
    let mut h = Harness::new();
    let base = h.vault.path().join("Projects.base");
    let canvas = h.vault.path().join("Board.canvas");
    let guide = h.write_note("Guide.markdown", "# Guide\n");
    std::fs::write(&base, "views:\n  - type: table\n").unwrap();
    std::fs::write(
        &canvas,
        r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":100,"height":50,"text":"Milly"}],"edges":[]}"#,
    )
    .unwrap();

    open(&mut h);

    let Some(Popup::Files(state)) = &h.app.popup else {
        panic!("Goto Anything did not open");
    };
    let paths = state.result_paths();
    assert!(paths.iter().any(|path| path == &base), "base is listed: {paths:?}");
    assert!(paths.iter().any(|path| path == &canvas), "canvas is listed: {paths:?}");
    assert!(paths.iter().any(|path| path == &guide), ".markdown note is listed: {paths:?}");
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
