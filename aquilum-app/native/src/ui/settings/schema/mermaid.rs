use super::*;

pub(super) fn blocks(config: &AppConfig) -> Vec<Block> {
    const ENGINES: [&str; 2] = ["classic", "next"];
    let engine = row(
        t("settings.mermaid.engine"),
        Some(t("settings.mermaid.engineHint")),
        Control::Segmented {
            options: vec![
                t("settings.mermaid.classic"),
                t("settings.mermaid.nextPreview"),
            ],
            selected: position(&ENGINES, &config.editor.mermaid_engine.as_str()),
        },
        |config, value| config.editor.mermaid_engine = pick(&ENGINES, value).to_owned(),
    );
    vec![Block {
        title: t("settings.mermaid.engineSection"),
        rows: vec![engine],
    }]
}
