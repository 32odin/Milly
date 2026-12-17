use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Crumb {
    pub label: String,
    pub action: Option<Action>,
}

/// Subpage trail for the Plugins section: available list -> plugin page.
pub fn breadcrumbs(section: Section, ctx: &Context) -> Vec<Crumb> {
    if section != Section::Plugins {
        return Vec::new();
    }
    let Some(id) = &ctx.plugin_page else {
        return Vec::new();
    };
    let name = ctx
        .installed_plugins
        .iter()
        .find(|plugin| &plugin.id == id)
        .map_or_else(|| id.clone(), |plugin| plugin.name.clone());
    vec![
        Crumb { label: t("settings.plugins.tab.available"), action: Some(Action::PluginBack) },
        Crumb { label: name, action: None },
    ]
}
