//! "Goto Anything" (`Ctrl+P`): a quick file switcher over the current scope.

use std::path::PathBuf;

use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers};
use masonry::core::{ErasedAction, NewWidget, Widget, WidgetId};
use masonry::widgets::Flex;

use aquilum_core::search::paths::{markdown_files, slash_path};

use super::search::{
    CardPick, PickerCommand, card_pick, lookup_field_action, lookup_shell, picker_command,
    select_card,
};
use super::{App, Outcome, Popup};
use crate::i18n::t;
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::scroll::ScrollArea;
use crate::ui::search::{self, CardData, CardKind, Placeholder, ResultCard};
use crate::ui::widgets::Slot;

const LIMIT: usize = 200;

pub(in crate::app) struct FilesState {
    pub(super) layer: WidgetId,
    pub(super) close: WidgetId,
    pub(super) field: Handle<TextEditor>,
    placeholder: Handle<Placeholder>,
    clear: Handle<crate::ui::widgets::IconButton>,
    body: Handle<Slot>,
    list: Option<Handle<ScrollArea<Flex>>>,
    query: String,
    files: Vec<(PathBuf, String)>,
    results: Vec<usize>,
    selected: usize,
    cards: Vec<WidgetId>,
    has_scope: bool,
    empty: &'static str,
}

#[cfg(test)]
impl FilesState {
    pub fn result_count(&self) -> usize {
        self.results.len()
    }

    pub fn selected_path(&self) -> PathBuf {
        self.files[self.results[self.selected]].0.clone()
    }

    pub fn result_paths(&self) -> Vec<PathBuf> {
        self.results
            .iter()
            .map(|&index| self.files[index].0.clone())
            .collect()
    }

    pub fn card_ids(&self) -> &[WidgetId] {
        &self.cards
    }
}

impl App {
    pub fn open_files(&mut self, root: &mut RenderRoot) {
        if matches!(self.popup, Some(Popup::Files(_))) {
            return;
        }
        self.commit_note();
        let files = self.list_files();
        let has_scope = self.note_scope().is_some();
        self.open_file_picker(
            root,
            files,
            has_scope,
            t("gotoAnything.title"),
            t("gotoAnything.placeholder"),
            "gotoAnything.noResults",
        );
    }

    pub fn open_recent(&mut self, root: &mut RenderRoot) {
        if matches!(self.popup, Some(Popup::Files(_))) {
            return;
        }
        self.commit_note();
        let files: Vec<(PathBuf, String)> = self
            .interface
            .recent_loose()
            .iter()
            .filter(|path| path.is_file())
            .map(|path| (path.clone(), path.to_string_lossy().replace('\\', "/")))
            .collect();
        self.open_file_picker(
            root,
            files,
            true,
            t("recentFiles.title"),
            t("recentFiles.placeholder"),
            "recentFiles.noResults",
        );
    }

    fn open_file_picker(
        &mut self,
        root: &mut RenderRoot,
        files: Vec<(PathBuf, String)>,
        has_scope: bool,
        title: String,
        hint: String,
        empty: &'static str,
    ) {
        let search_box = search::search_box_with("", hint);
        let (footer, close) = search::files_footer();
        let (layer, body) = lookup_shell(
            root,
            search_box.widget,
            search_box.field.id(),
            footer,
            &title,
        );
        let results = Self::filter_files(&files, "");
        self.popup = Some(Popup::Files(FilesState {
            layer,
            close,
            field: search_box.field,
            placeholder: search_box.placeholder,
            clear: search_box.clear,
            body,
            list: None,
            query: String::new(),
            files,
            results,
            selected: 0,
            cards: Vec::new(),
            has_scope,
            empty,
        }));
        self.render_files(root);
    }

    fn list_files(&self) -> Vec<(PathBuf, String)> {
        let Some(root) = self.note_scope() else {
            return Vec::new();
        };
        let mut files: Vec<(PathBuf, String)> = markdown_files(&root)
            .filter_map(|path| {
                path.strip_prefix(&root)
                    .ok()
                    .map(|relative| (path.clone(), slash_path(relative)))
            })
            .collect();
        files.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        files
    }

    fn filter_files(files: &[(PathBuf, String)], query: &str) -> Vec<usize> {
        let trimmed = query.trim();
        let terms: Vec<String> = trimmed.split_whitespace().map(str::to_lowercase).collect();
        let mut ranked: Vec<(usize, usize, usize)> = files
            .iter()
            .enumerate()
            .filter_map(|(index, (_, display))| {
                let stem = display.rsplit('/').next().unwrap_or(display);
                let stem = stem.to_lowercase();
                let hay = format!("{stem} {display}").to_lowercase();
                if terms.is_empty() || terms.iter().all(|term| hay.contains(term)) {
                    let score = if !terms.is_empty() && stem == terms[0] {
                        0
                    } else if terms.first().is_some_and(|term| stem.starts_with(term)) {
                        1
                    } else {
                        2
                    };
                    Some((score, index, index))
                } else {
                    None
                }
            })
            .collect();
        ranked.sort_by_key(|(score, index, _)| (*score, *index));
        ranked.truncate(LIMIT);
        ranked.into_iter().map(|(_, index, _)| index).collect()
    }

    pub(super) fn render_files(&mut self, root: &mut RenderRoot) {
        let open_paths = self.open_note_paths();
        let Some(Popup::Files(state)) = &mut self.popup else {
            return;
        };
        state.list = None;
        state.cards.clear();
        let widget: NewWidget<dyn Widget> = if !state.has_scope {
            search::empty_state(
                crate::ui::icons::FOLDER_SEARCH,
                &t("search.noFolder"),
                &t("search.noFolderHint"),
            )
            .erased()
        } else if state.results.is_empty() {
            search::empty_state(
                crate::ui::icons::SEARCH_X,
                &t("search.noResults"),
                &t(state.empty),
            )
            .erased()
        } else {
            let widgets: Vec<_> = state
                .results
                .iter()
                .enumerate()
                .map(|(position, &index)| {
                    let display = &state.files[index].1;
                    let (folder, stem) = match display.rsplit_once('/') {
                        Some((folder, stem)) => (folder.to_owned(), stem.to_owned()),
                        None => (String::new(), display.clone()),
                    };
                    let data = CardData {
                        title: stem,
                        extension: folder,
                        snippet: String::new(),
                        count: String::new(),
                        title_marks: Vec::new(),
                        extension_marks: Vec::new(),
                        snippet_marks: Vec::new(),
                        open: open_paths.iter().any(|open| aquilum_core::search::paths::same_path(open, &state.files[index].0)),
                    };
                    ResultCard::new(data, position == state.selected)
                })
                .collect();
            search::finish_list(widgets, &mut state.cards, &mut state.list)
        };
        state.placeholder.edit(root, |mut p| {
            Placeholder::set_empty(&mut p, state.query.is_empty())
        });
        state
            .body
            .edit(root, |mut slot| Slot::set_child(&mut slot, widget));
    }

    fn select_file(&mut self, root: &mut RenderRoot, index: usize) {
        let Some(Popup::Files(state)) = &mut self.popup else {
            return;
        };
        select_card(
            root,
            CardKind::Result,
            &state.cards,
            state.list,
            &mut state.selected,
            index,
        );
    }

    fn open_selected_file(&mut self, root: &mut RenderRoot, new_tab: bool) -> Outcome {
        let Some(Popup::Files(state)) = &self.popup else {
            return Outcome::default();
        };
        let Some(&index) = state.results.get(state.selected) else {
            return Outcome::default();
        };
        let path = state.files[index].0.clone();
        self.close_lookup(root);
        let title = self.open_at(root, path, new_tab, None);
        Outcome {
            title,
            ..Outcome::default()
        }
    }

    pub fn files_key(
        &mut self,
        root: &mut RenderRoot,
        key: &Key,
        modifiers: Modifiers,
    ) -> Option<Outcome> {
        let Some(Popup::Files(state)) = &self.popup else {
            return None;
        };
        let (count, selected) = (state.cards.len(), state.selected);
        match picker_command(count, selected, key, modifiers) {
            Some(PickerCommand::Move(index)) => {
                self.select_file(root, index);
                Some(Outcome::default())
            }
            Some(PickerCommand::Open(new_tab)) => Some(self.open_selected_file(root, new_tab)),
            Some(PickerCommand::Swallowed) => Some(Outcome::default()),
            None => None,
        }
    }

    pub(in crate::app) fn on_files_action(
        &mut self,
        root: &mut RenderRoot,
        id: WidgetId,
        action: &ErasedAction,
    ) -> Outcome {
        let Some(Popup::Files(state)) = &self.popup else {
            return Outcome::default();
        };
        let (field, clear, card_ids) = (state.field, state.clear, state.cards.clone());
        if lookup_field_action(id, action, &field, &clear, root, |root, text| {
            self.files_query_changed(root, text)
        }) {
            return Outcome::default();
        }
        let Some(pick) = card_pick(&card_ids, id, action) else {
            return Outcome::default();
        };
        match pick {
            CardPick::Hover(index) => {
                self.select_file(root, index);
                Outcome::default()
            }
            CardPick::Open { index, new_tab } => {
                if let Some(Popup::Files(state)) = &mut self.popup {
                    state.selected = index;
                }
                self.open_selected_file(root, new_tab)
            }
        }
    }

    fn files_query_changed(&mut self, root: &mut RenderRoot, query: String) {
        let Some(Popup::Files(state)) = &mut self.popup else {
            return;
        };
        state.query = query;
        state.selected = 0;
        state.results = Self::filter_files(&state.files, &state.query);
        self.render_files(root);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(display: &str) -> (PathBuf, String) {
        (PathBuf::from(display), display.to_owned())
    }

    #[test]
    fn filters_files_by_stem_and_keeps_the_sorted_order() {
        let files = vec![file("B/Бета.md"), file("Альфа.md"), file("A/Альфа 2.md")];
        let names: Vec<&str> = App::filter_files(&files, "альфа")
            .into_iter()
            .map(|i| files[i].1.as_str())
            .collect();
        assert_eq!(names, ["Альфа.md", "A/Альфа 2.md"]);
    }

    #[test]
    fn an_empty_query_lists_every_file() {
        let files = vec![file("z.md"), file("a.md")];
        assert_eq!(App::filter_files(&files, "   ").len(), 2);
    }

    #[test]
    fn a_non_matching_term_filters_everything_out() {
        let files = vec![file("Альфа.md")];
        assert!(App::filter_files(&files, "бета").is_empty());
    }
}
