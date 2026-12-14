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
            CatalogStatus::RollingBack(id) => t_with("settings.plugins.rollingBack", &[("id", id)]),
            CatalogStatus::RolledBack { id, version } => t_with("settings.plugins.rolledBack", &[("id", id), ("version", version)]),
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
        let mut buttons = Vec::new();
        match entry.installed.as_deref() {
            Some(version) if version == entry.version => {
                buttons.push(Button::new(t("settings.plugins.installedShort"), Action::CatalogRefresh).enabled(false));
            }
            Some(_) => buttons.push(Button::new(t("settings.plugins.update"), action)),
            None => buttons.push(Button::new(t("settings.plugins.install"), action)),
        }
        if entry.installed.is_some()
            && let Some(cached) = &entry.cached
            && Some(cached.as_str()) != entry.installed.as_deref()
        {
            buttons.push(
                Button::new(t("settings.plugins.rollback"), Action::CatalogRollback(entry.id.clone(), cached.clone()))
                    .icon(ButtonIcon::Undo),
            );
        }
        let mut description = if entry.description.is_empty() {
            format!("{} · {}", entry.id, entry.version)
        } else {
            format!("{} · {} · {}", entry.id, entry.version, entry.description)
        };
        if let Some(installed) = &entry.installed {
            description = format!("{description} · {}", t_with("settings.plugins.rowInstalled", &[("version", installed)]));
        }
        if let Some(cached) = &entry.cached {
            description = format!("{description} · {}", t_with("settings.plugins.rowCached", &[("version", cached)]));
        }
        rows.push(info(format!("{} {}", entry.name, entry.version), Some(description), Control::Buttons(buttons)));
    }
    if ctx.catalog.cache_count > 0 {
        let size = super::trash::format_size(ctx.catalog.cache_bytes);
        rows.push(info(
            t("settings.plugins.cache"),
            Some(t_with("settings.plugins.cacheHint", &[("count", &ctx.catalog.cache_count.to_string()), ("size", &size)])),
            Control::Buttons(vec![Button::new(t("settings.plugins.clearCache"), Action::CatalogClearCache).icon(ButtonIcon::Trash)]),
        ));
    }
    vec![Block { title: t("settings.plugins.section"), rows }]
}
