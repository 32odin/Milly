use masonry::kurbo::Rect;

use super::*;
use crate::app::MenuCommand;
use crate::app::note_page::menu::NoteCommand;
use crate::ui::editor::Mode;
use crate::ui::keymap::Command;

fn toggle(h: &mut Harness, command: Command) {
    h.app.command(&mut h.root, command);
    h.deliver();
}

#[test]
fn reading_view_hides_frontmatter_and_ignores_typing_and_paste() {
    let mut h = Harness::new();
    let note = h.write_note(
        "Заметка.md",
        "---\ntags: [a]\n---\n# Заголовок\n\n**жирный**\n",
    );
    h.app.interface.set_metadata_expanded(&note, true);
    h.open(note);

    toggle(&mut h, Command::ToggleReading);

    assert_eq!(h.app.editor_mode(), Mode::Reading);
    assert_eq!(
        h.body_text(),
        "# Заголовок\n\n**жирный**\n",
        "frontmatter скрыт, текст остаётся исходником"
    );
    let editor = h.focus_editor();
    assert_eq!(
        h.root
            .get_widget(editor)
            .unwrap()
            .downcast::<crate::ui::editor::TextEditor>()
            .unwrap()
            .inner()
            .mode(),
        Mode::Reading
    );

    let before = h.body_text();
    h.type_text("x");
    h.root
        .handle_text_event(TextEvent::ClipboardPaste("вставка".into()));
    h.deliver();

    assert_eq!(h.body_text(), before, "в режиме чтения текст не меняется");
}

#[test]
fn ctrl_e_leaves_reading_and_the_menu_switches_back_to_editing() {
    let mut h = Harness::new();
    h.open(h.write_note("Заметка.md", "# Заголовок\n"));
    toggle(&mut h, Command::ToggleReading);
    assert_eq!(h.app.editor_mode(), Mode::Reading);

    toggle(&mut h, Command::ToggleSource);

    assert_eq!(h.app.editor_mode(), Mode::Live);

    toggle(&mut h, Command::ToggleReading);
    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("меню действий не открыто")
    };
    let (layer, index) = (
        *layer,
        commands
            .iter()
            .position(|&command| command == MenuCommand::Note(NoteCommand::ReadingMode))
            .expect("пункт режима чтения"),
    );
    h.act(layer, crate::ui::menu::MenuChoice::Item(index));

    assert_eq!(h.app.editor_mode(), Mode::Live);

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
    assert_eq!(
        h.app.editor_mode(),
        Mode::Source,
        "из чтения меню открывает исходник"
    );
}

#[test]
fn each_tab_remembers_reading_and_a_new_tab_takes_the_default() {
    let mut h = Harness::new();
    let first = h.write_note("Первая.md", "альфа");
    h.open(first.clone());
    toggle(&mut h, Command::ToggleReading);
    let first_tab = h.app.tabs.active_id();

    let _ = h.app.new_tab(&mut h.root);
    h.open(h.write_note("Вторая.md", "бета"));
    assert_eq!(h.app.editor_mode(), Mode::Live);

    h.open(first);
    assert_eq!(h.app.tabs.active_id(), first_tab);
    assert_eq!(h.app.editor_mode(), Mode::Reading);

    h.app.default_mode = Mode::Reading;
    let _ = h.app.new_tab(&mut h.root);
    h.open(h.write_note("Третья.md", "# Читать\n"));
    assert_eq!(h.app.editor_mode(), Mode::Reading);
    assert_eq!(h.body_text(), "# Читать\n");
}
