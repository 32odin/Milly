use super::*;

pub(super) fn blocks(config: &AppConfig) -> Vec<Block> {
    const ENGINES: [&str; 2] = ["classic", "next"];
    const CONNECTORS: [&str; 2] = ["smooth", "straight"];
    const LINE_WIDTHS: [&str; 3] = ["thin", "normal", "bold"];
    const DENSITIES: [&str; 3] = ["compact", "normal", "spacious"];
    const CORNERS: [&str; 3] = ["square", "normal", "soft"];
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
    let connectors = row(
        t("settings.mermaid.connectors"),
        Some(t("settings.mermaid.connectorsHint")),
        Control::Segmented {
            options: vec![
                t("settings.mermaid.connectorsSmooth"),
                t("settings.mermaid.connectorsStraight"),
            ],
            selected: position(&CONNECTORS, &config.editor.mermaid_connectors.as_str()),
        },
        |config, value| config.editor.mermaid_connectors = pick(&CONNECTORS, value).to_owned(),
    );
    let shadows = row(
        t("settings.mermaid.shadows"),
        Some(t("settings.mermaid.shadowsHint")),
        Control::Switch(config.editor.mermaid_shadows),
        |config, value| config.editor.mermaid_shadows = flag(value),
    );
    let line_width = row(
        t("settings.mermaid.lineWidth"),
        Some(t("settings.mermaid.lineWidthHint")),
        Control::Segmented {
            options: vec![
                t("settings.mermaid.lineWidthThin"),
                t("settings.mermaid.lineWidthNormal"),
                t("settings.mermaid.lineWidthBold"),
            ],
            selected: position(&LINE_WIDTHS, &config.editor.mermaid_line_width.as_str()),
        },
        |config, value| config.editor.mermaid_line_width = pick(&LINE_WIDTHS, value).to_owned(),
    );
    let density = row(
        t("settings.mermaid.density"),
        Some(t("settings.mermaid.densityHint")),
        Control::Segmented {
            options: vec![
                t("settings.mermaid.densityCompact"),
                t("settings.mermaid.densityNormal"),
                t("settings.mermaid.densitySpacious"),
            ],
            selected: position(&DENSITIES, &config.editor.mermaid_density.as_str()),
        },
        |config, value| config.editor.mermaid_density = pick(&DENSITIES, value).to_owned(),
    );
    let gradients = row(
        t("settings.mermaid.gradients"),
        Some(t("settings.mermaid.gradientsHint")),
        Control::Switch(config.editor.mermaid_gradients),
        |config, value| config.editor.mermaid_gradients = flag(value),
    );
    let corners = row(
        t("settings.mermaid.corners"),
        Some(t("settings.mermaid.cornersHint")),
        Control::Segmented {
            options: vec![
                t("settings.mermaid.cornersSquare"),
                t("settings.mermaid.cornersNormal"),
                t("settings.mermaid.cornersSoft"),
            ],
            selected: position(&CORNERS, &config.editor.mermaid_corners.as_str()),
        },
        |config, value| config.editor.mermaid_corners = pick(&CORNERS, value).to_owned(),
    );
    vec![
        Block {
            title: t("settings.mermaid.engineSection"),
            rows: vec![engine],
        },
        Block {
            title: t("settings.mermaid.appearanceSection"),
            rows: vec![connectors, shadows, line_width, density, gradients, corners],
        },
    ]
}
