use masonry::core::WidgetId;
use masonry::kurbo::{Point, Rect};

use super::*;
use crate::app::editor_requests::EditorCommand::{self, *};
use crate::ui::editor::TextEditor;
use crate::ui::keymap::Command;
use crate::ui::menu::MenuChoice;
use crate::ui::tokens::size;

pub(super) const NOTE: &str = "первое слово\n\nвторая строка\n\n";

pub(super) fn caret_at(h: &mut Harness, offset: usize) -> Rect {
    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut editor| TextEditor::select_byte_range(&mut editor, offset, offset));
    let _ = h.root.redraw();
    let editor = body.get(&h.root).unwrap();
    editor.ctx().window_transform().transform_rect_bbox(editor.inner().caret_rect())
}

pub(super) fn press(h: &mut Harness, at: Point, button: PointerButton, count: u8) {
    let pointer = if button == PointerButton::Secondary { MOUSE } else { TOUCH };
    h.press(PointerState { count, ..pointer_at(at.x, at.y, 1.0) }, button, pointer);
}

pub(super) fn menu(h: &Harness) -> Option<(Rect, Vec<EditorCommand>)> {
    let (layer, _, commands, _) = h.app.editor_menu?;
    Some((h.root.get_widget(layer)?.ctx().bounding_box(), commands.to_vec()))
}

pub(super) fn choose(h: &mut Harness, item: usize) {
    let (layer, ..) = h.app.editor_menu.expect("меню открыто");
    let mut list = h.root.get_widget(layer).unwrap();
    while list.children().len() == 1 {
        list = list.children()[0];
    }
    let row = list
        .children()
        .into_iter()
        .filter(|child| child.downcast::<crate::ui::widgets::Rule>().is_none())
        .nth(item)
        .expect("menu row");
    let at = row.ctx().bounding_box().center();
    press(h, at, PointerButton::Primary, 1);
}

pub(super) fn scrolled(h: &mut Harness, at: Point, dy: f64) {
    h.scroll((at.x, at.y), 1.0, (0.0, dy));
    h.settle();
    h.deliver();
    std::thread::sleep(crate::ui::keymap::gesture::MENU_SETTLE * 2);
    crate::ui::timer::fire(&mut h.root, std::time::Instant::now());
    h.anim(std::time::Duration::from_millis(16));
    h.deliver();
}

pub(super) fn opened(text: &str) -> (Harness, WidgetId) {
    let mut h = Harness::new();
    h.open(h.write_note("Меню.md", text));
    let editor = h.focus_editor();
    (h, editor)
}

#[test]
fn a_touch_selection_brings_up_the_edit_menu_under_it_and_its_items_keep_the_editor_focused() {
    let (mut h, editor) = opened(NOTE);
    let (start, word) = (caret_at(&mut h, 0), caret_at(&mut h, 3));
    h.press(PointerState { count: 2, ..pointer_at(word.center().x, word.center().y, 1.0) }, PointerButton::Primary, MOUSE);
    assert!(menu(&h).is_none(), "на ПК выделение мышью не открывает меню, только правый щелчок");
    press(&mut h, word.center(), PointerButton::Primary, 2);
    let (frame, commands) = menu(&h).expect("двойной тап по слову не открыл меню");
    assert_eq!(commands, [Cut, Copy, Paste, SelectAll]);
    let below = word.y1 + size::SELECTION_HANDLE_SIZE;
    assert!(frame.y0 >= below && frame.y0 <= below + size::SPACE_8, "меню {frame:?} не под ручками строки {word:?}");
    assert!((frame.x0 - start.x0).abs() <= size::CARET_WIDTH, "меню {frame:?} не от начала выделения {start:?}");
    choose(&mut h, 1);
    assert_eq!(h.copied.as_deref(), Some("первое"));
    assert!(menu(&h).is_none(), "меню осталось после выбора");
    assert_eq!(h.root.focused_widget(), Some(editor), "нажатие на пункт меню увело фокус из редактора");

    let from = NOTE.find("вторая").unwrap();
    let (a, b) = (caret_at(&mut h, from), caret_at(&mut h, from + "вторая".len()));
    h.drag_with((a.x0 + 1.0, a.center().y), (b.x0, b.center().y), TOUCH);
    assert!(menu(&h).is_some(), "протяжка пальцем не открыла меню");
    choose(&mut h, 0);
    assert_eq!(h.copied.as_deref(), Some("вторая"));
    assert_eq!(h.body_text(), "первое слово\n\n строка\n\n");
}

fn open_formatting(h: &mut Harness, offset: usize) -> WidgetId {
    let word = caret_at(h, offset);
    press(h, word.center(), PointerButton::Secondary, 1);
    let (context_frame, _) = menu(h).expect("context menu");
    let (layer, ..) = h.app.editor_menu.expect("selection menu");
    let mut list = h.root.get_widget(layer).unwrap();
    while list.children().len() == 1 {
        list = list.children()[0];
    }
    let formatting = list.children().last().expect("formatting row").ctx().bounding_box().center();
    press(h, formatting, PointerButton::Primary, 1);
    h.deliver();
    assert!(menu(h).is_some(), "the context menu stays open beside the formatting flyout");
    match &h.app.popup {
        Some(Popup::Menu { layer, commands }) => {
            assert_eq!(commands.len(), 5);
            let layer = *layer;
            let flyout = h.root.get_widget(layer).unwrap().ctx().bounding_box();
            assert!(
                flyout.x0 >= context_frame.x1 - 0.5 || flyout.x1 <= context_frame.x0 + 0.5,
                "formatting menu flies out beside the context menu: {flyout:?} vs {context_frame:?}"
            );
            layer
        }
        _ => panic!("formatting menu is open"),
    }
}

#[test]
fn formatting_menu_highlights_with_active_theme_swatches_and_toggles() {
    let (mut h, _) = opened("hello world");
    let fmt_layer = open_formatting(&mut h, 3);
    let theme = theme::current();
    let expected = [
        theme.list_callout_highlight,
        theme.highlight_red,
        theme.highlight_orange,
        theme.highlight_yellow,
        theme.highlight_blue,
        theme.highlight_green,
        theme.highlight_purple,
    ];
    let mut expected_swatches = vec![None; 5];
    expected_swatches.extend(expected.map(Some));
    expected_swatches.push(None);
    assert_eq!(
        crate::ui::menu::Menu::swatches(&h.root, fmt_layer),
        expected_swatches,
        "each Formatting -> Highlight option shows the active theme color"
    );
    h.act(fmt_layer, MenuChoice::Hover(4));
    h.settle();
    h.snapshot(&format!("formatting-highlight-{}.png", if theme::is_dark() { "dark" } else { "light" }));
    h.act(fmt_layer, MenuChoice::Sub(4, 1));
    h.step();
    assert_eq!(h.body_text(), "==🔴hello== world");
    assert!(h.app.popup.is_none(), "choosing a highlight color closes the menu");
    assert!(h.app.editor_menu.is_none(), "choosing a format option also closes the context menu");
    assert_eq!(h.root.focused_widget(), Some(h.app.editor_id().unwrap()));

    // Reopen: choose blue, then reopen and choose blue again to toggle it off.
    let fmt_layer = open_formatting(&mut h, 8);
    h.act(fmt_layer, MenuChoice::Sub(4, 4));
    h.step();
    assert_eq!(h.body_text(), "==🔵hello== world");
    let fmt_layer = open_formatting(&mut h, 8);
    h.act(fmt_layer, MenuChoice::Sub(4, 4));
    h.step();
    assert_eq!(h.body_text(), "hello world", "choosing the active color removes the highlight");
    assert!(h.app.popup.is_none());
}

#[test]
fn formatting_highlight_submenu_works_from_the_keyboard() {
    use crate::ui::menu::Menu;
    let key = |h: &mut Harness, named: NamedKey| {
        assert!(h.app.menu_key(&mut h.root, &Key::Named(named), Modifiers::empty()).is_some(), "{named:?}");
        h.deliver();
        h.step();
    };
    let (mut h, _) = opened("hello world");
    let fmt_layer = open_formatting(&mut h, 3);
    for _ in 0..5 {
        key(&mut h, NamedKey::ArrowDown);
    }
    assert_eq!(Menu::chosen(&h.root, fmt_layer), Some(4), "Highlight row is selected");
    key(&mut h, NamedKey::ArrowRight);
    assert_eq!(Menu::chosen_sub(&h.root, fmt_layer), Some((4, 0)), "submenu opens on the checked/default color");
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::ArrowUp);
    assert_eq!(Menu::chosen_sub(&h.root, fmt_layer), Some((4, 1)), "arrows move inside the color submenu");
    key(&mut h, NamedKey::Enter);
    h.step();
    assert_eq!(h.body_text(), "==🔴hello== world");
    assert!(h.app.popup.is_none());

    let editor = h.app.editor_id().unwrap();
    h.app.open_format_menu(&mut h.root, editor, Rect::from_points(Point::new(300.0, 200.0), Point::new(300.0, 200.0)));
    let Some(Popup::Menu { layer, .. }) = &h.app.popup else { panic!("formatting menu") };
    let layer = *layer;
    for _ in 0..5 {
        key(&mut h, NamedKey::ArrowDown);
    }
    key(&mut h, NamedKey::ArrowRight);
    assert_eq!(Menu::chosen_sub(&h.root, layer), Some((4, 1)), "submenu starts on the active color");
    key(&mut h, NamedKey::ArrowDown);
    assert_eq!(Menu::chosen_sub(&h.root, layer), Some((4, 2)));
    key(&mut h, NamedKey::ArrowLeft);
    assert_eq!(Menu::chosen_sub(&h.root, layer), None, "Left returns to the main menu");
    assert!(matches!(h.app.popup, Some(Popup::Menu { .. })));
    key(&mut h, NamedKey::ArrowRight);
    key(&mut h, NamedKey::Escape);
    assert_eq!(Menu::chosen_sub(&h.root, layer), None, "Esc backs out of the submenu");
    assert!(matches!(h.app.popup, Some(Popup::Menu { .. })), "the formatting menu stays open");
    key(&mut h, NamedKey::ArrowRight);
    key(&mut h, NamedKey::Escape);
    assert_eq!(Menu::chosen_sub(&h.root, layer), None, "Esc backs out of the submenu again");
    assert!(matches!(h.app.popup, Some(Popup::Menu { .. })));
    key(&mut h, NamedKey::Escape);
    assert!(h.app.popup.is_none(), "the second Esc closes the formatting flyout");
}

#[test]
fn formatting_flyout_escape_returns_to_the_context_menu() {
    let (mut h, _) = opened("hello world");
    let fmt_layer = open_formatting(&mut h, 3);
    assert!(h.app.menu_key(&mut h.root, &Key::Named(NamedKey::Escape), Modifiers::empty()).is_some());
    h.deliver();
    h.step();
    assert!(h.app.popup.is_none(), "Esc closes the formatting flyout");
    assert!(h.root.get_widget(fmt_layer).is_none(), "the flyout layer is removed");
    assert!(h.app.editor_menu.is_some(), "the parent context menu stays open");
    h.escape();
    h.deliver();
    h.step();
    assert!(h.app.editor_menu.is_none(), "the next Esc closes the context menu");
}

#[test]
fn formatting_menu_custom_color_picker_applies_hex_and_shows_it_in_the_swatch() {
    use crate::ui::settings::controls::Picked;
    use milly_content::highlight::HighlightColor as C;
    let (mut h, _) = opened("hello world");
    let fmt_layer = open_formatting(&mut h, 3);
    h.act(fmt_layer, MenuChoice::Hover(4));
    h.act(fmt_layer, MenuChoice::Sub(4, 7));
    h.step();
    let Some(Popup::HighlightPicker { layer, .. }) = &h.app.popup else { panic!("custom color picker is open") };
    let picker = *layer;
    assert_eq!(h.root.focused_widget(), Some(picker));
    h.settle();
    h.snapshot(&format!("highlight-picker-{}.png", if theme::is_dark() { "dark" } else { "light" }));
    h.act(picker, Picked::Color("#12ab34".into()));
    h.step();
    assert_eq!(h.body_text(), "=={#12ab34}hello== world", "the picker previews live");
    assert!(matches!(h.app.popup, Some(Popup::HighlightPicker { .. })));
    h.act(picker, Picked::Color("#ff0000".into()));
    h.step();
    assert_eq!(h.body_text(), "=={#ff0000}hello== world");
    h.act(picker, Picked::Closed("#12ab34".into()));
    h.step();
    assert_eq!(h.body_text(), "=={#12ab34}hello== world");
    assert!(h.app.popup.is_none());
    assert_eq!(h.root.focused_widget(), Some(h.app.editor_id().unwrap()));

    let editor = h.app.editor_id().unwrap();
    h.app.open_format_menu(&mut h.root, editor, Rect::from_points(Point::new(300.0, 200.0), Point::new(300.0, 200.0)));
    let Some(Popup::Menu { layer, .. }) = &h.app.popup else { panic!("formatting menu") };
    let swatches = crate::ui::menu::Menu::swatches(&h.root, *layer);
    assert_eq!(swatches.last().copied().flatten(), Some(theme::highlight(C::Custom([0x12, 0xab, 0x34]))));
    h.escape();
    h.deliver();
    h.step();
    h.focus_editor();
    h.key(Key::Character("z".into()), crate::test_dir::command());
    h.step();
    assert_eq!(h.body_text(), "hello world", "the previewed color is one undo step");
    h.key(Key::Character("y".into()), crate::test_dir::command());
    h.step();
    assert_eq!(h.body_text(), "=={#12ab34}hello== world");
}

#[test]
fn back_closes_only_the_highlight_picker_and_restores_the_editor() {
    let (mut h, editor) = opened("hello world");
    let fmt_layer = open_formatting(&mut h, 3);
    h.act(fmt_layer, MenuChoice::Hover(4));
    h.act(fmt_layer, MenuChoice::Sub(4, 7));
    h.step();
    assert!(matches!(h.app.popup, Some(Popup::HighlightPicker { .. })));
    h.app.back(&mut h.root);
    assert!(h.app.popup.is_none());
    assert_eq!(h.body_text(), "hello world");
    assert_eq!(h.root.focused_widget(), Some(editor));
}

#[test]
fn formatting_menu_applies_bold_and_keeps_the_selection() {
    let (mut h, _) = opened("hello world");
    let word = caret_at(&mut h, 3);
    press(&mut h, word.center(), PointerButton::Primary, 2);
    assert!(menu(&h).is_some());
    let (layer, ..) = h.app.editor_menu.unwrap();
    let mut list = h.root.get_widget(layer).unwrap();
    while list.children().len() == 1 {
        list = list.children()[0];
    }
    let formatting = list.children().last().expect("formatting row").ctx().bounding_box().center();
    press(&mut h, formatting, PointerButton::Primary, 1);
    h.deliver();
    let Some(Popup::Menu { layer, .. }) = &h.app.popup else { panic!("formatting menu") };
    h.act(*layer, MenuChoice::Item(0));
    h.step();
    assert_eq!(h.body_text(), "**hello** world");
    assert_eq!(h.root.focused_widget(), Some(h.app.editor_id().unwrap()));
}

#[test]
fn right_click_and_a_double_tap_on_empty_space_offer_paste_and_inserts() {
    let (mut h, _) = opened(NOTE);
    let caret = [Paste, SelectAll, UploadImage, InsertTable, InsertFrontmatter];
    let (empty, word, second) = (caret_at(&mut h, NOTE.len()), caret_at(&mut h, 3), caret_at(&mut h, NOTE.find("вторая").unwrap() + 4));
    press(&mut h, empty.center(), PointerButton::Secondary, 1);
    let (frame, commands) = menu(&h).expect("правый щелчок не открыл меню");
    assert_eq!(commands, caret);
    assert!(frame.y0 >= empty.center().y && frame.y0 <= empty.center().y + size::SPACE_8, "меню {frame:?} не у точки щелчка {empty:?}");
    choose(&mut h, 1);
    let body = h.app.note_ids.as_ref().unwrap().body;
    assert_eq!(body.get(&h.root).unwrap().inner().selection(), 0..NOTE.len(), "«Выделить всё» не выделило заметку");

    press(&mut h, second.center(), PointerButton::Primary, 1);
    press(&mut h, second.center(), PointerButton::Primary, 2);
    assert_eq!(menu(&h).map(|(_, commands)| commands.len()), Some(4), "двойной тап по слову не открыл меню выделения");
    press(&mut h, word.center(), PointerButton::Secondary, 1);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(caret.to_vec()), "правый щелчок вне выделения не снял его");
    press(&mut h, empty.center(), PointerButton::Primary, 1);
    assert!(menu(&h).is_none(), "тап не закрыл меню");
    press(&mut h, empty.center(), PointerButton::Primary, 2);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(caret.to_vec()), "долгое нажатие на пустом месте не предложило вставку");
}

#[test]
fn context_menu_key_opens_the_edit_menu_at_the_caret_and_selection() {
    let (mut h, editor) = opened(NOTE);
    let end = caret_at(&mut h, NOTE.len());
    for (key, modifiers) in [
        (Key::Named(NamedKey::ContextMenu), Modifiers::empty()),
        (Key::Named(NamedKey::F10), Modifiers::SHIFT),
    ] {
        h.root.focus_on(Some(editor));
        h.key(key.clone(), modifiers);
        let (frame, commands) = menu(&h).unwrap_or_else(|| panic!("{key:?} did not open the edit menu"));
        assert_eq!(commands, [Paste, SelectAll, UploadImage, InsertTable, InsertFrontmatter]);
        assert!(frame.y0 >= end.center().y && frame.y0 <= end.center().y + size::SPACE_8, "{key:?}: menu {frame:?} is not at the caret {end:?}");
        h.key(key.clone(), modifiers);
        assert!(menu(&h).is_none(), "{key:?}: pressing the menu key again closes the menu");
    }

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut e| TextEditor::select_byte_range(&mut e, 0, 6));
    let _ = h.root.redraw();
    h.root.focus_on(Some(editor));
    h.key(Key::Named(NamedKey::ContextMenu), Modifiers::empty());
    let (_, commands) = menu(&h).expect("menu key on a selection");
    assert_eq!(commands, [Cut, Copy, Paste, SelectAll]);
    h.escape();
    assert!(menu(&h).is_none(), "Escape closes the keyboard-opened edit menu");
}

#[test]
fn context_menu_key_also_works_in_the_note_title() {
    let (mut h, _) = opened(NOTE);
    let title = h.app.note_ids.as_ref().unwrap().title;
    h.root.focus_on(Some(title.id()));
    h.key(Key::Named(NamedKey::ContextMenu), Modifiers::empty());
    let (_, commands) = menu(&h).expect("menu key in the title");
    assert!(commands.contains(&Paste) && commands.contains(&SelectAll), "{commands:?}");
}

#[test]
fn a_click_outside_the_editor_closes_the_context_and_formatting_menus() {
    let (mut h, _) = opened(NOTE);
    let word = caret_at(&mut h, 3);
    let body = h.app.note_ids.as_ref().unwrap().body;
    let bounds = body.get(&h.root).unwrap().ctx().bounding_box();
    let outside = Point::new((bounds.x0 - 24.0).max(4.0), bounds.center().y);
    assert!(!bounds.contains(outside), "test point must be outside the editor: {outside:?} in {bounds:?}");

    press(&mut h, word.center(), PointerButton::Secondary, 1);
    let (frame, _) = menu(&h).expect("context menu");
    assert!(!frame.contains(outside), "test point must be outside the menu: {outside:?} in {frame:?}");
    h.click(outside.x, outside.y);
    h.deliver();
    assert!(menu(&h).is_none(), "clicking outside the editor closes the context menu");
    assert!(h.app.editor_menu.is_none(), "the editor menu state is cleared");

    let fmt_layer = open_formatting(&mut h, 3);
    assert!(h.root.get_widget(fmt_layer).is_some(), "formatting menu is open");
    h.click(outside.x, outside.y);
    h.deliver();
    assert!(h.app.popup.is_none(), "clicking outside the editor closes the formatting menu");
    assert!(h.root.get_widget(fmt_layer).is_none(), "the formatting menu layer is removed");
    assert!(h.app.editor_menu.is_none(), "clicking outside also closes the parent context menu");
}

#[test]
fn the_edit_menu_closes_on_tap_escape_back_focus_loss_selection_change_and_typing() {
    let (mut h, editor) = opened(NOTE);
    let (word, elsewhere) = (caret_at(&mut h, 3), caret_at(&mut h, NOTE.find("слово").unwrap() + 4));
    let closers: [(&str, &dyn Fn(&mut Harness)); 6] = [
        ("тап мимо", &|h| press(h, elsewhere.center(), PointerButton::Primary, 1)),
        ("Escape", &|h| _ = h.escape()),
        ("«Назад»", &|h| _ = h.app.command(&mut h.root, Command::Back)),
        ("потеря фокуса окном", &|h| _ = h.root.handle_text_event(TextEvent::WindowFocusChange(false))),
        ("смена выделения", &|h| _ = h.key(Key::Named(NamedKey::ArrowRight), Modifiers::SHIFT)),
        ("набор текста", &|h| h.type_text("Ж")),
    ];
    for (what, close) in closers {
        h.root.handle_text_event(TextEvent::WindowFocusChange(true));
        h.root.focus_on(Some(editor));
        press(&mut h, word.center(), PointerButton::Primary, 2);
        assert!(menu(&h).is_some(), "{what}: меню не открылось");
        let before = h.body_text();
        close(&mut h);
        h.deliver();
        assert!(menu(&h).is_none(), "{what}: меню не закрылось");
        if what != "набор текста" {
            assert_eq!(h.body_text(), before, "{what}: текст изменился");
        }
    }
    assert_eq!(h.body_text(), "Ж слово\n\nвторая строка\n\n");
}

#[test]
fn the_edit_menu_stays_with_the_selection_while_scrolling_and_works_in_the_title() {
    let (mut h, _) = opened(&format!("{NOTE}{}", "абзац\n\n".repeat(60)));
    let word = caret_at(&mut h, 3);
    press(&mut h, word.center(), PointerButton::Primary, 2);
    let (before, offset) = (menu(&h).expect("меню не открылось").0, note_offset(&h));
    let below = Point::new(word.x0, word.y1 + 200.0);
    scrolled(&mut h, below, -60.0);
    let moved = note_offset(&h) - offset;
    let (after, _) = menu(&h).expect("после прокрутки меню не вернулось к выделению");
    assert!(moved > 10.0, "страница не прокрутилась: {moved}");
    assert!((before.y0 - after.y0 - moved).abs() < 1.0, "меню {after:?} не сдвинулось вместе с выделением на {moved} от {before:?}");
    choose(&mut h, 1);
    scrolled(&mut h, below, 60.0);
    assert!(menu(&h).is_none(), "закрытое меню вернулось при прокрутке");

    let title = h.app.note_ids.as_ref().unwrap().title;
    let frame = title.get(&h.root).unwrap().ctx().bounding_box();
    press(&mut h, Point::new(frame.x0 + 12.0, frame.center().y), PointerButton::Primary, 2);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(vec![Cut, Copy, Paste, SelectAll]), "двойной тап по заголовку не открыл меню");
    choose(&mut h, 1);
    assert_eq!(h.copied.as_deref(), Some("Меню"));
    assert_eq!(h.root.focused_widget(), Some(title.id()), "меню увело фокус из заголовка");
}

#[test]
fn near_the_bottom_right_the_edit_menu_opens_above_and_stays_on_screen() {
    let mut h = super::super::adaptive::at_width(360.0);
    let mut config = h.config();
    config.dictation.show_button = false;
    h.app.workspace.core.settings.update_config(config).unwrap();
    let bars = masonry::kurbo::Insets::new(0.0, 24.0, 0.0, 48.0);
    h.app.fit_window(&mut h.root, h.app.window, bars);
    h.open(h.write_note("Длинная.md", &"слово ".repeat(3000)));
    let body = h.app.note_ids.as_ref().unwrap().body;
    h.root.focus_on(Some(body.id()));
    let right = body.get(&h.root).unwrap().ctx().bounding_box().x1;
    let chrome = h.app.chrome.as_ref().unwrap();
    let bottom = h.root.get_widget(chrome.pages.id()).unwrap().ctx().bounding_box().y1;
    let y = bottom - 12.0;
    press(&mut h, Point::new(right - 30.0, y), PointerButton::Primary, 2);
    let (frame, _) = menu(&h).expect("двойной тап у нижнего края не открыл меню");
    let editor = body.get(&h.root).unwrap();
    let line = editor.ctx().window_transform().transform_rect_bbox(editor.inner().caret_rect());
    assert!(frame.y1 <= line.y0, "меню {frame:?} не поднялось над выделением {line:?} у края");
    assert!(frame.x0 >= size::SPACE_8 && frame.x1 <= 360.0 - size::SPACE_8 + 0.5, "меню {frame:?} вышло за экран");
    assert!(frame.y0 >= bars.y0 + size::SPACE_8, "меню {frame:?} зашло под строку состояния");
}

#[test]
fn compact_editor_menus_hide_desktop_shortcut_hints_while_desktop_keeps_them() {
    use crate::ui::menu::Menu;

    let (mut h, _) = opened(NOTE);
    let word = caret_at(&mut h, 3);
    press(&mut h, word.center(), PointerButton::Secondary, 1);
    let (layer, _, _, visible) = h.app.editor_menu.expect("desktop context menu");
    assert!(visible, "desktop context menu shows shortcut hints");
    let shortcuts = Menu::shortcuts(&h.root, layer);
    assert!(
        shortcuts.iter().filter(|shortcut| shortcut.is_some()).count() >= 2,
        "desktop keeps shortcut hints: {shortcuts:?}"
    );
    assert!(shortcuts.iter().all(|shortcut| shortcut.as_deref().is_none_or(|text| !text.is_empty())));
    drop(h);

    let mut h = super::super::adaptive::at_width(360.0);
    h.open(h.write_note("note.md", NOTE));
    let word = caret_at(&mut h, 3);
    press(&mut h, word.center(), PointerButton::Primary, 2);
    let (layer, _, _, visible) = h.app.editor_menu.expect("compact context menu");
    assert!(!visible, "compact layout hides desktop shortcut hints");
    let shortcuts = Menu::shortcuts(&h.root, layer);
    assert!(shortcuts.iter().all(Option::is_none), "compact context menu has no shortcut hints: {shortcuts:?}");
    h.escape();
    h.deliver();
    assert!(h.app.editor_menu.is_none());

    let fmt_layer = open_formatting(&mut h, 3);
    assert!(
        Menu::shortcuts(&h.root, fmt_layer).iter().all(Option::is_none),
        "compact formatting menu has no desktop shortcut hints"
    );
}

#[test]
fn keyboard_menu_actions_cut_copy_and_select_all_in_the_focused_field() {
    let (mut h, editor) = opened(NOTE);
    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut e| TextEditor::select_byte_range(&mut e, "первое ".len(), "первое слово".len()));
    h.app.text_command(&mut h.root, editor, Command::Copy);
    h.deliver();
    assert_eq!(h.copied.as_deref(), Some("слово"));
    h.app.text_command(&mut h.root, editor, Command::Cut);
    h.deliver();
    assert_eq!(h.body_text(), "первое \n\nвторая строка\n\n");
    h.app.text_command(&mut h.root, editor, Command::SelectAll);
    assert_eq!(body.get(&h.root).unwrap().inner().selection(), 0..h.body_text().len());
}
