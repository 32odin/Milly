use super::*;
use crate::ui::settings::schema::{PluginScope, Setter, Value};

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
fn speech_is_disabled_by_default_and_can_be_opted_in() {
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "text"));
    assert!(!h.app.plugin_enabled("milly.speech"), "Speech is off by default");
    assert!(
        !h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == "speech.toggle"),
        "disabled Speech registers no commands"
    );

    h.app.toggle_dictation(&mut h.root, "test");
    assert!(h.app.popup.is_none(), "a disabled Speech plugin must not open its model settings");
    assert!(!h.app.spoken.active(), "dictation cannot start while Speech is disabled");

    h.app.interface.set_settings_section("dictation");
    h.app.open_settings(&mut h.root);
    assert_eq!(h.section(), Some(Section::Plugins), "a disabled plugin page falls back to the unified Plugins section");
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin, "the fallback opens the built-in plugins list");
    assert_eq!(h.app.plugin_page, None, "a disabled plugin has no open settings page");

    let query = Section::Dictation.label();
    let hits = h.app.settings_search_hits(&query);
    assert!(
        !hits.iter().any(|hit| hit.section == Section::Dictation),
        "application settings search must not surface a plugin-owned settings page"
    );

    set_plugin(&mut h, "milly.speech", true);
    assert!(h.app.plugin_enabled("milly.speech"));
    assert!(
        h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == "speech.toggle"),
        "enabling Speech registers its commands"
    );
    for id in ["milly.math", "milly.books", "milly.daily-notes"] {
        assert!(h.app.plugin_enabled(id), "enabling opt-in Speech must keep {id} enabled");
    }
    let (profile, error) = crate::vault_profile::VaultProfile::load(Some(h.vault.path()));
    assert_eq!(error, None);
    assert!(profile.plugins.enabled.iter().any(|id| id == "milly.speech"), "the opt-in is persisted");
    h.app.interface.set_settings_section("dictation");
    h.app.open_settings(&mut h.root);
    assert_eq!(h.section(), Some(Section::Plugins), "the saved Speech page reopens inside Plugins");
    assert_eq!(h.app.plugin_page.as_deref(), Some("milly.speech"), "enabled Speech opens its own plugin settings page");

    set_plugin(&mut h, "milly.speech", false);
    assert!(!h.app.plugin_enabled("milly.speech"));
    assert!(!h.app.spoken.active());
}

#[test]
fn vim_mode_is_opt_in_and_edits_through_the_shared_editor() {
    let mut h = Harness::new();
    assert!(!h.app.plugin_enabled("milly.vim"), "Vim mode is off by default");
    assert!(
        !h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == "vim.help"),
        "disabled Vim mode registers no commands"
    );
    std::fs::create_dir_all(h.vault.path().join(".milly")).unwrap();
    std::fs::write(h.vault.path().join(".milly/vimrc"), "set expandtab tabstop=2\n").unwrap();
    set_plugin(&mut h, "milly.vim", true);
    assert!(h.app.plugin_enabled("milly.vim"));
    assert!(
        h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == "vim.help"),
        "enabling Vim mode registers its help command"
    );
    let note = h.write_note("mode.md", "hello world\n");
    h.open(note.clone());
    h.focus_editor();
    h.key(Key::Character("w".into()), Modifiers::empty());
    h.key(Key::Character("d".into()), Modifiers::empty());
    h.key(Key::Character("a".into()), Modifiers::empty());
    h.key(Key::Character("w".into()), Modifiers::empty());
    h.key(Key::Character("i".into()), Modifiers::empty());
    h.key(Key::Character("X".into()), Modifiers::empty());
    h.key(Key::Named(NamedKey::Tab), Modifiers::empty());
    h.escape();
    h.settle();
    assert_eq!(h.body_text(), "hello X  \n");
    h.key(Key::Character(":".into()), Modifiers::empty());
    h.key(Key::Character("w".into()), Modifiers::empty());
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    h.save_now();
    std::thread::sleep(std::time::Duration::from_millis(20));
    crate::disk::wait();
    assert_eq!(std::fs::read_to_string(&note).unwrap(), "hello X  \n");
}

#[test]
fn git_panel_is_opt_in_and_opens_a_status_scene() {
    let mut h = Harness::new();
    assert!(!h.app.plugin_enabled("milly.git"), "Git is off by default");
    assert!(
        !h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == "git.status"),
        "disabled Git registers no commands"
    );
    if let Err(error) = std::process::Command::new("git")
        .arg("-C")
        .arg(h.vault_root())
        .arg("init")
        .arg("-q")
        .status()
    {
        eprintln!("skipping Git panel UI test: git is not available: {error}");
        return;
    }
    set_plugin(&mut h, "milly.git", true);
    assert!(h.app.plugin_enabled("milly.git"));
    assert!(
        h.app.plugin_host.commands().list().iter().any(|spec| spec.id.as_str() == "git.status"),
        "enabling Git registers its panel commands"
    );
    let note = h.write_note("tracked.md", "hello\n");
    h.open(note);
    let _ = h.app.run_plugin_command_id(&mut h.root, "git.status");
    h.settle();
    assert!(
        matches!(h.app.popup, Some(Popup::PluginView { .. })),
        "Git: status panel opens a scene"
    );
}

#[test]
fn disabling_the_canvas_plugin_closes_its_open_preview_tab() {
    let mut h = Harness::new();
    let canvas = h.vault_root().join("Board.canvas");
    std::fs::write(
        &canvas,
        r#"{"nodes":[],"edges":[]}"#,
    )
    .unwrap();
    assert!(h.open(canvas.clone()));
    assert_eq!(h.app.tabs.active().preview_path(), Some(canvas.as_path()));
    set_plugin(&mut h, "milly.canvas", false);
    h.settle();
    assert!(
        h.app.tabs.active().preview_path().is_none(),
        "disabling Canvas closes its preview tab instead of leaving a stale embedded scene"
    );
}

#[test]
fn disabling_builtin_renderers_stops_rendering_their_blocks() {
    for (id, body) in [
        ("milly.math", "# Formula\n\n$$\nx^2 + y^2 = z^2\n$$\n"),
        ("milly.dataview", "# Query\n\n```dataview\nTABLE file.name\n```\n"),
        ("milly.bases", "# Board\n\n```base\nfilters: 'type == \"note\"'\nviews:\n  - type: table\n```\n"),
        ("milly.canvas", "# Board\n\n```canvas\n{\"nodes\":[{\"id\":\"a\",\"type\":\"text\",\"x\":0,\"y\":0,\"width\":100,\"height\":50,\"text\":\"hi\"}],\"edges\":[]}\n```\n"),
    ] {
        let mut h = Harness::new();
        set_plugin(&mut h, id, false);
        h.open(h.write_note("block.md", body));
        h.settle();
        let body = h.app.note_ids.as_ref().expect("note opened").body;
        let drawings = h
            .root
            .get_widget(body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| editor.inner().scene_drawings())
            .unwrap_or_default();
        assert_eq!(drawings, 0, "{id} must not render its block while disabled");
    }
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
    assert_eq!(h.section(), Some(Section::Plugins));
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin);
    assert_eq!(h.app.plugin_page, None, "a disabled Book plugin has no open settings page");
    let query = Section::Reader.label();
    let hits = h.app.settings_search_hits(&query);
    assert!(
        !hits.iter().any(|hit| hit.section == Section::Reader),
        "application settings search must not surface a plugin-owned settings page"
    );

    let page = h.write_note(
        "Book.md",
        "---\ntype: book\nbook_file: book.fb2\n---\n[p. 1](aquilum-reader:book=book.fb2&cfi=epubcfi%28%2F6%2F2%29)\n",
    );
    h.open(page);
    let ids = &h.app.note_ids.as_ref().unwrap().hero.1;
    assert!(ids.book_button.is_none(), "the hero loses its Read button while Books is disabled");
    assert!(h.app.open_reader_link(
        &mut h.root,
        "aquilum-reader:book=book.fb2&cfi=epubcfi%28%2F6%2F2%29"
    ));
    assert!(
        h.app.reader.is_none(),
        "source links cannot open the reader while Books is disabled"
    );
}

#[test]
fn disabling_math_plugin_turns_off_both_inline_and_block_formulas() {
    let mut h = Harness::new();
    h.open(h.write_note("math.md", "Intro $x^2 + 1$ here.\n\n$$\ny^2 = z\n$$\n"));
    h.settle();
    let counts = |h: &Harness| {
        let body = h.app.note_ids.as_ref().expect("note open").body;
        h.root
            .get_widget(body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| (editor.inner().inline_boxes(0), editor.inner().scene_drawings()))
            .unwrap_or_default()
    };
    assert_eq!(counts(&h), (1, 1), "math renders inline and block formulas while enabled");
    set_plugin(&mut h, "milly.math", false);
    assert_eq!(counts(&h), (0, 0), "disabling Math must remove inline and block formulas together");
    set_plugin(&mut h, "milly.math", true);
    assert_eq!(counts(&h), (1, 1), "enabling Math restores both formula kinds");
}
