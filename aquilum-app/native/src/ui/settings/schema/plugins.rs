use super::*;
use milly_api::SettingValue;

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
        let (status, tone) = match &ctx.catalog.status {
            CatalogStatus::Idle => (t("settings.plugins.idle"), Tone::Muted),
            CatalogStatus::Loading => (t("settings.plugins.loading"), Tone::Muted),
            CatalogStatus::Ready => (t("settings.plugins.ready"), Tone::Muted),
            CatalogStatus::Installing(id) => (t_with("settings.plugins.installing", &[("id", id)]), Tone::Muted),
            CatalogStatus::Installed(id) => (t_with("settings.plugins.installed", &[("id", id)]), Tone::Success),
            CatalogStatus::RollingBack(id) => (t_with("settings.plugins.rollingBack", &[("id", id)]), Tone::Muted),
            CatalogStatus::RolledBack { id, version } => (t_with("settings.plugins.rolledBack", &[("id", id), ("version", version)]), Tone::Success),
        };
        rows.push(info(
            t("settings.plugins.status"),
            None,
            Control::Status { text: status, tone },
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
        let busy = matches!(&ctx.catalog.status, CatalogStatus::Installing(current) | CatalogStatus::RollingBack(current) if current == &entry.id);
        let failed = ctx.catalog.error.as_deref().is_some_and(|error| error.contains(&entry.id));
        let control = if busy {
            for button in &mut buttons {
                button.enabled = false;
            }
            Control::Indicated(buttons, Indicator::Syncing)
        } else if failed {
            Control::Indicated(buttons, Indicator::Failed)
        } else {
            Control::Buttons(buttons)
        };
        rows.push(info(format!("{} {}", entry.name, entry.version), Some(description), control));
    }
    if ctx.catalog.cache_count > 0 {
        let size = super::trash::format_size(ctx.catalog.cache_bytes);
        rows.push(info(
            t("settings.plugins.cache"),
            Some(t_with("settings.plugins.cacheHint", &[("count", &ctx.catalog.cache_count.to_string()), ("size", &size)])),
            Control::Buttons(vec![Button::new(t("settings.plugins.clearCache"), Action::CatalogClearCache).icon(ButtonIcon::Trash)]),
        ));
    }
    let mut blocks = vec![Block { title: t("settings.plugins.section"), rows }];
    if !ctx.plugin_settings.is_empty() {
        let rows = ctx
            .plugin_settings
            .iter()
            .enumerate()
            .map(|(index, setting)| {
                let control = match &setting.value {
                    SettingValue::Bool(value) => Control::Switch(*value),
                    SettingValue::Text(value) => Control::Text {
                        value: value.clone(),
                        commit: true,
                    },
                    SettingValue::Number(value) => Control::Number(Number::new(
                        *value,
                        -1_000_000_000.0,
                        1_000_000_000.0,
                        1.0,
                    )),
                };
                let mut description = String::new();
                if !setting.plugin.is_empty() {
                    description.push_str(&setting.plugin);
                }
                if !setting.key.is_empty() {
                    if !description.is_empty() {
                        description.push_str(" · ");
                    }
                    description.push_str(&setting.key);
                }
                bound(
                    setting.title.clone(),
                    (!description.is_empty()).then_some(description),
                    control,
                    Setter::Plugin(index),
                )
            })
            .collect::<Vec<_>>();
        blocks.push(Block {
            title: t("settings.plugins.settingsSection"),
            rows,
        });
    }
    blocks
}
