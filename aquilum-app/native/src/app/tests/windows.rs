use std::sync::Arc;

use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Rect;

use super::*;
use crate::app::WindowCommand;
use crate::ui::keymap::Command;
use crate::ui::menu::MenuChoice;
use crate::window_directory::{WindowDirectory, WindowEntry};

fn directory() -> Arc<WindowDirectory> {
    let directory = Arc::new(WindowDirectory::default());
    directory.set(vec![
        WindowEntry { id: "main".into(), label: "Work".into() },
        WindowEntry { id: "window-2".into(), label: "Personal".into() },
        WindowEntry { id: "window-3".into(), label: "Archive".into() },
    ]);
    directory
}

fn attach(h: &mut Harness) {
    h.app.attach_window_directory(directory());
}

fn rect(h: &Harness, id: WidgetId) -> Rect {
    h.root.get_widget(id).unwrap().ctx().bounding_box()
}

#[test]
fn the_keyboard_cycles_windows_and_wraps() {
    let mut h = Harness::new();
    attach(&mut h);

    let next = h.app.command(&mut h.root, Command::NextWindow).expect("next window");
    assert_eq!(next.window, Some(WindowCommand::Focus("window-2".into())));
    let previous = h.app.command(&mut h.root, Command::PreviousWindow).expect("previous window");
    assert_eq!(previous.window, Some(WindowCommand::Focus("window-3".into())));
}

#[test]
fn a_single_window_has_nothing_to_cycle() {
    let mut h = Harness::new();
    let directory = Arc::new(WindowDirectory::default());
    directory.set(vec![WindowEntry { id: "main".into(), label: "Work".into() }]);
    h.app.attach_window_directory(directory);

    let outcome = h.app.command(&mut h.root, Command::NextWindow).expect("command handled");
    assert_eq!(outcome.window, None);
}

#[test]
fn the_titlebar_menu_lists_each_window_and_focuses_the_chosen_one() {
    let mut h = Harness::new();
    attach(&mut h);
    let button = h.app.chrome.as_ref().unwrap().windows;
    let center = rect(&h, button).center();
    h.click(center.x, center.y);

    let (layer, ids) = match &h.app.popup {
        Some(Popup::WindowsMenu { layer, ids, .. }) => (*layer, ids.clone()),
        _ => panic!("window menu did not open"),
    };
    assert_eq!(
        ids.iter().map(String::as_str).collect::<Vec<_>>(),
        ["main", "window-2", "window-3"],
        "window menu lost a window"
    );

    let choice = ErasedAction::from(Box::new(MenuChoice::Item(1)));
    let outcome = h.app.on_action(&mut h.root, layer, choice);
    assert_eq!(outcome.window, Some(WindowCommand::Focus("window-2".into())));
    assert!(h.app.popup.is_none(), "window menu stayed open after a choice");
}
