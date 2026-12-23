use super::*;
use crate::ui::widgets::{ItemAction, Pressed};

impl Harness {
    pub(super) fn wait_listing(&mut self) -> crate::links::Listing {
        let ready = wait_until(250, 20, || {
            self.app.tick(&mut self.root, std::time::Instant::now() + std::time::Duration::from_millis(200));
            self.app.on_core_events(&mut self.root);
            self.app.listing.as_ref().is_some_and(|l| l.generation == self.app.panel_generation)
        });
        assert!(ready, "панель не получила ответ");
        self.app.listing.clone().unwrap()
    }
}

#[test]
fn the_links_panel_reports_loading_until_the_first_listing() {
    let mut h = Harness::new();
    let note = h.write_note("a.md", "текст");
    h.app.interface.set_right_open(true);
    h.open(note);
    assert!(h.app.listing.is_none());
    assert!(h.app.panel_loading, "панель должна показать состояние загрузки");
    let listing = h.wait_listing();
    assert!(!h.app.panel_loading);
    assert_eq!(listing.generation, h.app.panel_generation);
}

#[test]
fn bookmarking_a_note_fills_the_bookmarks_panel() {
    let mut h = Harness::new();
    let note = h.write_note("a.md", "текст");
    h.open(note.clone());
    h.app.interface.set_right_open(true);
    h.app
        .note_command(&mut h.root, crate::app::note_page::menu::NoteCommand::Bookmark);
    assert!(h.app.interface.is_bookmarked(&note));

    h.app.interface.set_panel_mode("bookmarks");
    h.app.request_panel(&mut h.root);
    let listing = h.wait_listing();
    assert!(
        listing.items.iter().any(|item| matches!(&item.target, crate::links::Target::Note(path, _) if path == &note)),
        "закладка не попала в панель"
    );

    h.app
        .note_command(&mut h.root, crate::app::note_page::menu::NoteCommand::Bookmark);
    assert!(!h.app.interface.is_bookmarked(&note));
}

#[test]
fn the_tags_panel_lists_tags_and_opens_their_notes() {
    let mut h = Harness::new();
    h.write_note("a.md", "---\ntags: [fiction]\n---\nтекст");
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("tags");
    h.app.request_panel(&mut h.root);
    let listing = h.wait_listing();
    assert!(
        listing
            .items
            .iter()
            .any(|item| item.title == "#fiction" && matches!(&item.target, crate::links::Target::Tag(tag) if tag == "fiction")),
        "тег не попал в панель: {:?}",
        listing.items
    );

    h.app.open_tag_notes(&mut h.root, "fiction", masonry::kurbo::Rect::ZERO);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("список заметок тега не открыт")
    };
    let index = commands
        .iter()
        .position(|command| matches!(command, crate::app::MenuCommand::TagNote(_)))
        .expect("заметка с тегом");
    let layer = *layer;
    h.act(layer, crate::ui::menu::MenuChoice::Item(index));
    h.parked();

    assert_eq!(
        h.app.tabs.active().path(),
        Some(h.vault.path().join("a.md").as_path())
    );
}

#[test]
fn inline_tags_are_listed_and_open_their_notes() {
    let mut h = Harness::new();
    let inline = h.write_note("inline.md", "Текст #fiction и ` #code`");
    h.write_note("front.md", "---\ntags: [fiction]\n---\n");
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("tags");
    h.app.request_panel(&mut h.root);
    let listing = h.wait_listing();
    let fiction = listing.items.iter().find(|item| item.title == "#fiction").expect("inline tag");
    assert_eq!(fiction.counter.as_deref(), Some("2"), "the same tag from one note is counted once");
    assert!(!listing.items.iter().any(|item| item.title == "#code"), "code spans are not tags");

    h.app.open_tag_notes(&mut h.root, "fiction", masonry::kurbo::Rect::ZERO);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("список заметок тега не открыт")
    };
    assert_eq!(commands.len(), 2);
    let index = h.app.tag_notes.iter().position(|path| path == &inline).expect("inline note in tag menu");
    let layer = *layer;
    h.act(layer, crate::ui::menu::MenuChoice::Item(index));
    h.parked();
    assert_eq!(h.app.tabs.active().path(), Some(inline.as_path()));
}

#[test]
fn single_file_backlinks_stay_inside_the_file_folder() {
    let mut h = Harness::new();
    h.app.workspace.root = crate::workspace::Root::Empty;
    let folder = crate::test_dir::tempdir();
    let outside = crate::test_dir::tempdir();
    std::fs::write(folder.path().join("a.md"), "Ссылка на [[b]]").unwrap();
    std::fs::write(folder.path().join("b.md"), "Текст").unwrap();
    std::fs::write(outside.path().join("c.md"), "Тоже [[b]]").unwrap();
    h.app
        .on_picked(&mut h.root, crate::app::book::Picked::OpenFile(folder.path().join("b.md")));
    h.parked();
    assert_eq!(h.app.tree.root(), Some(folder.path()));

    let mut listing = h.wait_listing();
    for _ in 0..100 {
        if !listing.items.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
        h.app.request_panel(&mut h.root);
        listing = h.wait_listing();
    }

    let titles: Vec<_> = listing.items.iter().map(|item| item.title.as_str()).collect();
    assert_eq!(titles, ["a"], "в бэклинки попала только заметка из папки файла");
    assert!(matches!(
        &listing.items[0].target,
        crate::links::Target::Note(path, _) if path.ends_with("a.md") && !path.starts_with(outside.path())
    ));
}

#[test]
fn a_loose_note_in_a_vault_session_gets_backlinks_from_its_own_folder() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    std::fs::write(folder.path().join("a.md"), "Ссылка на [[b]]").unwrap();
    let note = folder.path().join("b.md");
    std::fs::write(&note, "Текст").unwrap();
    h.open(note);
    assert!(
        matches!(h.app.workspace.root, crate::workspace::Root::Vault(_)),
        "свободная заметка не должна менять режим базы"
    );

    let mut listing = h.wait_listing();
    for _ in 0..100 {
        if !listing.items.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
        h.app.request_panel(&mut h.root);
        listing = h.wait_listing();
    }

    assert_eq!(listing.items.len(), 1);
    assert_eq!(listing.items[0].title, "a");
    assert!(matches!(
        &listing.items[0].target,
        crate::links::Target::Note(path, _) if path.starts_with(folder.path())
    ));
}

#[test]
fn a_loose_note_in_a_vault_refreshes_backlinks_when_its_folder_changes_externally() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let other = folder.path().join("a.md");
    std::fs::write(&other, "без ссылки").unwrap();
    let note = folder.path().join("b.md");
    std::fs::write(&note, "заметка").unwrap();
    h.open(note);
    let listing = h.wait_listing();
    assert!(listing.items.is_empty(), "в гостевой папке пока нет обратных ссылок");

    std::fs::write(&other, "ссылка на [[b]]").unwrap();
    assert!(
        h.wait_for(|h| h.app.listing.as_ref().is_some_and(|listing| listing.items.iter().any(|item| item.title == "a"))),
        "внешняя правка в гостевой папке должна обновить панель без ручного запроса"
    );
}

#[test]
fn a_folder_that_was_once_a_vault_does_not_double_count_single_file_backlinks() {
    let mut h = Harness::new();
    let folder = h.vault.path().to_path_buf();
    std::fs::write(folder.join("a.md"), "Ссылка на [[b]]").unwrap();
    std::fs::write(folder.join("b.md"), "Текст").unwrap();
    h.app.workspace.root = crate::workspace::Root::Empty;
    h.app
        .on_picked(&mut h.root, crate::app::book::Picked::OpenFile(folder.join("b.md")));
    h.parked();

    let mut listing = h.wait_listing();
    for _ in 0..100 {
        if !listing.items.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
        h.app.request_panel(&mut h.root);
        listing = h.wait_listing();
    }

    assert_eq!(listing.items.len(), 1, "одна ссылка не должна попасть в список дважды");
    assert_eq!(listing.items[0].counter.as_deref(), Some("1"));
}

#[test]
fn backlinks_panel_lists_and_opens_mentions() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    h.write_note("a.md", "Ссылка на [[b]]");
    h.write_note("b.md", "Текст");
    h.app.tree.paths_changed(&mut h.root, &[vault.join("b.md")]);
    h.open(vault.join("b.md"));
    let mut listing = h.wait_listing();
    for _ in 0..50 {
        if !listing.items.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
        h.app.request_panel(&mut h.root);
        listing = h.wait_listing();
    }
    assert_eq!(listing.items.len(), 1);
    assert_eq!(listing.items[0].title, "a");

    let item = h.app.panel_body.as_ref().unwrap().items[0].0;
    h.send(item, ItemAction::Open { new_tab: true });
    assert_eq!(h.tab_paths(), [Some("b".to_owned()), Some("a".to_owned())]);

    let outgoing = super::outline::mode_button(&h, crate::links::Mode::Outgoing);
    h.send(outgoing, Pressed);
    let listing = h.wait_listing();
    assert_eq!(listing.items.len(), 1);
    assert!(matches!(&listing.items[0].target, crate::links::Target::Note(p, _) if p.ends_with("b.md")));

    let toggle = h.app.chrome.as_ref().unwrap().panel_toggle;
    h.send(toggle, Pressed);
    assert!(!h.app.interface.right_open());
    assert!(h.app.listing.is_none());
}

#[test]
fn unlinked_mentions_open_and_convert_to_undoable_wikilinks() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    let target = h.write_note("Цель.md", "Тело");
    let source = h.write_note("source.md", "До Цель после\n");
    h.app.tree.paths_changed(&mut h.root, &[vault.join("Цель.md"), source.clone()]);
    h.open(target.clone());
    let mut listing = h.wait_listing();
    for _ in 0..50 {
        if !listing.mentions.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
        h.app.request_panel(&mut h.root);
        listing = h.wait_listing();
    }
    assert_eq!(listing.mentions.len(), 1);
    assert_eq!(listing.mentions[0].title, "source");
    assert_eq!(listing.mentions[0].edit.replacement, "[[Цель]]");
    let row = h.app.panel_body.as_ref().unwrap().items[0].0;
    h.send(row, ItemAction::Open { new_tab: false });
    h.parked();
    assert_eq!(h.app.tabs.active().path(), Some(source.as_path()));

    h.open(target.clone());
    h.wait_listing();
    let convert = h.app.panel_body.as_ref().unwrap().converts[0].0;
    h.act(convert, Pressed);
    h.parked();
    assert_eq!(h.app.tabs.active().path(), Some(source.as_path()));
    assert_eq!(h.app.text.to_string(), "До [[Цель]] после\n");

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut editor| crate::ui::editor::TextEditor::undo(&mut editor, false));
    h.deliver();
    assert_eq!(h.app.text.to_string(), "До Цель после\n", "converting a mention is undoable");
}

#[test]
fn history_panel_opens_version_and_reverts_it() {
    use aquilum_core::files::document::hash_file;
    use aquilum_core::files::gate;
    use aquilum_core::history::Source;

    let mut h = Harness::new();
    let note = h.vault.path().join("a.md");
    h.open(note.clone());
    for (text, source) in [("один\nдва\n", Source::Me), ("один\nдва\nтри\n", Source::Agent)] {
        let hash = hash_file(&note).unwrap();
        gate::write(&h.app.workspace.core, &note, text, Some(&hash), source, None).unwrap();
    }
    let history_button = h
        .app
        .chrome
        .as_ref()
        .unwrap()
        .panel_parts
        .modes
        .iter()
        .find(|(_, mode)| *mode == crate::links::Mode::History)
        .expect("кнопка истории")
        .0
        .id();
    h.send(history_button, Pressed);
    let rows = h.app.history_body.as_ref().expect("список версий").rows.clone();
    assert!(rows.len() >= 2, "строк версий: {}", rows.len());

    let versions = h.app.history.as_ref().unwrap().versions.clone();
    let agent = versions.iter().position(|v| v.source == Source::Agent).expect("версия агента");
    let row = rows.iter().find(|(_, index)| *index == agent).unwrap().0;
    h.send(row, ItemAction::Open { new_tab: false });
    let view = h.app.version_view.as_ref().expect("версия открыта");
    let revert = view.revert.expect("у версии есть предыдущая");

    h.send(revert, Pressed);
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "один\nдва\n");
    assert!(h.app.version_view.is_none());
    assert_eq!(h.app.text.to_string(), "один\nдва\n");
}
