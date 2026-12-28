use super::*;
use super::super::support::texts;
use crate::app::MenuCommand;
use masonry::core::WidgetId;
use crate::i18n::t;
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::menu::MenuChoice;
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

fn list_input(h: &Harness, key: &str) -> WidgetId {
    h.app
        .properties
        .bindings()
        .list_inputs
        .iter()
        .find(|(_, name)| name == key)
        .map(|(id, _)| *id)
        .unwrap_or_else(|| panic!("no list property input for {key}"))
}

fn list_input_box(h: &Harness, key: &str) -> WidgetId {
    h.app
        .properties
        .bindings()
        .list_commits
        .iter()
        .find(|(_, _, name)| name == key)
        .map(|(id, _, _)| *id)
        .unwrap_or_else(|| panic!("no list property input box for {key}"))
}

fn remove_chip(h: &Harness, key: &str, index: usize) -> WidgetId {
    h.app
        .properties
        .bindings()
        .removes
        .iter()
        .find(|(_, name, at)| name == key && *at == index)
        .map(|(id, _, _)| *id)
        .unwrap_or_else(|| panic!("no chip {index} for {key}"))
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

fn collect_chips(widget: masonry::core::WidgetRef<'_, dyn masonry::core::Widget>, out: &mut Vec<String>) {
    if let Some(chip) = widget.downcast::<crate::ui::widgets::Chip>() {
        out.push(chip.inner().label().to_owned());
    }
    for child in widget.children() {
        collect_chips(child, out);
    }
}

fn chips(h: &Harness) -> Vec<String> {
    let body = h.app.chrome.as_ref().expect("chrome").panel_parts.body.id();
    let mut out = Vec::new();
    collect_chips(h.root.get_widget(body).expect("panel body"), &mut out);
    out
}

#[test]
fn properties_panel_renders_known_labels_types_and_aliases() {
    let mut h = Harness::new();
    let source = "---\ncover: true\nrating: 4.5\ncreated: 2026-12-19\ntags: [a, b]\naliases: [One, Two]\nsource: \"[[Note]]\"\nPage_cover: pattern:weave\nBook_cover: Files/cover.png\nПуть к файлу: Books/a.epub\ncustom_key: value\n---\nBody";
    let note = h.write_note("props.md", source);
    show(&mut h, note);

    for key in [
        "rating",
        "created",
        "source",
        "Page_cover",
        "Book_cover",
        "Путь к файлу",
        "custom_key",
    ] {
        input(&h, key);
    }
    switch(&h, "cover");
    list_input(&h, "tags");
    list_input(&h, "aliases");

    assert_eq!(value(&h, "Page_cover"), "pattern:weave");
    assert_eq!(value(&h, "Book_cover"), "Files/cover.png");
    assert_eq!(value(&h, "Путь к файлу"), "Books/a.epub");
    assert_eq!(chips(&h), ["a", "b", "One", "Two"]);

    let labels = panel_labels(&h);
    for key in [
        "cover",
        "rating",
        "created",
        "tags",
        "aliases",
        "source",
        "Page_cover",
        "Book_cover",
        "Путь к файлу",
        "custom_key",
    ] {
        assert!(labels.iter().any(|label| label == key), "missing property key {key}: {labels:?}");
    }
    assert!(labels.iter().any(|label| label == &t("properties.title")));
    let chip = h.root.get_widget(remove_chip(&h, "tags", 0)).unwrap().ctx().bounding_box();
    assert!(
        (chip.height() - crate::ui::tokens::size::PROPERTY_CHIP_HEIGHT).abs() < 0.01,
        "tag chips use the compact property height: {chip:?}"
    );
    let add_tag = h.root.get_widget(list_input_box(&h, "tags")).unwrap().ctx().bounding_box();
    assert!(
        (add_tag.height()
            - (crate::ui::tokens::size::PROPERTY_CHIP_HEIGHT
                + crate::ui::tokens::size::PROPERTY_FIELD_PADDING_Y * 2.0))
            .abs()
            < 0.01,
        "the add-tag field matches the compact row: {add_tag:?}"
    );
    assert!(add_tag.width() >= 100.0, "the add-tag field is wide enough for its Russian hint: {add_tag:?}");
    h.snapshot("properties.png");
}

#[test]
fn properties_panel_adds_and_removes_tag_and_alias_chips() {
    let mut h = Harness::new();
    let source = "---\ntags: moc, git\naliases: [Карта заметок]\n---\nBody";
    let note = h.write_note("props.md", source);
    show(&mut h, note);
    assert_eq!(chips(&h), ["moc", "git", "Карта заметок"]);

    let second = remove_chip(&h, "tags", 1);
    h.act(second, Pressed);
    assert_eq!(h.app.text.to_string(), "---\ntags: [moc]\naliases: [Карта заметок]\n---\nBody");
    assert_eq!(chips(&h), ["moc", "Карта заметок"]);

    let tags = list_input(&h, "tags");
    h.act(tags, TextAction::Entered("rust, moc".into()));
    assert_eq!(h.app.text.to_string(), "---\ntags: [moc, rust]\naliases: [Карта заметок]\n---\nBody");
    assert_eq!(chips(&h), ["moc", "rust", "Карта заметок"]);

    let aliases = list_input(&h, "aliases");
    h.act(aliases, TextAction::Entered("Оглавление".into()));
    assert_eq!(
        h.app.text.to_string(),
        "---\ntags: [moc, rust]\naliases: [Карта заметок, Оглавление]\n---\nBody"
    );

    h.act(remove_chip(&h, "tags", 1), Pressed);
    h.act(remove_chip(&h, "tags", 0), Pressed);
    assert_eq!(h.app.text.to_string(), "---\ntags: []\naliases: [Карта заметок, Оглавление]\n---\nBody");
    assert!(chips(&h).iter().all(|chip| chip != "moc" && chip != "rust"));
}

#[test]
fn property_name_picker_offers_common_names_and_keeps_custom_input() {
    let mut h = Harness::new();
    let note = h.write_note("props.md", "Body");
    show(&mut h, note);
    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    let picker = h.app.properties.bindings().key_menu.expect("property picker");
    h.act(picker, Pressed);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else { panic!("property picker menu did not open") };
    let layer = *layer;
    assert!(commands.iter().any(|command| matches!(command, MenuCommand::PropertyKey("tags"))));
    let tags = commands.iter().position(|command| matches!(command, MenuCommand::PropertyKey("tags"))).expect("tags preset");
    h.act(layer, MenuChoice::Item(tags));
    assert!(!matches!(h.app.popup, Some(Popup::Menu { .. })), "picker closes after choosing a key");
    let key_field = h.app.properties.bindings().new_key.expect("new key field");
    let value_field = h.app.properties.bindings().new_value.expect("new value field");
    assert_eq!(field_text(&h, key_field), "tags");
    assert_eq!(h.root.focused_widget(), Some(value_field), "focus moves to the value after picking a name");
    set_text(&mut h, value_field, "moc, git");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert_eq!(h.app.text.to_string(), "---\ntags: [moc, git]\n---\nBody");

    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    let picker = h.app.properties.bindings().key_menu.expect("property picker");
    h.act(picker, Pressed);
    let Some(Popup::Menu { commands, .. }) = &h.app.popup else { panic!("property picker menu did not open again") };
    assert!(
        !commands.iter().any(|command| matches!(command, MenuCommand::PropertyKey("tags"))),
        "existing property names are not offered again"
    );
    assert!(commands.iter().any(|command| matches!(command, MenuCommand::PropertyKey("aliases"))));
    h.escape();
    let key_field = h.app.properties.bindings().new_key.expect("new key field");
    let value_field = h.app.properties.bindings().new_value.expect("new value field");
    set_text(&mut h, key_field, "my_field");
    set_text(&mut h, value_field, "custom");
    let submit = h.app.properties.bindings().submit.expect("submit");
    h.act(submit, Pressed);
    assert_eq!(h.app.text.to_string(), "---\ntags: [moc, git]\nmy_field: custom\n---\nBody");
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
    let tags = list_input(&h, "tags");
    h.act(tags, TextAction::Entered("x, y".into()));
    assert!(h.app.text.to_string().contains("tags: [a, b, x, y]"));
    let remove = delete(&h, "type");
    h.act(remove, Pressed);
    assert_eq!(
        h.app.text.to_string(),
        "---\n# keep this comment\ncustom:\n  nested: 1\nauthor: Bob\ncover: false\ntags: [a, b, x, y]\n---\nBody"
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
        "---\n# keep this comment\ncustom:\n  nested: 1\nauthor: Bob\ncover: false\ntags: [a, b, x, y]\nrating: 5\n---\nBody"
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
fn properties_panel_keeps_nested_mappings_and_block_scalars_read_only() {
    let mut h = Harness::new();
    let source = "---\ncustom:\n  nested: 1\n  deep: [a, b]\ndescription: |\n  first line\n  second line\ntags:\n  - alpha\n  - beta\nauthor: Ann\n---\nBody";
    let note = h.write_note("props.md", source);
    show(&mut h, note);
    let bindings = h.app.properties.bindings();
    assert!(
        bindings.inputs.iter().all(|(_, key)| key != "custom" && key != "description" && key != "nested"),
        "nested mappings and block scalars are not exposed as one-line inputs"
    );
    assert!(
        bindings.deletes.iter().all(|(_, key)| key != "custom" && key != "description" && key != "nested"),
        "complex YAML rows cannot be deleted from the one-line panel"
    );
    list_input(&h, "tags");
    let labels = panel_labels(&h);
    assert!(labels.iter().any(|label| label == "custom"));
    assert!(labels.iter().any(|label| label == "description"));
    assert!(labels.iter().any(|label| label == "nested: 1\ndeep: [a, b]"), "nested summary is shown: {labels:?}");
    assert!(labels.iter().any(|label| label == "first line\nsecond line"), "block scalar summary is shown: {labels:?}");
    assert!(labels.iter().any(|label| label == &t("properties.editInSource")));
    assert!(!labels.iter().any(|label| label == "nested"), "nested keys are not flattened into top-level rows");

    let author = input(&h, "author");
    h.act(author, TextAction::Entered("Bob".into()));
    assert_eq!(
        h.app.text.to_string(),
        "---\ncustom:\n  nested: 1\n  deep: [a, b]\ndescription: |\n  first line\n  second line\ntags:\n  - alpha\n  - beta\nauthor: Bob\n---\nBody",
        "editing a simple property preserves nested and block YAML untouched"
    );
}

#[test]
fn properties_panel_keeps_block_lists_in_block_style_when_editing_items() {
    let mut h = Harness::new();
    let source = "---\ntags:\n  - alpha\n  - beta\nauthor: Ann\n---\nBody";
    let note = h.write_note("props.md", source);
    show(&mut h, note);
    assert_eq!(chips(&h), ["alpha", "beta"]);

    h.act(remove_chip(&h, "tags", 0), Pressed);
    assert_eq!(h.app.text.to_string(), "---\ntags:\n  - beta\nauthor: Ann\n---\nBody");
    assert_eq!(chips(&h), ["beta"]);

    let tags = list_input(&h, "tags");
    h.act(tags, TextAction::Entered("two words, rust".into()));
    assert_eq!(
        h.app.text.to_string(),
        "---\ntags:\n  - beta\n  - two words\n  - rust\nauthor: Ann\n---\nBody",
        "editing a block list keeps its indented style and removes the old item lines"
    );
    assert_eq!(chips(&h), ["beta", "two words", "rust"]);

    h.act(remove_chip(&h, "tags", 2), Pressed);
    h.act(remove_chip(&h, "tags", 1), Pressed);
    h.act(remove_chip(&h, "tags", 0), Pressed);
    assert_eq!(
        h.app.text.to_string(),
        "---\ntags: []\nauthor: Ann\n---\nBody",
        "removing the last item leaves a valid empty inline list"
    );
}

fn label_bounds(h: &Harness, text: &str) -> Option<masonry::kurbo::Rect> {
    fn walk(widget: masonry::core::WidgetRef<'_, dyn masonry::core::Widget>, text: &str, found: &mut Option<masonry::kurbo::Rect>) {
        if found.is_some() {
            return;
        }
        if let Some(label) = widget.downcast::<crate::ui::widgets::Label>()
            && label.inner().text() == text
        {
            *found = Some(widget.ctx().bounding_box());
        }
        for child in widget.children() {
            walk(child, text, found);
        }
    }
    let body = h.app.chrome.as_ref().expect("chrome").panel_parts.body.id();
    let mut found = None;
    walk(h.root.get_widget(body).expect("panel body"), text, &mut found);
    found
}

#[test]
fn properties_compact_rows_keep_long_chips_and_keys_inside_the_drawer() {
    use crate::interface::Side;

    let mut h = super::super::adaptive::at_width(360.0);
    let long_tag = "very-long-tag-name-that-would-otherwise-overflow-the-compact-drawer-boundary";
    let long_key = "very_long_property_key_that_wraps_in_the_compact_drawer";
    let source = format!("---\ntags: [{long_tag}, second]\n{long_key}: value\n---\nBody");
    let note = h.write_note("props.md", &source);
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
    let chips: Vec<WidgetId> = h.app.properties.bindings().removes.iter().map(|(id, ..)| *id).collect();
    assert_eq!(chips.len(), 2);
    for id in chips {
        let rect = h.root.get_widget(id).unwrap().ctx().bounding_box();
        assert!(rect.x0 >= bounds.x0 - 0.5 && rect.x1 <= bounds.x1 + 0.5, "long chip escapes the compact drawer: {rect:?} in {bounds:?}");
    }
    let add = list_input(&h, "tags");
    let add_rect = h.root.get_widget(add).unwrap().ctx().bounding_box();
    assert!(add_rect.x0 >= bounds.x0 - 0.5 && add_rect.x1 <= bounds.x1 + 0.5, "list add field escapes the compact drawer: {add_rect:?} in {bounds:?}");
    let key_rect = label_bounds(&h, long_key).expect("long key label");
    assert!(key_rect.x0 >= bounds.x0 - 0.5 && key_rect.x1 <= bounds.x1 + 0.5, "long key escapes the compact drawer: {key_rect:?} in {bounds:?}");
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

    let add = h.app.properties.bindings().add[0];
    h.act(add, Pressed);
    h.settle();
    let body = h.app.chrome.as_ref().unwrap().panel_parts.body.id();
    let bounds = h.root.get_widget(body).unwrap().ctx().bounding_box();
    let key = h.app.properties.bindings().new_key.expect("new key field");
    let value = h.app.properties.bindings().new_value.expect("new value field");
    let submit = h.app.properties.bindings().submit.expect("submit");
    let cancel = h.app.properties.bindings().cancel.expect("cancel");
    let rect = |id: WidgetId| h.root.get_widget(id).unwrap().ctx().bounding_box();
    let (key, value, submit, cancel) = (rect(key), rect(value), rect(submit), rect(cancel));
    for (name, rect) in [("key", key), ("value", value), ("submit", submit), ("cancel", cancel)] {
        assert!(
            rect.x0 >= bounds.x0 - 0.5 && rect.x1 <= bounds.x1 + 0.5,
            "add-property {name} escapes the compact drawer: {rect:?} in {bounds:?}"
        );
    }
    assert!(key.x1 <= value.x0 + 0.5, "key and value overlap: {key:?} {value:?}");
    assert!(value.x1 <= submit.x0 + 0.5, "value overlaps submit: {value:?} {submit:?}");
    assert!(submit.x1 <= cancel.x0 + 0.5, "submit and cancel overlap: {submit:?} {cancel:?}");
    h.snapshot("properties-compact-add.png");
}
