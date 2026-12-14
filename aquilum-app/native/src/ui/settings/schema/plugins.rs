use super::*;

pub(super) fn plugins(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    let p = &config.plugins;
    let mut rows = vec![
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
        info(
            t("settings.plugins.catalog"),
            None,
            Control::Buttons(vec![Button::new(
                t("settings.plugins.refresh"),
                Action::CatalogRefresh,
            )]),
        ),
    ];
    if let Some(error) = &ctx.catalog.error {
        rows.push(info(
            t("settings.plugins.status"),
            None,
            Control::Status {
                text: error.clone(),
                tone: Tone::Danger,
            },
        ));
    } else {
        let status = match &ctx.catalog.status {
            CatalogStatus::Idle => t("settings.plugins.idle"),
            CatalogStatus::Loading => t("settings.plugins.loading"),
            CatalogStatus::Ready => t("settings.plugins.ready"),
            CatalogStatus::Installing(id) => t_with("settings.plugins.installing", &[("id", id)]),
            CatalogStatus::Installed(id) => t_with("settings.plugins.installed", &[("id", id)]),
        };
        rows.push(info(
            t("settings.plugins.status"),
            None,
            Control::Status {
                text: status,
                tone: Tone::Muted,
            },
        ));
    }
    for entry in &ctx.catalog.entries {
        let action = Action::CatalogInstall(entry.id.clone());
        let button = match entry.installed.as_deref() {
            Some(version) if version == entry.version => {
                Button::new(t("settings.plugins.installedShort"), Action::CatalogRefresh).enabled(false)
            }
            Some(_) => Button::new(t("settings.plugins.update"), action),
            None => Button::new(t("settings.plugins.install"), action),
        };
        let description = if entry.description.is_empty() {
            format!("{} · {}", entry.id, entry.version)
        } else {
            format!("{} · {} · {}", entry.id, entry.version, entry.description)
        };
        rows.push(info(format!("{} {}", entry.name, entry.version), Some(description), Control::Buttons(vec![button])));
    }
    vec![Block { title: t("settings.plugins.section"), rows }]
}
