use super::*;

impl Harness {
    pub(super) fn type_search(&mut self, text: &str) {
        let field = match &self.app.popup {
            Some(Popup::Search(state)) => state.field_id(),
            _ => panic!("поиск не открыт"),
        };
        self.send(field, crate::ui::editor::TextAction::Changed(text.into()));
    }

    pub(in crate::app::tests) fn wait_indexed(&mut self, documents: u64) {
        let vault = self.vault.path().to_string_lossy().into_owned();
        self.app.start_index();
        wait_until(250, 20, || {
            let status = self.app.workspace.core.search.status(Some(&vault));
            status.state == aquilum_core::search::models::SearchIndexState::Ready && !status.updating && status.indexed_documents >= documents
        });
    }

    pub(super) fn wait_results(&mut self, at_least: usize) -> usize {
        let count = |h: &Harness| match &h.app.popup {
            Some(Popup::Search(state)) => state.result_count(),
            _ => 0,
        };
        let found = wait_until(250, 20, || {
            self.app.on_core_events(&mut self.root);
            count(self) >= at_least
        });
        assert!(found, "поиск не дал результатов");
        count(self)
    }
}

#[test]
fn search_finds_opens_and_creates_notes() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    h.write_note("Кофе.md", "Заметка про обжарку кофе");
    h.write_note("Чай.md", "Кофе тоже упомянут");
    h.wait_indexed(3);
    h.app.open_search(&mut h.root);
    h.type_search("кофе");
    assert_eq!(h.wait_results(2), 2);
    h.app.search_key(&mut h.root, &Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    let second = match &h.app.popup {
        Some(Popup::Search(state)) => state.selected_path(),
        _ => unreachable!(),
    };
    h.app.search_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().path(), Some(second.as_path()));

    h.app.open_search(&mut h.root);
    h.type_search("Новая идея");
    h.app.search_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::SHIFT);
    assert!(vault.join("Новая идея.md").exists());
    assert_eq!(h.app.tabs.active().path(), Some(vault.join("Новая идея.md").as_path()));
}

#[test]
fn an_unsaved_edit_is_found_as_soon_as_the_search_opens() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_string_lossy().into_owned();
    let note = h.write_note("Дневник.md", "Начало дня");
    h.app.start_index();
    wait_until(250, 20, || {
        let status = h.app.workspace.core.search.status(Some(&vault));
        status.state == aquilum_core::search::models::SearchIndexState::Ready && !status.updating && status.indexed_documents >= 1
    });
    h.app.open(&mut h.root, note);
    h.parked();
    let body = h.app.note_ids.as_ref().unwrap().body;
    h.root.focus_on(Some(body.id()));
    let end = body.get(&h.root).map_or(0, |b| b.inner().len());
    body.edit(&mut h.root, |mut b| crate::ui::editor::TextEditor::select_byte_range(&mut b, end, end));
    h.type_text(" щукаплывёт");

    h.app.open_search(&mut h.root);
    h.type_search("щукаплывёт");
    assert_eq!(h.wait_results(1), 1, "правка ищется сразу, без ожидания автосохранения");
}

#[test]
fn search_works_for_a_loose_notes_folder() {
    let mut h = Harness::new();
    h.app.workspace.root = crate::workspace::Root::Empty;
    let folder = crate::test_dir::tempdir();
    std::fs::write(folder.path().join("Кофе.md"), "про обжарку кофе").unwrap();
    std::fs::write(folder.path().join("Чай.md"), "кофе тоже упомянут").unwrap();
    h.app
        .on_picked(&mut h.root, crate::app::book::Picked::OpenFile(folder.path().join("Кофе.md")));
    h.parked();

    let root = folder.path().to_string_lossy().into_owned();
    h.app.start_index();
    let indexed = wait_until(250, 20, || {
        let status = h.app.workspace.core.search.status(Some(&root));
        status.state == aquilum_core::search::models::SearchIndexState::Ready
            && !status.updating
            && status.indexed_documents >= 2
    });
    assert!(indexed, "папка свободной заметки проиндексирована");

    h.app.open_search(&mut h.root);
    h.type_search("кофе");
    assert_eq!(h.wait_results(2), 2, "поиск ищет по папке заметки");
}

#[test]
fn search_scopes_a_loose_note_in_a_vault_to_its_folder() {
    let mut h = Harness::new();
    h.write_note("База.md", "кофе в базе");
    h.wait_indexed(2);
    let folder = crate::test_dir::tempdir();
    std::fs::write(folder.path().join("Свободная.md"), "кофе в папке").unwrap();
    h.open(folder.path().join("Свободная.md"));
    h.parked();

    h.app.open_search(&mut h.root);
    h.type_search("кофе");
    let found = wait_until(250, 20, || {
        h.app.on_core_events(&mut h.root);
        match &h.app.popup {
            Some(Popup::Search(state)) => state.result_count() >= 1 && state.selected_path().starts_with(folder.path()),
            _ => false,
        }
    });
    assert!(found, "поиск не дал результатов");

    let Some(Popup::Search(state)) = &h.app.popup else {
        panic!("поиск не открыт")
    };
    assert_eq!(state.result_count(), 1, "заметка из vault не должна попасть в папку");
    assert!(state.selected_path().starts_with(folder.path()));
}

#[test]
fn a_word_still_being_composed_already_searches() {
    let mut h = Harness::new();
    h.write_note("Кофе.md", "Заметка про обжарку кофе");
    h.wait_indexed(2);
    h.app.open_search(&mut h.root);
    let field = match &h.app.popup {
        Some(Popup::Search(state)) => state.field_id(),
        _ => panic!("поиск не открыт"),
    };
    h.root.focus_on(Some(field));
    h.root.handle_text_event(masonry::core::TextEvent::Ime(masonry::core::Ime::Preedit("кофе".into(), Some((8, 8)))));
    h.deliver();
    assert_eq!(h.wait_results(1), 1);
}

#[test]
fn regex_mode_searches_with_a_pattern() {
    let mut h = Harness::new();
    h.write_note("Первый.md", "alpha 123");
    h.write_note("Второй.md", "beta 456");
    h.app.open_search(&mut h.root);
    let toggle = match &h.app.popup {
        Some(Popup::Search(state)) => state.toggle_id(),
        _ => panic!("поиск не открыт"),
    };
    h.act(toggle, crate::ui::widgets::Pressed);
    h.type_search(r"\d+");
    assert_eq!(h.wait_results(2), 2, "regex находит цифры в обеих заметках");
    let selected = match &h.app.popup {
        Some(Popup::Search(state)) => state.selected_path(),
        _ => unreachable!(),
    };
    h.app.search_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().path(), Some(selected.as_path()));
}

#[test]
fn an_invalid_regex_is_reported() {
    let mut h = Harness::new();
    h.app.open_search(&mut h.root);
    let toggle = match &h.app.popup {
        Some(Popup::Search(state)) => state.toggle_id(),
        _ => panic!("поиск не открыт"),
    };
    h.act(toggle, crate::ui::widgets::Pressed);
    h.type_search("[");
    assert!(
        wait_until(250, 20, || {
            h.app.on_core_events(&mut h.root);
            matches!(&h.app.popup, Some(Popup::Search(state)) if state.failed())
        }),
        "некорректный шаблон должен перевести поиск в ошибку"
    );
}
