//! "Replace in folder" (`Ctrl+H`): preview affected notes, then replace in all of them.

use std::path::{Path, PathBuf};

use aquilum_core::Core;
use aquilum_core::files::gate;
use aquilum_core::files::replace::replace_file;
use aquilum_core::history::Source;
use aquilum_core::search::paths::{markdown_files, same_path, slash_path};
use aquilum_core::text::matcher::{IGNORE_CASE, Matcher};
use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers};
use masonry::core::{ErasedAction, NewWidget, Widget};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;
use regex::Regex;

use crate::patterns::{changed_edits, compile as compile_regex};
use super::search::lookup_shell;
use super::{App, Outcome, Popup};
use crate::file_ops::Step;
use crate::i18n::{t, t_with};
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::keymap::{self, Command, Scope};
use crate::ui::scroll::ScrollArea;
use crate::ui::search::{self, Placeholder};
use crate::ui::widgets::{DocumentItem, Slot};

pub(in crate::app) struct ReplaceState {
    pub(super) layer: masonry::core::WidgetId,
    pub(super) close: masonry::core::WidgetId,
    pub(super) field: Handle<TextEditor>,
    placeholder: Handle<Placeholder>,
    clear: Handle<crate::ui::widgets::IconButton>,
    pub(super) replace: Handle<TextEditor>,
    replace_placeholder: Handle<Placeholder>,
    body: Handle<Slot>,
    query: String,
    replacement: String,
    regex: bool,
    regex_toggle: masonry::core::WidgetId,
    invalid_regex: bool,
    preview: Vec<(PathBuf, String, usize)>,
    #[cfg(test)]
    pub(super) preview_rows: Vec<masonry::core::WidgetId>,
}

#[cfg(test)]
impl ReplaceState {
    pub fn preview_count(&self, path: &Path) -> Option<usize> {
        self.preview
            .iter()
            .find(|(found, ..)| same_path(found, path))
            .map(|(_, _, count)| *count)
    }

    pub fn invalid_regex(&self) -> bool {
        self.invalid_regex
    }

    pub fn toggle_id(&self) -> masonry::core::WidgetId {
        self.regex_toggle
    }
}

fn replace_file_regex(
    core: &Core,
    path: &Path,
    regex: &Regex,
    replacement: &str,
) -> Result<Option<String>, String> {
    let mut before = String::new();
    let mut changed = false;
    gate::retrying(path, |hash| {
        before = std::fs::read_to_string(path)?;
        let changes = changed_edits(&before, regex, replacement);
        if changes.is_empty() {
            return Ok(());
        }
        gate::edit(core, path, &changes, Some(hash), Source::Me, Some("Replace"))?;
        changed = true;
        Ok(())
    })
    .map_err(|error| error.to_string())?;
    Ok(changed.then_some(before))
}

impl App {
    pub fn open_replace(&mut self, root: &mut RenderRoot) {
        if matches!(self.popup, Some(Popup::Replace(_))) {
            return;
        }
        self.commit_note();
        let find_box = search::search_box_with_regex("", t("replaceInFolder.findPlaceholder"), false);
        let replace_box = search::find_box(t("replaceInFolder.replacePlaceholder"));
        let fields = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(find_box.widget)
            .with_fixed(replace_box.widget);
        let (footer, close) = search::replace_footer(self.shortcut_hints_visible());
        let (layer, body) = lookup_shell(
            root,
            NewWidget::new(fields),
            find_box.field.id(),
            footer,
            &t("replaceInFolder.title"),
        );
        self.popup = Some(Popup::Replace(ReplaceState {
            layer,
            close,
            field: find_box.field,
            placeholder: find_box.placeholder,
            clear: find_box.clear,
            replace: replace_box.field,
            replace_placeholder: replace_box.placeholder,
            body,
            query: String::new(),
            replacement: String::new(),
            regex: false,
            regex_toggle: find_box.regex.expect("replace box has a regex toggle"),
            invalid_regex: false,
            preview: Vec::new(),
            #[cfg(test)]
            preview_rows: Vec::new(),
        }));
        self.render_replace(root);
    }

    fn preview(scope: Option<&Path>, query: &str, regex_mode: bool) -> (Vec<(PathBuf, String, usize)>, bool) {
        let (Some(scope), false) = (scope, query.trim().is_empty()) else {
            return (Vec::new(), false);
        };
        let pattern = regex_mode.then(|| compile_regex(query));
        if pattern.as_ref().is_some_and(|pattern| pattern.is_err()) {
            return (Vec::new(), true);
        }
        let matcher = (!regex_mode).then(|| Matcher::new(query, IGNORE_CASE));
        let mut preview: Vec<(PathBuf, String, usize)> = markdown_files(scope)
            .filter_map(|path| {
                let text = std::fs::read_to_string(&path).ok()?;
                let found = match &pattern {
                    Some(Ok(regex)) => regex.find_iter(&text).count(),
                    _ => matcher.as_ref().map_or(0, |matcher| matcher.find_all(&text).len()),
                };
                (found > 0).then(|| {
                    (
                        path.clone(),
                        path.strip_prefix(scope).map(slash_path).unwrap_or_default(),
                        found,
                    )
                })
            })
            .collect();
        preview.sort_by(|a, b| a.1.cmp(&b.1));
        (preview, false)
    }

    pub(super) fn render_replace(&mut self, root: &mut RenderRoot) {
        let has_scope = self.tree.root().is_some();
        let Some(Popup::Replace(state)) = &mut self.popup else {
            return;
        };
        let empty = |icon, title: &str, description: String| {
            search::empty_state(icon, &t(title), &description).erased()
        };
        #[cfg(test)]
        let mut rows = Vec::new();
        let widget: NewWidget<dyn Widget> = if !has_scope {
            empty(
                crate::ui::icons::FOLDER_SEARCH,
                "search.noFolder",
                t("search.noFolderHint"),
            )
        } else if state.query.trim().is_empty() {
            empty(
                crate::ui::icons::SEARCH,
                "replaceInFolder.title",
                t("replaceInFolder.findPlaceholder"),
            )
        } else if state.invalid_regex {
            empty(
                crate::ui::icons::SEARCH_X,
                "search.invalidRegex",
                t("search.invalidRegexHint"),
            )
        } else if state.preview.is_empty() {
            empty(
                crate::ui::icons::SEARCH_X,
                "search.noResults",
                t("replaceInFolder.noResults"),
            )
        } else {
            let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
            for (_, relative, count) in &state.preview {
                let row = DocumentItem::plain(relative, Some(count.to_string()));
                #[cfg(test)]
                rows.push(row.id());
                column = column.with_fixed(row);
            }
            NewWidget::new(ScrollArea::new(search::list_column(column))).erased()
        };
        state
            .body
            .edit(root, |mut slot| Slot::set_child(&mut slot, widget));
        #[cfg(test)]
        {
            state.preview_rows = rows;
        }
        state.placeholder.edit(root, |mut p| {
            Placeholder::set_empty(&mut p, state.query.is_empty())
        });
        state.replace_placeholder.edit(root, |mut p| {
            Placeholder::set_empty(&mut p, state.replacement.is_empty())
        });
    }

    pub fn replace_key(
        &mut self,
        root: &mut RenderRoot,
        key: &Key,
        modifiers: Modifiers,
    ) -> Option<Outcome> {
        let Some(Popup::Replace(_)) = &self.popup else {
            return None;
        };
        if matches!(
            keymap::command(&[Scope::List], key, modifiers),
            Some(Command::ListOpen)
        ) {
            return Some(self.apply_replace(root));
        }
        None
    }

    pub(in crate::app) fn on_replace_action(
        &mut self,
        root: &mut RenderRoot,
        id: masonry::core::WidgetId,
        action: &ErasedAction,
    ) -> Outcome {
        let Some(Popup::Replace(state)) = &self.popup else {
            return Outcome::default();
        };
        let (field, replace, clear) = (state.field.id(), state.replace.id(), state.clear.id());
        let (toggle, query, regex_mode) = (state.regex_toggle, state.query.clone(), state.regex);
        if id == field {
            if let Some(crate::ui::editor::TextAction::Changed(query)) =
                action.downcast_ref::<crate::ui::editor::TextAction>()
            {
                self.set_replace_query(root, query.clone());
            }
            return Outcome::default();
        }
        if id == replace {
            if let Some(crate::ui::editor::TextAction::Changed(text)) =
                action.downcast_ref::<crate::ui::editor::TextAction>()
            {
                self.set_replace_text(root, text.clone());
            }
            return Outcome::default();
        }
        if id == clear
            && action
                .downcast_ref::<crate::ui::widgets::Pressed>()
                .is_some()
        {
            if let Some(Popup::Replace(state)) = &self.popup {
                state
                    .field
                    .edit(root, |mut f| TextEditor::reset_text(&mut f, ""));
                root.focus_on(Some(state.field.id()));
            }
            self.set_replace_query(root, String::new());
        } else if id == toggle
            && action
                .downcast_ref::<crate::ui::widgets::Pressed>()
                .is_some()
        {
            let regex = !regex_mode;
            if let Some(Popup::Replace(state)) = &mut self.popup {
                state.regex = regex;
            }
            root.edit_widget(toggle, |mut button| {
                crate::ui::widgets::TextButton::set_pressed(&mut button.downcast(), regex)
            });
            root.focus_on(Some(field));
            self.set_replace_query(root, query);
        }
        Outcome::default()
    }

    fn set_replace_query(&mut self, root: &mut RenderRoot, query: String) {
        let scope = self.tree.root().map(Path::to_path_buf);
        let regex = matches!(&self.popup, Some(Popup::Replace(state)) if state.regex);
        let (preview, invalid_regex) = Self::preview(scope.as_deref(), &query, regex);
        if let Some(Popup::Replace(state)) = &mut self.popup {
            state.preview = preview;
            state.query = query;
            state.invalid_regex = invalid_regex;
        }
        self.render_replace(root);
    }

    fn set_replace_text(&mut self, root: &mut RenderRoot, text: String) {
        if let Some(Popup::Replace(state)) = &mut self.popup {
            state.replacement = text;
        }
        self.render_replace(root);
    }

    fn apply_replace(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some(Popup::Replace(state)) = &self.popup else {
            return Outcome::default();
        };
        let (query, replacement, preview, regex_mode) = (
            state.query.clone(),
            state.replacement.clone(),
            state.preview.clone(),
            state.regex,
        );
        if query.trim().is_empty() || preview.is_empty() || (!regex_mode && query == replacement) {
            return Outcome::default();
        }
        let pattern = regex_mode.then(|| compile_regex(&query));
        let regex = match pattern.as_ref() {
            Some(Ok(regex)) => Some(regex),
            Some(Err(_)) => return Outcome::default(),
            None => None,
        };
        self.close_lookup(root);
        let active = self.note.as_ref().map(|note| note.path.clone());
        let mut steps = Vec::new();
        let mut replaced = 0;
        let mut failed: Vec<String> = Vec::new();
        for (path, ..) in &preview {
            if active
                .as_ref()
                .is_some_and(|active| same_path(active, path))
            {
                continue;
            }
            if let Some(regex) = regex {
                match replace_file_regex(&self.workspace.core, path, regex, &replacement) {
                    Ok(Some(before)) => {
                        steps.push(Step::Replaced(path.clone(), before));
                        replaced += 1;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        report!("{} не заменён: {error}", path.display());
                        failed.push(format!("{}: {error}", path.display()));
                    }
                }
            } else {
                match replace_file(&self.workspace.core, path, &query, &replacement) {
                    Ok(before) => {
                        steps.push(Step::Replaced(path.clone(), before));
                        replaced += 1;
                    }
                    Err(error) => {
                        report!("{} не заменён: {error}", path.display());
                        failed.push(format!("{}: {error}", path.display()));
                    }
                }
            }
        }
        if !failed.is_empty() {
            self.fail(root, failed.join("; "));
        }
        let active_changed = preview.iter().any(|(path, ..)| {
            active
                .as_ref()
                .is_some_and(|active| same_path(path, active))
        });
        let after = self.files_undo.version();
        let file_steps = steps.len();
        if !steps.is_empty() {
            self.files_undo.record(steps);
        }
        if active_changed {
            if let Some(regex) = regex {
                if let Some(ids) = &self.note_ids {
                    let text = ids
                        .body
                        .get(root)
                        .map(|body| body.inner().text())
                        .unwrap_or_default();
                    let edits = changed_edits(&text, regex, &replacement);
                    if !edits.is_empty() {
                        ids.body.edit(root, |mut body| {
                            TextEditor::replace_ranges(&mut body, edits);
                        });
                        replaced += 1;
                    }
                }
            } else if let Some(ids) = &self.note_ids {
                ids.body.edit(root, |mut body| {
                    TextEditor::find(&mut body, &query);
                    TextEditor::find_replace_all(&mut body, &replacement);
                });
                replaced += 1;
            }
        }
        if replaced > 0 {
            let text = t_with("fileNotice.replaced", &[("count", &replaced.to_string())]);
            if !active_changed && file_steps > 0 {
                self.notify_undo(root, text, after);
            } else {
                self.notify_info(root, text);
            }
        }
        report!("заменено файлов: {replaced}");
        Outcome::default()
    }
}
