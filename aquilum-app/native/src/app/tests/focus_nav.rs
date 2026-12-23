use super::*;
use crate::app::note_page::menu::NoteCommand;
use crate::ui::note::{FOCUS_NAV_OPACITY_DEFAULT, FOCUS_NAV_OPACITY_MAX, FOCUS_NAV_OPACITY_MIN};
use crate::ui::tokens::size;
use masonry::core::WidgetId;

fn long_note() -> String {
    let mut body = String::from("# First chapter\n\n");
    for i in 0..18 {
        body.push_str(&format!("First chapter paragraph {i} with enough words to fill the column and make the note scroll further down.\n\n"));
    }
    body.push_str("## Second chapter\n\n");
    for i in 0..18 {
        body.push_str(&format!("Second chapter paragraph {i} with enough words to fill the column and make the note scroll further down.\n\n"));
    }
    body
}

fn focus_harness() -> Harness {
    let mut h = Harness::new();
    let path = h.write_note("guide.md", &long_note());
    h.open(path);
    h.settle();
    h.app.toggle_focus_mode(&mut h.root);
    h.settle();
    h
}

fn bounds(h: &Harness, id: WidgetId) -> masonry::kurbo::Rect {
    h.root.get_widget(id).unwrap().ctx().bounding_box()
}

fn nav_ids(h: &Harness) -> (WidgetId, WidgetId) {
    let ids = h.app.note_ids.as_ref().unwrap();
    (ids.focus_nav.outline, ids.focus_nav.minimap)
}

fn layer_opacity(h: &Harness) -> f64 {
    h.app
        .note_ids
        .as_ref()
        .unwrap()
        .focus_nav
        .layer
        .get(&h.root)
        .unwrap()
        .inner()
        .opacity()
}

#[test]
fn focus_mode_shows_outline_and_minimap_in_the_free_margins_and_navigates() {
    let mut h = focus_harness();
    let (outline, minimap) = nav_ids(&h);
    assert!(
        !h.root.get_widget(outline).unwrap().ctx().is_stashed(),
        "focus outline is visible"
    );
    assert!(
        !h.root.get_widget(minimap).unwrap().ctx().is_stashed(),
        "document map is visible"
    );
    let outline_rect = bounds(&h, outline);
    let map_rect = bounds(&h, minimap);
    let body = bounds(&h, h.app.note_ids.as_ref().unwrap().body.id());
    assert!(
        outline_rect.width() >= size::SIZE_128,
        "outline has a readable width: {outline_rect:?}"
    );
    assert!(
        map_rect.width() >= size::SIZE_48,
        "minimap has a readable width: {map_rect:?}"
    );
    assert!(
        outline_rect.x1 <= body.x0,
        "outline stays in the left margin"
    );
    assert!(map_rect.x0 >= body.x1, "minimap stays in the right margin");

    let second = h.app.text.to_string().find("## Second chapter").unwrap();
    let row_y = outline_rect.y0 + size::SPACE_8 + size::SIZE_24 * 1.5;
    h.click(outline_rect.x0 + outline_rect.width() / 2.0, row_y);
    h.settle();
    h.deliver();
    let caret = h
        .app
        .note_ids
        .as_ref()
        .unwrap()
        .body
        .get(&h.root)
        .unwrap()
        .inner()
        .caret_offset();
    assert!(
        caret >= second && caret <= second + "## Second chapter".len(),
        "outline click jumps to the chapter: {caret}"
    );
    let after_outline = note_offset(&h);
    assert!(after_outline > 0.0, "outline click scrolled the note");

    let map_rect = bounds(&h, minimap);
    h.click(map_rect.center().x, map_rect.y1 - size::SPACE_8);
    h.settle();
    h.deliver();
    assert!(
        note_offset(&h) > after_outline,
        "minimap click seeks further down"
    );
}

#[test]
fn note_menu_toggles_focus_navigators_and_restores_them() {
    let mut h = focus_harness();
    let (outline, minimap) = nav_ids(&h);
    assert!(h.app.interface.focus_mode());
    super::wide::choose(&mut h, NoteCommand::FocusOutline);
    h.settle();
    assert!(!h.app.interface.focus_outline());
    assert!(
        h.root.get_widget(outline).unwrap().ctx().is_stashed(),
        "outline hides from the menu"
    );
    assert!(
        !h.root.get_widget(minimap).unwrap().ctx().is_stashed(),
        "minimap stays visible"
    );
    super::wide::choose(&mut h, NoteCommand::FocusOutline);
    h.settle();
    assert!(h.app.interface.focus_outline());
    assert!(
        !h.root.get_widget(outline).unwrap().ctx().is_stashed(),
        "outline comes back from the menu"
    );

    super::wide::choose(&mut h, NoteCommand::FocusMap);
    h.settle();
    assert!(!h.app.interface.focus_map());
    assert!(
        h.root.get_widget(minimap).unwrap().ctx().is_stashed(),
        "minimap hides from the menu"
    );
    assert!(
        !h.root.get_widget(outline).unwrap().ctx().is_stashed(),
        "outline stays visible"
    );
    h.app.toggle_focus_mode(&mut h.root);
    h.settle();
    assert!(
        h.root.get_widget(outline).unwrap().ctx().is_stashed(),
        "leaving focus mode hides the navigators"
    );
    h.app.toggle_focus_mode(&mut h.root);
    h.settle();
    assert!(
        h.root.get_widget(minimap).unwrap().ctx().is_stashed(),
        "the minimap preference is kept"
    );
    assert!(
        !h.root.get_widget(outline).unwrap().ctx().is_stashed(),
        "the outline preference is kept"
    );
}

#[test]
fn focus_note_menu_has_no_opacity_slider_and_keeps_the_default_navigator_opacity() {
    let mut h = focus_harness();
    assert!(
        (h.app.interface.focus_nav_opacity() - FOCUS_NAV_OPACITY_DEFAULT).abs() < 0.001,
        "navigators keep the subtle default opacity"
    );
    assert!((layer_opacity(&h) - FOCUS_NAV_OPACITY_DEFAULT).abs() < 0.001);
    h.app.open_note_actions_menu(
        &mut h.root,
        masonry::kurbo::Rect::new(10.0, 10.0, 42.0, 42.0),
    );
    let Some(Popup::Menu { commands, .. }) = &h.app.popup else {
        panic!("note actions menu did not open");
    };
    assert!(
        commands
            .iter()
            .any(|command| matches!(command, crate::app::MenuCommand::Note(NoteCommand::FocusOutline | NoteCommand::FocusMap))),
        "the navigator toggles stay in the focus note menu"
    );
    assert_eq!(
        commands
            .iter()
            .filter(|command| matches!(command, crate::app::MenuCommand::Note(NoteCommand::FocusOutline | NoteCommand::FocusMap)))
            .count(),
        2
    );
    h.escape();
    h.settle();
    assert!((layer_opacity(&h) - FOCUS_NAV_OPACITY_DEFAULT).abs() < 0.001);
}

#[test]
fn focus_nav_preferences_default_for_old_profiles_and_persist() {
    let dir = crate::test_dir::tempdir();
    let interface = crate::interface::Interface::load(dir.path());
    assert!(
        interface.focus_outline() && interface.focus_map(),
        "both navigators are on by default"
    );
    assert!(
        (interface.focus_nav_opacity() - FOCUS_NAV_OPACITY_DEFAULT).abs() < 0.001,
        "old profiles get the default navigator opacity"
    );
    let mut interface = interface;
    interface.set_focus_outline(false);
    interface.set_focus_map(false);
    interface.set_focus_nav_opacity(0.01);
    assert!(
        (interface.focus_nav_opacity() - FOCUS_NAV_OPACITY_MIN).abs() < 0.001,
        "opacity is clamped to the slider minimum"
    );
    interface.set_focus_nav_opacity(2.0);
    assert!(
        (interface.focus_nav_opacity() - FOCUS_NAV_OPACITY_MAX).abs() < 0.001,
        "opacity is clamped to full opacity"
    );
    interface.set_focus_nav_opacity(0.55);
    crate::disk::wait();
    let loaded = crate::interface::Interface::load(dir.path());
    assert!(!loaded.focus_outline() && !loaded.focus_map());
    assert!(
        (loaded.focus_nav_opacity() - 0.55).abs() < 0.001,
        "navigator opacity persists"
    );
}
