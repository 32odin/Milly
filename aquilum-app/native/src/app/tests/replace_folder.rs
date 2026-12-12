use masonry::core::ErasedAction;
use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::*;
use crate::app::Popup;
use crate::ui::editor::{TextAction, TextEditor};

fn set_field(h: &mut Harness, id: masonry::core::WidgetId, text: &str) {
    h.app.on_replace_action(
        &mut h.root,
        id,
        &ErasedAction::from(Box::new(TextAction::Changed(text.into()))),
    );
}

#[test]
fn replace_in_folder_previews_and_rewrites_all_notes_undoably() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("sub")).unwrap();
    let a = h.write_note("a.md", "кот и кот");
    let b = h.write_note("sub/b.md", "Кот");
    let c = h.write_note("c.md", "пёс");
    h.open(a.clone());

    h.app.open_replace(&mut h.root);
    let (field, replace) = match &h.app.popup {
        Some(Popup::Replace(state)) => (state.field.id(), state.replace.id()),
        _ => panic!("Replace in folder не открыт"),
    };
    set_field(&mut h, field, "кот");
    set_field(&mut h, replace, "пёс");

    let Some(Popup::Replace(state)) = &h.app.popup else {
        panic!("Replace in folder не открыт")
    };
    assert_eq!(state.preview_count(&a), Some(2));
    assert_eq!(state.preview_count(&b), Some(1));
    assert_eq!(
        state.preview_count(&c),
        None,
        "файл без совпадений не в предпросмотре"
    );

    h.app.replace_key(
        &mut h.root,
        &Key::Named(NamedKey::Enter),
        Modifiers::empty(),
    );
    h.deliver();
    h.save_now();

    assert_eq!(std::fs::read_to_string(&a).unwrap(), "пёс и пёс");
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "пёс");
    assert_eq!(std::fs::read_to_string(&c).unwrap(), "пёс");

    h.app
        .files_undo
        .undo(&h.app.workspace.core, h.vault.path().to_path_buf());
    wait_until(100, 20, || std::fs::read_to_string(&b).unwrap() == "Кот");
    assert_eq!(
        std::fs::read_to_string(&b).unwrap(),
        "Кот",
        "журнал вернул файл вне открытой заметки"
    );

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut b| TextEditor::undo(&mut b, false));
    h.deliver();
    assert_eq!(
        h.body_text(),
        "кот и кот",
        "открытая заметка отменяется редактором"
    );
}
