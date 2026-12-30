use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::support::{command_key, editor_id, focused, markdown_root, named, paste, press, root, selected, text, typing, TAG};
use crate::test_dir::command;
use crate::ui::editor::Smart;
use crate::ui::editor::TextEditor;

#[test]
fn typing_and_enter_build_paragraphs() {
    let mut root = root("");
    typing(&mut root, "привет");
    named(&mut root, NamedKey::Enter);
    typing(&mut root, "мир");
    assert_eq!(text(&root), "привет\nмир");
}

#[test]
fn android_ime_enter_commits_composition_and_continues_a_list() {
    use masonry::core::{Ime, TextEvent};

    let mut root = markdown_root("- ");
    press(&mut root, Key::Named(NamedKey::End), command());
    root.handle_text_event(TextEvent::Ime(Ime::Preedit("слово".into(), Some((10, 10)))));
    let _ = root.redraw();
    for event in [Ime::Preedit(String::new(), None), Ime::Commit("слово".into())] {
        root.handle_text_event(TextEvent::Ime(event));
    }
    named(&mut root, NamedKey::Enter);
    typing(&mut root, "дальше");
    assert_eq!(text(&root), "- слово\n- дальше");
}

#[test]
fn enter_adds_consecutive_lines_and_undoes_one_line_at_a_time() {
    let mut root = root("");
    typing(&mut root, "a");
    named(&mut root, NamedKey::Enter);
    named(&mut root, NamedKey::Enter);
    typing(&mut root, "b");
    assert_eq!(text(&root), "a\n\nb");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "a\n\n");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "a\n");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "a");
}

#[test]
fn enter_at_the_end_of_a_heading_opens_a_line_before_the_next_heading() {
    for (source, expected) in [
        ("## first\n\n### second", "## first\n\n\n### second"),
        ("## first\n### second", "## first\n\n### second"),
    ] {
        let mut root = markdown_root(source);
        press(&mut root, Key::Named(NamedKey::End), Modifiers::empty());
        let before = root.get_widget_with_tag(TAG).expect("editor").inner().top_of(expected.find("###").unwrap()).unwrap();
        named(&mut root, NamedKey::Enter);
        assert_eq!(text(&root), expected);
        let after = root.get_widget_with_tag(TAG).expect("editor").inner().top_of(expected.find("###").unwrap()).unwrap();
        assert!(after > before, "{source:?}: second heading did not move ({before} -> {after})");
    }
}

#[test]
fn backspace_at_paragraph_start_joins_paragraphs() {
    let mut root = root("один\nдва");
    press(&mut root, Key::Named(NamedKey::End), command());
    for _ in 0..3 {
        named(&mut root, NamedKey::ArrowLeft);
    }
    named(&mut root, NamedKey::Backspace);
    assert_eq!(text(&root), "одиндва");
    named(&mut root, NamedKey::Delete);
    assert_eq!(text(&root), "одинва");
}

fn at_second_line_start(body: &str) -> RenderRoot {
    let mut root = root(body);
    press(&mut root, Key::Named(NamedKey::Home), command());
    named(&mut root, NamedKey::ArrowDown);
    named(&mut root, NamedKey::Home);
    let caret = root.get_widget_with_tag(TAG).expect("редактор").inner().caret_offset();
    assert!(caret > 0 && caret < body.len(), "каретка не на второй строке: {caret}");
    root
}

#[test]
fn backspace_at_a_wrapped_line_start_deletes_the_character_before_it() {
    let body = "слово ".repeat(40);
    let mut root = at_second_line_start(&body);
    named(&mut root, NamedKey::Backspace);
    assert_eq!(text(&root).chars().count(), body.chars().count() - 1);
}

#[test]
fn delete_at_a_wrapped_line_end_deletes_the_character_after_it() {
    let body = "слово ".repeat(40);
    let mut root = at_second_line_start(&body);
    named(&mut root, NamedKey::ArrowLeft);
    named(&mut root, NamedKey::Delete);
    assert_eq!(text(&root).chars().count(), body.chars().count() - 1);
}

#[test]
fn edit_relayouts_only_its_paragraph() {
    let body: String = (0..2000).map(|i| format!("Абзац {i}: текст заметки, который переносится на несколько строк в колонке редактора.\n")).collect();
    let mut root = root(&body);
    press(&mut root, Key::Named(NamedKey::End), command());
    let mut samples: Vec<std::time::Duration> = (0..5)
        .map(|_| {
            let started = std::time::Instant::now();
            typing(&mut root, "abcdefghij");
            started.elapsed() / 10
        })
        .collect();
    samples.sort();
    let per_key = samples[samples.len() / 2];
    assert!(text(&root).ends_with("abcdefghij"));
    assert!(per_key < std::time::Duration::from_millis(25), "нажатие в большом документе: {per_key:?}, серия {samples:?}");
}

#[test]
fn insert_note_link_wraps_selection_and_puts_the_caret_inside_empty_brackets() {
    let mut root = markdown_root("слово");
    let editor = editor_id(&root);
    root.edit_widget(editor, |mut widget| {
        let mut editor = widget.downcast::<TextEditor>();
        TextEditor::select_byte_range(&mut editor, 0, "слово".len());
        TextEditor::insert_note_link(&mut editor);
    });
    let _ = root.redraw();
    assert_eq!(text(&root), "[[слово]]");
    assert_eq!(selected(&root), "слово");

    let mut root = markdown_root("текст");
    let editor = editor_id(&root);
    root.edit_widget(editor, |mut widget| {
        let mut editor = widget.downcast::<TextEditor>();
        TextEditor::select_byte_range(&mut editor, "текст".len(), "текст".len());
        TextEditor::insert_note_link(&mut editor);
    });
    let _ = root.redraw();
    assert_eq!(text(&root), "текст[[]]");
    assert_eq!(root.get_widget_with_tag(TAG).unwrap().inner().caret_offset(), "текст[[".len());
}

#[test]
fn undo_and_redo_group_typing_and_deleting() {
    let mut root = root("");
    typing(&mut root, "привет мир");
    named(&mut root, NamedKey::Backspace);
    named(&mut root, NamedKey::Backspace);
    assert_eq!(text(&root), "привет м");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "привет мир");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "");
    command_key(&mut root, "y");
    assert_eq!(text(&root), "привет мир");
    press(&mut root, Key::Character("z".into()), command() | Modifiers::SHIFT);
    assert_eq!(text(&root), "привет м");
    typing(&mut root, "!");
    command_key(&mut root, "y");
    assert_eq!(text(&root), "привет м!");
}

#[test]
fn words_and_backspaces_from_the_keyboard_undo_in_groups() {
    use masonry::core::{Ime, TextEvent};

    let mut root = root("");
    for word in ["при", "вет ", "мир"] {
        root.handle_text_event(TextEvent::Ime(Ime::Commit(word.into())));
    }
    for _ in 0..2 {
        root.handle_text_event(TextEvent::Ime(Ime::DeleteSurrounding { before_bytes: 2, after_bytes: 0 }));
    }
    assert_eq!(text(&root), "привет м");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "привет мир");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "");
}

#[test]
fn formatted_paste_goes_into_the_note_but_never_into_code_or_plain_fields() {
    let paste = |root: &mut RenderRoot, text: &str| {
        let id = super::support::editor_id(root);
        root.edit_widget(id, |mut widget| TextEditor::paste_markdown(&mut widget.downcast(), text))
    };
    let mut note = markdown_root("текст ");
    press(&mut note, Key::Named(NamedKey::End), command());
    assert!(paste(&mut note, "**жирный**"));
    assert_eq!(text(&note), "текст **жирный**");
    let mut code = markdown_root("```\nкод\n```");
    named(&mut code, NamedKey::ArrowDown);
    assert!(!paste(&mut code, "**жирный**"));
    assert_eq!(text(&code), "```\nкод\n```");
    assert!(!paste(&mut root("текст"), "**жирный**"));
}

#[test]
fn redo_restores_the_selection_inside_wrapped_brackets() {
    let mut root = root("abc");
    command_key(&mut root, "a");
    typing(&mut root, "(");
    assert_eq!((text(&root).as_str(), selected(&root).as_str()), ("(abc)", "abc"));
    command_key(&mut root, "z");
    assert_eq!(text(&root), "abc");
    command_key(&mut root, "y");
    assert_eq!((text(&root).as_str(), selected(&root).as_str()), ("(abc)", "abc"));
}

#[test]
fn single_line_fields_do_not_auto_pair_or_swallow_closers() {
    let mut field = focused(TextEditor::single_line(""), 300, 40);
    typing(&mut field, "(\"");
    assert_eq!(text(&field), "(\"", "plain inputs insert characters literally");

    let mut field = focused(TextEditor::single_line("()"), 300, 40);
    named(&mut field, NamedKey::ArrowRight);
    named(&mut field, NamedKey::Backspace);
    assert_eq!(text(&field), ")", "Backspace removes one bracket, not a pair");

    let mut field = focused(TextEditor::single_line(")"), 300, 40);
    typing(&mut field, ")");
    assert_eq!(text(&field), "))", "typing a closer inserts it before an existing one");
}

#[test]
fn single_line_paste_does_not_reflow_frontmatter() {
    let mut field = focused(TextEditor::single_line(""), 600, 40);
    paste(&mut field, "---\na: 1\n---\ntext");
    assert_eq!(text(&field), "--- a: 1 --- text");
}

#[test]
fn double_hyphen_and_space_become_dash() {
    let mut root = markdown_root("");
    let id = super::support::editor_id(&root);
    root.edit_widget(id, |mut w| TextEditor::set_smart(&mut w.downcast(), Smart { dashes: false, ..Default::default() }));
    typing(&mut root, "a-- b");
    assert_eq!(text(&root), "a-- b");
    root.edit_widget(id, |mut w| TextEditor::set_smart(&mut w.downcast(), Smart::default()));
    typing(&mut root, " c-- d--- e");
    assert_eq!(text(&root), "a-- b c— d--- e");
}
