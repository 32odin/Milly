use aquilum_core::search::hits::query_matcher;
use aquilum_core::search::models::SearchIndexState;
use aquilum_core::text::matcher::Matcher;
use masonry::app::RenderRoot;
use masonry::core::{NewWidget, Widget};

use super::{App, Popup, SearchMode, SemanticProblem};
use crate::i18n::{plural, t, t_with};
use crate::ui::icons;
use crate::ui::search::{self, CardData, Placeholder, ResultCard};
use crate::ui::widgets::Slot;

fn marks(matcher: &Matcher, text: &str) -> Vec<(usize, usize)> {
    matcher.find_all(text).into_iter().map(|found| (found.start, found.end)).collect()
}

impl App {
    pub(super) fn show_placeholder(&mut self, root: &mut RenderRoot) {
        let Some(Popup::Search(state)) = &self.popup else { return };
        let empty_query = state.query.is_empty();
        state.placeholder.edit(root, |mut p| Placeholder::set_empty(&mut p, empty_query));
    }

    pub(super) fn render_search(&mut self, root: &mut RenderRoot) {
        let open_paths = self.open_note_paths();
        let has_workspace = self.note_scope().is_some();
        let model_path = aquilum_core::semantic::model_path(self.workspace.core.data_dir()).display().to_string();
        let Some(Popup::Search(state)) = &mut self.popup else { return };
        let regex = if state.mode == SearchMode::Regex && !state.query.trim().is_empty() {
            crate::patterns::compile(&state.query).ok()
        } else {
            None
        };
        let invalid_regex = state.mode == SearchMode::Regex && !state.query.trim().is_empty() && regex.is_none();
        let check_fts = !matches!(state.mode, SearchMode::Regex | SearchMode::Semantic);
        let indexing = check_fts && state.status.as_ref().is_some_and(|s| s.state == SearchIndexState::Indexing);
        let error = state.semantic_problem.is_none()
            && (state.failed || (check_fts && state.status.as_ref().is_some_and(|s| s.state == SearchIndexState::Error)));
        let empty = |icon, title: &str, description: String| search::empty_state(icon, &t(title), &description).erased();
        state.list = None;
        state.cards.clear();
        let widget: NewWidget<dyn Widget> = if !has_workspace {
            empty(icons::FOLDER_SEARCH, "search.noFolder", t("search.noFolderHint"))
        } else if invalid_regex {
            empty(icons::SEARCH_X, "search.invalidRegex", t("search.invalidRegexHint"))
        } else if let Some(problem) = &state.semantic_problem {
            let (icon, title, description) = match problem {
                SemanticProblem::ModelMissing => (
                    icons::SEARCH_X,
                    "search.semanticModelMissing",
                    t_with("search.semanticModelMissingHint", &[("path", &model_path)]),
                ),
                SemanticProblem::IndexMissing => (
                    icons::SEARCH_X,
                    "search.semanticIndexMissing",
                    t("search.semanticIndexMissingHint"),
                ),
                SemanticProblem::IndexMismatch => (
                    icons::SEARCH_X,
                    "search.semanticIndexMismatch",
                    t("search.semanticIndexMismatchHint"),
                ),
                SemanticProblem::Unavailable(reason) => (
                    icons::DATABASE_ZAP,
                    "search.semanticUnavailable",
                    t_with("search.semanticUnavailableHint", &[("reason", reason)]),
                ),
            };
            empty(icon, title, description)
        } else if error {
            empty(icons::DATABASE_ZAP, "search.unavailable", t("search.unavailableHint"))
        } else if state.query.trim().is_empty() {
            empty(icons::SEARCH, "search.title", t("search.titleHint"))
        } else if state.rows.is_empty() && indexing {
            let scanned = state.status.as_ref().map_or(0, |s| s.scanned_documents).to_string();
            empty(icons::SEARCH, "search.indexing", t_with("search.indexingHint", &[("count", &scanned)]))
        } else if state.rows.is_empty() {
            empty(icons::SEARCH_X, "search.noResults", t_with("search.createHint", &[("shortcut", "Shift + ↵")]))
        } else {
            let matcher = (!state.terms.is_empty()).then(|| query_matcher(&state.terms));
            let highlight = |text: &str| -> Vec<(usize, usize)> {
                if let Some(regex) = &regex {
                    regex.find_iter(text).map(|found| (found.start(), found.end())).collect()
                } else if let Some(matcher) = &matcher {
                    marks(matcher, text)
                } else {
                    Vec::new()
                }
            };
            let widgets: Vec<_> = state
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let result = &row.result;
                let snippet = match result.heading.as_deref() {
                    Some(heading) if !heading.is_empty() => format!("{heading} — {}", result.snippet),
                    _ => result.snippet.clone(),
                };
                let count = match state.mode {
                    SearchMode::Lexical | SearchMode::Regex => plural("search.matches", result.match_count as u64),
                    SearchMode::Semantic => row
                        .line
                        .map_or_else(String::new, |line| t_with("search.line", &[("line", &line.to_string())])),
                    SearchMode::Hybrid => match (row.semantic, row.lexical) {
                        (true, true) => t("search.sourceBoth"),
                        (true, false) => t("search.sourceSemantic"),
                        _ => t("search.sourceText"),
                    },
                };
                let data = CardData {
                    title_marks: highlight(&result.title),
                    extension_marks: highlight(&result.extension),
                    snippet_marks: highlight(&snippet),
                    title: result.title.clone(),
                    extension: result.extension.clone(),
                    snippet,
                    count,
                    open: open_paths.iter().any(|open| {
                        aquilum_core::search::paths::same_path(open, std::path::Path::new(&result.path))
                    }),
                    icon: None,
                };
                ResultCard::new(data, index == state.selected)
            })
            .collect();
            search::finish_list(widgets, &mut state.cards, &mut state.list)
        };
        state.body.edit(root, |mut slot| Slot::set_child(&mut slot, widget));
        self.show_placeholder(root);
    }
}
