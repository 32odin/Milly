use masonry::app::{RenderRoot, RenderRootSignal};
use masonry::core::keyboard::{Key, Modifiers, NamedKey};
use masonry::core::{PointerEvent, Widget, WidgetRef};
use masonry::kurbo::{Axis, Point, Rect, Size};

use super::item::MenuItem;
use super::{Entry, Menu, MenuChoice};
use crate::ui::tokens::size;
use crate::ui::widgets::{Rule, beside};

fn rows(divided: bool) -> Vec<(f64, bool)> {
    let entries = [Entry::new("Отменить"), Entry::new("Копировать").divided(divided)];
    let mut root = RenderRoot::new(Menu::entries("меню", &entries).erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let mut list: WidgetRef<'_, dyn Widget> = root.get_layer_root(0);
    while list.children().len() == 1 {
        list = list.children()[0];
    }
    list.children().iter().map(|child| (child.ctx().bounding_box().y0, child.downcast::<Rule>().is_some())).collect()
}

#[test]
fn a_menu_stays_inside_the_safe_area() {
    let (area, menu) = (Rect::new(0.0, 40.0, 360.0, 700.0), Size::new(180.0, 140.0));
    assert_eq!(beside(Rect::new(300.0, 0.0, 340.0, 20.0), menu, area, Axis::Vertical, false), (Point::new(172.0, 48.0), 140.0), "под строкой состояния и у правого края");
    assert_eq!(beside(Rect::new(10.0, 650.0, 60.0, 670.0), menu, area, Axis::Vertical, false), (Point::new(10.0, 506.0), 140.0), "у нижнего края — над выделением");
    assert_eq!(beside(Rect::new(10.0, 100.0, 60.0, 120.0), menu, area, Axis::Vertical, false), (Point::new(10.0, 124.0), 140.0), "под выделением");
}

#[test]
fn a_tall_menu_scrolls_on_the_roomier_side_and_never_covers_the_trigger() {
    let (area, menu) = (Rect::new(0.0, 40.0, 360.0, 400.0), Size::new(180.0, 500.0));
    for trigger in [Rect::new(10.0, 150.0, 60.0, 170.0), Rect::new(10.0, 250.0, 60.0, 270.0)] {
        let (at, height) = beside(trigger, menu, area, Axis::Vertical, false);
        let placed = Rect::from_origin_size(at, Size::new(menu.width, height));
        assert!(placed.y1 <= trigger.y0 || placed.y0 >= trigger.y1, "меню накрыло строку {trigger:?}: {placed:?}");
        assert!(placed.y0 >= area.y0 && placed.y1 <= area.y1, "меню вышло за область: {placed:?}");
        assert!(height < menu.height && height >= (trigger.y0 - area.y0).max(area.y1 - trigger.y1) - size::SPACE_4 - size::SPACE_8 - 1.0, "высота не по большей стороне: {height}");
    }
}

#[test]
fn a_divider_separates_groups_by_its_own_height() {
    let plain = rows(false);
    let divided = rows(true);
    assert_eq!(divided.iter().map(|&(_, rule)| rule).collect::<Vec<_>>(), [false, true, false], "линия между пунктами");
    let shift = divided[2].0 - plain[1].0;
    assert!((shift - (size::BORDER_1 + 2.0 * size::SPACE_4 + size::GAP_XS)).abs() < 0.5, "второй пункт сдвинут на {shift}");
}

fn frame(widget: WidgetRef<'_, dyn Widget>) -> Rect {
    widget.ctx().border_box() + widget.ctx().window_transform().translation()
}

#[test]
fn items_sit_four_pixels_inside_the_menu_and_layers_keep_fractional_positions() {
    let entries = [Entry::new("Копировать"), Entry::new("Вставить")];
    let mut root = RenderRoot::new(Menu::entries("меню", &entries).erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let menu = root.get_layer_root(0);
    let mut list = menu;
    while list.children().len() == 1 {
        list = list.children()[0];
    }
    let (outer, item) = (frame(menu), frame(list.children()[0]));
    assert_eq!((item.x0 - outer.x0, item.y0 - outer.y0, outer.x1 - item.x1), (size::PADDING_2XS, size::PADDING_2XS, size::PADDING_2XS));
    let at = Point::new(10.25, 20.5);
    root.add_layer(Menu::entries("слой", &entries), at);
    let _ = root.redraw();
    assert_eq!(root.get_layer_root(1).ctx().window_transform().translation().to_point(), at, "слой округлён до целого пикселя");
}

fn count<W: Widget + masonry::core::FromDynWidget + ?Sized>(widget: WidgetRef<'_, dyn Widget>) -> usize {
    usize::from(widget.downcast::<W>().is_some()) + widget.children().into_iter().map(count::<W>).sum::<usize>()
}

#[test]
fn a_searchable_menu_filters_its_items_moves_with_arrows_and_keeps_the_indices() {
    let entries = [Entry::new("Копировать"), Entry::new("Вставить").divided(true), Entry::new("Как текст вставить")];
    let menu = Menu::searchable("меню", &entries, "Найти");
    let (layer, field) = (menu.id(), menu.widget.search_field());
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let shown = |root: &RenderRoot| (count::<MenuItem>(root.get_layer_root(0)), count::<Rule>(root.get_layer_root(0)));
    assert!(field.is_some_and(|field| root.has_widget(field)), "нет поля поиска");
    assert_eq!((shown(&root), Menu::chosen(&root, layer)), ((3, 2), Some(0)), "все пункты, линия группы и линия под полем");
    Menu::search(&mut root, layer, "ВСТА");
    let _ = root.redraw();
    assert_eq!((shown(&root), Menu::chosen(&root, layer)), ((2, 1), Some(1)), "совпадение с начала идёт первым, линии группы нет");
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(2));
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(1), "стрелка идёт по кругу");
    Menu::search(&mut root, layer, "щщщ");
    let _ = root.redraw();
    assert_eq!((shown(&root), Menu::chosen(&root, layer)), ((0, 1), None));
    Menu::search(&mut root, layer, "");
    let _ = root.redraw();
    assert_eq!(shown(&root), (3, 2), "пустой запрос возвращает все пункты и группы");
}

#[test]
fn searchable_menus_skip_disabled_matches_and_highlight_the_chosen_row() {
    let entries = [Entry::new("Rename"), Entry::new("Delete").disabled(true), Entry::new("Duplicate")];
    let menu = Menu::searchable("Menu", &entries, "Search");
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let current = |root: &RenderRoot| {
        let mut found = Vec::new();
        fn walk(widget: WidgetRef<'_, dyn Widget>, found: &mut Vec<bool>) {
            if let Some(item) = widget.downcast::<MenuItem>() {
                found.push(item.inner().current);
            }
            widget.children().into_iter().for_each(|child| walk(child, found));
        }
        walk(root.get_layer_root(0), &mut found);
        found
    };
    Menu::search(&mut root, layer, "e");
    let _ = root.redraw();
    assert_eq!(Menu::chosen(&root, layer), Some(0));
    assert_eq!(current(&root), [true, false, false], "the first matching row is highlighted immediately");
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(2), "keyboard navigation skips the disabled match");
    assert_eq!(current(&root), [false, false, true]);
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(0), "navigation wraps over selectable rows only");
    Menu::search(&mut root, layer, "del");
    let _ = root.redraw();
    assert_eq!(Menu::chosen(&root, layer), None, "a query matching only disabled rows has no Enter target");
    assert_eq!(current(&root), [false], "no invisible highlight is left behind");
}

#[test]
fn submenu_tops_follow_actual_menu_item_positions() {
    let entries = [Entry::new("One"), Entry::new("Two").divided(true), Entry::new("More").submenu()];
    let swatches = [super::Swatch { label: "Red", color: None, icon: None }];
    let sub = super::Submenu { at: 2, items: &swatches, checked: 0, columns: 1, search: None };
    let menu = Menu::with_submenus("Menu", &entries, std::slice::from_ref(&sub));
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let top = root.get_widget(layer).unwrap().downcast::<Menu>().unwrap().inner().subs[0].top;
    let mut item_top = None;
    fn walk(widget: WidgetRef<'_, dyn Widget>, item_top: &mut Option<f64>) {
        if let Some(item) = widget.downcast::<MenuItem>() {
            if item.inner().index() == 2 {
                *item_top = Some(frame(widget).y0);
            }
        }
        widget.children().into_iter().for_each(|child| walk(child, item_top));
    }
    walk(root.get_layer_root(0), &mut item_top);
    let item_top = item_top.expect("submenu row laid out");
    let menu_top = frame(root.get_layer_root(0)).y0;
    assert!((top - (item_top - menu_top)).abs() < 1.0, "submenu top {top} should match row top {}", item_top - menu_top);
}

#[test]
fn any_menu_can_highlight_the_item_the_keys_point_at() {
    let menu = Menu::new("меню", &["Один", "Два", "Три"]);
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let current = |root: &RenderRoot| {
        let mut found = Vec::new();
        fn walk(widget: WidgetRef<'_, dyn Widget>, found: &mut Vec<bool>) {
            if let Some(item) = widget.downcast::<MenuItem>() {
                found.push(item.inner().current);
            }
            widget.children().into_iter().for_each(|child| walk(child, found));
        }
        walk(root.get_layer_root(0), &mut found);
        found
    };
    assert_eq!(current(&root), [false, false, false]);
    Menu::point(&mut root, layer, 2);
    assert_eq!(current(&root), [false, false, true]);
    Menu::point(&mut root, layer, 0);
    assert_eq!(current(&root), [true, false, false]);
}

#[test]
fn menu_item_highlight_animates_with_motion_tokens_and_finishes_when_motion_is_off() {
    use std::time::Duration;

    let menu = Menu::new("Меню", &["Первая", "Вторая"]);
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    let highlight = |root: &RenderRoot| {
        let mut value = None;
        fn walk(widget: WidgetRef<'_, dyn Widget>, value: &mut Option<f64>) {
            if value.is_none()
                && let Some(item) = widget.downcast::<MenuItem>()
            {
                *value = Some(item.inner().highlight());
            }
            widget.children().into_iter().for_each(|child| walk(child, value));
        }
        walk(root.get_layer_root(0), &mut value);
        value.expect("menu item")
    };
    assert_eq!(highlight(&root), 0.0);
    Menu::point(&mut root, layer, 0);
    assert_eq!(highlight(&root), 0.0, "highlight starts from zero before the first animation frame");
    root.handle_window_event(masonry::core::WindowEvent::AnimFrame(Duration::from_millis(16)));
    let _ = root.redraw();
    let mid = highlight(&root);
    assert!(mid > 0.0 && mid < 1.0, "highlight should be mid-transition: {mid}");
    crate::ui::motion::set(false);
    let _ = root.redraw();
    assert_eq!(highlight(&root), 1.0, "motion off finishes the highlight immediately");
    crate::ui::motion::set(true);
}

#[test]
fn plain_menus_move_their_highlight_with_arrows_and_skip_disabled_items() {
    let entries = [Entry::new("Один"), Entry::new("Нельзя").disabled(true), Entry::new("Три")];
    let menu = Menu::entries("меню", &entries);
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(300, 300, 1.0));
    let _ = root.redraw();
    assert_eq!(Menu::chosen(&root, layer), None);
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(0));
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(2), "disabled item must be skipped");
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(0));
    Menu::step(&mut root, layer, false);
    assert_eq!(Menu::chosen(&root, layer), Some(2));
    let current = |root: &RenderRoot| {
        let mut found = Vec::new();
        fn walk(widget: WidgetRef<'_, dyn Widget>, found: &mut Vec<bool>) {
            if let Some(item) = widget.downcast::<MenuItem>() {
                found.push(item.inner().current);
            }
            widget.children().into_iter().for_each(|child| walk(child, found));
        }
        walk(root.get_layer_root(0), &mut found);
        found
    };
    assert_eq!(current(&root), [false, false, true]);
}

#[test]
fn offered_items_mark_what_was_typed() {
    let labels = ["Проект Альфа", "Альфа", "Бета"];
    let menu = Menu::offered("подсказки", &labels, "АЛЬФ", Rule::separator().id());
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(400, 300, 1.0));
    let _ = root.redraw();
    let mut marked = Vec::new();
    fn walk(widget: WidgetRef<'_, dyn Widget>, marked: &mut Vec<Option<std::ops::Range<usize>>>) {
        if let Some(item) = widget.downcast::<MenuItem>() {
            marked.push(item.inner().found.clone());
        }
        widget.children().into_iter().for_each(|child| walk(child, marked));
    }
    walk(root.get_layer_root(0), &mut marked);
    let marked: Vec<Option<&str>> = marked.into_iter().zip(labels).map(|(found, label)| found.map(|found| &label[found])).collect();
    assert_eq!(marked, [Some("Альф"), Some("Альф"), None]);
}

#[test]
fn a_searchable_menu_is_wide_enough_for_its_hint() {
    let width = |hint: &str| {
        let entries = [Entry::new("Дата")];
        let mut root = RenderRoot::new(Menu::entries("основа", &entries).erased(), |_| {}, crate::test_dir::options(600, 300, 1.0));
        root.add_layer(Menu::searchable("меню", &entries, hint), Point::ZERO);
        let _ = root.redraw();
        root.get_layer_root(1).ctx().bounding_box().width()
    };
    let (short, long) = (width("Найти"), width("Найти команду с очень длинной подсказкой"));
    assert!(long > short + 150.0, "меню не расширилось под подсказку: {short} и {long}");
}

#[test]
fn entries_can_carry_color_swatches_into_menu_rows() {
    let theme = crate::ui::theme::current();
    let entries = [Entry::new("Red").swatch(theme.highlight_red), Entry::new("Blue").swatch(theme.highlight_blue)];
    let menu = Menu::entries("Highlight", &entries);
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(360, 300, 1.0));
    let _ = root.redraw();
    assert_eq!(Menu::swatches(&root, layer), [Some(theme.highlight_red), Some(theme.highlight_blue)]);
}

#[test]
fn entries_render_shortcuts_checked_marks_and_compact_menu_rows() {
    let entries = [
        Entry::new("Копировать").shortcut("Ctrl+C").checked(true),
        Entry::new("Вставить").shortcut("Ctrl+V").checked(false),
    ];
    let menu = Menu::entries("меню", &entries);
    let layer = menu.id();
    let mut root = RenderRoot::new(menu.erased(), |_| {}, crate::test_dir::options(360, 300, 1.0));
    let _ = root.redraw();
    let mut items = Vec::new();
    fn walk(widget: WidgetRef<'_, dyn Widget>, items: &mut Vec<(f64, bool, Option<String>)>) {
        if let Some(item) = widget.downcast::<MenuItem>() {
            items.push((item.ctx().bounding_box().height(), item.inner().checked(), item.inner().shortcut().map(str::to_owned)));
        }
        widget.children().into_iter().for_each(|child| walk(child, items));
    }
    walk(root.get_layer_root(0), &mut items);
    assert_eq!(items, [(28.0, true, Some("Ctrl+C".into())), (28.0, false, Some("Ctrl+V".into()))], "menu rows are 28px and keep shortcut/checked data");
    assert_eq!(size::MENU_ROW_HEIGHT, 28.0);
    assert_eq!(size::SUGGEST_ROW_HEIGHT, 28.0);
    assert!(Menu::chosen(&root, layer).is_none());
}

#[test]
fn menu_slider_rows_take_pointer_and_keyboard_input_without_being_selected_as_items() {
    let _theme = crate::ui::theme::test_lock();
    let entries = [Entry::new("Opacity").slider(0.5, 0.2, 1.0, 0.05), Entry::new("Done")];
    let menu = Menu::entries("demo", &entries);
    let layer = menu.id();
    let (mut root, signals) = crate::test_dir::watched(menu.erased(), 320, 220);
    let _ = root.redraw();
    let frame = Menu::slider_bounds(&root, layer).expect("slider row");
    let x0 = frame.x0 + size::SIZE_12 / 2.0;
    let x1 = frame.x1 - size::SIZE_12 / 2.0;
    let x = x0 + (x1 - x0) * 0.75;
    let mut state = crate::test_dir::pointer_at(x, frame.center().y, 1.0);
    root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, state.clone()));
    root.handle_pointer_event(PointerEvent::Down(crate::test_dir::primary(state.clone())));
    state.buttons.remove(masonry::core::PointerButton::Primary);
    root.handle_pointer_event(PointerEvent::Up(crate::test_dir::primary(state)));
    let _ = root.redraw();
    let slides = |signals: &crate::test_dir::Signals| -> Vec<(usize, f64)> {
        std::mem::take(&mut *signals.borrow_mut())
            .into_iter()
            .filter_map(|signal| match signal {
                RenderRootSignal::Action(action, _) => action.downcast_ref::<MenuChoice>().and_then(|choice| match choice {
                    MenuChoice::Slide(index, value) => Some((*index, *value)),
                    _ => None,
                }),
                _ => None,
            })
            .collect()
    };
    let clicked = slides(&signals);
    assert!(clicked.iter().any(|&(index, value)| index == 0 && (value - 0.8).abs() < 0.001), "clicking the track emits the snapped value: {clicked:?}");
    assert_eq!(Menu::chosen(&root, layer), None);
    Menu::step(&mut root, layer, true);
    assert_eq!(Menu::chosen(&root, layer), Some(1), "keyboard navigation skips the slider row");

    crate::test_dir::key(&mut root, Key::Named(NamedKey::ArrowLeft), Modifiers::empty());
    let _ = root.redraw();
    let keyed = slides(&signals);
    assert!(keyed.iter().any(|&(index, value)| index == 0 && (value - 0.75).abs() < 0.001), "left arrow decreases the slider: {keyed:?}");
}
