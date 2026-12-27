use super::*;
use crate::app::MenuCommand;
use crate::app::note_page::menu::NoteCommand;
use crate::ui::reader::ReaderView;
use crate::ui::widgets::Pressed;

fn pick_reader_command(h: &mut Harness, command: NoteCommand) {
    h.act(
        h.app
            .reader
            .as_ref()
            .expect("читалка не открылась")
            .bar
            .more,
        Pressed,
    );
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("меню книги не открылось");
    };
    let at = commands
        .iter()
        .position(|&item| item == MenuCommand::Note(command))
        .unwrap_or_else(|| panic!("нет нужного пункта меню книги"));
    let layer = *layer;
    h.act(layer, crate::ui::menu::MenuChoice::Item(at));
    h.deliver();
    let _ = h.root.redraw();
    h.deliver();
}

fn panel_boxes(h: &mut Harness) -> Vec<masonry::kurbo::Rect> {
    let _ = h.root.redraw();
    let origin: masonry::kurbo::Vec2 = spot(h, 0.0, 0.0).into();
    reading(h, ReaderView::panel_boxes)
        .into_iter()
        .map(|rect| rect + origin)
        .collect()
}

#[test]
fn a_page_link_from_the_reader_opens_the_book_and_returns_to_the_note() {
    let mut h = Harness::new();
    let (file, page) = book_note(&h, "Заметки о книге");
    h.open(page.clone());
    let _ = h.root.redraw();
    open_book(&mut h, &file, Some(&page));
    turn_pages(&mut h, 5);
    let (_, before, _) = reading(&h, |view| view.position()).expect("позиция читалки");
    pick_reader_command(&mut h, NoteCommand::ReaderLinkPage);
    let text = std::fs::read_to_string(&page).unwrap();
    let found = crate::reader::sources::find(&text);
    assert_eq!(found.len(), 1, "ссылка на страницу не дописана: {text}");
    assert_eq!(found[0].cfi, before);
    assert_eq!(found[0].book.as_deref(), Some("Files/книга.fb2"));
    assert!(
        found[0].label.starts_with("с. ") || found[0].label.starts_with("p. "),
        "{}",
        found[0].label
    );
    let href = crate::links::reader::href(&found[0].cfi, found[0].book.as_deref());
    pick_reader_command(&mut h, NoteCommand::BookNote);
    assert_eq!(h.app.tabs.active().path(), Some(page.as_path()));

    h.app
        .open_target(&mut h.root, crate::links::Target::Url(href), false);
    h.deliver();
    let _ = h.root.redraw();
    h.deliver();
    h.settle();
    h.settle();
    assert!(h.reader(), "ссылка из заметки не открыла книгу");
    let (_, after, _) = reading(&h, |view| view.position()).expect("позиция читалки");
    assert_eq!(
        after.split('!').next(),
        before.split('!').next(),
        "открылась другая страница: {before} vs {after}"
    );
    pick_reader_command(&mut h, NoteCommand::BookNote);
    assert_eq!(
        h.app.tabs.active().path(),
        Some(page.as_path()),
        "из читалки не вернулись в заметку книги"
    );
}

#[test]
fn a_chapter_link_uses_the_chapter_title_and_start_and_timestamps_stay_unavailable() {
    let mut h = Harness::new();
    let (file, page) = book_note(&h, "Заметки о книге");
    open_book(&mut h, &file, Some(&page));
    turn_pages(&mut h, 200);
    let (_, chapter_title, chapter_cfi) =
        reading(&h, |view| view.chapter_location()).expect("глава читалки");
    assert_eq!(chapter_title.as_deref(), Some("Глава вторая"));
    assert!(chapter_cfi.starts_with("epubcfi(/6/4!"), "{chapter_cfi}");
    assert!(
        reading(&h, |view| view.timestamp_location()).is_none(),
        "у обычной книги нет таймкода"
    );
    pick_reader_command(&mut h, NoteCommand::ReaderLinkChapter);
    let text = std::fs::read_to_string(&page).unwrap();
    let found = crate::reader::sources::find(&text);
    assert_eq!(found.len(), 1, "ссылка на главу не дописана: {text}");
    assert_eq!(found[0].label, "Глава вторая");
    assert_eq!(found[0].cfi, chapter_cfi);
    assert_eq!(found[0].cfi.split('!').next(), Some("epubcfi(/6/4"));
}

#[test]
fn a_link_from_a_book_without_a_note_creates_the_note() {
    let mut h = Harness::new();
    let (file, _) = book_note(&h, "");
    std::fs::remove_file(h.vault.path().join("📖 Книга.md")).unwrap();
    super::loose::read_from_tree(&mut h, &file);
    pick_reader_command(&mut h, NoteCommand::ReaderLinkPage);
    let page = h
        .app
        .tabs
        .active()
        .book()
        .and_then(|book| book.page.clone())
        .expect("заметка книги не создалась");
    let found = crate::reader::sources::find(&std::fs::read_to_string(&page).unwrap());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].book.as_deref(), Some("Files/книга.fb2"));
}

#[test]
fn the_reader_contents_panel_lists_chapters_and_jumps_to_them() {
    let mut h = Harness::new();
    let (file, page) = book_note(&h, "");
    open_book(&mut h, &file, Some(&page));
    pick_reader_command(&mut h, NoteCommand::ReaderContents);
    assert!(reading(&h, ReaderView::panel_open), "contents panel opens");
    assert_eq!(reading(&h, |view| view.panel_kind()), crate::ui::reader::PanelKind::Contents);
    let titles = reading(&h, ReaderView::panel_titles);
    assert!(titles.iter().any(|title| title == "Глава первая"), "{titles:?}");
    assert!(titles.iter().any(|title| title == "Глава вторая"), "{titles:?}");
    let boxes = panel_boxes(&mut h);
    assert_eq!(boxes.len(), 2, "{boxes:?}");
    h.click(boxes[1].center().x, boxes[1].center().y);
    let _ = h.root.redraw();
    h.deliver();
    let (_, jumped, _) = reading(&h, |view| view.position()).unwrap();
    assert!(jumped.starts_with("epubcfi(/6/4!"), "contents jumps to the chapter: {jumped}");
    assert!(reading(&h, ReaderView::panel_open), "contents stays open after a jump");
    pick_reader_command(&mut h, NoteCommand::ReaderContents);
    assert!(!reading(&h, ReaderView::panel_open), "choosing contents again closes the panel");
    pick_reader_command(&mut h, NoteCommand::ReaderSources);
    assert!(reading(&h, ReaderView::panel_open), "sources still opens from contents");
    assert_eq!(reading(&h, |view| view.panel_kind()), crate::ui::reader::PanelKind::Sources);
    assert!(reading(&h, ReaderView::panel_titles).is_empty());
}

#[test]
fn the_reader_panel_lists_quotes_and_sources_and_jumps_to_them() {
    let mut h = Harness::new();
    let (file, page) = book_note(&h, "");
    open_book(&mut h, &file, Some(&page));
    let first = reading(&h, |view| view.position()).unwrap().1;
    turn_pages(&mut h, 200);
    let second = reading(&h, |view| view.chapter_location()).unwrap().2;
    close_book(&mut h);
    crate::disk::wait();
    let quote = crate::reader::quotes::format("Цитата", &first, Some("Files/книга.fb2"), 1);
    let source = crate::reader::sources::format_link("p. 2", &second, Some("Files/книга.fb2"));
    let body = format!(
        "---\nПуть к файлу: Files/книга.fb2\npages:\n---\nЗаметки о книге\n{quote}\n{source}"
    );
    h.write_note("📖 Книга.md", &body);
    h.open(page.clone());
    let _ = h.root.redraw();
    open_book(&mut h, &file, Some(&page));
    pick_reader_command(&mut h, NoteCommand::ReaderSources);
    assert!(reading(&h, ReaderView::panel_open), "панель не открылась");
    let titles = reading(&h, ReaderView::panel_titles);
    assert_eq!(titles.len(), 2, "{titles:?}");
    assert!(titles[0].contains("Цитата"), "{titles:?}");
    assert!(titles[1].contains("p. 2"), "{titles:?}");
    let boxes = panel_boxes(&mut h);
    assert_eq!(boxes.len(), 2, "{boxes:?}");

    h.click(boxes[1].center().x, boxes[1].center().y);
    let _ = h.root.redraw();
    h.deliver();
    let (_, jumped, _) = reading(&h, |view| view.position()).unwrap();
    assert!(
        jumped.starts_with("epubcfi(/6/4!"),
        "ссылка не открыла главу: {jumped}"
    );
    assert!(
        reading(&h, ReaderView::panel_open),
        "панель закрылась после перехода"
    );

    let boxes = panel_boxes(&mut h);
    h.click(boxes[0].center().x, boxes[0].center().y);
    let _ = h.root.redraw();
    h.deliver();
    let (_, back, _) = reading(&h, |view| view.position()).unwrap();
    assert!(
        back.starts_with("epubcfi(/6/2!"),
        "цитата не вернула на место: {back}"
    );
}
