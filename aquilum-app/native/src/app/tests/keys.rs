use super::*;
use crate::ui::keymap::Command;

#[test]
fn tab_cycles_inside_an_open_confirmation_dialog() {
    let mut h = Harness::new();
    h.open(h.write_note("dialog.md", "body"));
    let editor = h.app.editor_id().unwrap();
    h.settle();
    h.app.ask_danger(
        &mut h.root,
        crate::app::confirm::Confirmed::ResetGraph,
        "Reset",
        "Body",
        "Cancel",
        "Delete",
    );
    let (cancel, confirm) = match h.app.popup.as_ref() {
        Some(Popup::Confirm(ids, _)) => (ids.cancel(), ids.confirm()),
        _ => panic!("confirmation dialog did not open"),
    };
    assert_eq!(h.root.focused_widget(), Some(cancel));
    h.key(Key::Named(NamedKey::Tab), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), Some(confirm));
    h.key(Key::Named(NamedKey::Tab), Modifiers::empty());
    assert_eq!(h.root.focused_widget(), Some(cancel), "Tab wraps inside the dialog");
    h.key(Key::Named(NamedKey::Tab), Modifiers::SHIFT);
    assert_eq!(h.root.focused_widget(), Some(confirm), "Shift+Tab wraps backwards");
    assert_ne!(h.root.focused_widget(), Some(editor), "focus never reaches the editor behind the modal");
}

#[test]
fn ctrl_shift_w_asks_the_host_to_close_the_window() {
    let mut h = Harness::new();
    let outcome = h.app.command(&mut h.root, Command::CloseWindow).expect("command handled");
    assert_eq!(outcome.window, Some(crate::app::WindowCommand::Close));
}

#[test]
fn space_pages_through_a_note_in_reading_mode() {
    let mut h = Harness::new();
    let note = h.vault.path().join("Длинная.md");
    std::fs::write(&note, (0..300).map(|i| format!("Абзац {i}\n\n")).collect::<String>()).unwrap();
    h.open(note);
    h.app.command(&mut h.root, Command::ToggleReading);
    h.deliver();

    let body = h.app.note_ids.as_ref().unwrap().body;
    h.root.focus_on(Some(body.id()));
    h.deliver();
    let progress = |h: &Harness| h.app.note_ids.as_ref().unwrap().bar.progress_text(&h.root);
    assert_eq!(progress(&h).as_deref(), Some("0%"), "{:?}", progress(&h));

    h.key(Key::Character(" ".into()), Modifiers::empty());
    let down = note_offset(&h);
    assert!(down > 200.0, "Space did not page down: {down}");
    assert_ne!(progress(&h).as_deref(), Some("0%"), "the progress caption follows the page");

    h.key(Key::Character(" ".into()), Modifiers::SHIFT);
    assert!(note_offset(&h) < down, "Shift+Space did not page back up");
}

#[test]
fn page_keys_scroll_the_note_by_a_page_and_carry_the_caret() {
    let mut h = Harness::new();
    let note = h.vault.path().join("Длинная.md");
    std::fs::write(&note, (0..300).map(|i| format!("Абзац {i}

")).collect::<String>()).unwrap();
    h.open(note);
    let body = h.app.note_ids.as_ref().unwrap().body;
    h.root.focus_on(Some(body.id()));
    h.deliver();
    let selection = |h: &Harness| body.get(&h.root).unwrap().inner().selection();
    h.key(Key::Named(NamedKey::PageDown), Modifiers::empty());
    let (page, first) = (note_offset(&h), caret(&h));
    assert!(page > 200.0 && first > 0, "PageDown: прокрутка {page}, каретка {first}");
    h.key(Key::Named(NamedKey::PageDown), Modifiers::SHIFT);
    assert!((note_offset(&h) - 2.0 * page).abs() < 1.0, "второй PageDown сдвинул на {}", note_offset(&h) - page);
    assert_eq!(selection(&h).start, first, "Shift+PageDown не выделил страницу");
    assert!(selection(&h).end > first);
    for _ in 0..3 {
        h.key(Key::Named(NamedKey::PageUp), Modifiers::empty());
    }
    assert_eq!((note_offset(&h), caret(&h)), (0.0, 0), "PageUp у начала не вернул в начало");
}

#[test]
fn copy_and_paste_go_through_the_system_clipboard() {
    if !crate::test_dir::system_clipboard_available() {
        return;
    }
    let before = crate::clipboard::text();
    let mut h = Harness::new();
    h.open(h.write_note("Буфер.md", "первая строка"));
    h.focus_editor();
    h.key(Key::Character("a".into()), crate::test_dir::command());
    h.key(Key::Character("c".into()), crate::test_dir::command());
    assert_eq!(h.copied.as_deref(), Some("первая строка"), "Ctrl+C не отдал выделение");
    assert!(crate::clipboard::copy(h.copied.clone().unwrap()), "системный буфер не принял текст");
    assert_eq!(crate::clipboard::text().as_deref(), Some("первая строка"), "из системного буфера вернулось другое");
    assert!(crate::clipboard::copy("вставка\r\nиз буфера"));
    assert!(h.app.paste(&mut h.root, false), "вставка не сработала");
    h.deliver();
    assert_eq!(h.body_text(), "вставка\nиз буфера");
    if let Some(text) = before {
        crate::clipboard::copy(text);
    }
}

#[test]
fn the_keyboard_does_not_cover_the_caret() {
    let mut h = super::adaptive::at_width(360.0);
    h.open(h.write_note("Клавиатура.md", &(0..80).map(|i| format!("Абзац {i}\n\n")).collect::<String>()));
    let body = h.app.note_ids.as_ref().unwrap().body;
    h.root.focus_on(Some(body.id()));
    let low = masonry::kurbo::Point::new(100.0, f64::from(H) - 40.0);
    let at = body.get(&h.root).map(|w| w.inner().offset_at(w.ctx().window_transform().inverse(), low)).unwrap();
    body.edit(&mut h.root, |mut editor| crate::ui::editor::TextEditor::select_byte_range(&mut editor, at, at));
    h.settle();
    h.app.fit_window(&mut h.root, h.app.window, masonry::kurbo::Insets::new(0.0, 0.0, 0.0, 300.0));
    h.settle();
    let w = body.get(&h.root).unwrap();
    let caret = w.ctx().window_transform().transform_rect_bbox(w.inner().caret_rect());
    assert!(caret.y0 > 0.0 && caret.y1 <= f64::from(H) - 300.0 + 0.5, "клавиатура закрыла каретку: {caret:?}");
}
