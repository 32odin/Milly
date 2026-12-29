use super::*;

fn update_editor(h: &mut Harness, set: impl FnOnce(&mut aquilum_core::settings::models::EditorSettings)) {
    let mut config = h.app.workspace.core.settings.get_config();
    set(&mut config.editor);
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.render_note(&mut h.root);
    let _ = h.root.redraw();
}

#[test]
fn inline_title_can_be_hidden() {
    let mut h = Harness::new();
    let note = h.write_note("note.md", "text");
    h.open(note);
    let shown = h.app.note_ids.as_ref().unwrap().title_slot;
    assert!(shown.get(&h.root).unwrap().inner().is_shown(), "inline title is visible by default");

    update_editor(&mut h, |editor| editor.inline_title = false);
    let shown = h.app.note_ids.as_ref().unwrap().title_slot;
    assert!(!shown.get(&h.root).unwrap().inner().is_shown(), "inline title hides with the setting");

    update_editor(&mut h, |editor| editor.inline_title = true);
    let shown = h.app.note_ids.as_ref().unwrap().title_slot;
    assert!(shown.get(&h.root).unwrap().inner().is_shown());
}

#[test]
fn yaml_properties_can_be_hidden_or_shown_as_source() {
    let mut h = Harness::new();
    let note = h.write_note("yaml.md", "---\ntype: book\n---\nBody");
    h.app.interface.set_metadata_expanded(&note, false);
    h.open(note);
    assert_eq!(h.body_text(), "Body");
    assert_eq!(h.app.metadata_state(), Some(false));

    update_editor(&mut h, |editor| editor.yaml_properties = "hidden".into());
    assert_eq!(h.body_text(), "Body", "hidden properties never enter the body");
    assert_eq!(h.app.metadata_state(), None, "no metadata toggle is shown when hidden");

    update_editor(&mut h, |editor| editor.yaml_properties = "source".into());
    assert_eq!(h.body_text(), "---\ntype: book\n---\nBody", "source mode shows the raw YAML");
    assert_eq!(h.app.metadata_state(), None, "no toggle is shown in source mode");

    update_editor(&mut h, |editor| editor.yaml_properties = "visible".into());
    assert_eq!(h.app.metadata_state(), Some(false));
}

#[test]
fn editor_display_settings_rebuild_the_note_live() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let note = h.write_note("live.md", "---\nkind: note\n---\nBody");
    h.app.interface.set_metadata_expanded(&note, false);
    h.open(note);

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.inline_title = false), Value::Bool(false));
    h.app.finish(&mut h.root, effect);
    let shown = h.app.note_ids.as_ref().unwrap().title_slot;
    assert!(!shown.get(&h.root).unwrap().inner().is_shown(), "inline title hides live");

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.yaml_properties = "hidden".into()), Value::Index(1));
    h.app.finish(&mut h.root, effect);
    assert_eq!(h.body_text(), "Body", "hidden YAML removes metadata from the body live");

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.yaml_properties = "source".into()), Value::Index(2));
    h.app.finish(&mut h.root, effect);
    assert_eq!(h.body_text(), "---\nkind: note\n---\nBody", "source YAML shows the raw block live");

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.show_reading_time = true), Value::Bool(true));
    h.app.finish(&mut h.root, effect);
    let counter = h.app.note_ids.as_ref().unwrap().counter.expect("counter");
    let text = counter.get(&h.root).unwrap().inner().text().to_owned();
    let reading = crate::i18n::t_with("editor.readingTime", &[("minutes", "1")]);
    assert!(text.contains(&reading), "reading time shows live: {text}");

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.show_counter = false), Value::Bool(false));
    h.app.finish(&mut h.root, effect);
    assert!(h.app.note_ids.as_ref().unwrap().counter.is_none(), "counter hides live");
}

#[test]
fn double_line_break_defaults_on_and_can_be_disabled() {
    let mut h = Harness::new();
    let note = h.write_note("lines.md", "one\n\n\ntwo");
    h.open(note);
    let config = h.app.workspace.core.settings.get_config();
    assert!(config.editor.double_line_break, "double line break is on by default in the editor");
    let body = h.app.note_ids.as_ref().unwrap().body;
    assert!(body.get(&h.root).unwrap().inner().double_line_break());
    assert!(body.get(&h.root).unwrap().inner().text() == "one\n\n\ntwo");

    let effect = h.app.apply(
        crate::ui::settings::schema::Setter::Config(|c, _| c.editor.double_line_break = false),
        crate::ui::settings::schema::Value::Bool(false),
    );
    h.app.finish(&mut h.root, effect);
    assert!(!h.app.workspace.core.settings.get_config().editor.double_line_break);
    let body = h.app.note_ids.as_ref().unwrap().body;
    assert!(!body.get(&h.root).unwrap().inner().double_line_break());
}

#[test]
fn mermaid_engine_setting_rebuilds_the_note_and_selects_the_resolver() {
    use crate::ui::editor::resolve::Resolver;
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    h.open(h.write_note("diagram.md", "```mermaid\nflowchart LR\n    A --> B\n```"));
    assert!(!Resolver::mermaid_next(h.app.embeds.as_ref().unwrap()), "Classic is the default");

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.mermaid_engine = "next".into()), Value::Index(1));
    h.app.finish(&mut h.root, effect);
    h.deliver();
    assert_eq!(h.app.workspace.core.settings.get_config().editor.mermaid_engine, "next");
    assert!(Resolver::mermaid_next(h.app.embeds.as_ref().unwrap()), "the rebuilt note uses the Next engine");

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.mermaid_engine = "classic".into()), Value::Index(0));
    h.app.finish(&mut h.root, effect);
    h.deliver();
    assert!(!Resolver::mermaid_next(h.app.embeds.as_ref().unwrap()), "switching back restores Classic");
}

#[test]
fn mermaid_appearance_setting_rebuilds_the_note_without_changing_the_engine() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    h.open(h.write_note("diagram.md", "```mermaid\nflowchart LR\n    A --> B\n```"));
    let before = crate::ui::editor::appearance_from_settings(&h.app.workspace.core.settings.get_config().editor);
    assert!(before.smooth_connectors);

    let effect = h.app.apply(Setter::Config(|c, _| c.editor.mermaid_connectors = "straight".into()), Value::Index(1));
    h.app.finish(&mut h.root, effect);
    h.deliver();
    let config = h.app.workspace.core.settings.get_config();
    assert_eq!(config.editor.mermaid_engine, "classic");
    assert_eq!(config.editor.mermaid_connectors, "straight");
    let after = crate::ui::editor::appearance_from_settings(&config.editor);
    assert!(!after.smooth_connectors);
    crate::ui::editor::set_appearance_from_settings(&aquilum_core::settings::models::EditorSettings::default());
}
