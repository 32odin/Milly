use masonry::app::RenderRoot;

use super::{App, Failure, Popup};

impl App {
    pub(in crate::app) fn on_search_results(&mut self, root: &mut RenderRoot) {
        let Some(Popup::Search(state)) = &mut self.popup else {
            let _ = self.search_rx.try_iter().count();
            return;
        };
        let current = state.worker.current();
        let Some(found) = self.search_rx.try_iter().filter(|f| f.generation == current).last() else { return };
        let kept = std::mem::take(&mut state.refreshed).then(|| state.rows.get(state.selected).map(|row| row.result.path.clone())).flatten();
        match found.response {
            Ok(answer) => {
                state.rows = answer.rows;
                state.terms = answer.terms;
                state.status = Some(answer.status);
                state.failed = false;
                state.semantic_problem = None;
            }
            Err(Failure::Lexical(error)) => {
                report!("поиск не выполнен: {error}");
                state.failed = true;
                state.semantic_problem = None;
            }
            Err(Failure::Semantic(problem)) => {
                report!("семантический поиск недоступен: {problem:?}");
                state.failed = false;
                state.semantic_problem = Some(problem);
                state.rows.clear();
                state.terms.clear();
            }
        }
        state.selected = kept.and_then(|path| state.rows.iter().position(|row| row.result.path == path)).unwrap_or(0);
        self.render_search(root);
    }

    pub(in crate::app) fn search_index_changed(&mut self) {
        let workspace = self.note_scope();
        let Some(Popup::Search(state)) = &mut self.popup else { return };
        let query = state.query.trim();
        if let Some(workspace) = workspace.filter(|_| !query.is_empty()) {
            state.worker.ask(workspace, query.to_owned(), state.mode);
            state.refreshed = true;
        }
    }

    pub(super) fn query_changed(&mut self, root: &mut RenderRoot, query: String) {
        let workspace = self.note_scope();
        let Some(Popup::Search(state)) = &mut self.popup else { return };
        state.query = query;
        state.failed = false;
        state.semantic_problem = None;
        state.refreshed = false;
        let trimmed = state.query.trim();
        match workspace {
            Some(workspace) if !trimmed.is_empty() => {
                state.worker.ask(workspace, trimmed.to_owned(), state.mode);
                self.show_placeholder(root);
            }
            _ => {
                state.worker.stop();
                state.rows.clear();
                state.terms.clear();
                self.render_search(root);
            }
        }
    }
}
