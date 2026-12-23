use super::menu::{caret_at, choose, press};
use super::*;
use crate::spellcheck;
use crate::ui::editor::{Smart, TextEditor};

struct Dictionary;
impl Dictionary {
    fn install() -> Self {
        spellcheck::set_test_words(&["hello", "world", "second", "paragraph"]);
        Dictionary
    }
}
impl Drop for Dictionary {
    fn drop(&mut self) {
        spellcheck::clear_test_words();
    }
}

#[test]
fn right_click_offers_and_applies_a_spelling_correction() {
    let _dictionary = Dictionary::install();
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "helo world\n\n"));
    let word = caret_at(&mut h, 1);
    press(&mut h, word.center(), PointerButton::Secondary, 1);
    let (_, range, suggestions) = h
        .app
        .editor_menu_spell
        .clone()
        .expect("spell suggestions in context menu");
    assert_eq!(range, (0, 4));
    assert_eq!(suggestions.first().map(String::as_str), Some("hello"));

    choose(&mut h, 0);
    h.step();
    assert_eq!(h.body_text().trim_end(), "hello world");
    assert!(h.app.editor_menu.is_none());
}

#[test]
fn spellcheck_skips_headings_but_keeps_body_suggestions() {
    let _dictionary = Dictionary::install();
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "# helo heading\n\nhelo paragraph\n"));
    let heading = caret_at(&mut h, 3);
    press(&mut h, heading.center(), PointerButton::Secondary, 1);
    assert!(h.app.editor_menu.is_some(), "heading context menu still opens");
    assert!(
        h.app.editor_menu_spell.is_none(),
        "no spelling suggestions inside headings"
    );
    let body_offset = "# helo heading\n\n".len() + 1;
    let body = caret_at(&mut h, body_offset);
    press(&mut h, body.center(), PointerButton::Secondary, 1);
    assert!(
        h.app.editor_menu_spell.is_some(),
        "body misspellings still offer suggestions"
    );
}

#[test]
fn disabling_spellcheck_removes_menu_suggestions() {
    let _dictionary = Dictionary::install();
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "helo world\n\n"));
    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut editor| {
        TextEditor::set_smart(
            &mut editor,
            Smart {
                spellcheck: false,
                ..Smart::default()
            },
        );
    });
    let word = caret_at(&mut h, 1);
    press(&mut h, word.center(), PointerButton::Secondary, 1);
    assert!(
        h.app.editor_menu.is_some(),
        "the ordinary context menu still opens"
    );
    assert!(
        h.app.editor_menu_spell.is_none(),
        "no suggestions while spellcheck is off"
    );
}
