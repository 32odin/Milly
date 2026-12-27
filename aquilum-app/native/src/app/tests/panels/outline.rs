use super::*;
use crate::links::{Mode, Target};
use crate::ui::widgets::Pressed;

pub(super) fn mode_button(h: &Harness, mode: Mode) -> masonry::core::WidgetId {
    h.app.chrome.as_ref().unwrap().panel_parts.modes.iter().find(|(_, m)| *m == mode).unwrap().0.id()
}

#[test]
fn a_loose_note_gets_an_outline_from_its_folder_scope() {
    let mut h = Harness::new();
    h.app.workspace.root = crate::workspace::Root::Empty;
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Свободная.md");
    std::fs::write(&path, "# Глава\nтекст\n## Раздел\n").unwrap();
    h.app.on_picked(&mut h.root, crate::app::book::Picked::OpenFile(path));
    h.parked();

    h.send(mode_button(&h, Mode::Outline), Pressed);
    let listing = h.wait_listing();

    let rows: Vec<_> = listing.items.iter().map(|item| (item.title.as_str(), item.depth)).collect();
    assert_eq!(rows, [("Глава", 0), ("Раздел", 1)]);
    let widgets = h.app.panel_body.as_ref().unwrap();
    let level = |index: usize| {
        h.root
            .get_widget(widgets.items[index].0)
            .unwrap()
            .downcast::<crate::ui::widgets::DocumentItem>()
            .unwrap()
            .inner()
            .heading_level()
    };
    assert_eq!((level(0), level(1)), (Some(1), Some(2)), "outline rows keep their original heading levels");

    h.replace_body("# Глава\nтекст\n### Раздел\n");
    let listing = h.wait_listing();
    assert_eq!(listing.items[1].level, Some(3));
    let row = h.app.panel_body.as_ref().unwrap().items[1].0;
    let level = h.root.get_widget(row).unwrap().downcast::<crate::ui::widgets::DocumentItem>().unwrap().inner().heading_level();
    assert_eq!(level, Some(3), "changed heading level refreshes the outline badge");
}

#[test]
fn outline_jumps_to_headings_follows_edits_and_resets_with_the_note() {
    let mut h = Harness::new();
    let body = format!("# Первая\n{}## Вторая\nтекст\n", "строка\n".repeat(200));
    let note = h.write_note("a.md", &body);
    h.open(note);
    h.send(mode_button(&h, Mode::Outline), Pressed);
    let listing = h.wait_listing();
    let rows: Vec<_> = listing.items.iter().map(|item| (item.title.as_str(), item.depth)).collect();
    assert_eq!(rows, [("Первая", 0), ("Вторая", 1)]);

    let second = body.find("## Вторая").unwrap();
    let row = h.app.panel_body.as_ref().unwrap().items[1].0;
    let rect = h.root.get_widget(row).unwrap().ctx().bounding_box();
    crate::ui::motion::set(false);
    h.click(rect.center().x, rect.center().y);
    crate::ui::motion::set(true);
    let flashed = h.app.note_ids.as_ref().unwrap().body.get(&h.root).unwrap().inner().flashed();
    let heading_end = second + "## Вторая".len();
    assert_eq!(caret(&h), heading_end, "caret lands at the end of the heading line");
    assert_eq!(flashed, Some(second..heading_end), "заголовок не подсвечен без анимаций");
    assert!(note_offset(&h) > 0.0, "заметка не прокрутилась к заголовку");
    let ids = h.app.note_ids.as_ref().unwrap();
    let body_widget = ids.body.get(&h.root).unwrap();
    let local = body_widget.inner().top_of(second).unwrap();
    let heading_y = (body_widget.ctx().window_transform() * masonry::kurbo::Point::new(0.0, local)).y;
    let scroll_top = (ids.scroll.get(&h.root).unwrap().ctx().window_transform() * masonry::kurbo::Point::ZERO).y;
    assert!(
        (heading_y - scroll_top).abs() <= 1.0,
        "the heading is aligned with the top of the viewport: {heading_y} vs {scroll_top}"
    );
    assert_eq!(h.root.focused_widget(), Some(ids.body.id()), "редактор получил фокус");

    let intro = "Вступление\n";
    h.replace_body(&format!("{intro}{body}"));
    let listing = h.wait_listing();
    assert!(matches!(&listing.items[1].target, Target::Spot(spot) if spot.start == intro.len() + second));
    assert_eq!(h.app.panel_body.as_ref().unwrap().items[1].0, row, "после правки строки оглавления перестроились");

    let other = h.write_note("b.md", "без заголовков");
    h.open(other);
    let listing = h.wait_listing();
    assert!(listing.items.is_empty() && listing.notice.is_some());
}

#[test]
fn outline_click_closes_the_compact_drawer_focuses_the_editor_and_scrolls() {
    use crate::interface::Side;

    let mut h = super::super::adaptive::at_width(360.0);
    let body = format!("# Начало\n{}\n## Глубокая глава\n\nтекст\n", "строка\n".repeat(160));
    let note = h.write_note("long.md", &body);
    h.open(note);
    let toggle = h.app.chrome.as_ref().unwrap().panel_toggle;
    h.act(toggle, Pressed);
    h.settle();
    assert_eq!(h.app.interface.screen().drawer, Some(Side::Panel));
    h.send(mode_button(&h, Mode::Outline), Pressed);
    let _ = h.wait_listing();
    let target = h.body_text().find("## Глубокая глава").unwrap();
    let row = h.app.panel_body.as_ref().unwrap().items[1].0;
    let rect = h.root.get_widget(row).unwrap().ctx().bounding_box();
    crate::ui::motion::set(false);
    h.click(rect.center().x, rect.center().y);
    crate::ui::motion::set(true);
    assert_eq!(h.app.interface.screen().drawer, None, "the outline drawer closes after the tap");
    assert_eq!(h.root.focused_widget(), Some(h.app.note_ids.as_ref().unwrap().body.id()), "the editor receives focus");
    assert_eq!(caret(&h), target + "## Глубокая глава".len(), "the caret moves to the end of the chosen heading");
    assert!(note_offset(&h) > 0.0, "the editor scrolls to the heading below the fold");
}

#[test]
fn outline_click_jumps_in_source_and_reading_modes() {
    use crate::ui::editor::Mode as EditorMode;
    use crate::ui::keymap::Command;

    for (command, mode) in [(Command::ToggleSource, EditorMode::Source), (Command::ToggleReading, EditorMode::Reading)] {
        let mut h = Harness::new();
        let body = format!("---\ntags: [a]\n---\n# Начало\n{}\n## Глубокая глава\n\nтекст\n", "строка\n".repeat(120));
        let note = h.write_note("a.md", &body);
        h.app.interface.set_metadata_expanded(&note, true);
        h.open(note);
        h.app.command(&mut h.root, command);
        h.deliver();
        assert_eq!(h.app.editor_mode(), mode);
        h.send(mode_button(&h, Mode::Outline), Pressed);
        let _ = h.wait_listing();
        let target = h.body_text().find("## Глубокая глава").unwrap();
        let row = h.app.panel_body.as_ref().unwrap().items[1].0;
        let rect = h.root.get_widget(row).unwrap().ctx().bounding_box();
        crate::ui::motion::set(false);
        h.click(rect.center().x, rect.center().y);
        crate::ui::motion::set(true);
        assert_eq!(caret(&h), target + "## Глубокая глава".len(), "{mode:?}: caret at the end of the heading line");
        assert!(note_offset(&h) > 0.0, "{mode:?}: editor scrolled to the heading");
        assert_eq!(h.root.focused_widget(), Some(h.app.note_ids.as_ref().unwrap().body.id()), "{mode:?}: editor focused");
    }
}
