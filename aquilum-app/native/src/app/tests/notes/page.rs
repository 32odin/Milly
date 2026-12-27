use super::*;

#[test]
fn note_page_hides_frontmatter_renames_and_navigates() {
    use crate::ui::editor::TextAction;
    let mut h = Harness::new();
    let note = h.write_note("b.md", "---\ntype: book\n---\nтекст");
    h.open(h.vault.path().join("a.md"));
    h.open(note.clone());
    assert_eq!(h.body_text(), "текст");

    h.replace_body("новый текст");
    assert_eq!(h.app.text.to_string(), "---\ntype: book\n---\nновый текст");

    let toggle = h.app.note_ids.as_ref().unwrap().metadata.id();
    h.act(toggle, crate::ui::note::MetadataToggled);
    assert_eq!(h.body_text(), "---\ntype: book\n---\nновый текст");
    assert!(h.app.interface.metadata_expanded(&note));
    h.act(toggle, crate::ui::note::MetadataToggled);
    assert_eq!(h.body_text(), "новый текст");

    let ids = h.app.note_ids.as_ref().unwrap();
    let (title, back) = (ids.title.id(), ids.back);
    h.act(title, TextAction::Entered("  ".into()));
    assert_eq!(h.app.note_ids.as_ref().unwrap().title.get(&h.root).unwrap().inner().text(), "b");
    h.act(title, TextAction::Entered("Книга".into()));
    let renamed = h.vault.path().join("Книга.md");
    wait_until(1500, 20, || {
        h.app.on_core_events(&mut h.root);
        h.app.shows(&renamed)
    });
    assert!(h.app.shows(&renamed));
    assert!(h.app.interface.metadata_expanded(&renamed) == h.app.interface.metadata_expanded(&note));

    let outcome = h.act(back, crate::ui::widgets::Pressed);
    assert!(outcome.title);
    assert!(h.app.shows(&h.vault.path().join("a.md")));
    assert!(h.app.navigation.can_forward());

    h.app.toggle_focus_mode(&mut h.root);
    assert!(h.app.interface.focus_mode());
    assert!(!h.app.panel_visible());
}

#[test]
fn a_new_note_renamed_from_its_title_stays_open_with_the_caret_in_the_body() {
    use crate::ui::editor::TextAction;
    let mut h = Harness::new();
    h.open(h.vault.path().join("a.md"));
    assert!(h.app.new_note(&mut h.root));
    h.parked();
    let tabs = h.app.tabs.tabs().len();
    let ids = h.app.note_ids.as_ref().unwrap();
    let (title, body) = (ids.title.id(), ids.body.id());
    h.act(title, TextAction::Entered("Новая".into()));
    let renamed = h.vault.path().join("Новая.md");
    wait_until(100, 20, || {
        h.app.on_core_events(&mut h.root);
        h.app.shows(&renamed)
    });
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(30));
        h.app.on_core_events(&mut h.root);
    }
    assert_eq!(h.app.tabs.tabs().len(), tabs, "вкладка закрылась");
    assert_eq!(h.app.tabs.active().path(), Some(renamed.as_path()));
    assert!(h.app.shows(&renamed));
    assert_eq!(h.root.focused_widget(), Some(body), "каретка не в тексте заметки");
}

#[test]
fn home_button_appears_only_for_resolved_home_page() {
    let mut h = Harness::new();
    assert!(h.app.chrome.as_ref().unwrap().home_button.is_none());
    let root = h.vault.path().to_string_lossy().into_owned();
    h.app.workspace.core.ui_state.set_home_page(&root, "a").unwrap();
    h.app.refresh_home();
    wait_until(250, 20, || {
        h.app.on_core_events(&mut h.root);
        h.app.home.is_some()
    });
    assert!(h.app.home.as_ref().is_some_and(|p| p.ends_with("a.md")));
    let button = h.app.chrome.as_ref().unwrap().home_button.expect("кнопка главной");
    h.act(button, crate::ui::widgets::Pressed);
    assert!(h.app.shows(&h.vault.path().join("a.md")));
}

#[test]
fn formatted_paste_of_a_browser_report_keeps_headings_lists_and_table() {
    let mut h = Harness::new();
    h.open(h.write_note("report.md", ""));
    h.focus_editor();
    let html = r#"<meta charset="utf-8"><div style="white-space: pre;"><h2>🔴 Критические проблемы</h2><h3>1. PERMISSION_KEYS не включает git</h3><p>В <code>common.py</code>:</p><pre><code class="language-python">PERMISSION_KEYS = frozenset(
    {"vault_read"}
)</code></pre><table><thead><tr><th>#</th><th>Проблема</th></tr></thead><tbody><tr><td>1</td><td><strong>git permission</strong></td></tr></tbody></table><ol start="1"><li>Первый</li><li>Второй</li></ol></div>"#;
    assert!(h.app.paste_formatted_html(&mut h.root, html), "browser report HTML is converted and inserted");
    h.deliver();
    let text = h.body_text();
    assert!(text.contains("## 🔴 Критические проблемы"), "heading lost: {text}");
    assert!(text.contains("### 1. PERMISSION_KEYS не включает git"), "subheading lost: {text}");
    assert!(text.contains("```python\nPERMISSION_KEYS = frozenset("), "code block lost: {text}");
    assert!(text.contains("| \\# | Проблема |\n| --- | --- |\n| 1 | **git permission** |"), "table lost: {text}");
    assert!(text.contains("1. Первый\n2. Второй"), "list lost: {text}");
}

#[test]
fn pasted_image_is_saved_and_embedded() {
    let mut h = Harness::new();
    let note = h.write_note("Картинки.md", "до");
    h.open(note);
    let _ = h.root.redraw();
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(2000, 10, image::Rgba([255, 0, 0, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
    let ids = h.app.note_ids.as_ref().unwrap();
    let (title, body) = (ids.title.id(), ids.body.id());
    h.root.focus_on(Some(title));
    assert!(!h.app.paste_image(&mut h.root, png.get_ref()), "картинка вставилась из заголовка");
    h.root.focus_on(Some(body));
    assert!(h.app.paste_image(&mut h.root, png.get_ref()));
    h.deliver();
    let text = h.body_text();
    let (path, width) = embedded_image(&text).unwrap_or_else(|| panic!("нет встраивания: {text:?}"));
    assert!(h.vault.path().join(path).is_file(), "файл не сохранён: {path}");
    let width = width.unwrap_or_else(|| panic!("wide image needs a width cap: {text}"));
    assert!(width < 2000.0, "ширина не ограничена колонкой: {text}");
    assert!(text.starts_with("![[Files/image.png|"), "insertion uses the Obsidian wiki embed: {text}");
}

#[test]
fn an_image_picked_from_the_device_is_embedded() {
    let mut h = Harness::new();
    let note = h.write_note("Картинки.md", "до");
    h.open(note.clone());
    let _ = h.root.redraw();
    let file = h.vault.path().join("shot.png");
    image::RgbaImage::from_pixel(80, 40, image::Rgba([0, 180, 80, 255])).save(&file).unwrap();
    h.app.on_picked(&mut h.root, crate::app::book::Picked::NoteImage(note.clone(), file));
    h.deliver();
    let text = h.body_text();
    let (path, width) = embedded_image(&text).unwrap_or_else(|| panic!("нет встраивания: {text:?}"));
    assert!(h.vault.path().join(path).is_file(), "файл не сохранён: {path}");
    assert_eq!(width, None, "an image narrower than the column keeps the plain ![[path]] form: {text}");
    assert_eq!(text.trim(), "![[Files/shot.png]]\n\nдо");
    h.app.on_picked(&mut h.root, crate::app::book::Picked::NoteImage(h.vault.path().join("другая.md"), h.vault.path().join("shot.png")));
    assert_eq!(h.body_text(), text, "картинка вставилась в другую заметку");
}

fn embedded_image(text: &str) -> Option<(&str, Option<f64>)> {
    let start = text.find("![")?;
    let image = &text[start..];
    if let Some(wiki) = image.strip_prefix("![[") {
        let inner = wiki.split("]]").next()?;
        let (path, width) = match inner.split_once('|') {
            Some((path, width)) => (path, width.parse::<f64>().ok()),
            None => (inner, None),
        };
        return Some((path, width));
    }
    let rest = &image[2..];
    let params = rest.split(['|', ']']).next()?;
    let width = params.parse().ok()?;
    let path = rest.split("](<").nth(1).and_then(|p| p.split('>').next()).or_else(|| rest.split("](").nth(1).and_then(|p| p.split(')').next()))?;
    Some((path, Some(width)))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn pages_with_text(pdf: &[u8]) -> usize {
    let mut rest = pdf;
    let mut pages = 0;
    while let Some(at) = find(rest, b"stream\n") {
        let data = &rest[at + 7..];
        let end = find(data, b"endstream").unwrap_or(data.len());
        let mut content = Vec::new();
        if std::io::Read::read_to_end(&mut flate2::read::ZlibDecoder::new(&data[..end]), &mut content).is_ok() && find(&content, b" Tf").is_some() {
            pages += 1;
        }
        rest = &data[(end + b"endstream".len()).min(data.len())..];
    }
    pages
}

#[test]
fn pdf_export_keeps_what_the_editor_shows() {
    let h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    image::RgbaImage::from_pixel(120, 80, image::Rgba([200, 60, 60, 255])).save(vault.join("pic.png")).unwrap();
    image::RgbaImage::from_fn(2400, 1800, |x, y| image::Rgba([(x / 10) as u8, (y / 8) as u8, 120, 255])).save(vault.join("photo.png")).unwrap();
    let mut body = "# Заголовок\n\nТекст с **жирным** и *курсивом*, Latin **bold** and *italic*, эмодзи 😀🔥.\n\n- пункт один\n- пункт два\n\n| Колонка | Число |\n|---|---|\n| яблоко | 2 |\n\n![](pic.png)\n\n```rust\nfn main() {\n    println!(\"код\");\n}\n```\n\n> цитата\n".to_owned();
    for i in 0..80 {
        body.push_str(&format!("\nParagraph {i}: the quick brown fox jumps over the lazy dog, съешь же ещё этих мягких французских булок.\n"));
        if i == 60 {
            body.push_str("\n![](photo.png)\n");
        }
    }
    let note = h.write_note("Экспорт.md", &body);
    let embeds = crate::app::note_page::export::loading(&h.app.workspace.core, &vault, note, h._data.path(), milly_kernel::RendererRegistry::default());
    let pdf = crate::app::note_page::export::render("Экспорт", crop::Rope::from(body.as_str()), crate::ui::editor::Smart::default(), Some(embeds)).unwrap();
    if let Ok(out) = std::env::var("AQ_OUT") {
        std::fs::write(std::path::Path::new(&out).join("export.pdf"), &pdf).unwrap();
    }
    assert!(pdf.starts_with(b"%PDF"), "не PDF");
    let pages = pdf.windows(11).filter(|w| w.starts_with(b"/Type/Page") && w[10] != b's').count();
    assert!(pages >= 5, "заметка на {pages} страницах — потерялась часть текста");
    assert!(pages_with_text(&pdf) >= pages, "есть страницы без текста");
    assert!(find(&pdf, b"/DCTDecode").is_some(), "фото в конце заметки не попало в PDF или не сжато в JPEG");
    assert!(find(&pdf, b"/Width 2400").is_none(), "фото не уменьшено до размера на странице");
    assert!(pdf.len() < 400_000, "PDF раздут: {} байт", pdf.len());
}

#[test]
fn a_pdf_export_runs_under_a_splash_and_a_failed_write_is_shown() {
    let mut h = Harness::new();
    h.open(h.vault.path().join("a.md"));
    let out = crate::test_dir::tempdir();
    let file = out.path().join("a.pdf");
    h.app.write_pdf(&mut h.root, crate::native_dialog::Destination::file(file.clone()));
    assert!(h.app.update.exporting.is_some(), "пока PDF готовится, нет заставки ожидания");
    assert!(h.wait_for(|h| h.app.update.exporting.is_none()), "заставка экспорта не закрылась");
    assert!(std::fs::read(&file).unwrap_or_default().starts_with(b"%PDF"), "PDF не записан");
    assert!(h.app.popup.is_none(), "удачный экспорт показал окно");
    h.app.write_pdf(&mut h.root, crate::native_dialog::Destination::file(out.path().join("нет папки").join("a.pdf")));
    assert!(h.wait_for(|h| h.app.update.exporting.is_none()), "заставка не закрылась после ошибки");
    assert!(matches!(h.app.popup, Some(Popup::Info(..))), "ошибка записи PDF не показана");
    let Some(Popup::Info(dialog, crate::app::confirm::Confirmed::ExportPdf)) = &h.app.popup else { unreachable!() };
    let shown = super::texts(h.root.get_widget(dialog.layer).unwrap());
    assert!(shown.contains(&crate::i18n::t("pdfExport.failed")));
}

#[test]
fn the_space_below_a_short_note_puts_the_caret_at_the_end_and_selects_upward() {
    let mut h = Harness::new();
    let text = "первая строка\n```\nкод\n```";
    let note = h.write_note("Короткая.md", text);
    h.open(note);
    let body = h.app.note_ids.as_ref().unwrap().body;
    let rect = h.root.get_widget(body.id()).unwrap().ctx().bounding_box();
    let page = h.root.get_widget(h.app.chrome.as_ref().unwrap().note_page.id()).unwrap().ctx().bounding_box();
    assert!((rect.y1 - page.y1).abs() < 0.5, "редактор не занимает место под текстом: {rect:?}");
    let below = (rect.center().x, rect.y1 - 10.0);
    h.click(below.0, below.1);
    assert_eq!(caret(&h), text.len(), "щелчок под текстом не поставил каретку в конец");
    h.drag(below, (rect.center().x, rect.y0 - 10.0));
    assert_eq!(body.get(&h.root).unwrap().inner().selection(), 0..text.len(), "выделение снизу вверх не захватило конец заметки");
}

#[test]
fn a_long_note_title_wraps_on_a_narrow_screen() {
    let mut h = crate::app::tests::adaptive::at_width(360.0);
    let title_height = |h: &mut Harness, name: &str| {
        let note = h.write_note(name, "");
        h.open(note);
        h.settle();
        let id = h.app.note_ids.as_ref().unwrap().title.id();
        h.root.get_widget(id).unwrap().ctx().bounding_box()
    };
    let short = title_height(&mut h, "Коротко.md");
    let long = title_height(&mut h, "Очень длинное название заметки, которое не помещается в строку.md");
    assert!(long.height() > short.height() * 2.5, "название не переносится: {} при одной строке {}", long.height(), short.height());
    assert!(long.x1 <= 360.0, "название выходит за край окна: {}", long.x1);
}

#[test]
fn a_share_from_another_app_becomes_a_new_note_with_its_text_and_files() {
    let mut h = Harness::new();
    let cache = crate::test_dir::tempdir();
    let (photo, pdf) = (cache.path().join("IMG_2041.png"), cache.path().join("Договор.pdf"));
    image::RgbaImage::from_pixel(40, 30, image::Rgba([200, 60, 60, 255])).save(&photo).unwrap();
    std::fs::write(&pdf, b"%PDF-1.4").unwrap();
    h.open(h.vault.path().join("a.md"));
    let opened = |h: &Harness| h.app.note.as_ref().and_then(|n| n.path.file_name().map(|n| n.to_string_lossy().into_owned()));
    let share = |h: &mut Harness, title: Option<&str>, text: &str, files: Vec<std::path::PathBuf>, note: &str| {
        h.app.receive_shared(&mut h.root, title.map(str::to_owned), text.to_owned(), files);
        assert!(h.app.update.sharing.is_some(), "пока присланное сохраняется, нет заставки ожидания");
        assert!(h.wait_for(|h| h.app.update.sharing.is_none()), "заставка ожидания не закрылась");
        h.parked();
        assert_eq!(opened(h).as_deref(), Some(note));
    };
    share(&mut h, Some("Из галереи"), "  подпись к фото  ", vec![photo.clone(), pdf.clone()], "Из галереи.md");
    let text = h.body_text();
    assert!(text.starts_with("подпись к фото"), "текст не вставлен в начало: {text:?}");
    assert!(text.contains("![") && text.contains("IMG_2041.png"), "фото не встроено: {text:?}");
    assert!(text.contains("[[Files/Договор.pdf]]"), "документ не связан ссылкой: {text:?}");
    assert!(h.vault.path().join("Files/IMG_2041.png").exists() && h.vault.path().join("Files/Договор.pdf").exists(), "файлы не скопированы в базу");
    assert!(!photo.exists() && !pdf.exists(), "временные копии из кэша остались");
    share(&mut h, None, "  ", vec![cache.path().join("нет такого.png")], "Из галереи.md");
    let scan = cache.path().join("Скан паспорта.pdf");
    std::fs::write(&scan, b"%PDF-1.4").unwrap();
    share(&mut h, None, "", vec![scan], "Без названия.md");
    share(&mut h, None, " http://127.0.0.1:9/page ", Vec::new(), "127.0.0.1 9.md");
    assert_eq!(h.body_text().trim(), "[127.0.0.1:9](http://127.0.0.1:9/page)", "у ссылки без заголовка нет подписи, как при вставке ссылки");
}

#[test]
fn a_quick_capture_lands_in_inbox_and_opens_the_new_note() {
    let mut h = Harness::new();
    h.open(h.vault.path().join("a.md"));
    let capture = aquilum_core::capture::Capture {
        url: Some("https://example.test/post".into()),
        title: Some("Quick Clip".into()),
        text: Some("Clipped body".into()),
    };
    h.app.receive_capture(&mut h.root, &capture);
    h.settle();
    let first = h.vault.path().join("Inbox/Quick Clip.md");
    assert!(first.is_file(), "capture saved into Inbox/");
    let text = std::fs::read_to_string(&first).unwrap();
    assert!(text.contains("title: \"Quick Clip\""), "{text}");
    assert!(text.contains("source: \"https://example.test/post\""), "{text}");
    assert!(text.contains("\nClipped body\n"), "{text}");
    assert_eq!(h.app.tabs.active().path(), Some(first.as_path()), "captured note opens");

    h.app.receive_capture(&mut h.root, &capture);
    h.settle();
    let second = h.vault.path().join("Inbox/Quick Clip 2.md");
    assert!(second.is_file(), "duplicate captures get numbered without overwriting");
    assert_eq!(h.app.tabs.active().path(), Some(second.as_path()));
}

#[test]
fn inbox_triage_actions_tag_move_capture_and_undo() {
    use crate::ui::editor::resolve::Request;
    let mut h = Harness::new();
    let vault = h.vault_root();
    std::fs::create_dir_all(vault.join("Inbox")).unwrap();
    let note = h.write_note("Inbox/Clip.md", "Body\n");
    h.app.on_editor_request(
        &mut h.root,
        Request::InboxTag {
            target: "Inbox/Clip.md".into(),
            tag: "#reading".into(),
        },
    );
    h.settle();
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "Body\n\n#reading\n");
    h.app.on_editor_request(
        &mut h.root,
        Request::InboxTag {
            target: "Inbox/Clip.md".into(),
            tag: "reading".into(),
        },
    );
    h.settle();
    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "Body\n\n#reading\n",
        "tagging twice keeps one tag"
    );
    h.app.on_editor_request(&mut h.root, Request::InboxUndo);
    let _ = h.wait_for(|_| std::fs::read_to_string(&note).unwrap_or_default() == "Body\n");
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "Body\n", "file undo restores the note");

    h.app.on_editor_request(
        &mut h.root,
        Request::InboxMove {
            target: "Inbox/Clip.md".into(),
            folder: "Archive".into(),
        },
    );
    h.settle();
    let archived = vault.join("Archive/Clip.md");
    assert!(archived.is_file(), "archive moves the note into Archive/");
    assert!(!note.exists());
    h.app.on_editor_request(&mut h.root, Request::InboxUndo);
    let restored = h.wait_for(|_| note.is_file());
    assert!(restored, "undo moves the archived note back");
    assert!(!archived.exists());

    let before = std::fs::read_dir(vault.join("Inbox")).unwrap().count();
    h.app.on_editor_request(
        &mut h.root,
        Request::InboxNew {
            folder: "Inbox".into(),
        },
    );
    h.settle();
    let after = std::fs::read_dir(vault.join("Inbox")).unwrap().count();
    assert_eq!(after, before + 1, "capture creates a new note in Inbox/");
    assert!(
        h.app.tabs.active().path().is_some_and(|path| path.parent() == Some(vault.join("Inbox").as_path())),
        "the new capture note opens in Inbox/"
    );
}

#[test]
fn fsrs_card_review_updates_frontmatter_and_undoes() {
    use crate::ui::editor::resolve::Request;
    let mut h = Harness::new();
    let vault = h.vault_root();
    std::fs::create_dir_all(vault.join("Cards")).unwrap();
    let note = h.write_note(
        "Cards/Go.md",
        "---\nfsrs: true\ndeck: Spanish\nfront: go\nback: went\n---\n\nBody stays.\n",
    );
    h.app.on_editor_request(
        &mut h.root,
        Request::CardReview {
            target: "Cards/Go.md".into(),
            rating: "good".into(),
        },
    );
    h.settle();
    let reviewed = std::fs::read_to_string(&note).unwrap();
    assert!(reviewed.contains("fsrs: true\ndeck: Spanish\nfront: go\nback: went\n"), "{reviewed}");
    assert!(reviewed.contains("state: review"), "{reviewed}");
    assert!(reviewed.contains("reps: 1"), "{reviewed}");
    assert!(reviewed.contains("lapses: 0"), "{reviewed}");
    assert!(reviewed.contains("last_review: 20"), "{reviewed}");
    assert!(reviewed.contains("due: 20"), "{reviewed}");
    assert!(reviewed.ends_with("\n\nBody stays.\n"), "body stays untouched: {reviewed}");

    h.app.on_editor_request(
        &mut h.root,
        Request::CardReview {
            target: "Cards/Go.md".into(),
            rating: "again".into(),
        },
    );
    h.settle();
    let again = std::fs::read_to_string(&note).unwrap();
    assert!(again.contains("state: relearning"), "{again}");
    assert!(again.contains("reps: 2"), "{again}");
    assert!(again.contains("lapses: 1"), "{again}");

    h.app.on_editor_request(&mut h.root, Request::InboxUndo);
    let restored = h.wait_for(|_| std::fs::read_to_string(&note).map(|text| text == reviewed).unwrap_or(false));
    assert!(restored, "undo restores the previous FSRS schedule");

    let error_note = h.write_note("Cards/Plain.md", "---\ntitle: Plain\n---\n\nno card\n");
    h.app.on_editor_request(
        &mut h.root,
        Request::CardReview {
            target: "Cards/Plain.md".into(),
            rating: "good".into(),
        },
    );
    h.settle();
    assert_eq!(
        std::fs::read_to_string(&error_note).unwrap(),
        "---\ntitle: Plain\n---\n\nno card\n",
        "non-card notes are not modified"
    );
}

#[test]
fn a_quick_note_opens_for_typing_and_is_never_removed_by_the_app() {
    let mut h = Harness::new();
    let a = h.vault.path().join("a.md");
    h.open(a.clone());
    let empty = h.quick_note(false).unwrap();
    assert_ne!(empty, a, "быстрая заметка не открылась");
    assert_eq!(h.root.focused_widget(), h.app.editor_id(), "курсор не в тексте новой заметки");
    assert!(h.app.take_keyboard(), "клавиатура не вызвана");
    let written = h.quick_note(false).unwrap();
    for _ in 0..10 {
        h.step();
    }
    assert!(empty.exists(), "приложение удалило пустую быструю заметку");
    h.focus_editor();
    h.type_text("мысль");
    h.open(a);
    for _ in 0..10 {
        h.step();
    }
    crate::disk::wait();
    assert_eq!(std::fs::read_to_string(&written).unwrap(), "мысль", "написанное в быструю заметку потерялось");
}
