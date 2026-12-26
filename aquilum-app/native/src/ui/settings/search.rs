use aquilum_core::settings::models::AppConfig;
use masonry::core::{NewWidget, WidgetId};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{Flex, SizedBox};

use super::schema::{self, Context, Section};
use crate::i18n::{t, t_with};
use crate::ui::icons;
use crate::ui::search::empty_state;
use crate::ui::tokens::size;
use crate::ui::widgets::{ItemButton, spaced};

/// One setting row that matched the settings search query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub section: Section,
    pub label: String,
}

/// Collect matching setting rows across every section. Every whitespace-separated
/// word must appear in the section, block title, row label or description.
pub fn find(config: &AppConfig, ctx: &Context, query: &str) -> Vec<Hit> {
    let terms: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for &section in Section::ALL {
        if !schema::section_available(section, ctx) || section.builtin_plugin_id().is_some() {
            continue;
        }
        let section_name = section.label().to_lowercase();
        let key = section.key();
        for block in schema::search_blocks(section, config, ctx) {
            let block_title = block.title.to_lowercase();
            for row in block.rows {
                let description = row.description.as_deref().unwrap_or("");
                let haystack = format!("{section_name} {key} {block_title} {} {description}", row.label).to_lowercase();
                if !terms.iter().all(|term| haystack.contains(term)) {
                    continue;
                }
                let hit = Hit { section, label: row.label };
                if !hits.contains(&hit) {
                    hits.push(hit);
                }
            }
        }
    }
    hits
}

fn empty(query: &str) -> NewWidget<Flex> {
    let hint = t_with("settings.search.emptyHint", &[("query", query.trim())]);
    let state = empty_state(icons::SEARCH, &t("settings.search.empty"), &hint);
    NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(state))
}

/// Search results as a clickable list: grouped by section like the sidebar,
/// with compact 48px rows on touch and 32px rows on desktop.
pub fn results_column(hits: &[Hit], compact: bool, padding: f64, query: &str) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>) {
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let mut ids = Vec::new();
    if hits.is_empty() {
        column = column.with_fixed(empty(query));
        return (spaced(column, size::SPACE_2, padding), ids);
    }
    let height = super::nav_row_height(compact);
    let mut current = None;
    for hit in hits {
        if current != Some(hit.section) {
            current = Some(hit.section);
            column = column.with_fixed(super::caption_heading(&hit.section.label(), size::GAP_LG));
        }
        let button = NewWidget::new(ItemButton::new(hit.section.icon(), hit.label.clone()));
        ids.push((button.id(), hit.section));
        column = column.with_fixed(NewWidget::new(SizedBox::new(button).height(height)));
    }
    (spaced(column, size::SPACE_2, padding), ids)
}

/// Results shown in the detail pane on wide windows.
pub fn results_content(hits: &[Hit], query: &str) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>) {
    results_column(hits, false, size::GAP_XL, query)
}
