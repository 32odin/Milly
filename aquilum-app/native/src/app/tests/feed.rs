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
