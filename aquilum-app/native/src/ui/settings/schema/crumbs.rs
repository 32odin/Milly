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
    let plugin = ctx.installed_plugins.iter().find(|plugin| &plugin.id == id);
    let name = plugin.map_or_else(|| id.clone(), super::plugins::plugin_title);
    let root = if plugin.is_some_and(|plugin| plugin.source == crate::plugins::PluginSource::BuiltIn) {
        t("settings.plugins.scope.builtin")
    } else {
        t("settings.plugins.tab.available")
    };
    vec![
        Crumb { label: root, action: Some(Action::PluginBack) },
        Crumb { label: name, action: None },
    ]
}
