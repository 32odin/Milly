use super::*;
use milly_api::{Permissions, SettingValue};
use milly_kernel::PluginSetting;

use crate::plugins::{PluginInfo, PluginSource};

fn titled(name: &str, version: &str) -> String {
    if version.is_empty() {
        name.to_owned()
    } else {
        format!("{name} {version}")
    }
}

fn source_label(source: PluginSource) -> String {
    match source {
        PluginSource::BuiltIn => t("settings.plugins.builtin"),
        PluginSource::VaultPack => t("settings.plugins.vaultPack"),
    }
}

fn owner_label(ctx: &Context, plugin: &str) -> String {
    ctx.installed_plugins
        .iter()
        .find(|info| info.id == plugin)
        .map_or_else(|| plugin.to_owned(), |info| info.name.clone())
}

fn permission_labels(permissions: &Permissions) -> String {
    let mut labels = Vec::new();
    if permissions.vault_read {
        labels.push(t("settings.plugins.permission.vaultRead"));
    }
    if permissions.vault_write {
        labels.push(t("settings.plugins.permission.vaultWrite"));
    }
    if permissions.network {
        labels.push(t("settings.plugins.permission.network"));
    }
    if permissions.filesystem {
        labels.push(t("settings.plugins.permission.filesystem"));
    }
    if permissions.microphone {
        labels.push(t("settings.plugins.permission.microphone"));
    }
    labels.join(" · ")
}

fn setting_row(ctx: &Context, setting: &PluginSetting, index: usize) -> Row {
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
    let description = t_with(
        "settings.plugins.owner",
        &[("plugin", &owner_label(ctx, &setting.plugin)), ("key", &setting.key)],
    );
    bound(setting.title.clone(), Some(description), control, Setter::Plugin(index))
}

fn catalog_buttons(ctx: &Context, entry: &CatalogRow) -> Control {
    let mut buttons = Vec::new();
    match entry.installed.as_deref() {
        Some(version) if version == entry.version => {
            buttons.push(Button::new(t("settings.plugins.installedShort"), Action::CatalogRefresh).enabled(false));
        }
        Some(_) => buttons.push(Button::new(t("settings.plugins.update"), Action::CatalogInstall(entry.id.clone()))),
        None => buttons.push(Button::new(t("settings.plugins.install"), Action::CatalogInstall(entry.id.clone()))),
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
    let busy = matches!(&ctx.catalog.status, CatalogStatus::Installing(current) | CatalogStatus::RollingBack(current) if current == &entry.id);
    let failed = ctx.catalog.error.as_deref().is_some_and(|error| error.contains(&entry.id));
    if busy {
        for button in &mut buttons {
            button.enabled = false;
        }
        Control::Indicated(buttons, Indicator::Syncing)
    } else if failed {
        Control::Indicated(buttons, Indicator::Failed)
    } else {
        Control::Buttons(buttons)
    }
}

fn catalog_description(entry: &CatalogRow) -> String {
    let mut description = if entry.description.is_empty() {
        format!("{} · {}", entry.id, entry.version)
    } else {
        format!("{} · {} · {}", entry.id, entry.version, entry.description)
    };
    if let Some(installed) = &entry.installed {
        description = format!("{} · {}", description, t_with("settings.plugins.rowInstalled", &[("version", installed)]));
    }
    if let Some(cached) = &entry.cached {
        description = format!("{} · {}", description, t_with("settings.plugins.rowCached", &[("version", cached)]));
    }
    description
}

fn installed_rows(ctx: &Context) -> Vec<Row> {
    ctx.installed_plugins
        .iter()
        .map(|plugin| {
            let mut description = format!("{} · {}", plugin.id, source_label(plugin.source));
            if let Some(error) = &plugin.error {
                description = format!("{description} · {error}");
            }
            let mut row = info(
                titled(&plugin.name, &plugin.version),
                Some(description),
                Control::Buttons(vec![Button::new(t("settings.plugins.open"), Action::PluginOpen(plugin.id.clone()))]),
            );
            row.tag = Some((
                if plugin.enabled { t("settings.plugins.enabled") } else { t("settings.plugins.disabled") },
                if plugin.enabled { Tone::Success } else { Tone::Muted },
            ));
            row
        })
        .collect()
}

fn detail_blocks(_config: &AppConfig, ctx: &Context, plugin: &PluginInfo) -> Vec<Block> {
    let mut buttons = Vec::new();
    if let Some(entry) = ctx.catalog.entries.iter().find(|entry| entry.id == plugin.id) {
        match catalog_buttons(ctx, entry) {
            Control::Buttons(found) | Control::Indicated(found, _) => buttons.extend(found),
            _ => {}
        }
    }
    if let Some(url) = &plugin.repository {
        buttons.push(Button::new(t("settings.plugins.detail.openSource"), Action::OpenUrl(url.clone())));
    }
    let control = if buttons.is_empty() {
        Control::Status { text: source_label(plugin.source), tone: Tone::Muted }
    } else {
        Control::Buttons(buttons)
    };
    let mut main = info(titled(&plugin.name, &plugin.version), (!plugin.description.is_empty()).then(|| plugin.description.clone()), control);
    main.tag = Some((
        if plugin.enabled { t("settings.plugins.enabled") } else { t("settings.plugins.disabled") },
        if plugin.enabled { Tone::Success } else { Tone::Muted },
    ));
    let mut rows = vec![
        main,
        info(
            t("settings.plugins.detail.id"),
            Some(format!("{} · {}", plugin.id, source_label(plugin.source))),
            Control::Status { text: plugin.version.clone(), tone: Tone::Muted },
        ),
    ];
    if let Some(index) = ctx.installed_plugins.iter().position(|info| info.id == plugin.id) {
        rows.push(bound(
            t("settings.plugins.detail.enabled"),
            None,
            Control::Switch(plugin.enabled),
            Setter::PluginEnabled(index),
        ));
    }
    let permissions = permission_labels(&plugin.permissions);
    if !permissions.is_empty() {
        rows.push(info(
            t("settings.plugins.detail.permissions"),
            Some(permissions),
            Control::Status { text: t("settings.plugins.detail.permissionsHint"), tone: Tone::Muted },
        ));
    }
    if let Some(error) = &plugin.error {
        rows.push(info(
            t("settings.plugins.detail.error"),
            None,
            Control::Status { text: error.clone(), tone: Tone::Danger },
        ));
    }
    for (index, setting) in ctx.plugin_settings.iter().enumerate() {
        if setting.plugin == plugin.id {
            rows.push(setting_row(ctx, setting, index));
        }
    }
    rows.push(info(
        t("settings.plugins.detail.back"),
        None,
        Control::Buttons(vec![Button::new(t("settings.plugins.detail.back"), Action::PluginBack)]),
    ));
    vec![Block { title: plugin.name.clone(), rows }]
}

fn all_settings_blocks(ctx: &Context) -> Vec<Block> {
    let mut rows = vec![bound(
        t("settings.plugins.search"),
        Some(t("settings.plugins.searchHint")),
        Control::Text { value: ctx.plugin_query.clone(), commit: false },
        Setter::PluginSearch,
    )];
    let query = ctx.plugin_query.trim().to_lowercase();
    for (index, setting) in ctx.plugin_settings.iter().enumerate() {
        let info = ctx.installed_plugins.iter().find(|info| info.id == setting.plugin);
        let name = owner_label(ctx, &setting.plugin);
        let description = info.map_or_else(String::new, |info| info.description.clone());
        let haystack = format!("{} {} {} {} {}", setting.title, setting.key, name, setting.plugin, description).to_lowercase();
        if !query.is_empty() && !haystack.contains(&query) {
            continue;
        }
        rows.push(setting_row(ctx, setting, index));
    }
    vec![Block { title: t("settings.plugins.settingsSection"), rows }]
}

pub(super) fn plugins(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    if let Some(id) = &ctx.plugin_page
        && let Some(plugin) = ctx.installed_plugins.iter().find(|plugin| &plugin.id == id)
    {
        return detail_blocks(config, ctx, plugin);
    }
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
        rows.push(info(titled(&entry.name, &entry.version), Some(catalog_description(entry)), catalog_buttons(ctx, entry)));
    }
    if ctx.catalog.cache_count > 0 {
        let size = super::trash::format_size(ctx.catalog.cache_bytes);
        rows.push(info(
            t("settings.plugins.cache"),
            Some(t_with("settings.plugins.cacheHint", &[("count", &ctx.catalog.cache_count.to_string()), ("size", &size)])),
            Control::Buttons(vec![Button::new(t("settings.plugins.clearCache"), Action::CatalogClearCache).icon(ButtonIcon::Trash)]),
        ));
    }
    let mut blocks = vec![
        Block { title: t("settings.plugins.section"), rows },
        Block { title: t("settings.plugins.installedSection"), rows: installed_rows(ctx) },
    ];
    blocks.extend(all_settings_blocks(ctx));
    blocks
}
