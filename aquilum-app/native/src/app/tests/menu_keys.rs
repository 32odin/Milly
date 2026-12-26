use std::sync::Arc;

use masonry::core::keyboard::{Key, Modifiers, NamedKey};
use masonry::kurbo::Point;

use super::*;
use crate::app::WindowCommand;
use crate::ui::file_tree::Sort;
use crate::ui::settings::Binding;
use crate::window_directory::{WindowDirectory, WindowEntry};

fn key(h: &mut Harness, named: NamedKey) -> Outcome {
    h.key(Key::Named(named), Modifiers::empty())
}

fn open_tabs(h: &mut Harness, count: usize) {
    let vault = h.vault.path().to_path_buf();
    for i in 0..count {
        let path = vault.join(format!("note-{i:02}.md"));
        std::fs::write(&path, "text").unwrap();
        h.app.open_in(&mut h.root, path, true);
    }
    h.settle();
}

#[test]
fn file_menu_moves_with_arrows_and_opens_the_chosen_command() {
    let mut h = Harness::new();
    let note = h.write_note("note.md", "text");
    h.app.open_file_menu(&mut h.root, vec![note.clone()], note, false, Point::new(300.0, 200.0), None);
    assert!(matches!(h.app.popup, Some(Popup::FileMenu { .. })));
    for _ in 0..8 {
        key(&mut h, NamedKey::ArrowDown);
    }
    key(&mut h, NamedKey::Enter);
    assert!(matches!(h.app.popup, Some(Popup::Confirm(..))), "Enter on Delete must open its confirmation");
}

#[test]
fn sort_menu_moves_with_arrows_and_enter_picks_the_sort() {
    let mut h = Harness::new();
    let [_, _, sort, _] = h.app.tree.toolbar_ids().expect("tree toolbar");
    h.app.open_sort_menu(&mut h.root, sort);
    assert!(matches!(h.app.popup, Some(Popup::SortMenu { .. })));
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::Enter);
    assert!(h.app.popup.is_none(), "sort menu stayed open");
    assert_eq!(h.app.tree.sort(), Sort::ALL[1]);
}

#[test]
fn tab_menu_moves_with_arrows_and_enter_picks_a_tab() {
    let mut h = Harness::new();
    open_tabs(&mut h, 3);
    let button = h.app.chrome.as_ref().unwrap().tab_list;
    let center = h.root.get_widget(button).unwrap().ctx().bounding_box().center();
    h.click(center.x, center.y);
    assert!(matches!(h.app.popup, Some(Popup::TabsMenu { .. })));
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::Enter);
    assert!(h.app.popup.is_none(), "tab menu stayed open");
    assert_eq!(h.app.tabs.active_index(), 1);
}

#[test]
fn windows_menu_moves_with_arrows_and_enter_focuses_the_chosen_window() {
    let mut h = Harness::new();
    let directory = Arc::new(WindowDirectory::default());
    directory.set(vec![
        WindowEntry { id: "main".into(), label: "Work".into(), path: None },
        WindowEntry { id: "window-2".into(), label: "Personal".into(), path: None },
    ]);
    h.app.attach_window_directory(directory);
    let button = h.app.chrome.as_ref().unwrap().windows;
    let center = h.root.get_widget(button).unwrap().ctx().bounding_box().center();
    h.click(center.x, center.y);
    assert!(matches!(h.app.popup, Some(Popup::WindowsMenu { .. })));
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::ArrowDown);
    let outcome = key(&mut h, NamedKey::Enter);
    assert_eq!(outcome.window, Some(WindowCommand::Focus("window-2".into())));
    assert!(h.app.popup.is_none(), "window menu stayed open");
}

#[test]
fn settings_dropdown_menu_moves_with_arrows_and_enter() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    h.open_section(Section::History);
    let retention = h.binding("history retention", |b| matches!(b, Binding::Dropdown { .. }));
    let center = h.root.get_widget(retention).unwrap().ctx().bounding_box().center();
    h.click(center.x, center.y);
    assert!(h.menu_open());
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::Enter);
    assert!(!h.menu_open(), "settings menu stayed open");
    assert_eq!(h.config().history.retention_days, 30);
}

#[test]
fn escape_still_closes_an_arrow_navigable_menu() {
    let mut h = Harness::new();
    let note = h.write_note("note.md", "text");
    h.app.open_file_menu(&mut h.root, vec![note.clone()], note, false, Point::new(300.0, 200.0), None);
    key(&mut h, NamedKey::ArrowDown);
    key(&mut h, NamedKey::Escape);
    assert!(h.app.popup.is_none(), "Escape did not close the menu");
}
