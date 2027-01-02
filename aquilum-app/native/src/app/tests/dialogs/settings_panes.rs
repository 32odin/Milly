use masonry::core::WidgetId;
use masonry::kurbo::Insets;

use super::super::adaptive::{at_width, bounds, hidden, resize};
use super::*;
use crate::ui::editor::TextEditor;
use crate::ui::keymap::Command;
use crate::ui::settings::{Binding, SettingsDialog};
use crate::ui::tokens::size;

const LIST: [bool; 4] = [true, false, false, true];
const DETAIL: [bool; 4] = [false, true, true, false];
const BOTH: [bool; 4] = [true, true, false, true];

fn dialog(h: &Harness) -> &SettingsDialog {
    match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog,
        _ => panic!("настройки не открыты"),
    }
}

fn opened(width: f64) -> Harness {
    let mut h = at_width(width);
    h.app.open_settings(&mut h.root);
    h.settle();
    h
}

fn shown(h: &Harness) -> [bool; 4] {
    let d = dialog(h);
    [d.list.id(), d.content.id(), d.back, d.close].map(|id| !hidden(h, id))
}

fn press(h: &mut Harness, id: WidgetId) {
    let center = bounds(h, id).center();
    h.click(center.x, center.y);
    h.settle();
}

fn back(h: &mut Harness) {
    h.app.command(&mut h.root, Command::Back).expect("«Назад» обработан");
    h.deliver();
    h.settle();
}

#[test]
fn phone_settings_open_on_the_section_list_and_return_to_it() {
    let mut h = opened(360.0);
    assert_eq!(shown(&h), LIST, "сначала список разделов");
    let panes = bounds(&h, dialog(&h).panes.id());
    assert_eq!((panes.x0, panes.y0, panes.x1, panes.y1), (0.0, 0.0, 360.0, f64::from(H)), "во весь экран");
    let row = bounds(&h, h.nav(Section::Editor));
    let wide = 360.0 - 2.0 * size::SPACE_8 - size::SCROLLBAR_WIDTH - 2.0 * size::SPACE_8;
    assert_eq!((row.height(), row.width()), (size::SIZE_48, wide), "крупная строка в карточке во всю ширину, кроме полосы прокрутки");

    h.open_section(Section::Editor);
    assert_eq!((h.section(), shown(&h)), (Some(Section::Editor), DETAIL), "раздел вместо списка");
    assert_eq!(dialog(&h).title.get(&h.root).unwrap().inner().text(), Section::Editor.label());
    assert_eq!(bounds(&h, dialog(&h).content.id()).width(), 360.0);

    let arrow = dialog(&h).back;
    press(&mut h, arrow);
    assert_eq!((h.section(), shown(&h)), (Some(Section::Editor), LIST), "стрелка в заголовке — к списку");

    h.open_section(Section::History);
    assert_eq!((h.section(), shown(&h)), (Some(Section::History), DETAIL));
    back(&mut h);
    assert_eq!((h.section(), shown(&h)), (Some(Section::History), LIST), "«Назад» из раздела — к списку");
    back(&mut h);
    assert!(h.app.popup.is_none(), "«Назад» из списка закрывает настройки");
}

#[test]
fn phone_settings_close_sub_closes_directly_from_detail() {
    let mut h = opened(360.0);
    h.open_section(Section::Editor);
    let close_sub = dialog(&h).close_sub;
    assert!(!hidden(&h, close_sub), "крестик виден в деталях раздела");
    press(&mut h, close_sub);
    assert!(h.app.popup.is_none(), "нажатие на крестик в разделе сразу закрывает настройки");
}

#[test]
fn phone_settings_stay_inside_the_safe_area() {
    let mut h = opened(360.0);
    h.app.fit_window(&mut h.root, h.app.window, Insets::new(0.0, 24.0, 0.0, 48.0));
    h.settle();
    assert!(bounds(&h, dialog(&h).close).y0 >= 24.0, "заголовок под строкой состояния");
    assert_eq!(bounds(&h, dialog(&h).list.id()).y1, f64::from(H) - 48.0, "список над панелью навигации");
    h.open_section(Section::Editor);
    assert!(bounds(&h, dialog(&h).back).y0 >= 24.0);
    assert_eq!(bounds(&h, dialog(&h).content.id()).y1, f64::from(H) - 48.0);
}

#[test]
fn wide_settings_keep_both_columns() {
    let mut h = opened(1000.0);
    assert_eq!(shown(&h), BOTH);
    let d = dialog(&h);
    let (panes, list, content) = (bounds(&h, d.panes.id()), bounds(&h, d.list.id()), bounds(&h, d.content.id()));
    assert_eq!((panes.x0, panes.y0, panes.x1, panes.y1), (50.0, 45.0, 950.0, 555.0), "карточка по центру, как раньше");
    assert_eq!((list.width(), content.x0), (size::SETTINGS_NAV_WIDTH, list.x1 + size::BORDER_1));
    assert_eq!(bounds(&h, h.nav(Section::Editor)).height(), size::SIZE_32);
    let close = bounds(&h, d.close);
    assert!(close.x0 >= list.x0 && close.x1 <= list.x1, "the sidebar header stays within the navigation column");
    let detail_close = bounds(&h, d.close_sub);
    assert!(detail_close.x0 >= content.x0 && detail_close.x1 <= content.x1, "the detail header close stays in the detail column");
    assert!((close.center().y - detail_close.center().y).abs() <= 1.0, "both headers share one line");
    let header_height = content.y0 - panes.y0;
    assert!(
        (36.0..=44.0).contains(&header_height),
        "settings header stays a compact single line: height={header_height}"
    );
    h.open_section(Section::Editor);
    assert_eq!((h.section(), shown(&h)), (Some(Section::Editor), BOTH));
    back(&mut h);
    assert!(h.app.popup.is_none(), "на широком окне «Назад» сразу закрывает настройки");
}

#[test]
fn desktop_main_window_delegates_settings_to_its_own_window() {
    let mut h = at_width(1000.0);
    h.app.set_settings_delegate(true);
    h.app.open_settings(&mut h.root);
    h.settle();
    assert!(h.app.popup.is_none(), "the main window keeps its current page");
    let request = h.app.take_settings_window_request().expect("settings window request");
    assert_eq!(request.section, Section::Ui);
    assert!(request.listing && !request.search);

    let outcome = h.app.command(&mut h.root, Command::FindSetting).expect("find setting handled");
    assert!(outcome.window.is_none());
    let request = h.app.take_settings_window_request().expect("find setting request");
    assert!(request.listing && request.search);
    assert!(h.app.popup.is_none());
}

#[test]
fn desktop_settings_header_drags_smoothly_without_pointer_feedback() {
    let mut h = opened(1000.0);
    let before = bounds(&h, dialog(&h).panes.id());
    let start = (before.x0 + 90.0, before.y0 + 24.0);
    let target = (start.0 + 40.0, start.1 + 30.0);
    let state = |x: f64, y: f64, pressed: bool| {
        let mut state = pointer_at(x, y, 1.0);
        if pressed {
            state.buttons.insert(masonry::core::PointerButton::Primary);
        }
        state
    };
    h.root.handle_pointer_event(moved(MOUSE, state(start.0, start.1, false)));
    h.root.handle_pointer_event(PointerEvent::Down(masonry::core::PointerButtonEvent {
        pointer: MOUSE,
        ..primary(state(start.0, start.1, true))
    }));
    let mut xs = Vec::new();
    for step in 1..=10 {
        let k = step as f64 / 10.0;
        let at = (start.0 + (target.0 - start.0) * k, start.1 + (target.1 - start.1) * k);
        h.root.handle_pointer_event(moved(MOUSE, state(at.0, at.1, true)));
        h.deliver();
        let _ = h.root.redraw();
        xs.push(bounds(&h, dialog(&h).panes.id()).x0 - before.x0);
    }
    h.root.handle_pointer_event(PointerEvent::Up(masonry::core::PointerButtonEvent {
        pointer: MOUSE,
        ..primary(state(target.0, target.1, false))
    }));
    h.deliver();
    h.settle();
    let after = bounds(&h, dialog(&h).panes.id());
    assert!((after.x0 - before.x0 - 40.0).abs() <= 1.0, "header drag moves horizontally: {before:?} -> {after:?}");
    assert!((after.y0 - before.y0 - 30.0).abs() <= 1.0, "header drag moves vertically: {before:?} -> {after:?}");
    assert!(xs.windows(2).all(|pair| pair[1] + 0.01 >= pair[0]), "no backward jumps while the window follows the pointer: {xs:?}");
}

#[test]
fn desktop_settings_can_be_pulled_partially_outside_the_window() {
    let mut h = opened(1000.0);
    let before = bounds(&h, dialog(&h).panes.id());
    let start = (before.x0 + 90.0, before.y0 + 24.0);
    h.drag(start, (start.0 + 2000.0, start.1));
    h.settle();
    let right = bounds(&h, dialog(&h).panes.id());
    assert!(right.x1 > 1000.0, "the window can be pulled past the right edge: {right:?}");
    assert!(
        right.x0 >= 1000.0 - size::DIALOG_DRAG_KEEP_VISIBLE - 1.0,
        "enough header remains reachable to drag it back: {right:?}"
    );
    drop(h);

    let mut h = opened(1000.0);
    let before = bounds(&h, dialog(&h).panes.id());
    let start = (before.x0 + 90.0, before.y0 + 24.0);
    h.drag(start, (start.0 - 2000.0, start.1 + 2000.0));
    h.settle();
    let left_bottom = bounds(&h, dialog(&h).panes.id());
    assert!(left_bottom.x0 < 0.0 && left_bottom.y1 > f64::from(H), "the window can extend past left/bottom edges: {left_bottom:?}");
    assert!(left_bottom.x1 >= size::DIALOG_DRAG_KEEP_VISIBLE - 1.0, "right edge strip stays reachable: {left_bottom:?}");
    assert!(left_bottom.y0 >= 0.0 && left_bottom.y0 <= f64::from(H) - size::DIALOG_DRAG_HEADER_KEEP + 1.0, "header stays visible: {left_bottom:?}");
}

#[test]
fn phone_settings_are_fullscreen_without_a_move_grip() {
    let h = opened(360.0);
    let d = dialog(&h);
    assert_eq!(bounds(&h, d.panes.id()), masonry::kurbo::Rect::new(0.0, 0.0, 360.0, f64::from(H)));
}

#[test]
fn width_change_keeps_the_section_and_typed_text() {
    let mut h = opened(360.0);
    h.open_section(Section::Mcp);
    let port = h.binding("поле порта", |b| matches!(b, Binding::Number { number, .. } if number.commit));
    let before = h.config().mcp.port;
    press(&mut h, port);
    h.key(Key::Named(NamedKey::End), Modifiers::empty());
    h.type_text("1");
    let text = |h: &Harness| h.root.get_widget(port).and_then(|w| w.downcast::<TextEditor>()).unwrap().inner().text();
    let typed = format!("{before}1");
    assert_eq!(text(&h), typed);

    resize(&mut h, 1000.0);
    assert_eq!((h.section(), shown(&h)), (Some(Section::Mcp), BOTH), "две колонки с тем же разделом");
    assert_eq!((text(&h), h.root.focused_widget()), (typed.clone(), Some(port)), "введённое и фокус на месте");

    resize(&mut h, 360.0);
    assert_eq!((h.section(), shown(&h)), (Some(Section::Mcp), DETAIL), "снова раздел, а не список");
    assert_eq!(text(&h), typed);
    assert_eq!(h.config().mcp.port, before, "порт применяется только по Enter");

    h.app.rebuild(&mut h.root);
    h.settle();
    assert_eq!((h.section(), shown(&h)), (Some(Section::Mcp), DETAIL), "пересборка окна не возвращает к списку");
}
