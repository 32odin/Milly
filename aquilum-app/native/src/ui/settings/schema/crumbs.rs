use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Crumb {
    pub label: String,
    pub action: Option<Action>,
}

/// Subpage trail for the Plugins section: hub -> installed list -> plugin page.
pub fn breadcrumbs(section: Section, ctx: &Context) -> Vec<Crumb> {
    if section != Section::Plugins {
        return Vec::new();
    }
    if let Some(id) = &ctx.plugin_page {
        let name = ctx
            .installed_plugins
            .iter()
            .find(|plugin| &plugin.id == id)
            .map_or_else(|| id.clone(), |plugin| plugin.name.clone());
        return vec![
            Crumb { label: t("settings.nav.plugins"), action: Some(Action::PluginHome) },
            Crumb { label: t("settings.plugins.installedSection"), action: Some(Action::PluginInstalled) },
            Crumb { label: name, action: None },
        ];
    }
    if ctx.plugin_installed {
        return vec![
            Crumb { label: t("settings.nav.plugins"), action: Some(Action::PluginHome) },
            Crumb { label: t("settings.plugins.installedSection"), action: None },
        ];
    }
    Vec::new()
}
