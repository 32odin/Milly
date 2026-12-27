mod input;
mod query;
mod regex;
mod render;
mod semantic;
mod worker;

use std::sync::Arc;

use crate::ui::editor::TextEditor;

use aquilum_core::search::models::{SearchIndexStatus, SearchResult};
use masonry::accesskit::Role;
use masonry::app::RenderRoot;
use masonry::core::{NewWidget, Widget, WidgetId};
use masonry::kurbo::Point;
use masonry::widgets::Flex;

use super::{App, Outcome, Popup};
use crate::i18n::{t, t_with};
use crate::ui::dialog::{self, CardSize, Modal};
use crate::ui::handle::Handle;
use crate::ui::scroll::ScrollArea;
use crate::ui::search::{self, CardKind, Placeholder, ResultCard};
use crate::ui::widgets::Slot;

pub(super) use worker::Found;
pub(in crate::app) use input::{card_pick, lookup_field_action, picker_command, CardPick, PickerCommand};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SearchMode {
    Lexical,
    Regex,
    Semantic,
    Hybrid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SemanticProblem {
    ModelMissing,
    IndexMissing,
    IndexMismatch,
    Unavailable(String),
}

pub(super) struct SearchRow {
    pub(super) result: SearchResult,
    pub(super) line: Option<usize>,
    pub(super) semantic: bool,
    pub(super) lexical: bool,
}

pub(super) struct Answer {
    pub(super) rows: Vec<SearchRow>,
    pub(super) terms: Vec<String>,
    pub(super) status: SearchIndexStatus,
}

pub(super) enum Failure {
    Lexical(String),
    Semantic(SemanticProblem),
}

pub(super) struct SearchState {
    pub(super) layer: WidgetId,
    close: WidgetId,
    field: Handle<TextEditor>,
    placeholder: Handle<Placeholder>,
    clear: Handle<crate::ui::widgets::IconButton>,
    body: Handle<Slot>,
    list: Option<Handle<ScrollArea<Flex>>>,
    query: String,
    mode: SearchMode,
    regex_toggle: WidgetId,
    semantic_toggle: WidgetId,
    hybrid_toggle: WidgetId,
    worker: worker::Worker,
    rows: Vec<SearchRow>,
    terms: Vec<String>,
    status: Option<SearchIndexStatus>,
    failed: bool,
    semantic_problem: Option<SemanticProblem>,
    selected: usize,
    refreshed: bool,
    cards: Vec<WidgetId>,
}

#[cfg(test)]
impl SearchState {
    pub fn field_id(&self) -> WidgetId {
        self.field.id()
    }

    pub fn result_count(&self) -> usize {
        self.rows.len()
    }

    pub fn failed(&self) -> bool {
        self.failed
    }

    pub fn selected_path(&self) -> std::path::PathBuf {
        std::path::PathBuf::from(&self.rows[self.selected].result.path)
    }

    pub fn selected_offset(&self) -> usize {
        self.rows[self.selected].result.match_offset
    }

    pub fn selected_flags(&self) -> (bool, bool) {
        let row = &self.rows[self.selected];
        (row.semantic, row.lexical)
    }

    pub fn toggle_id(&self) -> WidgetId {
        self.regex_toggle
    }

    pub fn semantic_toggle_id(&self) -> WidgetId {
        self.semantic_toggle
    }

    pub fn hybrid_toggle_id(&self) -> WidgetId {
        self.hybrid_toggle
    }

    pub fn problem(&self) -> Option<&'static str> {
        match &self.semantic_problem {
            Some(SemanticProblem::ModelMissing) => Some("model"),
            Some(SemanticProblem::IndexMissing) => Some("index"),
            Some(SemanticProblem::IndexMismatch) => Some("mismatch"),
            Some(SemanticProblem::Unavailable(_)) => Some("unavailable"),
            None => None,
        }
    }

    #[cfg(feature = "memory-probe")]
    pub fn generation(&self) -> u64 {
        self.worker.current()
    }
}

pub(super) fn select_card(root: &mut RenderRoot, kind: CardKind, cards: &[WidgetId], list: Option<Handle<ScrollArea<Flex>>>, selected: &mut usize, index: usize) {
    if index >= cards.len() {
        return;
    }
    let previous = std::mem::replace(selected, index);
    for (i, on) in [(previous, false), (index, true)] {
        if let Some(&card) = cards.get(i) {
            root.edit_widget(card, |mut w| ResultCard::set_selected(&mut w.downcast(), on));
        }
    }
    if let Some(list) = list {
        let (top, bottom) = search::offset_of(kind, index);
        list.edit(root, |mut area| ScrollArea::reveal(&mut area, top, bottom));
    }
}

pub(super) fn show_layer(root: &mut RenderRoot, card: NewWidget<Flex>, title: &str, size: CardSize, focus: WidgetId) -> WidgetId {
    let layer = Modal::new(card, title, size, Role::Dialog, false);
    let id = layer.id();
    root.add_layer(layer, Point::ORIGIN);
    root.focus_on(Some(focus));
    id
}

pub(super) fn lookup_shell(root: &mut RenderRoot, widget: NewWidget<Flex>, focus: WidgetId, footer: NewWidget<Flex>, title: &str) -> (WidgetId, Handle<Slot>) {
    let body = Slot::new(NewWidget::new(Flex::column()).erased());
    let body_handle = Handle::of(&body);
    let card = dialog::card(widget, body, footer);
    let layer = show_layer(root, card, title, CardSize::Window(search::card_size), focus);
    (layer, body_handle)
}

pub(super) fn finish_lookup_body(
    root: &mut RenderRoot,
    placeholder: Handle<Placeholder>,
    body: Handle<Slot>,
    empty: bool,
    widget: NewWidget<dyn Widget>,
) {
    placeholder.edit(root, |mut p| Placeholder::set_empty(&mut p, empty));
    body.edit(root, |mut slot| Slot::set_child(&mut slot, widget));
}

pub(super) enum PickerStep {
    Move(usize),
    Open(bool),
    Swallowed,
    Ignored,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LookupKind {
    Files,
    Palette,
}

pub(super) fn picker_step(
    count: usize,
    selected: usize,
    key: &masonry::core::keyboard::Key,
    modifiers: masonry::core::keyboard::Modifiers,
) -> PickerStep {
    match picker_command(count, selected, key, modifiers) {
        Some(PickerCommand::Move(index)) => PickerStep::Move(index),
        Some(PickerCommand::Open(new_tab)) => PickerStep::Open(new_tab),
        Some(PickerCommand::Swallowed) => PickerStep::Swallowed,
        None => PickerStep::Ignored,
    }
}

impl App {
    pub fn open_search(&mut self, root: &mut RenderRoot) {
        if matches!(self.popup, Some(Popup::Search(_))) {
            return;
        }
        self.commit_note();
        let scope = self.note_scope();
        let title = scope
            .as_deref()
            .and_then(|scope| scope.file_name())
            .map(|name| t_with("search.inScope", &[("name", &name.to_string_lossy())]))
            .unwrap_or_else(|| t("search.title"));
        let search_box = search::search_box_modes("", false, false, false);
        let (footer, close) = search::footer(self.shortcut_hints_visible());
        let (layer, body) = lookup_shell(root, search_box.widget, search_box.field.id(), footer, &title);
        let status = scope.as_ref().map(|w| self.workspace.core.search.status(Some(&w.to_string_lossy())));
        self.popup = Some(Popup::Search(SearchState {
            layer,
            close,
            field: search_box.field,
            placeholder: search_box.placeholder,
            clear: search_box.clear,
            body,
            list: None,
            query: String::new(),
            mode: SearchMode::Lexical,
            regex_toggle: search_box.regex.expect("search box has a regex toggle"),
            semantic_toggle: search_box.semantic.expect("search box has a semantic toggle"),
            hybrid_toggle: search_box.hybrid.expect("search box has a hybrid toggle"),
            worker: worker::Worker::spawn(Arc::clone(&self.workspace.core), self.search_tx.clone(), Arc::clone(&self.workspace.wake)),
            rows: Vec::new(),
            terms: Vec::new(),
            status,
            failed: false,
            semantic_problem: None,
            selected: 0,
            refreshed: false,
            cards: Vec::new(),
        }));
        self.render_search(root);
    }

    pub(super) fn handle_lookup_key(
        &mut self,
        root: &mut RenderRoot,
        key: &masonry::core::keyboard::Key,
        modifiers: masonry::core::keyboard::Modifiers,
        kind: LookupKind,
    ) -> Option<Outcome> {
        let (count, selected) = match (&self.popup, kind) {
            (Some(Popup::Files(state)), LookupKind::Files) => state.picker_counts(),
            (Some(Popup::Palette(state)), LookupKind::Palette) => state.picker_counts(),
            _ => return None,
        };
        match picker_step(count, selected, key, modifiers) {
            PickerStep::Move(index) => {
                match kind {
                    LookupKind::Files => self.select_file(root, index),
                    LookupKind::Palette => self.select_command(root, index),
                }
                Some(Outcome::default())
            }
            PickerStep::Open(new_tab) => Some(match kind {
                LookupKind::Files => self.open_selected_file(root, new_tab),
                LookupKind::Palette => self.run_selected_command(root),
            }),
            PickerStep::Swallowed => Some(Outcome::default()),
            PickerStep::Ignored => None,
        }
    }

    pub(super) fn lookup_layer(&self) -> Option<WidgetId> {
        match &self.popup {
            Some(Popup::Search(state)) => Some(state.layer),
            Some(Popup::Files(state)) => Some(state.layer),
            Some(Popup::Palette(state)) => Some(state.layer),
            Some(Popup::Replace(state)) => Some(state.layer),
            Some(Popup::Templates(state)) => Some(state.layer),
            _ => None,
        }
    }

    pub(super) fn lookup_close(&self) -> Option<WidgetId> {
        match &self.popup {
            Some(Popup::Search(state)) => Some(state.close),
            Some(Popup::Files(state)) => Some(state.close),
            Some(Popup::Palette(state)) => Some(state.close),
            Some(Popup::Replace(state)) => Some(state.close),
            Some(Popup::Templates(state)) => Some(state.close),
            _ => None,
        }
    }

    pub(super) fn close_lookup(&mut self, root: &mut RenderRoot) {
        let Some(layer) = self.lookup_layer() else { return };
        self.popup = None;
        dialog::close(root, layer);
        if let Some(ids) = &self.note_ids {
            root.focus_on(Some(ids.body.id()));
        }
    }
}
