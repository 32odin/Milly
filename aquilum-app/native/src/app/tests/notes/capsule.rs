use super::*;

use crate::ui::editor::{Mode, TextEditor};
use crate::ui::tokens::size;
use crate::ui::widgets::{IconButton, Pressed};

fn capsule_ids(h: &Harness) -> (masonry::core::WidgetId, masonry::core::WidgetId, masonry::core::WidgetId, masonry::core::WidgetId, masonry::core::WidgetId, masonry::core::WidgetId, masonry::core::WidgetId) {
    let c = &h.app.note_ids.as_ref().unwrap().capsule;
    (c.live, c.source, c.reading, c.bold, c.italic, c.link, c.image)
}

#[test]
fn compact_note_floats_one_restrained_capsule_above_content() {
    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("заметка.md", "текст");
    h.open(note);
    h.settle();
    let ids = h.app.note_ids.as_ref().unwrap();
    let bar = ids.capsule.bar.get(&h.root).unwrap();
    let bar = bar.ctx().window_transform().transform_rect_bbox(bar.ctx().border_box());
    let page = h.root.get_widget(h.app.chrome.as_ref().unwrap().note_page.id()).unwrap();
    let page = page.ctx().window_transform().transform_rect_bbox(page.ctx().border_box());
    assert!((bar.center().x - page.center().x).abs() <= 1.0, "capsule is not centered: {bar:?} in {page:?}");
    assert!(bar.x0 >= page.x0 && bar.x1 <= page.x1 + 0.5, "capsule escapes the compact page: {bar:?} in {page:?}");
    assert!((page.y1 - bar.y1 - size::CAPSULE_INSET).abs() <= 1.0, "capsule floats above the bottom edge: {bar:?} in {page:?}");
    let (live, source, reading, bold, italic, link, image) = capsule_ids(&h);
    for id in [live, source, reading, bold, italic, link, image] {
        assert!(!h.root.get_widget(id).unwrap().ctx().is_stashed(), "capsule action is hidden: {id:?}");
    }
    assert_eq!(h.root.get_widget(bold).unwrap().downcast::<IconButton>().unwrap().inner().pressed(), None);
}

#[test]
fn desktop_note_hides_the_capsule_and_resizing_toggles_it() {
    let mut h = Harness::new();
    let note = h.write_note("note.md", "text");
    h.open(note);
    h.settle();
    assert!(!h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    super::super::adaptive::resize(&mut h, 360.0);
    assert!(h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    super::super::adaptive::resize(&mut h, 1000.0);
    assert!(!h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
}

#[test]
fn capsule_switches_modes_updates_selection_and_hides_formatting_in_reading() {
    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("заметка.md", "---\ntags: [a]\n---\n# Заголовок\n");
    h.app.interface.set_metadata_expanded(&note, false);
    h.open(note);
    h.settle();
    let (live, source, reading, bold, italic, link, image) = capsule_ids(&h);
    let pressed = |h: &Harness, id| h.root.get_widget(id).unwrap().downcast::<IconButton>().unwrap().inner().pressed();
    assert_eq!((pressed(&h, live), pressed(&h, source), pressed(&h, reading)), (Some(true), Some(false), Some(false)));

    h.act(source, Pressed);
    h.deliver();
    assert_eq!(h.app.editor_mode(), Mode::Source);
    assert_eq!((pressed(&h, live), pressed(&h, source), pressed(&h, reading)), (Some(false), Some(true), Some(false)));
    assert!(h.body_text().starts_with("---\ntags: [a]\n---"), "source mode keeps frontmatter visible");

    h.act(reading, Pressed);
    h.deliver();
    assert_eq!(h.app.editor_mode(), Mode::Reading);
    assert_eq!((pressed(&h, live), pressed(&h, source), pressed(&h, reading)), (Some(false), Some(false), Some(true)));
    let actions = h.app.note_ids.as_ref().unwrap().capsule.actions.get(&h.root).unwrap().inner().is_shown();
    assert!(!actions, "reading view only keeps the mode switcher");
    for id in [bold, italic, link, image] {
        assert!(h.root.get_widget(id).unwrap().ctx().is_stashed(), "formatting action stays focusable in reading view");
    }

    h.act(live, Pressed);
    h.deliver();
    assert_eq!(h.app.editor_mode(), Mode::Live);
    assert_eq!((pressed(&h, live), pressed(&h, source), pressed(&h, reading)), (Some(true), Some(false), Some(false)));
    assert!(h.app.note_ids.as_ref().unwrap().capsule.actions.get(&h.root).unwrap().inner().is_shown());
    assert!(!h.root.get_widget(bold).unwrap().ctx().is_stashed());
}

#[test]
fn capsule_formats_selection_and_inserts_link_brackets() {
    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("заметка.md", "слово");
    h.open(note);
    h.settle();
    let (_, _, _, bold, italic, _, _) = capsule_ids(&h);
    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut editor| TextEditor::select_byte_range(&mut editor, 0, "слово".len()));
    h.act(bold, Pressed);
    h.deliver();
    h.step();
    assert_eq!(h.body_text(), "**слово**");
    body.edit(&mut h.root, |mut editor| TextEditor::select_byte_range(&mut editor, "**".len(), "**слово".len()));
    h.act(italic, Pressed);
    h.deliver();
    h.step();
    assert_eq!(h.body_text(), "***слово***");

    let fresh = h.write_note("ссылка.md", "текст ");
    h.open(fresh);
    h.settle();
    let (_, _, _, _, _, link, _) = capsule_ids(&h);
    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut editor| TextEditor::select_byte_range(&mut editor, "текст ".len(), "текст ".len()));
    h.act(link, Pressed);
    h.deliver();
    h.step();
    assert_eq!(h.body_text(), "текст [[]]");
    assert_eq!(body.get(&h.root).unwrap().inner().caret_offset(), "текст [[".len());
}
