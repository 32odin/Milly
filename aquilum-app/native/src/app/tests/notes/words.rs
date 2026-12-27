use super::*;
use crate::i18n::t_with;

fn counter(h: &Harness) -> String {
    let caption = h.app.note_ids.as_ref().unwrap().counter.expect("counter caption");
    caption.get(&h.root).unwrap().inner().text().to_owned()
}

#[test]
fn the_word_and_character_counter_counts_the_whole_note() {
    let mut h = Harness::new();
    let note = h.write_note("words.md", "---\ntags: [a]\n---\n# Title\n\nTwo words.\n");
    h.open(note);

    assert_eq!(
        counter(&h),
        t_with("editor.wordCharCount", &[("words", "5"), ("chars", "38")]),
        "every word and character in the note is counted, including frontmatter and line breaks"
    );

    h.replace_body("# Title\n\nOne\n");
    assert!(h.app.deadline().is_some());
    h.app.tick(&mut h.root, std::time::Instant::now() + std::time::Duration::from_millis(200));
    assert_eq!(
        counter(&h),
        t_with("editor.wordCharCount", &[("words", "4"), ("chars", "31")]),
        "the counter updates after the live refresh and keeps counting frontmatter"
    );
}

#[test]
fn the_counter_clears_the_vertical_scrollbar() {
    let mut h = Harness::new();
    let note = h.write_note("long.md", &(1..=120).map(|i| format!("Строка {i}\n")).collect::<String>());
    h.open(note);
    h.settle();
    let ids = h.app.note_ids.as_ref().unwrap();
    let counter = ids.counter.expect("counter").id();
    let scroll = ids.scroll.id();
    let bounds = |id| {
        let widget = h.root.get_widget(id).unwrap();
        widget.ctx().window_transform().transform_rect_bbox(widget.ctx().border_box())
    };
    let text = h
        .root
        .get_widget(counter)
        .unwrap()
        .downcast::<crate::ui::note::Counter>()
        .unwrap()
        .inner()
        .text_rect(bounds(counter));
    let scrollbar = bounds(scroll).x1 - crate::ui::tokens::size::SCROLLBAR_WIDTH;
    assert!(text.x1 <= scrollbar, "counter text overlaps the vertical scrollbar: {text:?} vs {scrollbar}");
}

#[test]
fn reading_time_is_shown_next_to_the_counter_only_when_enabled() {
    let mut h = Harness::new();
    let note = h.write_note("words.md", "one two three\n");
    h.open(note);
    assert_eq!(
        counter(&h),
        t_with("editor.wordCharCount", &[("words", "3"), ("chars", "14")]),
        "reading time is off by default"
    );

    let mut config = h.app.workspace.core.settings.get_config();
    config.editor.show_reading_time = true;
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.render_note(&mut h.root);
    assert_eq!(
        counter(&h),
        format!(
            "{} · {}",
            t_with("editor.wordCharCount", &[("words", "3"), ("chars", "14")]),
            t_with("editor.readingTime", &[("minutes", "1")])
        )
    );

    h.replace_body("one two three four\n");
    h.app.tick(&mut h.root, std::time::Instant::now() + std::time::Duration::from_millis(200));
    assert_eq!(
        counter(&h),
        format!(
            "{} · {}",
            t_with("editor.wordCharCount", &[("words", "4"), ("chars", "19")]),
            t_with("editor.readingTime", &[("minutes", "1")])
        ),
        "the live refresh keeps the reading time"
    );
}

#[test]
fn compact_notes_hide_the_counter_without_changing_the_setting() {
    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("words.md", "one two");
    let mut config = h.config();
    config.editor.show_reading_time = true;
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.open(note);
    assert!(h.config().editor.show_counter, "the saved desktop setting stays enabled");
    assert!(h.config().editor.show_reading_time, "the saved reading-time setting stays enabled");
    assert!(
        h.app.note_ids.as_ref().unwrap().counter.is_none(),
        "compact note pages have no word counter or duplicate reading time"
    );
}

#[test]
fn the_counter_can_be_hidden_from_settings() {
    let mut h = Harness::new();
    let note = h.write_note("words.md", "one two");
    h.open(note);
    assert!(h.app.note_ids.as_ref().unwrap().counter.is_some());

    let mut config = h.app.workspace.core.settings.get_config();
    config.editor.show_counter = false;
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.render_note(&mut h.root);

    assert!(h.app.note_ids.as_ref().unwrap().counter.is_none());
}
