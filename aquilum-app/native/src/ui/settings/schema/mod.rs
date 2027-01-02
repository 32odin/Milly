use std::path::{Path, PathBuf};

use aquilum_core::files::deletions::{TrashedDeletion, deletion_page_impl};
use aquilum_core::files::trash::trash_state_impl;
use aquilum_core::history;
use aquilum_core::mcp::McpStatus;
use aquilum_core::sync::SyncStatus;
use aquilum_core::settings::models::{AppConfig, McpSettings};

use crate::i18n::{self, plural, t, t_with};
use crate::interface::{MAX_SCALE, MIN_SCALE, SCALE_STEP};

mod appearance;
mod crumbs;
mod data;
mod dictation;
mod intro;
mod mcp;
mod mermaid;
mod plugins;
mod section;
mod semantic;
mod support;
pub mod sync;
mod system;
#[cfg(test)]
mod tests;
mod trash;
mod types;

pub use crumbs::{breadcrumbs, Crumb};
pub use data::templates_path;
pub use dictation::DictationState;
pub use intro::{intro, SectionIntro};
pub use mcp::new_token;
pub use plugins::plugin_title;
pub use section::Section;
pub use support::THEMES as BUILTIN_THEMES;
#[cfg(test)]
pub use system::update_row;
pub use types::*;

use appearance::*;
use data::*;
use dictation::*;
use mcp::*;
use plugins::*;
use sync::*;
use support::*;
use system::*;
use trash::*;

pub fn blocks(section: Section, config: &AppConfig, ctx: &Context) -> Vec<Block> {
    match section {
        Section::Ui => ui(config, ctx),
        Section::Editor => editor(config),
        Section::Mermaid => mermaid::blocks(config),
        Section::Reader => reader(config),
        Section::Data => [templates(config, ctx), files(config), semantic::block(ctx)].into_iter().flatten().collect(),
        Section::Analysis => analysis(config),
        Section::BuiltinPlugins => plugins::builtin_blocks(ctx),
        Section::ThirdPartyPlugins | Section::Plugins => plugins(config, ctx),
        Section::Mcp => mcp(config, ctx),
        Section::History => history(config, ctx),
        Section::Trash => trash(config, ctx),
        Section::Sync => sync(config, ctx),
        Section::Dictation => dictation(config, ctx),
        Section::System => system(config, ctx),
        Section::Shortcuts => shortcuts(config, ctx),
    }
}

/// Rows indexable by the global settings search. Application settings are
/// searched globally; settings owned by a plugin (registered settings and
/// native built-in plugin pages) live inside that plugin's page and are
/// searched there, never in the application-wide list. The legacy
/// BuiltinPlugins section is hidden from search too.
pub fn search_blocks(section: Section, config: &AppConfig, ctx: &Context) -> Vec<Block> {
    if matches!(section, Section::BuiltinPlugins | Section::ThirdPartyPlugins)
        || section.builtin_plugin_id().is_some()
    {
        return Vec::new();
    }
    if section == Section::Plugins && ctx.plugin_page.is_none() {
        let mut out = builtin_blocks(ctx);
        out.extend(plugins_for_tab(config, ctx, PluginTab::Available));
        out.extend(plugins_for_tab(config, ctx, PluginTab::Advanced));
        return out;
    }
    blocks(section, config, ctx)
}

/// Whether a section is currently reachable: pages owned by built-in plugins
/// disappear while that plugin is disabled.
pub fn section_available(section: Section, ctx: &Context) -> bool {
    section
        .builtin_plugin_id()
        .is_none_or(|id| ctx.installed_plugins.iter().any(|plugin| plugin.id == id && plugin.enabled && plugin.error.is_none()))
}
