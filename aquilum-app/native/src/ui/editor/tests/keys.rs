use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::support::{command_key, editor_id, markdown_root, named, press, text};
use crate::ui::editor::TextEditor;

#[test]
fn ctrl_shift_e_wraps_the_word_under_the_caret_or_the_selection_in_backticks() {
    let mut root = markdown_root("вызов функции здесь");
    fn code(root: &mut masonry::app::RenderRoot) {
        press(root, Key::Character("e".into()), crate::test_dir::command() | Modifiers::SHIFT);
    }
    for _ in 0..8 {
        named(&mut root, NamedKey::ArrowRight);
    }
    code(&mut root);
    assert_eq!(text(&root), "вызов `функции` здесь");
    code(&mut root);
    assert_eq!(text(&root), "вызов функции здесь", "повторное Ctrl+Shift+E снимает код");
    command_key(&mut root, "a");
    code(&mut root);
    assert_eq!(text(&root), "`вызов функции здесь`");
}

#[test]
fn shortcuts_toggle_bold_italic_and_strike() {
    let mut root = markdown_root("слово");
    command_key(&mut root, "a");
    command_key(&mut root, "b");
    assert_eq!(text(&root), "**слово**");
    command_key(&mut root, "b");
    assert_eq!(text(&root), "слово");
    command_key(&mut root, "i");
    assert_eq!(text(&root), "*слово*");
    command_key(&mut root, "b");
    assert_eq!(text(&root), "***слово***");
    command_key(&mut root, "i");
    assert_eq!(text(&root), "**слово**");
    press(&mut root, Key::Character("s".into()), crate::test_dir::command() | Modifiers::SHIFT);
    assert_eq!(text(&root), "**~~слово~~**");
    named(&mut root, NamedKey::End);
    command_key(&mut root, "b");
    assert_eq!(text(&root), "**~~слово~~**", "каретка вне разметки и без выделения ничего не меняет");
    for _ in 0..5 {
        named(&mut root, NamedKey::ArrowLeft);
    }
    command_key(&mut root, "b");
    assert_eq!(text(&root), "~~слово~~", "каретка внутри жирного снимает его");
}

#[test]
fn mark_shortcuts_stay_out_of_code() {
    let mut block = markdown_root("```\nword\n```");
    let id = editor_id(&block);
    block.edit_widget(id, |mut w| TextEditor::select_byte_range(&mut w.downcast(), 4, 8));
    command_key(&mut block, "b");
    assert_eq!(text(&block), "```\nword\n```", "bold stays out of code blocks");

    let mut inline = markdown_root("`word`");
    let id = editor_id(&inline);
    inline.edit_widget(id, |mut w| TextEditor::select_byte_range(&mut w.downcast(), 1, 5));
    command_key(&mut inline, "b");
    assert_eq!(text(&inline), "`word`", "bold stays out of inline code");
}

#[test]
fn three_backticks_open_a_fence_in_its_quote_or_list_and_enter_stays_inside() {
    for (source, prefix) in [("", ""), ("> ", "> "), ("> > ", "> > "), ("- пункт\n  ", "  "), ("- пункт\n  - подпункт\n    ", "    "), ("> - пункт\n>   ", ">   ")] {
        for language in ["", "rust"] {
            let mut root = markdown_root(source);
            press(&mut root, Key::Named(NamedKey::End), crate::test_dir::command());
            super::support::typing(&mut root, "```");
            super::support::typing(&mut root, language);
            assert_eq!(text(&root), format!("{source}```{language}\n{prefix}```"), "the caret must stay on the language line");
            named(&mut root, NamedKey::Enter);
            super::support::typing(&mut root, "код");
            assert_eq!(text(&root), format!("{source}```{language}\n{prefix}код\n{prefix}```"));
        }
    }
    let mut root = markdown_root("слово");
    named(&mut root, NamedKey::End);
    super::support::typing(&mut root, "``");
    super::support::typing(&mut root, "`");
    assert!(!text(&root).ends_with("``````"), "после буквы ограждение не открывается: {}", text(&root));
}
