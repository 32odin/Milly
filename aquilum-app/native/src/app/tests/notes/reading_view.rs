use super::*;
use crate::ui::editor::Mode;
use crate::ui::keymap::Command;
use crate::ui::widgets::Pressed;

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
fn reading_view_collapses_blank_lines_even_when_double_line_break_is_on() {
    let mut h = Harness::new();
    let note = h.write_note("lines.md", "one\n\n\ntwo");
    h.open(note);
    let config = h.app.workspace.core.settings.get_config();
    assert!(config.editor.double_line_break, "editor keeps blank lines by default");
    let body = h.app.note_ids.as_ref().unwrap().body;
    assert!(body.get(&h.root).unwrap().inner().double_line_break());

    toggle(&mut h, Command::ToggleReading);
    let body = h.app.note_ids.as_ref().unwrap().body;
    assert!(
        !body.get(&h.root).unwrap().inner().double_line_break(),
        "reading view always follows Markdown and collapses blank lines"
    );
}

#[test]
fn ctrl_e_leaves_reading_and_the_capsule_switches_to_editing_and_source() {
    let mut h = Harness::new();
    h.open(h.write_note("Заметка.md", "# Заголовок\n"));
    toggle(&mut h, Command::ToggleReading);
    assert_eq!(h.app.editor_mode(), Mode::Reading);

    toggle(&mut h, Command::ToggleSource);

    assert_eq!(h.app.editor_mode(), Mode::Live);

    toggle(&mut h, Command::ToggleReading);
    let (live, source) = {
        let capsule = &h.app.note_ids.as_ref().unwrap().capsule;
        (capsule.desktop_live, capsule.desktop_source)
    };
    h.act(live, Pressed);
    h.deliver();
    assert_eq!(h.app.editor_mode(), Mode::Live);

    h.act(source, Pressed);
    h.deliver();
    assert_eq!(
        h.app.editor_mode(),
        Mode::Source,
        "the capsule opens the source view from live"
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
