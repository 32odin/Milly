use super::*;
use super::super::support::texts;
use masonry::core::WidgetId;
use crate::i18n::t;
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::settings::controls::Changed;
use crate::ui::widgets::Pressed;

fn show(h: &mut Harness, note: std::path::PathBuf) {
    h.open(note);
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("properties");
    h.app.request_panel(&mut h.root);
    let _ = h.root.redraw();
}

fn field_text(h: &Harness, id: WidgetId) -> String {
    h.root.get_widget(id).unwrap().downcast::<TextEditor>().unwrap().inner().text()
}

fn input(h: &Harness, key: &str) -> WidgetId {
    h.app
        .properties
        .bindings()
        .inputs
        .iter()
        .find(|(_, name)| name == key)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("no property input for {key}"))
}

fn value(h: &Harness, key: &str) -> String {
    field_text(h, input(h, key))
}

fn switch(h: &Harness, key: &str) -> WidgetId {
    h.app
        .properties
        .bindings()
        .switches
        .iter()
        .find(|(_, name)| name == key)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("no property switch for {key}"))
}

fn delete(h: &Harness, key: &str) -> WidgetId {
    h.app
        .properties
        .bindings()
        .deletes
        .iter()
        .find(|(_, name)| name == key)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("no property delete for {key}"))
}

fn set_text(h: &mut Harness, id: WidgetId, text: &str) {
    h.root.edit_widget(id, |mut widget| {
        TextEditor::reset_text(&mut widget.downcast(), text);
    });
}

fn panel_labels(h: &Harness) -> Vec<String> {
    let body = h.app.chrome.as_ref().expect("chrome").panel_parts.body.id();
    texts(h.root.get_widget(body).expect("panel body"))
}

#[test]
fn properties_panel_renders_known_labels_types_and_aliases() {
    let mut h = Harness::new();
    let source = "---\ncover: true\nrating: 4.5\ncreated: 2026-12-19\ntags: [a, b]\nsource: \"[[Note]]\"\nPage_cover: pattern:weave\nBook_cover: Files/cover.png\nПуть к файлу: Books/a.epub\ncustom_key: value\n---\nBody";
    let note = h.write_note("props.md", source);
    show(&mut h, note);

    for key in [
        "cover",
        "rating",
        "created",
        "tags",
        "source",
        "Page_cover",
        "Book_cover",
        "Путь к файлу",
        "custom_key",
    ] {
        if key == "cover" {
            switch(&h, key);
        } else {
            input(&h, key);
        }
    }
    assert_eq!(value(&h, "Page_cover"), "pattern:weave");
    assert_eq!(value(&h, "Book_cover"), "Files/cover.png");
    assert_eq!(value(&h, "Путь к файлу"), "Books/a.epub");
    assert_eq!(value(&h, "tags"), "a, b");

    let labels = panel_labels(&h);
    for key in [
        "properties.field.pageCover",
        "properties.field.bookCover",
        "properties.field.bookFile",
        "properties.kind.bool",
        "properties.kind.number",
        "properties.kind.date",
        "properties.kind.list",
        "properties.kind.link",
        "properties.kind.text",
    ] {
        assert!(
            labels.iter().any(|label| label.contains(&t(key))),
            "missing localized label/type {key}: {labels:?}"
        );
    }
    assert!(labels.iter().any(|label| label == &t("properties.title")));
    assert!(labels.iter().any(|label| label.contains("custom_key")));
    h.snapshot("properties.png");
}

#[test]
fn properties_panel_creates_a_frontmatter_block_and_undoes_edits() {
    let mut h = Harness::new();
    let note = h.write_note("props.md", "Body");
    show(&mut h, note);
    assert!(!h.app.text.to_string().contains("---"));
    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    assert!(h.app.properties.add_open());
    let key_field = h.app.properties.bindings().new_key.expect("new key field");
    let value_field = h.app.properties.bindings().new_value.expect("new value field");
    set_text(&mut h, key_field, "status");
    set_text(&mut h, value_field, "draft");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert_eq!(h.app.text.to_string(), "---\nstatus: draft\n---\nBody");
    assert!(!h.app.properties.add_open());
    assert_eq!(value(&h, "status"), "draft");

    let status = input(&h, "status");
    h.act(status, TextAction::Entered("done".into()));
    assert_eq!(h.app.text.to_string(), "---\nstatus: done\n---\nBody");
    assert_eq!(value(&h, "status"), "done");

    let body = h.app.note_ids.as_ref().unwrap().body;
    body.edit(&mut h.root, |mut editor| TextEditor::undo(&mut editor, false));
    h.deliver();
    assert_eq!(h.app.text.to_string(), "---\nstatus: draft\n---\nBody");
    assert_eq!(value(&h, "status"), "draft");
    body.edit(&mut h.root, |mut editor| TextEditor::undo(&mut editor, false));
    h.deliver();
    assert_eq!(h.app.text.to_string(), "Body", "creating the frontmatter block is undoable");
    let labels = panel_labels(&h);
    assert!(labels.iter().any(|label| label == &t("properties.emptyTitle")), "the empty state returns after undoing creation");

    body.edit(&mut h.root, |mut editor| TextEditor::undo(&mut editor, true));
    h.deliver();
    assert_eq!(h.app.text.to_string(), "---\nstatus: draft\n---\nBody");
    body.edit(&mut h.root, |mut editor| TextEditor::undo(&mut editor, true));
    h.deliver();
    assert_eq!(h.app.text.to_string(), "---\nstatus: done\n---\nBody");
    assert_eq!(value(&h, "status"), "done");

    let remove = delete(&h, "status");
    h.act(remove, Pressed);
    assert_eq!(h.app.text.to_string(), "---\n---\nBody");
    body.edit(&mut h.root, |mut editor| TextEditor::undo(&mut editor, false));
    h.deliver();
    assert_eq!(h.app.text.to_string(), "---\nstatus: done\n---\nBody", "deleting a field is undoable");
}

#[test]
fn properties_panel_preserves_comments_order_and_unknown_keys() {
    let mut h = Harness::new();
    let source = "---\n# keep this comment\ncustom:\n  nested: 1\ntype: book\nauthor: Ann\ncover: true\ntags: [a, b]\n---\nBody";
    let note = h.write_note("props.md", source);
    h.app.interface.set_metadata_expanded(&note, true);
    show(&mut h, note);

    let author = input(&h, "author");
    h.act(author, TextAction::Entered("Bob".into()));
    assert_eq!(
        h.app.text.to_string(),
        "---\n# keep this comment\ncustom:\n  nested: 1\ntype: book\nauthor: Bob\ncover: true\ntags: [a, b]\n---\nBody"
    );
    let cover = switch(&h, "cover");
    h.act(cover, Changed::Bool(false));
    assert!(h.app.text.to_string().contains("cover: false"));
    let tags = input(&h, "tags");
    h.act(tags, TextAction::Entered("x, y".into()));
    assert!(h.app.text.to_string().contains("tags: [x, y]"));
    let remove = delete(&h, "type");
    h.act(remove, Pressed);
    assert_eq!(
        h.app.text.to_string(),
        "---\n# keep this comment\ncustom:\n  nested: 1\nauthor: Bob\ncover: false\ntags: [x, y]\n---\nBody"
    );

    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    let key_field = h.app.properties.bindings().new_key.expect("new key");
    let value_field = h.app.properties.bindings().new_value.expect("new value");
    set_text(&mut h, key_field, "rating");
    set_text(&mut h, value_field, "5");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert_eq!(
        h.app.text.to_string(),
        "---\n# keep this comment\ncustom:\n  nested: 1\nauthor: Bob\ncover: false\ntags: [x, y]\nrating: 5\n---\nBody"
    );
}

#[test]
fn properties_panel_uses_an_existing_empty_block_for_the_first_field() {
    let mut h = Harness::new();
    let source = "---\n---\nBody";
    let note = h.write_note("props.md", source);
    show(&mut h, note);
    assert!(h.app.properties.bindings().inputs.is_empty());
    let labels = panel_labels(&h);
    assert!(labels.iter().any(|label| label == &t("properties.emptyTitle")));
    h.snapshot("properties-empty.png");
    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    let key_field = h.app.properties.bindings().new_key.expect("new key");
    let value_field = h.app.properties.bindings().new_value.expect("new value");
    set_text(&mut h, key_field, "status");
    set_text(&mut h, value_field, "draft");
    h.act(value_field, TextAction::Entered("draft".into()));
    assert_eq!(h.app.text.to_string(), "---\nstatus: draft\n---\nBody");
    assert!(!h.app.properties.add_open());
}

#[test]
fn properties_panel_validates_new_fields_and_keeps_the_form_open() {
    let mut h = Harness::new();
    let note = h.write_note("props.md", "---\nstatus: draft\nPage_cover: pattern:weave\n---\nBody");
    show(&mut h, note);
    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    let key_field = h.app.properties.bindings().new_key.expect("new key");
    let value_field = h.app.properties.bindings().new_value.expect("new value");
    set_text(&mut h, key_field, "status");
    set_text(&mut h, value_field, "done");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert!(h.app.properties.add_open());
    assert_eq!(h.app.properties.error(), Some(t("properties.keyExists").as_str()));
    assert_eq!(h.app.text.to_string(), "---\nstatus: draft\nPage_cover: pattern:weave\n---\nBody");
    let key_field = h.app.properties.bindings().new_key.expect("new key");
    let value_field = h.app.properties.bindings().new_value.expect("new value");
    assert_eq!((field_text(&h, key_field).as_str(), field_text(&h, value_field).as_str()), ("status", "done"), "the form keeps what was typed after an error");

    set_text(&mut h, key_field, "page_cover_url");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert_eq!(h.app.properties.error(), Some(t("properties.keyExists").as_str()), "aliases count as existing fields");

    let key_field = h.app.properties.bindings().new_key.expect("new key");
    set_text(&mut h, key_field, "bad:key");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert_eq!(h.app.properties.error(), Some(t("properties.keyInvalid").as_str()));

    let key_field = h.app.properties.bindings().new_key.expect("new key");
    let value_field = h.app.properties.bindings().new_value.expect("new value");
    let submit = h.app.properties.bindings().submit.expect("submit");
    set_text(&mut h, key_field, "rating");
    set_text(&mut h, value_field, "  ");
    h.act(submit, Pressed);
    assert_eq!(h.app.properties.error(), Some(t("properties.valueRequired").as_str()));

    let cancel = h.app.properties.bindings().cancel.expect("cancel");
    h.act(cancel, Pressed);
    assert!(!h.app.properties.add_open());
    assert_eq!(h.app.properties.error(), None);
    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    let key_field = h.app.properties.bindings().new_key.expect("new key");
    let value_field = h.app.properties.bindings().new_value.expect("new value");
    assert_eq!((field_text(&h, key_field), field_text(&h, value_field)), (String::new(), String::new()));
}

#[test]
fn properties_panel_keeps_link_values_quoted() {
    let mut h = Harness::new();
    let note = h.write_note("props.md", "---\nsource: \"[[Note]]\"\n---\nBody");
    show(&mut h, note);
    let source = input(&h, "source");
    h.act(source, TextAction::Entered("[[Other]]".into()));
    assert_eq!(h.app.text.to_string(), "---\nsource: \"[[Other]]\"\n---\nBody");
    assert_eq!(value(&h, "source"), "[[Other]]");
}

#[test]
fn properties_panel_syncs_with_external_changes_and_tab_switches() {
    let mut h = Harness::new();
    let first = h.write_note("first.md", "---\nstatus: draft\n---\nBody");
    let second = h.write_note("second.md", "---\nauthor: Ann\n---\nOther");
    show(&mut h, first.clone());
    assert_eq!(value(&h, "status"), "draft");

    std::fs::write(&first, "---\nstatus: done\n---\nBody").unwrap();
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::ContentChanged(vec![first.to_string_lossy().into_owned()]));
    h.app.on_core_events(&mut h.root);
    h.deliver();
    let _ = h.root.redraw();
    assert_eq!(value(&h, "status"), "done");

    h.open(second.clone());
    h.app.interface.set_panel_mode("properties");
    h.app.request_panel(&mut h.root);
    let _ = h.root.redraw();
    assert_eq!(value(&h, "author"), "Ann");

    h.open(first.clone());
    h.app.interface.set_panel_mode("properties");
    h.app.request_panel(&mut h.root);
    let _ = h.root.redraw();
    assert_eq!(value(&h, "status"), "done");
}

#[test]
fn properties_panel_fits_in_the_compact_right_drawer() {
    use crate::interface::Side;

    let mut h = super::super::adaptive::at_width(360.0);
    let note = h.write_note("props.md", "---\nstatus: draft\ncover: true\n---\nBody");
    h.open(note);
    let toggle = h.app.chrome.as_ref().unwrap().panel_toggle;
    h.act(toggle, Pressed);
    h.settle();
    assert_eq!(h.app.interface.screen().drawer, Some(Side::Panel));
    h.app.interface.set_panel_mode("properties");
    h.app.request_panel(&mut h.root);
    h.settle();
    let body = h.app.chrome.as_ref().unwrap().panel_parts.body.id();
    let bounds = h.root.get_widget(body).unwrap().ctx().bounding_box();
    let field = input(&h, "status");
    let field_bounds = h.root.get_widget(field).unwrap().ctx().bounding_box();
    assert!(field_bounds.x0 >= bounds.x0 - 0.5 && field_bounds.x1 <= bounds.x1 + 0.5, "property field escapes compact drawer: {field_bounds:?} in {bounds:?}");
    let labels = panel_labels(&h);
    assert!(labels.iter().any(|label| label == &t("properties.title")));
    h.snapshot("properties-compact.png");
}
