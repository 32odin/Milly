use super::*;
use crate::ui::settings::Binding;
use crate::ui::settings::schema::Action;
use crate::ui::widgets::Pressed;

const MODEL: &str = r#"{
    "name": "fixture",
    "dimensions": 4,
    "vectors": {
        "garden": [0, 0, 0, 1],
        "tea": [0, 0, 1, 0]
    }
}"#;

#[test]
fn semantic_settings_remove_and_rebuild_the_local_index() {
    let mut h = Harness::new();
    let vault = h.vault_root();
    h.write_note("Сад.md", "# Сад\n\nВторая строка про garden и чай\n");
    let data = h.app.workspace.data_dir.clone();
    let source = data.join("semantic-model-source.json");
    std::fs::write(&source, MODEL).unwrap();
    aquilum_core::semantic::install_model(&data, &source).unwrap();
    let model = aquilum_core::semantic::Model::from_text(MODEL).unwrap();
    aquilum_core::semantic::rebuild_index(&data, &vault, &model).unwrap();

    h.app.show_settings(&mut h.root, Section::Data);
    h.settle();
    let state = |h: &Harness| {
        h.app
            .settings_context(Section::Data, None, 0)
            .semantic
            .expect("semantic state in settings")
    };
    let ready = state(&h);
    assert!(ready.status.model.is_some());
    assert_eq!(
        ready.status.index.as_ref().map(|index| index.documents),
        Some(1)
    );

    let remove = h.binding("semantic remove", |binding| {
        matches!(binding, Binding::Button(Action::SemanticRemoveIndex))
    });
    h.act(remove, Pressed);
    assert!(
        wait_until(500, 10, || {
            h.app.on_core_events(&mut h.root);
            let state = state(&h);
            !state.busy && state.status.index.is_none()
        }),
        "semantic index was not removed from settings"
    );
    assert!(!aquilum_core::semantic::index_path(&data).is_file());

    let rebuild = h.binding("semantic rebuild", |binding| {
        matches!(binding, Binding::Button(Action::SemanticRebuild))
    });
    h.act(rebuild, Pressed);
    assert!(
        wait_until(500, 10, || {
            h.app.on_core_events(&mut h.root);
            let state = state(&h);
            !state.busy && state.status.index.is_some()
        }),
        "semantic index was not rebuilt from settings"
    );
    let rebuilt = state(&h);
    let index = rebuilt.status.index.expect("index after rebuild");
    assert_eq!(index.documents, 1);
    assert!(index.chunks >= 1);
}

#[test]
fn semantic_settings_explain_a_model_mismatch_and_keep_actions_available() {
    let mut h = Harness::new();
    let vault = h.vault_root();
    let data = h.app.workspace.data_dir.clone();
    let source = data.join("semantic-model-source.json");
    std::fs::write(&source, MODEL).unwrap();
    aquilum_core::semantic::install_model(&data, &source).unwrap();
    let model = aquilum_core::semantic::Model::from_text(MODEL).unwrap();
    aquilum_core::semantic::rebuild_index(&data, &vault, &model).unwrap();
    let changed = MODEL.replace("\"fixture\"", "\"fixture-2\"");
    std::fs::write(&source, changed).unwrap();
    aquilum_core::semantic::install_model(&data, &source).unwrap();

    h.app.show_settings(&mut h.root, Section::Data);
    h.settle();
    let state = h
        .app
        .settings_context(Section::Data, None, 0)
        .semantic
        .expect("semantic state in settings");
    assert!(state.mismatch);
    assert!(state.status.index.is_some());
    let rebuild = h.binding("semantic rebuild", |binding| {
        matches!(binding, Binding::Button(Action::SemanticRebuild))
    });
    h.act(rebuild, Pressed);
    assert!(
        wait_until(500, 10, || {
            h.app.on_core_events(&mut h.root);
            let state = h
                .app
                .settings_context(Section::Data, None, 0)
                .semantic
                .expect("semantic state in settings");
            !state.busy && !state.mismatch
        }),
        "rebuilding the index clears the model mismatch"
    );
}
