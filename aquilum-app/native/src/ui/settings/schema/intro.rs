use aquilum_core::speech::Tier;

use super::*;
use crate::dictation::Progress;

#[derive(Clone, Debug, PartialEq)]
pub struct SectionIntro {
    pub description: String,
    pub actions: Vec<Button>,
}

pub fn intro(section: Section, config: &AppConfig, ctx: &Context) -> Option<SectionIntro> {
    if section == Section::Plugins
        && let Some(id) = &ctx.plugin_page
    {
        // A built-in plugin with a native settings page keeps its own intro
        // (description and contextual actions) inside its plugin page while
        // the plugin is enabled.
        let enabled = ctx.installed_plugins.iter().any(|plugin| plugin.id == *id && plugin.enabled);
        return enabled.then(|| Section::for_builtin_plugin(id)).flatten().and_then(|native| intro(native, config, ctx));
    }
    let description_key = if section == Section::Mcp && !crate::system::DESKTOP {
        "settings.intro.apps"
    } else {
        match section {
            Section::Ui => "settings.intro.ui",
            Section::Editor => "settings.intro.editor",
            Section::Reading => "settings.intro.reading",
            Section::Reader => "settings.intro.reader",
            Section::Data => "settings.intro.data",
            Section::Analysis => "settings.intro.analysis",
            Section::BuiltinPlugins => "settings.intro.builtinPlugins",
            Section::Plugins if ctx.plugin_scope == PluginScope::Builtin => "settings.intro.builtinPlugins",
            Section::Plugins => "settings.intro.plugins",
            Section::Mcp => "settings.intro.mcp",
            Section::History => "settings.intro.history",
            Section::Trash => "settings.intro.trash",
            Section::Sync => "settings.intro.sync",
            Section::Dictation => "settings.intro.dictation",
            Section::System => "settings.intro.system",
            Section::Shortcuts => "settings.intro.shortcuts",
        }
    };
    let actions = match section {
        Section::Ui => vec![
            Button::new(t("settings.ui.exportThemeButton"), Action::ExportTheme).enabled(ctx.workspace.is_some()),
        ],
        Section::Data => {
            let mut actions = Vec::new();
            if crate::system::DESKTOP {
                actions.push(Button::new(t("common.openFolder"), Action::OpenVaultFolder).enabled(ctx.workspace.is_some()));
            }
            if let Some(workspace) = &ctx.workspace
                && !templates_path(workspace, &config.templates.folder).is_dir()
            {
                actions.push(Button::new(t("settings.templates.createButton"), Action::CreateTemplates));
            }
            actions
        }
        Section::Plugins if ctx.plugin_scope == PluginScope::Builtin => vec![
            Button::new(t("settings.plugins.reloadPlugins"), Action::PluginReload),
        ],
        Section::Plugins => vec![
            Button::new(t("extensions.open"), Action::OpenExtensions),
            Button::new(t("settings.plugins.reloadPlugins"), Action::PluginReload),
        ],
        Section::Trash if crate::system::DESKTOP => vec![
            Button::new(t("settings.trash.open"), Action::OpenTrash).enabled(ctx.workspace.is_some()),
        ],
        Section::System => vec![Button::new(t("whatsNew.open"), Action::WhatsNew)],
        Section::Dictation => dictation_actions(config, ctx),
        _ => Vec::new(),
    };
    Some(SectionIntro { description: t(description_key), actions })
}

fn dictation_actions(config: &AppConfig, ctx: &Context) -> Vec<Button> {
    let Some(state) = &ctx.dictation else {
        return Vec::new();
    };
    let tier = Tier::from_key(&config.dictation.model);
    match &state.progress {
        Progress::Running { .. } => vec![Button::new(t("common.cancel"), Action::DictationCancel)],
        Progress::Failed(_) => vec![Button::new(t("settings.dictation.retry"), Action::DictationDownload)],
        Progress::Idle => match state.installed {
            None => vec![Button::new(t("settings.dictation.download"), Action::DictationDownload)],
            Some(installed) if installed != tier => {
                vec![Button::new(t("settings.dictation.apply"), Action::DictationDownload)]
            }
            Some(_) => Vec::new(),
        },
    }
}
