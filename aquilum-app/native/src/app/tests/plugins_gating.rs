use super::*;
use crate::ui::settings::schema::{Setter, Value};

fn set_plugin(h: &mut Harness, id: &str, enabled: bool) {
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == id)
        .unwrap_or_else(|| panic!("missing plugin {id}"));
    let effect = h.app.apply(Setter::PluginEnabled(index), Value::Bool(enabled));
    h.app.finish(&mut h.root, effect);
    h.deliver();
}

#[test]
fn disabling_speech_hides_dictation_and_its_settings_page() {
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "text"));
    assert!(h.app.plugin_enabled("milly.speech"));

    set_plugin(&mut h, "milly.speech", false);
    assert!(!h.app.plugin_enabled("milly.speech"));
    h.app.toggle_dictation(&mut h.root, "test");
    assert!(h.app.popup.is_none(), "a disabled Speech plugin must not open its model settings");
    assert!(!h.app.spoken.active(), "dictation cannot start while Speech is disabled");

    h.app.interface.set_settings_section("dictation");
    h.app.open_settings(&mut h.root);
    assert_eq!(h.section(), Some(Section::BuiltinPlugins), "a hidden plugin page falls back to the plugin list");

    let query = Section::Dictation.label();
    let hits = h.app.settings_search_hits(&query);
    assert!(
        !hits.iter().any(|hit| hit.section == Section::Dictation),
        "settings search must not surface the disabled Dictation page"
    );

    set_plugin(&mut h, "milly.speech", true);
    assert!(h.app.plugin_enabled("milly.speech"));
}

#[test]
fn disabling_books_closes_the_reader_and_hides_book_actions() {
    let mut h = Harness::new();
    let file = h.vault.path().join("book.fb2");
    std::fs::write(&file, crate::reader::tests::sample_fb2()).unwrap();
    h.app
        .open_reader(&mut h.root, crate::app::reader::Opening { file: file.clone(), page: None, quote: None });
    h.deliver();
    assert!(h.app.reader.is_some(), "Books is enabled by default");

    set_plugin(&mut h, "milly.books", false);
    assert!(!h.app.plugin_enabled("milly.books"));
    assert!(h.app.reader.is_none(), "disabling Books closes the open reader");
    assert!(!h.app.open(&mut h.root, file), "book files cannot open while Books is disabled");

    h.app.interface.set_settings_section("reader");
    h.app.open_settings(&mut h.root);
    assert_eq!(h.section(), Some(Section::BuiltinPlugins));
    let query = Section::Reader.label();
    let hits = h.app.settings_search_hits(&query);
    assert!(
        !hits.iter().any(|hit| hit.section == Section::Reader),
        "settings search must not surface the disabled Reader page"
    );

    let page = h.write_note("Book.md", "---\ntype: book\nbook_file: book.fb2\n---\nBook notes");
    h.open(page);
    let ids = &h.app.note_ids.as_ref().unwrap().hero.1;
    assert!(ids.book_button.is_none(), "the hero loses its Read button while Books is disabled");
}
