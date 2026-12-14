use super::*;

pub(super) fn plugins(config: &AppConfig) -> Vec<Block> {
    let p = &config.plugins;
    vec![Block {
        title: t("settings.plugins.section"),
        rows: vec![
            row(
                t("settings.plugins.catalogUrl"),
                Some(t("settings.plugins.catalogUrlHint")),
                Control::Text {
                    value: p.catalog_url.clone(),
                    commit: true,
                },
                |c, v| c.plugins.catalog_url = text(v),
            ),
            row(
                t("settings.plugins.trustKey"),
                Some(t("settings.plugins.trustKeyHint")),
                Control::Text {
                    value: p.trust_key.clone(),
                    commit: true,
                },
                |c, v| c.plugins.trust_key = text(v),
            ),
            row(
                t("settings.plugins.requireSignature"),
                Some(t("settings.plugins.requireSignatureHint")),
                Control::Switch(p.require_signature),
                |c, v| c.plugins.require_signature = flag(v),
            ),
        ],
    }]
}
