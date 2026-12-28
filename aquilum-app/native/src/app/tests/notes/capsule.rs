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

fn capsule_rect(h: &Harness) -> masonry::kurbo::Rect {
    let bar = h.app.note_ids.as_ref().unwrap().capsule.bar.get(&h.root).unwrap();
    bar.ctx().window_transform().transform_rect_bbox(bar.ctx().border_box())
}

fn desktop_capsule_rect(h: &Harness) -> masonry::kurbo::Rect {
    let bar = h.app.note_ids.as_ref().unwrap().capsule.desktop_bar.get(&h.root).unwrap();
    bar.ctx().window_transform().transform_rect_bbox(bar.ctx().border_box())
}

fn scroll_rect(h: &Harness) -> masonry::kurbo::Rect {
    let scroll = h.app.note_ids.as_ref().unwrap().scroll.get(&h.root).unwrap();
    scroll.ctx().window_transform().transform_rect_bbox(scroll.ctx().border_box())
}

#[test]
fn compact_capsule_carries_search_and_scroll_hides_chrome() {
    let mut h = super::super::adaptive::at_width(360.0);
    let body = (0..80).map(|index| format!("строка {index} текста заметки\n\n")).collect::<String>();
    let note = h.write_note("long.md", &body);
    h.open(note);
    h.settle();
    let ids = h.app.note_ids.as_ref().unwrap();
    assert!(
        !h.root.get_widget(ids.capsule.search).unwrap().ctx().is_stashed(),
        "search sits inside the compact capsule"
    );
    assert!(h.root.get_widget(ids.search).unwrap().ctx().is_stashed(), "the toolbar search is hidden on compact layouts");
    assert!(h.root.get_widget(ids.bar.more).unwrap().ctx().is_stashed(), "no extra ellipsis on compact layouts");
    assert!(ids.top.get(&h.root).unwrap().inner().is_shown());
    assert!(ids.capsule.shown.get(&h.root).unwrap().inner().is_shown());
    let titlebar = h.app.chrome.as_ref().unwrap().titlebar_shown;
    assert!(titlebar.get(&h.root).unwrap().inner().is_shown());

    let scroll = ids.scroll.id();
    h.act(scroll, crate::ui::scroll::Scrolled(160.0));
    let ids = h.app.note_ids.as_ref().unwrap();
    assert!(!ids.top.get(&h.root).unwrap().inner().is_shown(), "scrolling down hides the top strip");
    assert!(!titlebar.get(&h.root).unwrap().inner().is_shown(), "scrolling down hides the titlebar in compact mode");
    assert!(!ids.capsule.shown.get(&h.root).unwrap().inner().is_shown(), "scrolling down hides the bottom capsule");

    h.act(scroll, crate::ui::scroll::Scrolled(170.0));
    let ids = h.app.note_ids.as_ref().unwrap();
    assert!(!ids.top.get(&h.root).unwrap().inner().is_shown(), "small downward jitter keeps chrome hidden");
    assert!(!titlebar.get(&h.root).unwrap().inner().is_shown());

    h.act(scroll, crate::ui::scroll::Scrolled(120.0));
    let ids = h.app.note_ids.as_ref().unwrap();
    assert!(ids.top.get(&h.root).unwrap().inner().is_shown(), "scrolling up shows the top strip");
    assert!(titlebar.get(&h.root).unwrap().inner().is_shown(), "scrolling up shows the titlebar");
    assert!(ids.capsule.shown.get(&h.root).unwrap().inner().is_shown(), "scrolling up shows the bottom capsule");

    let search = ids.capsule.search;
    h.act(search, Pressed);
    h.deliver();
    assert!(h.app.find.is_some(), "capsule search opens the find bar");
}

#[test]
fn switching_to_reading_hides_the_mobile_keyboard_and_restores_chrome() {
    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("note.md", "text\n");
    h.open(note);
    h.settle();
    let ids = h.app.note_ids.as_ref().unwrap();
    h.act(ids.scroll.id(), crate::ui::scroll::Scrolled(160.0));
    let reading = h.app.note_ids.as_ref().unwrap().capsule.reading;
    h.act(reading, Pressed);
    h.deliver();
    assert!(h.app.take_keyboard_hide(), "reading view asks the host to hide the soft keyboard");
    assert!(h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    assert!(h.app.note_ids.as_ref().unwrap().top.get(&h.root).unwrap().inner().is_shown());
    assert!(h.app.chrome.as_ref().unwrap().titlebar_shown.get(&h.root).unwrap().inner().is_shown());
}

#[test]
fn compact_real_wheel_scroll_hides_and_restores_the_navigation_bars() {
    let mut h = super::super::adaptive::at_width(360.0);
    let body = (0..80).map(|index| format!("Строка {index} текста заметки\n\n")).collect::<String>();
    let note = h.write_note("long.md", &body);
    h.open(note);
    h.settle();
    let ids = h.app.note_ids.as_ref().unwrap();
    let scroll = ids.scroll.id();
    let titlebar = h.app.chrome.as_ref().unwrap().titlebar_shown;
    let area = scroll_rect(&h);
    h.scroll((area.center().x, area.center().y), 1.0, (0.0, -180.0));
    h.deliver();
    h.settle();
    assert!(super::super::support::note_offset(&h) > 0.0, "the wheel scrolled the note");
    assert!(!h.app.note_ids.as_ref().unwrap().top.get(&h.root).unwrap().inner().is_shown());
    assert!(!titlebar.get(&h.root).unwrap().inner().is_shown());
    assert!(!h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    assert!(!h.root.get_widget(scroll).unwrap().ctx().is_stashed(), "hidden chrome keeps the note scrollable");
    h.scroll((area.center().x, area.center().y), 1.0, (0.0, 180.0));
    h.deliver();
    h.settle();
    assert!(h.app.note_ids.as_ref().unwrap().top.get(&h.root).unwrap().inner().is_shown());
    assert!(titlebar.get(&h.root).unwrap().inner().is_shown());
    assert!(h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
}

#[test]
fn desktop_scroll_keeps_navigation_chrome_visible() {
    let mut h = Harness::new();
    let body = (0..80).map(|index| format!("Строка {index} текста заметки\n\n")).collect::<String>();
    let note = h.write_note("long.md", &body);
    h.open(note);
    h.settle();
    let scroll = h.app.note_ids.as_ref().unwrap().scroll.id();
    let titlebar = h.app.chrome.as_ref().unwrap().titlebar_shown;
    h.act(scroll, crate::ui::scroll::Scrolled(160.0));
    let ids = h.app.note_ids.as_ref().unwrap();
    assert!(ids.top.get(&h.root).unwrap().inner().is_shown(), "desktop never hides the note toolbar");
    assert!(titlebar.get(&h.root).unwrap().inner().is_shown(), "desktop never hides the titlebar");
    assert!(ids.capsule.toolbar.get(&h.root).unwrap().inner().is_shown(), "desktop keeps the mode capsule");
    h.act(scroll, crate::ui::scroll::Scrolled(800.0));
    let ids = h.app.note_ids.as_ref().unwrap();
    assert!(ids.top.get(&h.root).unwrap().inner().is_shown());
    assert!(titlebar.get(&h.root).unwrap().inner().is_shown());
}

#[test]
fn desktop_note_shows_mode_capsule_top_right_and_resizing_moves_it_to_bottom() {
    let mut h = Harness::new();
    let note = h.write_note("note.md", "text");
    h.open(note);
    h.settle();
    let (live, source, reading, bold, italic, link, image) = capsule_ids(&h);
    let (desktop_live, desktop_source, desktop_reading, desktop_focus) = {
        let capsule = &h.app.note_ids.as_ref().unwrap().capsule;
        (capsule.desktop_live, capsule.desktop_source, capsule.desktop_reading, capsule.desktop_focus)
    };
    assert!(!h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    assert!(h.app.note_ids.as_ref().unwrap().capsule.toolbar.get(&h.root).unwrap().inner().is_shown());
    let (bar, scroll) = (desktop_capsule_rect(&h), scroll_rect(&h));
    assert!(bar.y1 <= scroll.y0 + 0.5, "desktop mode capsule sits below the toolbar: {bar:?} vs {scroll:?}");
    assert!(bar.x1 <= scroll.x1 + 0.5 && bar.x0 >= scroll.x0, "desktop mode capsule escapes the top-right corner: {bar:?} in {scroll:?}");
    for id in [desktop_live, desktop_source, desktop_reading, desktop_focus] {
        assert!(!h.root.get_widget(id).unwrap().ctx().is_stashed(), "desktop capsule mode is hidden: {id:?}");
    }
    for id in [live, source, reading, bold, italic, link, image] {
        assert!(h.root.get_widget(id).unwrap().ctx().is_stashed(), "desktop capsule hides the compact pill: {id:?}");
    }

    super::super::adaptive::resize(&mut h, 360.0);
    assert!(h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    let (bar, scroll) = (capsule_rect(&h), scroll_rect(&h));
    assert!((bar.center().x - scroll.center().x).abs() <= 1.0, "compact capsule is not centered: {bar:?} in {scroll:?}");
    assert!((scroll.y1 - bar.y1 - size::CAPSULE_INSET).abs() <= 1.0, "compact capsule floats above the bottom edge: {bar:?} in {scroll:?}");
    for id in [bold, italic, link, image] {
        assert!(!h.root.get_widget(id).unwrap().ctx().is_stashed(), "compact capsule action is hidden: {id:?}");
    }
    for id in [desktop_live, desktop_source, desktop_reading, desktop_focus] {
        assert!(h.root.get_widget(id).unwrap().ctx().is_stashed(), "compact hides the desktop toolbar capsule: {id:?}");
    }

    super::super::adaptive::resize(&mut h, 1000.0);
    assert!(!h.app.note_ids.as_ref().unwrap().capsule.shown.get(&h.root).unwrap().inner().is_shown());
    assert!(h.app.note_ids.as_ref().unwrap().capsule.toolbar.get(&h.root).unwrap().inner().is_shown());
}

#[test]
fn desktop_focus_mode_is_a_highlighted_icon_inside_the_capsule() {
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "text"));
    h.settle();
    let focus = h.app.note_ids.as_ref().unwrap().capsule.desktop_focus;
    let capsule = desktop_capsule_rect(&h);
    let rect = h.root.get_widget(focus).unwrap().ctx().window_transform().transform_rect_bbox(h.root.get_widget(focus).unwrap().ctx().border_box());
    assert!(rect.x0 >= capsule.x0 && rect.x1 <= capsule.x1 && rect.y0 >= capsule.y0 && rect.y1 <= capsule.y1, "focus control sits inside the capsule: {rect:?} in {capsule:?}");
    let pressed = |h: &Harness| h.root.get_widget(focus).unwrap().downcast::<IconButton>().unwrap().inner().pressed();
    assert_eq!(pressed(&h), Some(false));

    h.act(focus, Pressed);
    h.deliver();
    h.settle();
    assert!(h.app.interface.focus_mode());
    assert_eq!(pressed(&h), Some(true), "active focus mode is highlighted");
    assert!(!h.root.get_widget(focus).unwrap().ctx().is_stashed(), "focus mode keeps the capsule focus control visible");

    h.act(focus, Pressed);
    h.deliver();
    h.settle();
    assert!(!h.app.interface.focus_mode());
    assert_eq!(pressed(&h), Some(false));
}

#[test]
fn reading_view_shows_add_to_vault_for_an_external_document() {
    let mut h = super::super::adaptive::at_width(360.0);
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join("Внешний.md");
    std::fs::write(&path, "# Снаружи\n").unwrap();
    h.app.open_external_document(&mut h.root, path);
    h.parked();
    h.settle();
    assert_eq!(h.app.editor_mode(), Mode::Reading);
    let transfer = h.app.note_ids.as_ref().unwrap().capsule.transfer;
    assert!(
        !h.root.get_widget(transfer).unwrap().ctx().is_stashed(),
        "add to vault is visible in reading view for an external document"
    );
    h.act(transfer, Pressed);
    assert!(
        matches!(h.app.popup, Some(Popup::Menu { .. })),
        "add to vault opens the folder menu"
    );

    let vault_note = h.write_note("В базе.md", "текст");
    h.open(vault_note);
    h.settle();
    let transfer = h.app.note_ids.as_ref().unwrap().capsule.transfer;
    assert!(
        h.root.get_widget(transfer).unwrap().ctx().is_stashed(),
        "a note already inside the vault has no add-to-vault action"
    );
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

#[test]
fn compact_note_bar_names_the_mode_and_updates_on_switch() {
    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("mode.md", "text\n");
    h.open(note);
    h.settle();
    let mode_text = |h: &Harness| h.app.note_ids.as_ref().unwrap().bar.mode_text(&h.root);
    assert_eq!(mode_text(&h).as_deref(), Some(crate::i18n::t("editor.liveMode").as_str()));
    let source = h.app.note_ids.as_ref().unwrap().capsule.source;
    h.act(source, Pressed);
    h.deliver();
    assert_eq!(mode_text(&h).as_deref(), Some(crate::i18n::t("editor.sourceMode").as_str()));
    let reading = h.app.note_ids.as_ref().unwrap().capsule.reading;
    h.act(reading, Pressed);
    h.deliver();
    assert_eq!(mode_text(&h).as_deref(), Some(crate::i18n::t("editor.readingMode").as_str()));
    let live = h.app.note_ids.as_ref().unwrap().capsule.live;
    h.act(live, Pressed);
    h.deliver();
    assert_eq!(mode_text(&h).as_deref(), Some(crate::i18n::t("editor.liveMode").as_str()));
    super::super::adaptive::resize(&mut h, 1000.0);
    assert_eq!(mode_text(&h), None, "desktop keeps the pressed mode buttons in the top capsule");
}
