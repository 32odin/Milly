use super::*;

#[test]
fn page_search_counts_and_steps_through_matches() {
    let mut h = Harness::new();
    let note = h.write_note("Коты.md", "кот и Кот\n\nещё КОТ");
    h.open(note);
    let _ = h.root.redraw();
    h.app.open_find(&mut h.root);
    let _ = h.root.redraw();
    let counter = |h: &Harness| h.app.find.as_ref().unwrap().counter.get(&h.root).unwrap().inner().text().to_owned();
    h.type_text("кот");
    assert_eq!(counter(&h), "1/3");
    assert!(h.app.find_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty()));
    assert_eq!(counter(&h), "2/3");
    assert!(h.app.find_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::SHIFT));
    assert!(h.app.find_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::SHIFT));
    assert_eq!(counter(&h), "3/3");
    assert!(h.app.find_key(&mut h.root, &Key::Named(NamedKey::Escape), Modifiers::empty()));
    assert!(h.app.find.is_none());
}

#[test]
fn page_search_marks_table_cells_and_counter_fits() {
    let mut h = Harness::new();
    let note = h.write_note("таблица.md", "Слово в тексте.\n\n| Колонка | Ещё |\n| --- | --- |\n| слово тут | нет |\n| и снова слово | да |\n");
    h.open(note);
    let _ = h.root.redraw();
    h.app.open_find(&mut h.root);
    h.type_text("слово");
    h.settle();
    let counter = h.app.find.as_ref().unwrap().counter.id();
    let width = h.root.get_widget(counter).unwrap().ctx().bounding_box().width();
    assert!(width > 15.0, "счётчик сжат до многоточия: {width}");
    let r = h.frame(W as u16, H as u16, 1.0);
    let pink = r.frame_pixels().iter().filter(|&&p| {
        let (red, green, blue) = (((p >> 16) & 0xff) as i32, ((p >> 8) & 0xff) as i32, (p & 0xff) as i32);
        red > green + 30 && red > blue
    }).count();
    dump("find-table.png", &r);
    assert!(pink > 200, "совпадения в таблице не подсвечены: {pink}");
}

#[test]
fn replace_swaps_the_active_match_and_replace_all_swaps_every_match_undoably() {
    use crate::ui::editor::TextEditor;
    use crate::ui::widgets::Pressed;
    use masonry::core::ErasedAction;

    let mut h = Harness::new();
    let note = h.write_note("Коты.md", "кот и Кот и кот");
    h.open(note);
    let _ = h.root.redraw();
    h.app.open_find(&mut h.root);
    h.type_text("кот");

    let (replace, button, all) = {
        let find = h.app.find.as_ref().unwrap();
        (find.replace, find.replace_button, find.replace_all)
    };
    replace.edit(&mut h.root, |mut f| TextEditor::reset_text(&mut f, "пёс"));

    h.app.on_find_action(&mut h.root, button, &ErasedAction::from(Box::new(Pressed)));
    h.deliver();
    assert_eq!(h.body_text(), "пёс и Кот и кот", "заменено только активное совпадение");

    h.app.on_find_action(&mut h.root, all, &ErasedAction::from(Box::new(Pressed)));
    h.deliver();
    assert_eq!(h.body_text(), "пёс и пёс и пёс");

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut b| TextEditor::undo(&mut b, false));
    h.deliver();
    assert_eq!(h.body_text(), "пёс и Кот и кот", "замена всех отменяется одной командой");
}

#[test]
fn regex_find_and_replace_uses_groups_and_undoes_in_one_step() {
    use crate::ui::editor::TextAction;
    use crate::ui::editor::TextEditor;
    use crate::ui::widgets::Pressed;
    use masonry::core::ErasedAction;

    let mut h = Harness::new();
    let note = h.write_note("Люди.md", "User: Alice\nUser: Bob");
    h.open(note);
    let _ = h.root.redraw();
    h.app.open_find(&mut h.root);
    let (field, toggle) = {
        let find = h.app.find.as_ref().unwrap();
        (find.field.id(), find.regex_toggle)
    };
    h.app.on_find_action(&mut h.root, toggle, &ErasedAction::from(Box::new(Pressed)));
    h.app.on_find_action(
        &mut h.root,
        field,
        &ErasedAction::from(Box::new(TextAction::Changed("user: ([A-Za-z]+)".into()))),
    );
    h.deliver();

    let counter = h.app.find.as_ref().unwrap().counter.get(&h.root).unwrap().inner().text().to_owned();
    assert_eq!(counter, "1/2");

    let (replace, button, all) = {
        let find = h.app.find.as_ref().unwrap();
        (find.replace, find.replace_button, find.replace_all)
    };
    replace.edit(&mut h.root, |mut field| TextEditor::reset_text(&mut field, "Name: $1"));

    h.app.on_find_action(&mut h.root, button, &ErasedAction::from(Box::new(Pressed)));
    h.deliver();
    assert_eq!(h.body_text(), "Name: Alice\nUser: Bob", "replace заменяет активное совпадение с группой");

    h.app.on_find_action(&mut h.root, all, &ErasedAction::from(Box::new(Pressed)));
    h.deliver();
    assert_eq!(h.body_text(), "Name: Alice\nName: Bob");

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut body| TextEditor::undo(&mut body, false));
    h.deliver();
    assert_eq!(h.body_text(), "Name: Alice\nUser: Bob", "replace all отменяется одной командой");
}

#[test]
fn invalid_regex_in_find_shows_an_error_in_the_counter() {
    use crate::ui::editor::TextAction;
    use crate::ui::widgets::Pressed;
    use masonry::core::ErasedAction;

    let mut h = Harness::new();
    let note = h.write_note("Ошибка.md", "текст");
    h.open(note);
    let _ = h.root.redraw();
    h.app.open_find(&mut h.root);
    let (field, toggle) = {
        let find = h.app.find.as_ref().unwrap();
        (find.field.id(), find.regex_toggle)
    };
    h.app.on_find_action(&mut h.root, toggle, &ErasedAction::from(Box::new(Pressed)));
    h.app.on_find_action(
        &mut h.root,
        field,
        &ErasedAction::from(Box::new(TextAction::Changed("[".into()))),
    );
    h.deliver();

    let counter = h.app.find.as_ref().unwrap().counter.get(&h.root).unwrap().inner().text().to_owned();
    assert_eq!(counter, crate::i18n::t("editor.regexError"));
}

#[test]
fn find_prefills_single_line_selection_and_selects_it_for_retyping() {
    use crate::ui::editor::TextEditor;

    let mut h = Harness::new();
    let note = h.write_note("Поиск.md", "alpha beta alpha");
    h.open(note);
    h.settle();
    let body = h.app.editor_id().unwrap();
    h.root.edit_widget(body, |mut widget| {
        TextEditor::select_byte_range(&mut widget.downcast(), 6, 10);
    });
    h.app.open_find(&mut h.root);
    h.settle();
    let find = h.app.find.as_ref().unwrap();
    let field = find.field;
    assert_eq!(
        field.get(&h.root).unwrap().inner().text(),
        "beta",
        "Ctrl/Cmd+F uses the selected single-line text"
    );
    assert_eq!(
        field.get(&h.root).unwrap().inner().selected_text().as_deref(),
        Some("beta"),
        "the prefilled query is selected so typing replaces it"
    );
    assert_eq!(
        find.counter.get(&h.root).unwrap().inner().text(),
        "1/1",
        "the seeded query finds matches immediately"
    );
    h.type_text("alpha");
    h.settle();
    assert_eq!(field.get(&h.root).unwrap().inner().text(), "alpha");
    assert_eq!(
        h.app.find.as_ref().unwrap().counter.get(&h.root).unwrap().inner().text(),
        "1/2"
    );
}

#[test]
fn find_ignores_multiline_selection_when_prefilling() {
    use crate::ui::editor::TextEditor;

    let mut h = Harness::new();
    let note = h.write_note("Многострочно.md", "one\ntwo");
    h.open(note);
    h.settle();
    let body = h.app.editor_id().unwrap();
    h.root.edit_widget(body, |mut widget| TextEditor::select_everything(&mut widget.downcast()));
    h.app.open_find(&mut h.root);
    h.settle();
    let find = h.app.find.as_ref().unwrap();
    assert_eq!(find.field.get(&h.root).unwrap().inner().text(), "");
    assert_eq!(find.counter.get(&h.root).unwrap().inner().text(), "0/0");
}

#[test]
fn escape_closes_find_from_replace_field_and_find_buttons() {
    let mut h = Harness::new();
    let note = h.write_note("Эскейп.md", "one two");
    h.open(note);
    h.settle();
    h.app.open_find(&mut h.root);
    h.settle();
    let (replace, next) = {
        let find = h.app.find.as_ref().unwrap();
        (find.replace.id(), find.next)
    };
    h.root.focus_on(Some(replace));
    assert!(
        h.app.find_key(&mut h.root, &Key::Named(NamedKey::Escape), Modifiers::empty()),
        "Escape closes the find bar from the replace field"
    );
    h.settle();
    assert!(h.app.find.is_none());

    h.app.open_find(&mut h.root);
    h.settle();
    h.root.focus_on(Some(next));
    assert!(
        h.app.find_key(&mut h.root, &Key::Named(NamedKey::Escape), Modifiers::empty()),
        "Escape closes the find bar from its buttons"
    );
    h.settle();
    assert!(h.app.find.is_none());
}
