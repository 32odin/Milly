use super::super::adaptive::{at_width, bounds, resize};
use super::*;
use crate::ui::editor::TextEditor;
use crate::ui::keymap::Command;
use crate::ui::settings::schema::Section;
use crate::ui::settings::SettingsDialog;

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

fn focus_search(h: &mut Harness) {
    let field = dialog(h).search.id();
    let center = bounds(h, field).center();
    h.click(center.x, center.y);
    h.settle();
    assert_eq!(h.root.focused_widget(), Some(field), "поле поиска не получило фокус");
}

fn field_text(h: &Harness) -> String {
    let id = dialog(h).search.id();
    h.root.get_widget(id).and_then(|widget| widget.downcast::<TextEditor>()).unwrap().inner().text()
}

fn back(h: &mut Harness) {
    h.app.command(&mut h.root, Command::Back).expect("«Назад» обработан");
    h.deliver();
    h.settle();
}

#[test]
fn settings_search_commands_open_focused_and_refocus_when_already_open() {
    let mut h = at_width(1000.0);
    h.open(h.write_note("a.md", "body"));
    h.focus_editor();
    h.app.command(&mut h.root, Command::OpenSettings).expect("settings command handled");
    h.deliver();
    h.settle();
    assert!(matches!(h.app.popup, Some(Popup::Settings { .. })), "Ctrl/Cmd+, opens settings");
    assert_eq!(
        h.root.focused_widget(),
        Some(dialog(&h).search.id()),
        "the settings search is focused immediately"
    );
    h.type_text("тема");
    h.settle();
    assert_eq!(dialog(&h).query, "тема");

    h.app.command(&mut h.root, Command::FindSetting).expect("find setting handled while open");
    h.deliver();
    h.settle();
    let d = dialog(&h);
    assert_eq!(d.query, "тема", "jumping back to search keeps the query");
    assert_eq!(h.root.focused_widget(), Some(d.search.id()));
}

#[test]
fn compact_find_setting_returns_to_the_list_pane_with_search_focused() {
    let mut h = at_width(360.0);
    h.app.open_settings(&mut h.root);
    h.settle();
    h.open_section(Section::Editor);
    assert!(matches!(&h.app.popup, Some(Popup::Settings { dialog, .. }) if !dialog.listing));
    h.app.command(&mut h.root, Command::FindSetting).expect("find setting handled");
    h.deliver();
    h.settle();
    assert!(matches!(&h.app.popup, Some(Popup::Settings { dialog, .. }) if dialog.listing));
    assert_eq!(h.root.focused_widget(), Some(dialog(&h).search.id()));
}

#[test]
fn wide_settings_search_finds_a_setting_and_opens_its_section() {
    let mut h = opened(1000.0);
    assert!(!dialog(&h).searching());
    focus_search(&mut h);
    h.type_text("анимац");
    h.settle();
    assert_eq!(dialog(&h).query, "анимац");
    assert!(dialog(&h).searching());
    assert!(dialog(&h).hits.iter().any(|hit| hit.section == Section::Ui), "найдены настройки анимаций");
    assert!(!dialog(&h).results.is_empty(), "результаты показаны в правой области");
    assert!(dialog(&h).bindings.is_empty(), "вместо раздела показаны результаты поиска");
    h.snapshot("settings-search.png");

    let result = dialog(&h).results.iter().find(|(_, section)| *section == Section::Ui).expect("результат из раздела интерфейса").0;
    let center = bounds(&h, result).center();
    h.click(center.x, center.y);
    h.settle();
    assert_eq!(h.section(), Some(Section::Ui));
    let d = dialog(&h);
    assert_eq!((d.query.as_str(), d.searching()), ("", false));
    assert!(d.results.is_empty(), "результаты поиска убраны");
    assert!(!d.bindings.is_empty(), "содержимое раздела вернулось");
    assert_eq!(field_text(&h), "", "поле поиска очищено");
}

#[test]
fn search_clear_button_restores_navigation_and_focus() {
    let mut h = opened(1000.0);
    focus_search(&mut h);
    h.type_text("анимац");
    h.settle();
    assert!(!dialog(&h).results.is_empty());
    let clear = dialog(&h).search_clear.id();
    let center = bounds(&h, clear).center();
    h.click(center.x, center.y);
    h.settle();
    let d = dialog(&h);
    assert_eq!((d.query.as_str(), d.searching()), ("", false));
    assert!(!d.nav.is_empty(), "навигация вернулась");
    assert!(d.results.is_empty());
    assert!(d.bindings.len() > 1);
    assert_eq!(field_text(&h), "");
    assert_eq!(h.root.focused_widget(), Some(d.search.id()), "после очистки фокус снова в поиске");
}

#[test]
fn an_empty_search_result_explains_itself() {
    let mut h = opened(1000.0);
    focus_search(&mut h);
    h.type_text("нет такой настройки");
    h.settle();
    let d = dialog(&h);
    assert!(d.hits.is_empty());
    assert!(d.results.is_empty());
    assert!(d.bindings.is_empty());
    let content = texts(h.root.get_widget(d.content.id()).unwrap());
    assert!(
        content.iter().any(|line| line == &crate::i18n::t("settings.search.empty")),
        "пустой результат объясняет, что ничего не найдено: {content:?}"
    );
}

#[test]
fn compact_settings_search_replaces_sections_and_returns_to_navigation() {
    let mut h = opened(360.0);
    focus_search(&mut h);
    h.type_text("анимац");
    h.settle();
    assert!(dialog(&h).nav.is_empty(), "на узком экране поиск заменяет список разделов");
    assert!(!dialog(&h).results.is_empty(), "результаты в списке разделов");
    let result = dialog(&h).results.iter().find(|(_, section)| *section == Section::Ui).expect("результат поиска").0;
    let center = bounds(&h, result).center();
    h.click(center.x, center.y);
    h.settle();
    assert_eq!(h.section(), Some(Section::Ui));
    assert!(!dialog(&h).nav.is_empty(), "после перехода доступна навигация");
    assert!(dialog(&h).results.is_empty());
    assert_eq!(field_text(&h), "");
    back(&mut h);
    assert!(matches!(&h.app.popup, Some(Popup::Settings { dialog, .. }) if dialog.listing), "назад возвращает к списку разделов");
}

#[test]
fn compact_back_clears_search_before_closing_settings() {
    let mut h = opened(360.0);
    focus_search(&mut h);
    h.type_text("анимац");
    h.settle();
    assert!(dialog(&h).searching());
    back(&mut h);
    assert!(matches!(&h.app.popup, Some(Popup::Settings { dialog, .. }) if !dialog.searching()), "первый «Назад» очищает поиск");
    assert!(!dialog(&h).nav.is_empty(), "список разделов вернулся");
    assert_eq!(field_text(&h), "");
    back(&mut h);
    assert!(h.app.popup.is_none(), "второй «Назад» закрывает настройки");
}

#[test]
fn resizing_while_searching_keeps_the_query_and_moves_results() {
    let mut h = opened(1000.0);
    focus_search(&mut h);
    h.type_text("анимац");
    h.settle();
    assert!(!dialog(&h).results.is_empty() && !dialog(&h).nav.is_empty());
    resize(&mut h, 360.0);
    assert_eq!(dialog(&h).query, "анимац", "запрос пережил сужение окна");
    assert!(dialog(&h).nav.is_empty(), "на узком экране результаты заняли список");
    assert!(!dialog(&h).results.is_empty());
    assert_eq!(field_text(&h), "анимац");
    resize(&mut h, 1000.0);
    assert_eq!(dialog(&h).query, "анимац", "запрос пережил расширение окна");
    assert!(!dialog(&h).nav.is_empty(), "на широком экране вернулась навигация");
    assert!(!dialog(&h).results.is_empty());
    assert_eq!(field_text(&h), "анимац");
}
