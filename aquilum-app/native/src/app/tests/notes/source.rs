use masonry::kurbo::Rect;

use super::*;
use crate::app::MenuCommand;
use crate::app::note_page::menu::NoteCommand;
use crate::ui::editor::Mode;

fn toggle(h: &mut Harness) {
    h.app.command(&mut h.root, crate::ui::keymap::Command::ToggleSource);
    h.deliver();
}

#[test]
fn ctrl_e_shows_the_raw_markdown_with_frontmatter_and_goes_back() {
    let mut h = Harness::new();
    let note = h.write_note(
        "Заметка.md",
        "---\ntags: [a]\n---\n# Заголовок\n\n**жирный**\n",
    );
    h.app.interface.set_metadata_expanded(&note, false);
    h.open(note);
    assert_eq!(
        h.body_text(),
        "# Заголовок\n\n**жирный**\n",
        "свёрнутый frontmatter не в теле"
    );

    toggle(&mut h);

    assert_eq!(h.app.editor_mode(), Mode::Source);
    assert_eq!(
        h.body_text(),
        "---\ntags: [a]\n---\n# Заголовок\n\n**жирный**\n",
        "исходник показывает frontmatter и разметку как текст"
    );

    toggle(&mut h);

    assert_eq!(h.app.editor_mode(), Mode::Live);
    assert_eq!(h.body_text(), "# Заголовок\n\n**жирный**\n");
}

#[test]
fn source_mode_is_still_editable_and_saves_the_raw_text() {
    let mut h = Harness::new();
    let note = h.write_note("Заметка.md", "# Заголовок\n");
    h.open(note.clone());
    toggle(&mut h);

    h.replace_body("# Заголовок\n\nдописано в исходнике\n");
    h.save_now();

    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "# Заголовок\n\nдописано в исходнике\n"
    );
}

#[test]
fn a_note_tab_remembers_source_when_another_tab_is_opened() {
    let mut h = Harness::new();
    let first = h.write_note("Первая.md", "альфа");
    h.open(first.clone());
    toggle(&mut h);
    assert_eq!(h.app.editor_mode(), Mode::Source);
    let first_tab = h.app.tabs.active_id();

    let _ = h.app.new_tab(&mut h.root);
    h.open(h.write_note("Вторая.md", "бета"));
    assert_eq!(
        h.app.editor_mode(),
        Mode::Live,
        "новая заметка открывается в live"
    );

    h.open(first);
    assert_eq!(h.app.tabs.active_id(), first_tab, "вернулись на первую вкладку");

    assert_eq!(h.app.editor_mode(), Mode::Source);
    assert_eq!(h.body_text(), "альфа");
}

#[test]
fn a_new_note_tab_takes_the_default_mode_from_settings() {
    let mut h = Harness::new();
    h.app.default_mode = Mode::Source;
    let _ = h.app.new_tab(&mut h.root);
    h.open(h.write_note("Исходник.md", "# Сырой\n"));

    assert_eq!(h.app.editor_mode(), Mode::Source);
    assert_eq!(h.body_text(), "# Сырой\n");
}

#[test]
fn the_note_actions_menu_switches_to_source_and_the_label_offers_live() {
    let mut h = Harness::new();
    h.open(h.write_note("Заметка.md", "# Заголовок\n"));

    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("меню действий не открыто")
    };
    let (layer, index) = (
        *layer,
        commands
            .iter()
            .position(|&command| command == MenuCommand::Note(NoteCommand::Source))
            .expect("пункт режима исходника"),
    );
    h.act(layer, crate::ui::menu::MenuChoice::Item(index));

    assert_eq!(h.app.editor_mode(), Mode::Source);
    assert_eq!(h.body_text(), "# Заголовок\n");

    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    let Some(Popup::Menu { commands, .. }) = &h.app.popup else {
        panic!("меню действий не открыто")
    };
    assert_eq!(
        commands
            .iter()
            .filter(|&&command| command == MenuCommand::Note(NoteCommand::Source))
            .count(),
        1
    );
    h.escape();
}
