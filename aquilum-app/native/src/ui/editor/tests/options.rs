use masonry::core::keyboard::NamedKey;

use super::support::{TAG, click, command_key, focused, markdown_root_with, named, text, typing, unfocused};
use crate::ui::editor::{Smart, TextEditor};

const WIDTH: u32 = 600;
const HEIGHT: u32 = 400;

fn render(editor: TextEditor, name: &str) -> Vec<u32> {
    let mut root = unfocused(editor, WIDTH, HEIGHT);
    let (layers, _) = root.redraw();
    let mut renderer = crate::render::Renderer::new(2);
    renderer.render(&layers, WIDTH as u16, HEIGHT as u16, 1.0, crate::ui::theme::background()).unwrap();
    if let Ok(out) = std::env::var("AQ_OUT") {
        std::fs::write(std::path::Path::new(&out).join(name), renderer.png()).unwrap();
    }
    renderer.frame_pixels().to_vec()
}

fn left_diff(a: &[u32], b: &[u32], columns: usize) -> usize {
    let width = WIDTH as usize;
    (0..a.len()).filter(|&i| i % width < columns && a[i] != b[i]).count()
}

#[test]
fn folded_table_source_lines_do_not_paint_spelling_underlines_over_the_table() {
    let _theme = crate::ui::theme::test_lock();
    crate::spellcheck::set_test_words(&["hello", "world"]);
    let text = "| helo | world |\n| --- | --- |\n| helo | world |";
    let editor = |spellcheck| TextEditor::new(text).markdown().with_smart(Smart { spellcheck, ..Smart::default() });
    let on = render(editor(true), "spell-table-on.png");
    let off = render(editor(false), "spell-table-off.png");
    crate::spellcheck::clear_test_words();
    let diff = on.iter().zip(&off).filter(|(a, b)| a != b).count();
    assert_eq!(diff, 0, "folded table source lines must not draw spelling underlines over the table");
}

#[test]
fn line_numbers_shift_the_text_and_paint_the_gutter() {
    let _theme = crate::ui::theme::test_lock();
    let plain = Smart { line_numbers: false, ..Smart::default() };
    let numbered = Smart { line_numbers: true, ..Smart::default() };
    let a = focused(TextEditor::new("one\ntwo").markdown().with_smart(plain), WIDTH, HEIGHT);
    let b = focused(TextEditor::new("one\ntwo").markdown().with_smart(numbered), WIDTH, HEIGHT);
    let (xa, xb) = (
        a.get_widget_with_tag(TAG).unwrap().inner().caret_rect().x0,
        b.get_widget_with_tag(TAG).unwrap().inner().caret_rect().x0,
    );
    assert!(xb > xa + 8.0, "line-number gutter moves the caret right: {xa} -> {xb}");
    assert!(
        crate::ui::tokens::size::EDITOR_LINE_NUMBER_GAP >= 16.0,
        "line numbers keep a readable gap from the text"
    );
    let left = b.get_widget_with_tag(TAG).unwrap().inner().line_number_left();
    assert!(
        left < crate::ui::tokens::size::CARET_WIDTH - 4.0,
        "line numbers are outset into the page margin: {left}"
    );
    assert!(
        left > 0.0 - crate::ui::tokens::size::SPACE_8,
        "line numbers stay close to the gutter: {left}"
    );
    let tm = crate::ui::theme::current();
    assert_eq!(
        tm.editor_line_number_color, tm.text_muted,
        "line numbers use muted ink"
    );

    let off = render(TextEditor::new("one\ntwo\nthree").markdown().with_smart(plain), "line-numbers-off.png");
    let on = render(TextEditor::new("one\ntwo\nthree").markdown().with_smart(numbered), "line-numbers-on.png");
    assert!(left_diff(&off, &on, 24) > 0, "line numbers are painted in the left gutter");
}

#[test]
fn clicking_a_heading_in_reading_view_keeps_markdown_markers_hidden() {
    let _theme = crate::ui::theme::test_lock();
    let mut reading = focused(TextEditor::new("# Heading\nbody").markdown().readonly(), WIDTH, HEIGHT);
    assert!(!reading.get_widget_with_tag(TAG).unwrap().inner().has_syntax(0));
    click(&mut reading, 20.0, 10.0);
    let reading = reading.get_widget_with_tag(TAG).unwrap();
    assert!(
        !reading.inner().has_syntax(0),
        "reading view must not reveal `#` when its heading is clicked"
    );

    let mut live = focused(TextEditor::new("# Heading\nbody").markdown(), WIDTH, HEIGHT);
    click(&mut live, 20.0, 10.0);
    assert!(
        live.get_widget_with_tag(TAG).unwrap().inner().has_syntax(0),
        "live preview still reveals heading markers under the caret"
    );
}

#[test]
fn inline_code_is_weighted_and_uses_a_stronger_backdrop() {
    let _theme = crate::ui::theme::test_lock();
    let before = crate::ui::theme::is_dark();
    crate::ui::theme::apply_setting("light", false, "#1471eb");
    let tm = crate::ui::theme::current();
    assert!(
        crate::ui::tokens::number::EDITOR_CODE_WEIGHT >= crate::ui::tokens::number::FONT_WEIGHT_UI_MEDIUM,
        "inline code uses a medium weight"
    );
    assert_ne!(
        tm.editor_code_bg, tm.editor_bg,
        "inline code draws its own stronger backdrop"
    );
    let rendered = render(TextEditor::new("`код`").markdown(), "inline-code.png");
    assert!(rendered.iter().any(|&p| p != 0), "inline code renders");
    crate::ui::theme::apply_setting(if before { "dark" } else { "light" }, before, "#1471eb");
}

#[test]
fn reading_view_does_not_offer_a_text_cursor() {
    use masonry::core::CursorIcon;
    use crate::test_dir::{MOUSE, moved, pointer_at};
    let mut reading = focused(TextEditor::new("# Heading\nbody").markdown().readonly(), WIDTH, HEIGHT);
    reading.handle_pointer_event(moved(MOUSE, pointer_at(20.0, 10.0, 1.0)));
    let _ = reading.redraw();
    assert_ne!(
        reading.cursor_icon(),
        CursorIcon::Text,
        "reading view touches must not look like text editing or raise the keyboard"
    );
    let mut live = focused(TextEditor::new("# Heading\nbody").markdown(), WIDTH, HEIGHT);
    live.handle_pointer_event(moved(MOUSE, pointer_at(20.0, 10.0, 1.0)));
    let _ = live.redraw();
    assert_eq!(live.cursor_icon(), CursorIcon::Text);
}

#[test]
fn reading_view_does_not_offer_task_checkbox_editing() {
    use masonry::core::CursorIcon;
    use crate::test_dir::{MOUSE, moved, pointer_at};

    let _theme = crate::ui::theme::test_lock();
    let mut reading = focused(TextEditor::new("- [ ] todo").markdown().readonly(), WIDTH, HEIGHT);
    let rect = reading.get_widget_with_tag(TAG).unwrap().inner().checkbox_rect(0).expect("task checkbox");
    reading.handle_pointer_event(moved(MOUSE, pointer_at(rect.center().x, rect.center().y, 1.0)));
    let _ = reading.redraw();
    assert_ne!(
        reading.cursor_icon(),
        CursorIcon::Pointer,
        "reading view must not look like a clickable task checkbox"
    );
    click(&mut reading, rect.center().x, rect.center().y);
    assert_eq!(text(&reading), "- [ ] todo", "reading view must not toggle the task");

    let mut live = focused(TextEditor::new("- [ ] todo").markdown(), WIDTH, HEIGHT);
    let rect = live.get_widget_with_tag(TAG).unwrap().inner().checkbox_rect(0).expect("task checkbox");
    live.handle_pointer_event(moved(MOUSE, pointer_at(rect.center().x, rect.center().y, 1.0)));
    let _ = live.redraw();
    assert_eq!(live.cursor_icon(), CursorIcon::Pointer, "live preview keeps the task pointer cursor");
    click(&mut live, rect.center().x, rect.center().y);
    assert_eq!(text(&live), "- [x] todo", "live preview toggles the task");
}

#[test]
fn indent_guides_can_be_turned_off() {
    let _theme = crate::ui::theme::test_lock();
    let source = "- parent\n  - child 1\n  - child 2";
    let on = render(TextEditor::new(source).markdown(), "indent-guides-on.png");
    let off = render(
        TextEditor::new(source).markdown().with_smart(Smart { indent_guides: false, ..Smart::default() }),
        "indent-guides-off.png",
    );
    assert!(left_diff(&on, &off, 60) > 0, "guides disappear when the setting is off");
}

#[test]
fn table_labels_toggle_and_the_header_row_has_its_own_background() {
    let _theme = crate::ui::theme::test_lock();
    let source = "| Name | Value |\n| --- | --- |\n| alpha | 1 |";
    let on = render(TextEditor::new(source).markdown(), "table-labels-on.png");
    let off = render(
        TextEditor::new(source).markdown().with_smart(Smart { table_coordinates: false, ..Smart::default() }),
        "table-labels-off.png",
    );
    let diff = on.iter().zip(&off).filter(|(a, b)| a != b).count();
    assert!(diff > 500, "row and column labels change the table rendering: {diff} pixels");
    let pixel = |x: usize, y: usize| on[y * WIDTH as usize + x];
    assert_ne!(pixel(150, 50), pixel(150, 90), "the header row is painted with its semantic background");
}

#[test]
fn auto_pairs_can_be_turned_off_while_highlights_still_work() {
    let mut root = markdown_root_with("", Smart { pairs: false, ..Smart::default() });
    typing(&mut root, "(");
    assert_eq!(text(&root), "(", "a bracket is inserted without an auto-closed pair");

    let mut root = markdown_root_with("", Smart { pairs: false, ..Smart::default() });
    typing(&mut root, "==");
    named(&mut root, NamedKey::Escape);
    assert_eq!(text(&root), "====", "highlight typing still creates an == pair");

    let mut root = markdown_root_with("abc", Smart { pairs: false, ..Smart::default() });
    command_key(&mut root, "a");
    typing(&mut root, "(");
    assert_eq!(text(&root), "(", "the selection is replaced instead of wrapped");

    let mut root = markdown_root_with("", Smart::default());
    typing(&mut root, "(");
    assert_eq!(text(&root), "()", "pairs still close by default");
    typing(&mut root, "x");
    assert_eq!(text(&root), "(x)");
}
