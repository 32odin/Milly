use masonry::core::ErasedAction;
use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::*;
use crate::app::Popup;
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::widgets::DocumentItem;

fn set_field(h: &mut Harness, id: masonry::core::WidgetId, text: &str) {
    h.app.on_replace_action(
        &mut h.root,
        id,
        &ErasedAction::from(Box::new(TextAction::Changed(text.into()))),
    );
}

#[test]
fn replace_preview_rows_are_read_only() {
    let mut h = Harness::new();
    let a = h.write_note("a.md", "old old");
    h.write_note("b.md", "old");
    h.open(a);

    h.app.open_replace(&mut h.root);
    let field = match &h.app.popup {
        Some(Popup::Replace(state)) => state.field.id(),
        _ => panic!("Replace in folder did not open"),
    };
    set_field(&mut h, field, "old");
    h.settle();

    let rows = match &h.app.popup {
        Some(Popup::Replace(state)) => state.preview_rows.clone(),
        _ => panic!("Replace in folder did not open"),
    };
    assert_eq!(rows.len(), 2);
    for id in rows {
        let bounds = {
            let widget = h.root.get_widget(id).unwrap();
            let item = widget.downcast::<DocumentItem>().unwrap();
            assert!(!item.inner().is_interactive(), "replace preview rows must not pretend to be interactive");
            item.ctx().bounding_box()
        };
        h.click(bounds.center().x, bounds.center().y);
        assert!(matches!(h.app.popup, Some(Popup::Replace(_))), "clicking a preview row changed the dialog");
    }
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

#[test]
fn regex_replace_previews_and_rewrites_with_groups_undoably() {
    let mut h = Harness::new();
    let a = h.write_note("a.md", "User: Alice\nUser: Bob");
    let b = h.write_note("b.md", "User: Carol");
    let c = h.write_note("c.md", "User: 42");
    h.open(a.clone());

    h.app.open_replace(&mut h.root);
    let toggle = match &h.app.popup {
        Some(Popup::Replace(state)) => state.toggle_id(),
        _ => panic!("Replace in folder не открыт"),
    };
    h.send(toggle, crate::ui::widgets::Pressed);
    let (field, replace) = match &h.app.popup {
        Some(Popup::Replace(state)) => (state.field.id(), state.replace.id()),
        _ => panic!("Replace in folder не открыт"),
    };
    set_field(&mut h, field, "User: ([A-Za-z]+)");
    set_field(&mut h, replace, "Name: $1");

    let Some(Popup::Replace(state)) = &h.app.popup else {
        panic!("Replace in folder не открыт")
    };
    assert_eq!(state.preview_count(&a), Some(2));
    assert_eq!(state.preview_count(&b), Some(1));
    assert_eq!(state.preview_count(&c), None);

    h.app.replace_key(
        &mut h.root,
        &Key::Named(NamedKey::Enter),
        Modifiers::empty(),
    );
    h.deliver();
    h.save_now();

    assert_eq!(std::fs::read_to_string(&a).unwrap(), "Name: Alice\nName: Bob");
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "Name: Carol");
    assert_eq!(std::fs::read_to_string(&c).unwrap(), "User: 42");

    h.app
        .files_undo
        .undo(&h.app.workspace.core, h.vault.path().to_path_buf());
    wait_until(100, 20, || std::fs::read_to_string(&b).unwrap() == "User: Carol");
    assert_eq!(
        std::fs::read_to_string(&b).unwrap(),
        "User: Carol",
        "журнал вернул файл вне открытой заметки"
    );

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut b| TextEditor::undo(&mut b, false));
    h.deliver();
    assert_eq!(
        h.body_text(),
        "User: Alice\nUser: Bob",
        "открытая заметка отменяется редактором"
    );
}

#[test]
fn replace_in_folder_offers_an_undo_notice_for_other_files() {
    use crate::app::notice::NoticeKey;
    use crate::ui::widgets::Pressed;

    let mut h = Harness::new();
    let a = h.write_note("a.md", "keep");
    let b = h.write_note("b.md", "old");
    let c = h.write_note("c.md", "old");
    h.open(a);
    h.app.open_replace(&mut h.root);
    let (field, replace) = match &h.app.popup {
        Some(Popup::Replace(state)) => (state.field.id(), state.replace.id()),
        _ => panic!("Replace in folder did not open"),
    };
    set_field(&mut h, field, "old");
    set_field(&mut h, replace, "new");
    h.app.replace_key(
        &mut h.root,
        &Key::Named(NamedKey::Enter),
        Modifiers::empty(),
    );
    h.deliver();
    h.settle();
    crate::disk::wait();
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "new");
    let expected = crate::i18n::t_with("fileNotice.replaced", &[("count", "2")]);
    let Some(NoticeKey::Undo { text, .. }) = h.app.notices.head() else {
        panic!("replace in folder did not raise an undo notice");
    };
    assert_eq!(text, &expected);
    let undo = h.app.notices.test_ids().undo.expect("undo action");
    h.act(undo, Pressed);
    crate::disk::wait();
    h.settle();
    wait_until(100, 20, || std::fs::read_to_string(&b).unwrap() == "old");
    assert_eq!(std::fs::read_to_string(&c).unwrap(), "old");
    assert!(h.app.notices.head().is_none(), "undo dismisses the notice");
}

#[test]
fn invalid_regex_in_replace_is_reported() {
    let mut h = Harness::new();
    let a = h.write_note("a.md", "текст");
    h.open(a.clone());

    h.app.open_replace(&mut h.root);
    let toggle = match &h.app.popup {
        Some(Popup::Replace(state)) => state.toggle_id(),
        _ => panic!("Replace in folder не открыт"),
    };
    h.send(toggle, crate::ui::widgets::Pressed);
    let field = match &h.app.popup {
        Some(Popup::Replace(state)) => state.field.id(),
        _ => panic!("Replace in folder не открыт"),
    };
    set_field(&mut h, field, "[");

    let Some(Popup::Replace(state)) = &h.app.popup else {
        panic!("Replace in folder не открыт")
    };
    assert!(state.invalid_regex(), "некорректный шаблон должен быть отмечен ошибкой");
    assert_eq!(state.preview_count(&a), None);
}
