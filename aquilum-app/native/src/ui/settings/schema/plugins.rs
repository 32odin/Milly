use super::*;
use milly_api::{Permissions, SettingValue};
use milly_kernel::PluginSetting;

use crate::plugin_github::{AssetView, SignatureStatus, TOKEN_SECRET};
use crate::plugins::{PluginInfo, PluginJournalEntry, PluginJournalEvent, PluginSource};

const PLUGIN_JOURNAL_ROWS: usize = 50;
use crate::ui::icons;
use crate::ui::widgets::PluginTone;

fn plugin_tile(id: &str, source: PluginSource) -> RowIcon {
    match id {
        "milly.daily-notes" => RowIcon::new(icons::CALENDAR, PluginTone::Blue),
        "milly.mermaid" => RowIcon::new(icons::WORKFLOW, PluginTone::Green),
        "milly.math" => RowIcon::new(icons::SIGMA, PluginTone::Teal),
        "milly.bases" => RowIcon::new(icons::DATABASE, PluginTone::Blue),
        "milly.dataview" => RowIcon::new(icons::LIST_TREE, PluginTone::Purple),
        "milly.speech" => RowIcon::new(icons::MIC, PluginTone::Pink),
        "milly.books" => RowIcon::new(icons::BOOK_OPEN, PluginTone::Orange),
        "milly.canvas" => RowIcon::new(icons::WORKFLOW, PluginTone::Teal),
        _ => match source {
            PluginSource::BuiltIn => RowIcon::new(icons::PLUG, PluginTone::Neutral),
            PluginSource::VaultPack => RowIcon::new(icons::PACKAGE, PluginTone::Orange),
            PluginSource::GitHub => RowIcon::new(icons::CODE_XML, PluginTone::Purple),
            PluginSource::Dev => RowIcon::new(icons::CODE_XML, PluginTone::Green),
            PluginSource::Server => RowIcon::new(icons::PLUG, PluginTone::Blue),
        },
    }
}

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
        PluginSource::Server => t("settings.plugins.catalogSource"),
        PluginSource::GitHub => t("settings.plugins.github"),
        PluginSource::Dev => t("settings.plugins.devSource"),
    }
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
    if permissions.git {
        labels.push(t("settings.plugins.permission.git"));
    }
    labels.join(" · ")
}

/// Per-plugin health shown on the plugin detail page: active, disabled or
/// broken (a load or activation error is reported by the error row).
fn plugin_health(plugin: &PluginInfo) -> (String, Tone) {
    if plugin.error.is_some() {
        (t("settings.plugins.health.broken"), Tone::Danger)
    } else if !plugin.missing_permissions.is_empty() {
        (t("settings.plugins.health.needsPermissions"), Tone::Danger)
    } else if plugin.enabled {
        (t("settings.plugins.health.active"), Tone::Success)
    } else {
        (t("settings.plugins.health.disabled"), Tone::Muted)
    }
}

fn journal_event(event: PluginJournalEvent) -> (&'static str, Tone) {
    match event {
        PluginJournalEvent::Activated => ("settings.plugins.journalEvent.activated", Tone::Success),
        PluginJournalEvent::Denied => ("settings.plugins.journalEvent.denied", Tone::Danger),
        PluginJournalEvent::Failed => ("settings.plugins.journalEvent.failed", Tone::Danger),
        PluginJournalEvent::Granted => ("settings.plugins.journalEvent.granted", Tone::Secondary),
        PluginJournalEvent::Installed => ("settings.plugins.journalEvent.installed", Tone::Success),
        PluginJournalEvent::Enabled => ("settings.plugins.journalEvent.enabled", Tone::Secondary),
        PluginJournalEvent::Disabled => ("settings.plugins.journalEvent.disabled", Tone::Muted),
        PluginJournalEvent::SafeMode => ("settings.plugins.journalEvent.safeMode", Tone::Muted),
    }
}

fn journal_row(entry: &PluginJournalEntry) -> Row {
    let when = crate::dates::date_time(entry.at_ms.max(0) as u64);
    let mut parts = vec![when];
    if !entry.source.is_empty() {
        parts.push(entry.source.clone());
    }
    if !entry.permissions.is_empty() {
        let labels = entry
            .permissions
            .iter()
            .map(|id| crate::plugin_update::permission_label(id))
            .collect::<Vec<_>>()
            .join(" · ");
        parts.push(labels);
    }
    if let Some(message) = entry.message.as_deref().filter(|message| !message.is_empty()) {
        parts.push(message.to_owned());
    }
    let mut row = info(
        if entry.version.is_empty() {
            entry.plugin.clone()
        } else {
            format!("{} {}", entry.plugin, entry.version)
        },
        Some(parts.join(" · ")),
        Control::Note,
    );
    let (key, tone) = journal_event(entry.event);
    row.tag = Some((t(key), tone));
    row
}

fn plugin_journal_block(ctx: &Context) -> Block {
    let total = ctx.plugin_journal.len();
    let mut rows: Vec<Row> = ctx
        .plugin_journal
        .iter()
        .take(PLUGIN_JOURNAL_ROWS)
        .map(journal_row)
        .collect();
    if total == 0 {
        rows.push(info(t("settings.plugins.journalEmpty"), None, Control::Note));
    } else {
        if total > PLUGIN_JOURNAL_ROWS {
            rows.push(info(
                t_with(
                    "settings.plugins.journalMore",
                    &[("shown", &PLUGIN_JOURNAL_ROWS.to_string()), ("total", &total.to_string())],
                ),
                None,
                Control::Note,
            ));
        }
        rows.push(info(
            t("settings.plugins.journalLocal"),
            Some(t_with(
                "settings.plugins.journalEntries",
                &[("count", &total.to_string())],
            )),
            Control::Buttons(vec![Button::new(
                t("settings.plugins.journalClear"),
                Action::PluginJournalClear,
            )]),
        ));
    }
    Block {
        title: t("settings.plugins.journal"),
        rows,
    }
}

fn github_status_row(ctx: &Context) -> Row {
    if let Some(error) = &ctx.github.error {
        return info(
            t("settings.plugins.status"),
            None,
            Control::Status {
                text: error.clone(),
                tone: Tone::Danger,
            },
        );
    }
    let (text, tone) = match ctx.github.status {
        GithubStatus::Idle => (t("settings.plugins.githubIdle"), Tone::Muted),
        GithubStatus::Checking => (t("settings.plugins.githubChecking"), Tone::Muted),
        GithubStatus::Ready => (t("settings.plugins.githubReady"), Tone::Muted),
        GithubStatus::Installing => (t("settings.plugins.githubInstalling"), Tone::Muted),
        GithubStatus::Installed => (t("settings.plugins.githubInstalled"), Tone::Success),
        GithubStatus::UpToDate => (t("settings.plugins.githubUpToDate"), Tone::Muted),
    };
    info(
        t("settings.plugins.status"),
        None,
        Control::Status { text, tone },
    )
}

fn signature_label(signature: &SignatureStatus) -> (String, Tone) {
    match signature {
        SignatureStatus::Unsigned => (t("settings.plugins.githubUnsigned"), Tone::Secondary),
        SignatureStatus::Unverified => (t("settings.plugins.githubUnverified"), Tone::Secondary),
        SignatureStatus::Verified => (t("settings.plugins.githubVerified"), Tone::Success),
        SignatureStatus::Invalid(error) => (
            t_with("settings.plugins.githubInvalid", &[("error", error)]),
            Tone::Danger,
        ),
    }
}

fn signature_warning(signature: &SignatureStatus) -> Option<String> {
    match signature {
        SignatureStatus::Unsigned => Some(t("settings.plugins.githubUnsignedWarning")),
        SignatureStatus::Unverified => Some(t("settings.plugins.githubUnverifiedWarning")),
        SignatureStatus::Verified | SignatureStatus::Invalid(_) => None,
    }
}

fn github_asset_details(asset: &AssetView) -> Vec<Row> {
    let mut rows = vec![
        info(
            t("settings.plugins.githubPlugin"),
            Some(format!("{} {}", asset.manifest.name, asset.manifest.version)),
            Control::Status {
                text: asset.manifest.id.clone(),
                tone: Tone::Muted,
            },
        ),
        info(
            t("settings.plugins.githubAsset"),
            Some(asset.asset.name.clone()),
            Control::Status {
                text: super::trash::format_size(asset.asset.size),
                tone: Tone::Muted,
            },
        ),
        info(
            t("settings.plugins.githubChecksum"),
            Some(asset.sha256.clone()),
            Control::Status {
                text: t("settings.plugins.githubChecksumHint"),
                tone: Tone::Muted,
            },
        ),
    ];
    let permissions = permission_labels(&asset.manifest.permissions);
    if !permissions.is_empty() {
        rows.push(info(
            t("settings.plugins.detail.permissions"),
            Some(permissions),
            Control::Status {
                text: t("settings.plugins.detail.permissionsHint"),
                tone: Tone::Muted,
            },
        ));
    }
    let (signature, tone) = signature_label(&asset.signature);
    rows.push(info(
        t("settings.plugins.githubSignature"),
        signature_warning(&asset.signature),
        Control::Status { text: signature, tone },
    ));
    if let Some(reason) = &asset.compatible {
        rows.push(info(
            t("settings.plugins.githubIncompatible"),
            None,
            Control::Status {
                text: reason.clone(),
                tone: Tone::Danger,
            },
        ));
    }
    rows
}

fn github_preview_rows(ctx: &Context, target: Option<&str>) -> Vec<Row> {
    if ctx.github.target.as_deref() != target {
        return Vec::new();
    }
    let mut rows = vec![github_status_row(ctx)];
    let Some(release) = &ctx.github.release else {
        return rows;
    };
    rows.push(info(
        t("settings.plugins.githubRepo"),
        Some(release.repo.url()),
        Control::Status {
            text: release.repo.slug(),
            tone: Tone::Muted,
        },
    ));
    rows.push(info(
        t("settings.plugins.githubRelease"),
        Some(format!("{} · {}", release.tag, release.commit)),
        Control::Status {
            text: release.name.clone().unwrap_or_else(|| release.tag.clone()),
            tone: Tone::Muted,
        },
    ));
    if let Some(skipped) = &release.skipped {
        rows.push(info(
            t("settings.plugins.githubSkipped"),
            Some(t_with(
                "settings.plugins.githubSkippedHint",
                &[("skipped", skipped), ("shown", &release.tag)],
            )),
            Control::Status {
                text: release.tag.clone(),
                tone: Tone::Muted,
            },
        ));
    }
    if let Some(body) = &release.body
        && !body.trim().is_empty()
    {
        rows.push(info(
            t("settings.plugins.releaseNotes"),
            None,
            Control::Status {
                text: body.clone(),
                tone: Tone::Muted,
            },
        ));
    }
    if release.assets.len() > 1 {
        for (index, asset) in release.assets.iter().enumerate() {
            let mut description = format!(
                "{} {} · {}",
                asset.manifest.name,
                asset.manifest.version,
                super::trash::format_size(asset.asset.size)
            );
            if let Some(reason) = &asset.compatible {
                description = format!("{description} · {reason}");
            }
            let selected = ctx.github.selected == Some(index);
            let button = Button::new(
                if selected {
                    t("settings.plugins.githubSelected")
                } else {
                    t("settings.plugins.githubChoose")
                },
                Action::GithubSelectAsset(index),
            )
            .enabled(!selected && asset.compatible.is_none());
            rows.push(info(
                asset.asset.name.clone(),
                Some(description),
                Control::Buttons(vec![button]),
            ));
        }
    }
    let Some(asset) = ctx
        .github
        .selected
        .and_then(|index| release.assets.get(index))
    else {
        if release.assets.len() > 1 {
            rows.push(info(
                t("settings.plugins.githubChooseHint"),
                None,
                Control::Buttons(vec![Button::new(
                    t("common.cancel"),
                    Action::GithubCancel,
                )]),
            ));
        }
        return rows;
    };
    rows.extend(github_asset_details(asset));
    let mut added = Vec::new();
    if let Some(installed) = target.and_then(|id| {
        ctx.installed_plugins
            .iter()
            .find(|plugin| plugin.id == id)
    }) {
        added = crate::plugin_update::added_permissions(installed, &asset.manifest);
        let removed = crate::plugin_update::removed_permissions(installed, &asset.manifest);
        if installed.version != asset.manifest.version {
            rows.push(info(
                t("settings.plugins.updateVersionChange"),
                None,
                Control::Status {
                    text: format!("{} → {}", installed.version, asset.manifest.version),
                    tone: Tone::Muted,
                },
            ));
        }
        if !removed.is_empty() {
            rows.push(info(
                t("settings.plugins.updatePermissionsRemoved"),
                None,
                Control::Status {
                    text: crate::plugin_update::labels(&removed),
                    tone: Tone::Muted,
                },
            ));
        }
        if !added.is_empty() {
            rows.push(info(
                t("settings.plugins.updatePermissionsAdded"),
                None,
                Control::Status {
                    text: crate::plugin_update::labels(&added),
                    tone: Tone::Secondary,
                },
            ));
        }
    }
    let busy = matches!(
        ctx.github.status,
        GithubStatus::Checking | GithubStatus::Installing
    );
    let install_label = if target.is_some() {
        t("settings.plugins.update")
    } else {
        t("settings.plugins.githubInstall")
    };
    let installed_missing = target
        .and_then(|id| ctx.installed_plugins.iter().find(|plugin| plugin.id == id))
        .is_some_and(|plugin| !plugin.missing_permissions.is_empty());
    let install_action = if target.is_some() {
        if added.is_empty() && !installed_missing {
            Action::GithubInstall
        } else {
            Action::GithubInstallConfirm
        }
    } else if crate::plugins::install_confirmation_permissions(&asset.manifest.permissions).is_empty() {
        Action::GithubInstall
    } else {
        Action::GithubInstallConfirm
    };
    let buttons = vec![
        Button::new(install_label, install_action).enabled(asset.can_install() && !busy),
        Button::new(t("common.cancel"), Action::GithubCancel).enabled(!busy),
    ];
    let control = if matches!(ctx.github.status, GithubStatus::Installing) {
        Control::Indicated(buttons, Indicator::Syncing)
    } else {
        Control::Buttons(buttons)
    };
    rows.push(info(t("settings.plugins.githubConfirm"), None, control));
    rows
}

fn github_install_rows(ctx: &Context) -> Vec<Row> {
    let saved = ctx.secret_names.iter().any(|name| name == TOKEN_SECRET);
    let available = ctx.secrets_warning.is_none();
    let mut rows = vec![
        bound(
            t("settings.plugins.githubRepo"),
            Some(t("settings.plugins.githubRepoHint")),
            Control::Text {
                value: ctx.github_repo.clone(),
                commit: false,
            },
            Setter::GithubRepo,
        ),
        bound(
            t("settings.plugins.githubToken"),
            Some(t("settings.plugins.githubTokenHint")),
            Control::Secret { saved, available },
            Setter::GithubToken,
        ),
        info(
            t("settings.plugins.github"),
            None,
            Control::Buttons(vec![
                Button::new(t("settings.plugins.githubCheck"), Action::GithubCheck).enabled(
                    !matches!(
                        ctx.github.status,
                        GithubStatus::Checking | GithubStatus::Installing
                    ),
                ),
            ]),
        ),
    ];
    if let Some(reason) = &ctx.secrets_warning {
        rows.push(info(
            t("settings.plugins.secretStorage"),
            None,
            Control::Status {
                text: t_with(
                    "settings.plugins.secretsUnavailable",
                    &[("reason", reason)],
                ),
                tone: Tone::Danger,
            },
        ));
    }
    rows.extend(github_preview_rows(ctx, None));
    rows
}

fn setting_visible(setting: &PluginSetting, all: &[PluginSetting]) -> bool {
    let Some(condition) = &setting.show_if else {
        return true;
    };
    all.iter()
        .find(|candidate| candidate.key == condition.key.as_str())
        .is_some_and(|candidate| condition.matches(&candidate.value))
}

fn setting_control(ctx: &Context, setting: &PluginSetting) -> Control {
    if setting.secret {
        return Control::Secret {
            saved: ctx.secret_names.iter().any(|name| name == &setting.key),
            available: ctx.secrets_warning.is_none(),
        };
    }
    match &setting.value {
        SettingValue::Bool(value) => Control::Switch(*value),
        SettingValue::Text(value) if !setting.choices.is_empty() => {
            let options = setting.choices.iter().map(|choice| choice.label.clone()).collect();
            let selected = setting
                .choices
                .iter()
                .position(|choice| &choice.value == value)
                .unwrap_or(0);
            Control::Dropdown { options, selected }
        }
        SettingValue::Text(value) => Control::Text {
            value: value.clone(),
            commit: true,
        },
        SettingValue::Number(value) => {
            let mut min = setting.min.unwrap_or(-1_000_000_000.0);
            let mut max = setting.max.unwrap_or(1_000_000_000.0);
            if min > max {
                std::mem::swap(&mut min, &mut max);
            }
            Control::Number(Number::new(*value, min, max, 1.0))
        }
    }
}

fn setting_row(ctx: &Context, setting: &PluginSetting, index: usize) -> Row {
    let control = setting_control(ctx, setting);
    let description = setting
        .description
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);
    let mut row = bound(setting.title.clone(), description, control, Setter::Plugin(index));
    row.error = setting.error.clone();
    row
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

fn plugin_haystack(plugin: &PluginInfo) -> String {
    format!(
        "{} {} {} {} {}",
        plugin.name,
        plugin.id,
        plugin.description,
        source_label(plugin.source),
        if plugin.enabled { "enabled" } else { "disabled" }
    )
    .to_lowercase()
}

fn setting_haystack(ctx: &Context, setting: &PluginSetting) -> String {
    let info = ctx.installed_plugins.iter().find(|info| info.id == setting.plugin);
    let name = info.map_or_else(|| setting.plugin.clone(), |info| info.name.clone());
    let plugin_description = info.map_or_else(String::new, |info| info.description.clone());
    let setting_description = setting.description.clone().unwrap_or_default();
    let group = setting.group.clone().unwrap_or_default();
    let choices = setting
        .choices
        .iter()
        .map(|choice| format!("{} {}", choice.value, choice.label))
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "{} {} {} {} {} {} {} {}",
        setting.title,
        setting.key,
        name,
        setting.plugin,
        plugin_description,
        setting_description,
        group,
        choices
    )
    .to_lowercase()
}

fn setting_matches(ctx: &Context, setting: &PluginSetting, query: &str) -> bool {
    query.is_empty() || setting_haystack(ctx, setting).contains(query)
}

fn visible_settings<'a>(ctx: &'a Context, plugin_id: &str) -> Vec<(usize, &'a PluginSetting)> {
    let mut settings = ctx
        .plugin_settings
        .iter()
        .enumerate()
        .filter(|(_, setting)| setting.plugin == plugin_id && setting_visible(setting, &ctx.plugin_settings))
        .collect::<Vec<_>>();
    settings.sort_by(|(_, left), (_, right)| {
        left.order
            .unwrap_or(i32::MAX)
            .cmp(&right.order.unwrap_or(i32::MAX))
            .then_with(|| left.key.cmp(&right.key))
    });
    settings
}

fn plugin_matches(ctx: &Context, plugin: &PluginInfo, query: &str) -> bool {
    if query.is_empty() || plugin_haystack(plugin).contains(query) {
        return true;
    }
    visible_settings(ctx, &plugin.id)
        .into_iter()
        .any(|(_, setting)| setting_matches(ctx, setting, query))
}

fn builtin_text(id: &str, name: &str, description: &str) -> (String, String) {
    let (name_key, description_key) = match id {
        "milly.daily-notes" => (
            "settings.plugins.builtinPage.dailyNotes",
            "settings.plugins.builtinPage.dailyNotesDesc",
        ),
        "milly.mermaid" => (
            "settings.plugins.builtinPage.mermaid",
            "settings.plugins.builtinPage.mermaidDesc",
        ),
        "milly.math" => (
            "settings.plugins.builtinPage.math",
            "settings.plugins.builtinPage.mathDesc",
        ),
        "milly.bases" => (
            "settings.plugins.builtinPage.bases",
            "settings.plugins.builtinPage.basesDesc",
        ),
        "milly.dataview" => (
            "settings.plugins.builtinPage.dataview",
            "settings.plugins.builtinPage.dataviewDesc",
        ),
        "milly.speech" => (
            "settings.plugins.builtinPage.speech",
            "settings.plugins.builtinPage.speechDesc",
        ),
        "milly.books" => (
            "settings.plugins.builtinPage.books",
            "settings.plugins.builtinPage.booksDesc",
        ),
        "milly.canvas" => (
            "settings.plugins.builtinPage.canvas",
            "settings.plugins.builtinPage.canvasDesc",
        ),
        "milly.vim" => (
            "settings.plugins.builtinPage.vim",
            "settings.plugins.builtinPage.vimDesc",
        ),
        "milly.git" => (
            "settings.plugins.builtinPage.git",
            "settings.plugins.builtinPage.gitDesc",
        ),
        _ => return (name.to_owned(), description.to_owned()),
    };
    (t(name_key), t(description_key))
}

pub fn plugin_title(plugin: &PluginInfo) -> String {
    builtin_text(&plugin.id, &plugin.name, &plugin.description).0
}

fn plugin_state(plugin: &PluginInfo) -> (String, Tone) {
    if plugin.error.is_some() {
        (t("settings.plugins.state.error"), Tone::Danger)
    } else if !plugin.missing_permissions.is_empty() && plugin.enabled {
        (t("settings.plugins.state.needsPermissions"), Tone::Danger)
    } else if plugin.enabled {
        (t("settings.plugins.enabled"), Tone::Success)
    } else {
        (t("settings.plugins.disabled"), Tone::Muted)
    }
}

pub(super) fn builtin_blocks(ctx: &Context) -> Vec<Block> {
    let raw_query = ctx.plugin_query.trim();
    let query = raw_query.to_lowercase();
    let has_any = ctx
        .installed_plugins
        .iter()
        .any(|plugin| plugin.source == PluginSource::BuiltIn && plugin.id != "milly.core");
    let mut entries = Vec::new();
    for (index, plugin) in ctx.installed_plugins.iter().enumerate() {
        if plugin.source != PluginSource::BuiltIn || plugin.id == "milly.core" {
            continue;
        }
        let (name, description) = builtin_text(&plugin.id, &plugin.name, &plugin.description);
        let haystack = format!(
            "{} {} {} {}",
            plugin.id,
            name,
            description,
            if plugin.enabled { "enabled" } else { "disabled" }
        )
        .to_lowercase();
        if !query.is_empty() && !haystack.contains(&query) {
            continue;
        }
        let mut row = plugin_row(
            name,
            (!description.trim().is_empty()).then_some(description),
            plugin,
            index,
        );
        if plugin.enabled
            && (Section::for_builtin_plugin(&plugin.id).is_some() || !visible_settings(ctx, &plugin.id).is_empty())
        {
            row.extra.push(
                Button::new(
                    t("settings.plugins.openSettings"),
                    Action::PluginOpen(plugin.id.clone()),
                )
                .icon(ButtonIcon::Settings),
            );
        }
        entries.push(row);
    }
    let rows = plugin_list(ctx, has_any, entries, &query, raw_query);
    vec![Block { title: t("settings.plugins.builtinPage.section"), rows }]
}

fn available_blocks(ctx: &Context) -> Vec<Block> {
    let raw_query = ctx.plugin_query.trim();
    let query = raw_query.to_lowercase();
    let third_party_installed = ctx
        .installed_plugins
        .iter()
        .any(|plugin| plugin.source != PluginSource::BuiltIn);
    let catalog_entries = ctx.catalog.entries.iter().any(|entry| {
        !ctx.installed_plugins
            .iter()
            .any(|plugin| plugin.id == entry.id && plugin.source == PluginSource::BuiltIn)
    });
    let has_any = third_party_installed || catalog_entries;
    let mut entries: Vec<(u8, String, Row)> = Vec::new();
    for (index, plugin) in ctx.installed_plugins.iter().enumerate() {
        if plugin.source == PluginSource::BuiltIn {
            continue;
        }
        if !plugin_matches(ctx, plugin, &query) {
            continue;
        }
        let catalog = ctx
            .catalog
            .entries
            .iter()
            .find(|entry| entry.id == plugin.id && plugin.source != PluginSource::Dev);
        let update = catalog.and_then(|entry| {
            (entry.installed.as_deref() == Some(plugin.version.as_str()) && entry.version != plugin.version)
                .then_some(entry.version.as_str())
        });
        let mut description = if plugin.description.trim().is_empty() {
            format!("{} · {}", plugin.id, source_label(plugin.source))
        } else {
            format!("{} · {}", plugin.description.trim(), source_label(plugin.source))
        };
        if let Some(version) = update {
            description = format!(
                "{description} · {}",
                t_with("settings.plugins.updateAvailable", &[("version", version)])
            );
        }
        if !query.is_empty() {
            let matched: Vec<String> = visible_settings(ctx, &plugin.id)
                .into_iter()
                .filter(|(_, setting)| setting_matches(ctx, setting, &query))
                .map(|(_, setting)| setting.title.clone())
                .collect();
            if !matched.is_empty() {
                description = format!(
                    "{description} · {}",
                    t_with("settings.plugins.matchingSettings", &[("settings", &matched.join(", "))])
                );
            }
        }
        let mut row = plugin_row(
            titled(&plugin.name, &plugin.version),
            Some(description),
            plugin,
            index,
        );
        // The Settings button leads to this plugin's own settings page and is
        // shown only when the plugin actually contributes settings. Plugins
        // without settings stay manageable from their row alone.
        if !visible_settings(ctx, &plugin.id).is_empty() {
            row.extra.push(
                Button::new(t("settings.plugins.openSettings"), Action::PluginOpen(plugin.id.clone()))
                    .icon(ButtonIcon::Settings),
            );
        }
        let rank = if plugin.error.is_some() {
            0
        } else if update.is_some() {
            1
        } else if plugin.enabled {
            2
        } else {
            3
        };
        entries.push((rank, plugin.name.to_lowercase(), row));
    }
    for entry in &ctx.catalog.entries {
        if ctx
            .installed_plugins
            .iter()
            .any(|plugin| plugin.id == entry.id && plugin.source == PluginSource::BuiltIn)
        {
            continue;
        }
        if ctx.installed_plugins.iter().any(|plugin| plugin.id == entry.id) {
            continue;
        }
        let description = catalog_description(entry);
        let haystack = format!("{} {} {} {}", entry.id, entry.name, entry.version, description).to_lowercase();
        if !query.is_empty() && !haystack.contains(&query) {
            continue;
        }
        let mut row = info(titled(&entry.name, &entry.version), Some(description), catalog_buttons(ctx, entry));
        row.icon = Some(plugin_tile(&entry.id, PluginSource::Server));
        row.tag = Some((t("settings.plugins.state.notInstalled"), Tone::Muted));
        if ctx.catalog.error.as_deref().is_some_and(|error| error.contains(&entry.id)) {
            row.error = ctx.catalog.error.clone();
        }
        entries.push((4, entry.name.to_lowercase(), row));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let entries = entries.into_iter().map(|(_, _, row)| row).collect();
    let mut rows = Vec::new();
    if ctx.catalog.error.is_some() || !matches!(&ctx.catalog.status, CatalogStatus::Idle) {
        rows.push(catalog_status_row(ctx));
    }
    rows.extend(plugin_list(ctx, has_any, entries, &query, raw_query));
    vec![Block { title: t("settings.plugins.availableSection"), rows }]
}

fn plugin_row(label: String, description: Option<String>, plugin: &PluginInfo, index: usize) -> Row {
    let (state, tone) = plugin_state(plugin);
    let mut row = bound(
        label,
        description,
        Control::Switch(plugin.enabled),
        Setter::PluginEnabled(index),
    );
    row.icon = Some(plugin_tile(&plugin.id, plugin.source));
    row.tag = Some((state, tone));
    row.error = plugin.error.clone();
    if plugin.error.is_some() {
        row.extra.push(Button::new(t("common.retry"), Action::PluginReload));
    }
    if !plugin.missing_permissions.is_empty() && plugin.enabled {
        row.extra.push(Button::new(
            t("settings.plugins.allowPermissions"),
            Action::PluginGrant(index),
        ));
    }
    row
}

fn plugin_list(ctx: &Context, has_any: bool, entries: Vec<Row>, query: &str, raw_query: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    if has_any {
        rows.push(bound(
            t("settings.plugins.searchInstalled"),
            Some(t("settings.plugins.searchInstalledHint")),
            Control::Text { value: ctx.plugin_query.clone(), commit: false },
            Setter::PluginSearch,
        ));
    }
    if !has_any {
        rows.push(info(
            t("settings.plugins.emptyInstalled"),
            Some(t("settings.plugins.emptyInstalledHint")),
            Control::Note,
        ));
    } else if entries.is_empty() && !query.is_empty() {
        rows.push(info(
            t("settings.plugins.noMatchingPlugins"),
            Some(t_with("settings.plugins.noMatchingPluginsHint", &[("query", raw_query)])),
            Control::Note,
        ));
    } else {
        rows.extend(entries);
    }
    rows
}

fn detail_blocks(config: &AppConfig, ctx: &Context, plugin: &PluginInfo) -> Vec<Block> {
    let mut buttons = Vec::new();
    if plugin.source == PluginSource::GitHub {
        if plugin.github.as_ref().is_some_and(|github| !github.repo.is_empty()) {
            buttons.push(Button::new(
                t("settings.plugins.githubCheckUpdates"),
                Action::GithubCheckUpdate(plugin.id.clone()),
            )
            .enabled(!matches!(
                ctx.github.status,
                GithubStatus::Checking | GithubStatus::Installing
            )));
        }
        if let Some(cached) = &plugin.cached_version
            && cached != &plugin.version
        {
            buttons.push(
                Button::new(
                    t("settings.plugins.rollback"),
                    Action::CatalogRollback(plugin.id.clone(), cached.clone()),
                )
                .icon(ButtonIcon::Undo),
            );
        }
    } else if let Some(entry) = ctx
        .catalog
        .entries
        .iter()
        .find(|entry| entry.id == plugin.id && plugin.source != PluginSource::Dev)
    {
        match catalog_buttons(ctx, entry) {
            Control::Buttons(found) | Control::Indicated(found, _) => buttons.extend(found),
            _ => {}
        }
    }
    if let Some(url) = &plugin.repository {
        buttons.push(Button::new(t("settings.plugins.detail.openSource"), Action::OpenUrl(url.clone())));
    }
    let raw_query = ctx.plugin_query.trim();
    let query = raw_query.to_lowercase();
    let all_settings = visible_settings(ctx, &plugin.id);
    let has_settings = !all_settings.is_empty();
    let filtering = !query.is_empty() && !plugin_haystack(plugin).contains(&query);
    let settings: Vec<_> = all_settings
        .into_iter()
        .filter(|(_, setting)| !filtering || setting_matches(ctx, setting, &query))
        .collect();
    let no_matches = has_settings && filtering && settings.is_empty();
    let (state, tone) = plugin_state(plugin);
    let installed = ctx.installed_plugins.iter().position(|info| info.id == plugin.id);
    let control = match installed {
        Some(_) => Control::Switch(plugin.enabled),
        None => Control::Status { text: source_label(plugin.source), tone: Tone::Muted },
    };
    let (name, description) = builtin_text(&plugin.id, &plugin.name, &plugin.description);
    let mut main = info(
        name,
        (!description.trim().is_empty()).then_some(description),
        control,
    );
    if let Some(index) = installed {
        main.setter = Some(Setter::PluginEnabled(index));
    }
    main.icon = Some(plugin_tile(&plugin.id, plugin.source).large());
    main.tag = Some((state, tone));
    main.error = plugin.error.clone();
    if plugin.error.is_some() {
        main.extra.push(Button::new(t("common.retry"), Action::PluginReload));
    }
    if !plugin.missing_permissions.is_empty()
        && let Some(index) = installed
    {
        main.extra.push(Button::new(
            t("settings.plugins.allowPermissions"),
            Action::PluginGrant(index),
        ));
    }
    let mut rows = vec![main];
    if !plugin.missing_permissions.is_empty() {
        let permissions = plugin
            .missing_permissions
            .iter()
            .map(|id| crate::plugin_update::permission_label(id))
            .collect::<Vec<_>>()
            .join(" · ");
        rows.push(info(
            t("settings.plugins.permissionsNeeded"),
            Some(permissions),
            Control::Buttons(
                installed
                    .map(|index| vec![Button::new(t("settings.plugins.allowPermissions"), Action::PluginGrant(index))])
                    .unwrap_or_default(),
            ),
        ));
    }
    if !buttons.is_empty() {
        rows.push(info(
            t("settings.plugins.detail.actions"),
            None,
            Control::Buttons(buttons),
        ));
    }
    rows.extend(github_preview_rows(ctx, Some(&plugin.id)));
    if let Some(reason) = &ctx.secrets_warning {
        rows.push(info(
            t("settings.plugins.secretStorage"),
            None,
            Control::Status {
                text: t_with("settings.plugins.secretsUnavailable", &[("reason", reason)]),
                tone: Tone::Danger,
            },
        ));
    }
    if has_settings {
        rows.push(bound(
            t("settings.plugins.search"),
            Some(t("settings.plugins.searchHint")),
            Control::Text { value: ctx.plugin_query.clone(), commit: false },
            Setter::PluginSearch,
        ));
    }
    if no_matches {
        rows.push(info(
            t("settings.plugins.noMatchingSettings"),
            Some(t_with("settings.plugins.noMatchingSettingsHint", &[("query", raw_query)])),
            Control::Note,
        ));
    }
    let mut blocks = vec![Block { title: String::new(), rows }];
    // Native settings pages owned by a built-in plugin (Dictation/Reader) are
    // rendered inside that plugin's page, never as separate application
    // settings sections.
    if plugin.enabled
        && let Some(section) = Section::for_builtin_plugin(&plugin.id)
    {
        blocks.extend(super::blocks(section, config, ctx));
    }
    let mut groups: Vec<(Option<String>, Vec<Row>, bool)> = Vec::new();
    for (index, setting) in settings {
        let group = setting
            .group
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        let secret = setting.secret;
        let row = setting_row(ctx, setting, index);
        if let Some((_, rows, has_secret)) = groups.iter_mut().find(|(existing, _, _)| existing == &group) {
            rows.push(row);
            *has_secret |= secret;
        } else {
            groups.push((group, vec![row], secret));
        }
    }
    for (group, mut rows, secret) in groups {
        if secret {
            rows.push(info(t("settings.plugins.secretNote"), None, Control::Note));
        }
        let title = group.unwrap_or_else(|| t("settings.plugins.detail.settings"));
        blocks.push(Block { title, rows });
    }
    let mut details = vec![info(
        t("settings.plugins.detail.id"),
        Some(format!("{} · {}", plugin.id, source_label(plugin.source))),
        Control::Status { text: plugin.version.clone(), tone: Tone::Muted },
    )];
    let (health_text, health_tone) = plugin_health(plugin);
    let rollback = plugin
        .cached_version
        .as_ref()
        .filter(|cached| cached.as_str() != plugin.version.as_str())
        .map(|cached| {
            t_with("settings.plugins.detail.rollbackAvailable", &[("version", cached.as_str())])
        });
    details.push(info(
        t("settings.plugins.detail.health"),
        rollback,
        Control::Status { text: health_text, tone: health_tone },
    ));
    let permissions = permission_labels(&plugin.permissions);
    if !permissions.is_empty() {
        details.push(info(
            t("settings.plugins.detail.permissions"),
            Some(permissions),
            Control::Status { text: t("settings.plugins.detail.permissionsHint"), tone: Tone::Muted },
        ));
    }
    blocks.push(Block { title: t("settings.plugins.detail.details"), rows: details });
    blocks
}

pub(super) fn plugins(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    if ctx.plugin_page.is_none() && ctx.plugin_scope == PluginScope::Builtin {
        return builtin_blocks(ctx);
    }
    plugins_for_tab(config, ctx, ctx.plugin_tab)
}

pub(super) fn plugins_for_tab(config: &AppConfig, ctx: &Context, tab: PluginTab) -> Vec<Block> {
    if let Some(id) = &ctx.plugin_page
        && let Some(plugin) = ctx.installed_plugins.iter().find(|plugin| &plugin.id == id)
    {
        return detail_blocks(config, ctx, plugin);
    }
    match tab {
        PluginTab::Available => available_blocks(ctx),
        PluginTab::Advanced => advanced_blocks(config, ctx),
    }
}

fn catalog_status_row(ctx: &Context) -> Row {
    if let Some(error) = &ctx.catalog.error {
        let mut row = info(
            t("settings.plugins.status"),
            None,
            Control::Status {
                text: error.clone(),
                tone: Tone::Danger,
            },
        );
        row.extra.push(Button::new(t("common.retry"), Action::CatalogRefresh));
        return row;
    }
    let (status, tone) = match &ctx.catalog.status {
        CatalogStatus::Idle => (t("settings.plugins.idle"), Tone::Muted),
        CatalogStatus::Loading => (t("settings.plugins.loading"), Tone::Muted),
        CatalogStatus::Ready => (t("settings.plugins.ready"), Tone::Muted),
        CatalogStatus::UpToDate => (t("settings.plugins.catalogUpToDate"), Tone::Muted),
        CatalogStatus::Installing(id) => (t_with("settings.plugins.installing", &[("id", id)]), Tone::Muted),
        CatalogStatus::Installed(id) => (t_with("settings.plugins.installed", &[("id", id)]), Tone::Success),
        CatalogStatus::RollingBack(id) => (t_with("settings.plugins.rollingBack", &[("id", id)]), Tone::Muted),
        CatalogStatus::RolledBack { id, version } => (t_with("settings.plugins.rolledBack", &[("id", id), ("version", version)]), Tone::Success),
    };
    info(
        t("settings.plugins.status"),
        None,
        Control::Status { text: status, tone },
    )
}

fn advanced_blocks(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    let p = &config.plugins;
    let mut rows = vec![
        bound(
            t("settings.plugins.safeMode"),
            Some(t("settings.plugins.safeModeHint")),
            Control::Switch(ctx.vault_safe_mode),
            Setter::PluginSafeMode,
        ),
        row(
            t("settings.plugins.catalogUrl"),
            Some(if p.catalog_url.trim().is_empty() {
                format!(
                    "{} · {}",
                    t("settings.plugins.catalogUrlHint"),
                    t("settings.plugins.catalogUrlBuiltin")
                )
            } else {
                t("settings.plugins.catalogUrlHint")
            }),
            Control::Text {
                value: p.catalog_url.clone(),
                commit: true,
            },
            |c, v| c.plugins.catalog_url = text(v),
        ),
        row(
            t("settings.plugins.trustKey"),
            Some(if p.trust_key.trim().is_empty() {
                format!(
                    "{} · {}",
                    t("settings.plugins.trustKeyHint"),
                    t("settings.plugins.trustKeyBuiltin")
                )
            } else {
                t("settings.plugins.trustKeyHint")
            }),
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
        row(
            t("settings.plugins.devFolder"),
            Some(t("settings.plugins.devFolderHint")),
            Control::Text {
                value: p.dev_folder.clone(),
                commit: true,
            },
            |c, v| c.plugins.dev_folder = text(v),
        ),
        info(
            t("settings.plugins.catalog"),
            None,
            Control::Buttons(vec![Button::new(
                t("settings.plugins.refresh"),
                Action::CatalogRefresh,
            )
            .enabled(!matches!(&ctx.catalog.status, CatalogStatus::Loading))]),
        ),
        info(
            t("settings.plugins.devReload"),
            None,
            Control::Buttons(vec![Button::new(
                t("settings.plugins.reloadPlugins"),
                Action::PluginReload,
            )]),
        ),
    ];
    rows.push(catalog_status_row(ctx));
    if ctx.catalog.cache_count > 0 {
        let size = super::trash::format_size(ctx.catalog.cache_bytes);
        rows.push(info(
            t("settings.plugins.cache"),
            Some(t_with("settings.plugins.cacheHint", &[("count", &ctx.catalog.cache_count.to_string()), ("size", &size)])),
            Control::Buttons(vec![Button::new(t("settings.plugins.clearCache"), Action::CatalogClearCache).icon(ButtonIcon::Trash)]),
        ));
    }
    vec![
        Block { title: t("settings.plugins.section"), rows },
        Block { title: t("settings.plugins.githubSection"), rows: github_install_rows(ctx) },
        plugin_journal_block(ctx),
    ]
}
