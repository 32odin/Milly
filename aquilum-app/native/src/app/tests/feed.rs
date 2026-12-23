use super::*;
use crate::ui::settings::schema::{Setter, Value};
use crate::ui::widgets::{ItemAction, Pressed};

#[test]
fn the_feed_tab_groups_daily_notes_and_opens_them() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Daily notes")).unwrap();
    h.write_note("Daily notes/2026-12-17.md", "# 2026-12-17\n\nВчера");
    h.write_note("Daily notes/2026-12-18.md", "# 2026-12-18\n\nСегодня");
    h.write_note("Daily notes/2026-12-18-work.md", "Рабочая");
    h.write_note("2026-12-16.md", "В корне");
    h.write_note("plain.md", "Просто заметка");
    let button = h.app.chrome.as_ref().unwrap().feed_button.expect("feed button");
    let rect = h.root.get_widget(button).unwrap().ctx().bounding_box();
    h.click(rect.center().x, rect.center().y);
    h.settle();
    h.snapshot("daily-feed.png");
    assert!(h.app.tabs.active().is_feed(), "the rail button opens the feed tab");
    assert_eq!(h.app.page(), crate::ui::Page::Feed);
    let names: Vec<String> = h
        .app
        .feed_rows
        .iter()
        .map(|(_, path)| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["2026-12-18-work.md", "2026-12-18.md", "2026-12-17.md"]);
    let row = h.app.feed_rows[0].0;
    h.send(row, ItemAction::Open { new_tab: false });
    assert_eq!(
        h.app.tabs.active().path().unwrap().file_name().unwrap().to_string_lossy(),
        "2026-12-18-work.md"
    );
    assert!(h.app.tabs.has_feed(), "the feed tab stays open while the note opens");
}

#[test]
fn daily_notes_open_in_regular_tabs_and_reuse_the_same_days_tab() {
    let mut h = Harness::new();
    let first = h.write_note("first.md", "one");
    h.open(first.clone());
    assert_eq!(h.app.tabs.tabs().len(), 1);

    h.app.run_plugin_command_id(&mut h.root, crate::plugins::DAILY_OPEN_COMMAND);
    h.parked();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let daily = h.vault.path().join("Daily notes").join(format!("{date}.md"));
    assert!(daily.is_file());
    assert_eq!(h.app.tabs.active().path(), Some(daily.as_path()));
    assert_eq!(h.app.tabs.tabs().len(), 2, "daily note opens beside the current note tab");
    assert!(h.app.tabs.tabs().iter().any(|tab| tab.path() == Some(first.as_path())), "the other note tab stays open");

    h.open(first.clone());
    h.app.run_plugin_command_id(&mut h.root, crate::plugins::DAILY_OPEN_COMMAND);
    h.parked();
    assert_eq!(h.app.tabs.active().path(), Some(daily.as_path()));
    assert_eq!(h.app.tabs.tabs().len(), 2, "today's tab is focused instead of duplicated");
}

#[test]
fn feed_toggle_switches_without_losing_tabs_and_rows_open_daily_note_tabs() {
    let mut h = Harness::new();
    let folder = h.vault.path().join("Daily notes");
    std::fs::create_dir_all(&folder).unwrap();
    h.write_note("Daily notes/2026-12-17.md", "# 2026-12-17\n\nВчера");
    h.write_note("Daily notes/2026-12-18.md", "# 2026-12-18\n\nСегодня");
    let note = h.write_note("first.md", "one");
    h.open(note.clone());
    let toggle = |h: &mut Harness| {
        let button = h.app.chrome.as_ref().unwrap().feed_button.expect("feed button");
        let rect = h.root.get_widget(button).unwrap().ctx().bounding_box();
        h.click(rect.center().x, rect.center().y);
        h.settle();
    };

    toggle(&mut h);
    assert!(h.app.tabs.active().is_feed());
    assert_eq!(h.app.tabs.tabs().len(), 2);
    toggle(&mut h);
    assert!(!h.app.tabs.active().is_feed(), "toggling again closes the feed");
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()), "the previous note tab is restored");
    assert_eq!(h.app.tabs.tabs().len(), 1);

    toggle(&mut h);
    assert!(h.app.tabs.active().is_feed());
    let row17 = h
        .app
        .feed_rows
        .iter()
        .find(|(_, path)| path.ends_with("2026-12-17.md"))
        .unwrap()
        .0;
    h.send(row17, ItemAction::Open { new_tab: false });
    assert_eq!(h.app.tabs.active().path().unwrap().file_name().unwrap().to_string_lossy(), "2026-12-17.md");
    assert!(h.app.tabs.has_feed(), "the feed tab stays open while a note opens");

    toggle(&mut h);
    assert!(h.app.tabs.active().is_feed(), "the existing feed tab is focused, not duplicated");
    assert_eq!(h.app.tabs.tabs().iter().filter(|tab| tab.is_feed()).count(), 1);
    let row18 = h
        .app
        .feed_rows
        .iter()
        .find(|(_, path)| path.ends_with("2026-12-18.md"))
        .unwrap()
        .0;
    h.send(row18, ItemAction::Open { new_tab: false });
    let note_tabs: Vec<_> = h
        .app
        .tabs
        .tabs()
        .iter()
        .filter_map(|tab| tab.path().and_then(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned()))
        .collect();
    assert_eq!(note_tabs, ["first.md", "2026-12-17.md", "2026-12-18.md"], "different daily dates open in their own tabs");
    assert!(h.app.tabs.has_feed(), "the feed stays open behind the daily note tabs");
}

#[test]
fn the_feed_empty_state_creates_today_note_and_disables_with_plugin() {
    let mut h = Harness::new();
    h.app.open_feed(&mut h.root);
    h.settle();
    h.snapshot("daily-feed-empty.png");
    assert!(h.app.tabs.active().is_feed());
    assert!(h.app.feed_rows.is_empty());
    let today = h.app.feed_today[0];
    h.send(today, Pressed);
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let note = h.vault.path().join("Daily notes").join(format!("{date}.md"));
    assert!(note.is_file(), "the Today button creates the daily note");
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()));
    assert!(h.app.tabs.has_feed(), "the Today button keeps the feed tab open");
    h.app.open_feed(&mut h.root);
    assert!(h.app.tabs.active().is_feed());
    assert_eq!(h.app.feed_rows.len(), 1);

    let index = h.app.installed_plugins.iter().position(|plugin| plugin.id == "milly.daily-notes").expect("daily notes plugin");
    let effect = h.app.apply(Setter::PluginEnabled(index), Value::Bool(false));
    h.app.finish(&mut h.root, effect);
    h.deliver();
    assert!(!h.app.tabs.has_feed(), "disabling Daily notes closes the feed tab");
    assert!(h.app.chrome.as_ref().unwrap().feed_button.is_none(), "the rail button hides with the plugin");
    h.app.open_feed(&mut h.root);
    assert!(!h.app.tabs.active().is_feed(), "open_feed is gated by the plugin");
}

#[test]
fn a_restored_feed_tab_keeps_note_tabs_and_disappears_when_the_plugin_is_disabled() {
    let mut h = Harness::new();
    let folder = h.vault.path().join("Daily notes");
    std::fs::create_dir_all(&folder).unwrap();
    h.write_note("Daily notes/2026-12-18.md", "# 2026-12-18\n\nСегодня");
    let note = h.write_note("first.md", "one");
    h.open(note.clone());
    h.app.open_feed(&mut h.root);
    h.settle();
    assert!(h.app.tabs.has_feed());

    let mut h = h.restarted(1.0);
    assert!(h.app.tabs.has_feed(), "the feed tab is restored from the session");
    assert!(h.app.tabs.active().is_feed());
    assert!(h.app.tabs.tabs().iter().any(|tab| tab.path() == Some(note.as_path())), "note tabs are restored too");
    h.settle();
    assert_eq!(h.app.feed_rows.len(), 1);

    let profile = h.vault.path().join(".milly");
    std::fs::create_dir_all(&profile).unwrap();
    std::fs::write(profile.join("vault.toml"), "[plugins]\ndisabled = [\"milly.daily-notes\"]\n").unwrap();
    let h = h.restarted(1.0);
    assert!(!h.app.tabs.has_feed(), "a restored feed closes when the plugin is disabled");
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()), "the note tab becomes active again");
    assert!(h.app.chrome.as_ref().unwrap().feed_button.is_none(), "the feed entry point is hidden");
}

#[test]
fn daily_note_actions_offer_day_photos_only_for_dated_daily_notes() {
    use crate::app::note_page::menu::NoteCommand;
    use crate::app::{MenuCommand, Popup};
    use masonry::kurbo::Rect;

    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Daily notes")).unwrap();
    let has = |h: &mut Harness| {
        h.app
            .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
        let commands = match &h.app.popup {
            Some(Popup::Menu { commands, .. }) => commands.clone(),
            _ => panic!("note menu did not open"),
        };
        h.escape();
        commands.contains(&MenuCommand::Note(NoteCommand::InsertDayPhotos))
    };
    h.open(h.write_note("plain.md", "Body"));
    assert!(!has(&mut h), "a regular note does not offer day photos");
    h.open(h.write_note("Daily notes/2026-12-18.md", "# Day"));
    assert!(has(&mut h), "a dated note in the daily folder offers day photos");
    h.open(h.write_note("Daily notes/ideas.md", "Ideas"));
    assert!(!has(&mut h), "an undated note in the daily folder does not offer day photos");

    use crate::ui::settings::schema::{Setter, Value};
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.plugin == "milly.daily-notes" && setting.key == "daily.folder")
        .expect("daily folder setting");
    h.app.apply(Setter::Plugin(index), Value::Text("Journal/2026".into()));
    std::fs::create_dir_all(h.vault.path().join("Journal").join("2026")).unwrap();
    h.open(h.write_note("Journal/2026/2026-12-18.md", "# Day"));
    assert!(has(&mut h), "the configured daily folder is honoured");
    h.open(h.write_note("2026-12-18.md", "# Day"));
    assert!(!has(&mut h), "a root dated note stops being daily with a custom folder");
}

#[test]
fn picked_day_photos_are_imported_into_the_daily_note() {
    use crate::app::book::Picked;
    use crate::ui::editor::TextEditor;

    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Daily notes")).unwrap();
    let note = h.write_note("Daily notes/2026-12-18.md", "# Day\n\nBody");
    h.open(note.clone());
    let body = h.app.note_ids.as_ref().unwrap().body;
    let len = h.app.text.to_string().len();
    body.edit(&mut h.root, |mut editor| TextEditor::select_byte_range(&mut editor, len, len));
    let source = crate::test_dir::tempdir();
    let first = source.path().join("first.png");
    let second = source.path().join("second.png");
    image::RgbaImage::from_pixel(80, 40, image::Rgba([200, 30, 30, 255])).save(&first).unwrap();
    image::RgbaImage::from_pixel(80, 40, image::Rgba([30, 30, 200, 255])).save(&second).unwrap();
    h.app
        .on_picked(&mut h.root, Picked::DayPhotos(note.clone(), vec![first.clone(), second.clone()]));
    h.deliver();
    let text = h.body_text();
    assert_eq!(text.matches("![").count(), 2, "both picked photos are embedded: {text:?}");
    assert!(text.starts_with("# Day\n\nBody\n"), "photos append below the note body: {text:?}");
    for name in ["first.png", "second.png"] {
        assert!(text.contains(&format!("Files/{name}")), "photo is linked in the note: {text:?}");
        assert!(h.vault.path().join("Files").join(name).is_file(), "photo is copied into attachments: {name}");
    }
    let before = text.clone();
    h.app.on_picked(&mut h.root, Picked::DayPhotos(h.vault.path().join("other.md"), vec![first, second]));
    assert_eq!(h.body_text(), before, "picked photos are ignored after switching notes");
}

#[test]
fn the_feed_reads_the_configured_daily_notes_folder() {
    let mut h = Harness::new();
    let folder = h.vault.path().join("Journal").join("2026");
    std::fs::create_dir_all(&folder).unwrap();
    h.write_note("Journal/2026/2026-12-18.md", "В журнале");
    h.write_note("2026-12-17.md", "В корне");
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.plugin == "milly.daily-notes" && setting.key == "daily.folder")
        .expect("daily folder setting");
    h.app.apply(Setter::Plugin(index), Value::Text("Journal/2026".into()));
    h.app.open_feed(&mut h.root);
    assert_eq!(h.app.feed_rows.len(), 1, "root daily notes are outside the configured folder");
    assert_eq!(h.app.feed_rows[0].1, folder.join("2026-12-18.md"));
}
