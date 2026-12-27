use masonry::core::WidgetId;
use masonry::kurbo::{Insets, Rect};

use super::*;
use crate::interface::{Side, WidthClass, drawer_width};
use crate::ui::keymap::Command;
use crate::ui::tokens::size;
use crate::ui::widgets::Pressed;

pub(super) fn at_width(width: f64) -> Harness {
    let mut h = Harness::new();
    resize(&mut h, width);
    h
}

pub(super) fn resize(h: &mut Harness, width: f64) {
    resize_to(h, width, H);
}

pub(super) fn resize_to(h: &mut Harness, width: f64, height: u32) {
    h.root.handle_window_event(masonry::core::WindowEvent::Resize(PhysicalSize::new(width as u32, height)));
    h.app.window_resized(&mut h.root, Size::new(width, f64::from(height)));
    h.settle();
}

pub(super) fn bounds(h: &Harness, id: WidgetId) -> Rect {
    h.root.get_widget(id).unwrap().ctx().bounding_box()
}

pub(super) fn hidden(h: &Harness, id: WidgetId) -> bool {
    h.root.get_widget(id).unwrap().ctx().is_stashed()
}

fn ids(h: &Harness) -> (WidgetId, WidgetId, WidgetId, WidgetId) {
    let chrome = h.app.chrome.as_ref().unwrap();
    (chrome.drawer, chrome.sidebar.id(), chrome.panel.id(), chrome.scrim)
}

fn press(h: &mut Harness, id: impl Fn(&crate::ui::Chrome) -> WidgetId) {
    let id = id(h.app.chrome.as_ref().unwrap());
    h.act(id, Pressed);
    h.settle();
}

#[test]
fn width_classes_follow_material_breakpoints() {
    let classes: Vec<_> = [360.0, 599.0, 600.0, 839.0, 840.0, 900.0, 1400.0].into_iter().map(WidthClass::of).collect();
    use WidthClass::{Compact, Expanded, Medium};
    assert_eq!(classes, [Compact, Compact, Medium, Medium, Expanded, Expanded, Expanded]);
}

#[test]
fn every_width_shows_its_own_layout() {
    for width in [360.0, 600.0, 900.0, 1400.0] {
        let h = at_width(width);
        let compact = width < 600.0;
        let (drawer, sidebar, panel, scrim) = ids(&h);
        assert_eq!(h.app.compact(), compact, "{width}: класс ширины");
        assert_eq!(hidden(&h, drawer), !compact, "{width}: кнопка шторки");
        assert_eq!(hidden(&h, sidebar), compact, "{width}: дерево файлов");
        assert_eq!(hidden(&h, panel), compact, "{width}: правая панель");
        assert!(hidden(&h, scrim), "{width}: затемнение без шторки");
        let chrome = h.app.chrome.as_ref().unwrap();
        let (strip, select) = (chrome.tab_strip.id(), chrome.tab_select.id());
        assert_eq!((hidden(&h, strip), hidden(&h, select), hidden(&h, chrome.tab_list)), (compact, !compact, compact), "{width}: на телефоне поле выбора вместо полосы вкладок");
        assert_eq!(hidden(&h, chrome.windows), compact, "{width}: переключатель окон на телефоне скрыт");
        let tabs = bounds(&h, if compact { select } else { strip });
        assert!(tabs.x1 <= width && tabs.width() > 0.0, "{width}: вкладки {tabs:?}");
        if !compact {
            assert_eq!(bounds(&h, sidebar).x0, size::SIDEBAR_RAIL_WIDTH, "{width}: дерево сразу за полосой значков");
        }
    }
}

#[test]
fn drawer_slides_over_the_note_and_closes_by_tap_outside() {
    let mut h = at_width(360.0);
    let (_, sidebar, _, scrim) = ids(&h);
    press(&mut h, |c| c.drawer);
    assert_eq!(h.app.interface.screen().drawer, Some(Side::Sidebar));
    assert!(!hidden(&h, sidebar) && !hidden(&h, scrim));
    let tree = bounds(&h, sidebar);
    assert_eq!((tree.x0, tree.width()), (size::SIDEBAR_RAIL_WIDTH, drawer_width(360.0, Side::Sidebar)), "шторка у левого края");
    assert_eq!(bounds(&h, scrim).width(), 360.0, "затемнение на всё окно");
    h.click(350.0, 300.0);
    h.settle();
    assert_eq!(h.app.interface.screen().drawer, None, "тап вне шторки закрывает её");
    assert!(hidden(&h, sidebar) && hidden(&h, scrim));
    assert!(h.app.interface.sidebar_open(), "настройка ПК не тронута");
}

#[test]
fn opening_a_note_or_the_rail_toggle_closes_the_drawer() {
    let mut h = at_width(360.0);
    std::fs::write(h.vault.path().join("b.md"), "второй").unwrap();
    press(&mut h, |c| c.drawer);
    assert!(h.open(h.vault.path().join("b.md")));
    assert_eq!(h.app.interface.screen().drawer, None, "заметка открыта — шторка закрыта");
    press(&mut h, |c| c.drawer);
    assert!(h.open(h.vault.path().join("b.md")));
    assert_eq!(h.app.interface.screen().drawer, None, "та же заметка — шторка всё равно закрыта");
    press(&mut h, |c| c.drawer);
    h.app.open_graph(&mut h.root);
    assert_eq!(h.app.interface.screen().drawer, None, "граф открыт — шторка закрыта");
    press(&mut h, |c| c.drawer);
    press(&mut h, |c| c.toggle_sidebar);
    assert_eq!(h.app.interface.screen().drawer, None, "кнопка в полосе значков закрывает шторку");
    assert!(h.app.interface.sidebar_open());
}

#[test]
fn right_panel_is_a_drawer_on_a_phone() {
    let mut h = at_width(360.0);
    let (_, _, panel, _) = ids(&h);
    press(&mut h, |c| c.panel_toggle);
    assert_eq!(h.app.interface.screen().drawer, Some(Side::Panel));
    let rect = bounds(&h, panel);
    assert_eq!((rect.x0, rect.x1), (360.0 - drawer_width(360.0, Side::Panel), 360.0), "правая шторка у правого края");
    assert!(h.app.interface.right_open(), "настройка правой панели на ПК не тронута");
    press(&mut h, |c| c.scrim);
    assert!(hidden(&h, panel));
}

#[test]
fn back_closes_the_top_element_then_walks_history() {
    let mut h = at_width(360.0);
    std::fs::write(h.vault.path().join("b.md"), "второй").unwrap();
    let (a, b) = (h.vault.path().join("a.md"), h.vault.path().join("b.md"));
    assert!(h.open(a.clone()) && h.open(b));
    press(&mut h, |c| c.drawer);
    h.app.open_search(&mut h.root);
    let back = |h: &mut Harness| {
        h.app.command(&mut h.root, Command::Back).expect("«Назад» обработан");
        h.deliver();
        h.settle();
    };
    back(&mut h);
    assert!(h.app.popup.is_none(), "сначала закрыт поиск");
    assert_eq!(h.app.interface.screen().drawer, Some(Side::Sidebar), "шторка ещё открыта");
    back(&mut h);
    assert_eq!(h.app.interface.screen().drawer, None, "потом шторка");
    back(&mut h);
    assert_eq!(h.app.tabs.active().path(), Some(a.as_path()), "потом история заметок");
    h.app.open_settings(&mut h.root);
    back(&mut h);
    assert!(h.app.popup.is_none(), "настройки закрываются «Назад»");
}

#[test]
fn a_phone_opens_settings_as_a_list_and_a_named_section_directly() {
    use crate::ui::settings::{Pane, schema::Section};
    let mut h = at_width(360.0);
    let pane = |h: &Harness| match &h.app.popup { Some(Popup::Settings { dialog, .. }) => Some((dialog.pane(), dialog.section)), _ => None };
    h.app.open_settings(&mut h.root);
    assert!(matches!(pane(&h), Some((Pane::List, _))), "общий вход — список разделов");
    h.app.command(&mut h.root, Command::Back).expect("«Назад» обработан");
    h.deliver();
    assert!(h.app.popup.is_none());
    h.enable_speech();
    h.app.show_settings(&mut h.root, Section::Dictation);
    assert!(matches!(pane(&h), Some((Pane::Detail, Section::Plugins))), "переход к настройкам плагина — сразу страница плагина в разделе «Плагины»");
}

#[test]
fn back_closes_menus_like_their_own_dismissal() {
    let mut h = at_width(360.0);
    let folder = h.vault.path().to_path_buf();
    h.app.open_file_menu(&mut h.root, vec![folder.clone()], folder, true, masonry::kurbo::Point::new(100.0, 100.0), None);
    let [_, _, sort, _] = h.app.tree.toolbar_ids().unwrap();
    for open in [None, Some(sort)] {
        if let Some(button) = open {
            h.app.open_sort_menu(&mut h.root, button);
        }
        let layer = match &h.app.popup {
            Some(Popup::FileMenu { layer, .. } | Popup::SortMenu { layer, .. }) => *layer,
            _ => panic!("меню не открыто"),
        };
        h.app.command(&mut h.root, Command::Back).expect("«Назад» обработан");
        assert!(h.app.popup.is_none(), "меню закрыто");
        assert!(h.root.get_widget(layer).is_none(), "слой меню убран");
    }
}

#[test]
fn hidden_compact_controls_are_stashed_and_refuse_focus() {
    let mut h = at_width(360.0);
    assert!(h.open(h.vault.path().join("a.md")));
    h.settle();
    let chrome = h.app.chrome.as_ref().unwrap();
    let (list, windows) = (chrome.tab_list, chrome.windows);
    for (what, id) in [("tab list", list), ("window list", windows)] {
        assert!(hidden(&h, id), "{what} should be stashed in the compact layout");
        h.root.focus_on(Some(id));
        assert_ne!(h.root.focused_widget(), Some(id), "hidden {what} took focus");
    }
    let focus = h.app.note_ids.as_ref().unwrap().capsule.desktop_focus;
    assert!(hidden(&h, focus), "the focus-mode button should be stashed in the compact layout");
    h.root.focus_on(Some(focus));
    assert_ne!(h.root.focused_widget(), Some(focus), "hidden focus-mode button took focus");

    resize(&mut h, 1000.0);
    h.settle();
    let chrome = h.app.chrome.as_ref().unwrap();
    let list = chrome.tab_list;
    assert!(!hidden(&h, list));
    h.root.focus_on(Some(list));
    assert_eq!(h.root.focused_widget(), Some(list));
    let focus = h.app.note_ids.as_ref().unwrap().capsule.desktop_focus;
    assert!(!hidden(&h, focus));
    h.root.focus_on(Some(focus));
    assert_eq!(h.root.focused_widget(), Some(focus));
}

#[test]
fn compact_search_dialog_hides_desktop_key_hints() {
    let escape = crate::ui::keymap::label(crate::ui::keymap::Scope::Dialog, crate::ui::keymap::Command::Close);
    let mut h = at_width(360.0);
    h.app.open_search(&mut h.root);
    h.settle();
    let Some(Popup::Search(state)) = &h.app.popup else { panic!("search dialog is not open") };
    let layer = state.layer;
    let shown = texts(h.root.get_widget(layer).unwrap());
    assert!(
        !shown.contains(&escape) && !shown.contains(&crate::i18n::t("search.navigate")),
        "compact search footer hides desktop key hints: {shown:?}"
    );
}

#[test]
fn switching_classes_keeps_desktop_preferences() {
    let mut h = Harness::new();
    let (_, sidebar, panel, _) = ids(&h);
    assert!(!hidden(&h, sidebar) && !hidden(&h, panel));
    resize(&mut h, 360.0);
    press(&mut h, |c| c.drawer);
    resize(&mut h, 1000.0);
    assert_eq!(h.app.interface.screen().drawer, None, "смена класса закрывает шторку");
    assert!(!h.app.compact() && !hidden(&h, sidebar) && !hidden(&h, panel), "панели ПК вернулись");
    assert_eq!(bounds(&h, sidebar).x0, size::SIDEBAR_RAIL_WIDTH);
}

#[test]
fn right_panel_modes_wrap_inside_the_header_without_clipping() {
    let h = Harness::new();
    let chrome = h.app.chrome.as_ref().unwrap();
    let panel = bounds(&h, chrome.panel.id());
    let usable_right = panel.x1 - crate::ui::controls_width() + 0.5;
    assert!(chrome.panel_parts.modes.len() >= 7);
    for (handle, mode) in &chrome.panel_parts.modes {
        let rect = bounds(&h, handle.id());
        assert!(!hidden(&h, handle.id()), "{mode:?} must stay visible");
        assert!(
            rect.x0 >= panel.x0 && rect.x1 <= usable_right,
            "{mode:?} is clipped by the window controls: {rect:?} over {:?}..={usable_right}",
            panel.x0
        );
        assert!(rect.y0 >= panel.y0 && rect.height() > 0.0, "{mode:?} is outside the panel header");
    }
}

#[test]
fn safe_area_keeps_the_layout_clear_of_system_bars() {
    let mut h = at_width(360.0);
    h.app.fit_window(&mut h.root, h.app.window, Insets::new(0.0, 24.0, 0.0, 48.0));
    h.settle();
    let chrome = h.app.chrome.as_ref().unwrap();
    let (strip, pages, bar) = (bounds(&h, chrome.tab_strip.id()), bounds(&h, chrome.pages.id()), bounds(&h, chrome.statusbar));
    assert!(strip.y0 >= 24.0, "заголовок под строкой состояния: {strip:?}");
    assert_eq!(pages.y1, bar.y0, "the page area ends above the plugin statusbar");
    assert_eq!(bar.y1, f64::from(H) - 48.0, "низ над панелью навигации и клавиатурой");
    resize(&mut h, 900.0);
    h.app.fit_window(&mut h.root, h.app.window, Insets::new(30.0, 0.0, 0.0, 0.0));
    h.settle();
    let rail = bounds(&h, h.app.chrome.as_ref().unwrap().rail.id());
    assert_eq!(rail.x0, 30.0, "полоса значков правее выреза камеры");
}
