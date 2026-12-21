use std::path::PathBuf;

use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers};
use crate::ui::keymap::{self, Command, Scope};
use masonry::core::{ErasedAction, WidgetId};

use super::{App, Popup, SearchMode, select_card};
use crate::app::Outcome;
use crate::app::tabs::open::Reveal;
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::handle::Handle;
use crate::ui::search::CardAction;
use crate::ui::widgets::{Pressed, TextButton};

impl App {
    fn select_result(&mut self, root: &mut RenderRoot, index: usize) {
        let Some(Popup::Search(state)) = &mut self.popup else { return };
        select_card(root, crate::ui::search::CardKind::Result, &state.cards, state.list, &mut state.selected, index);
    }

    fn open_selected(&mut self, root: &mut RenderRoot, new_tab: bool) -> Outcome {
        let Some(Popup::Search(state)) = &self.popup else { return Outcome::default() };
        let Some(row) = state.rows.get(state.selected) else { return Outcome::default() };
        let path = PathBuf::from(&row.result.path);
        let offset = row.result.match_offset;
        self.close_lookup(root);
        let title = self.open_at(root, path, new_tab, Some(Reveal::At(offset)));
        Outcome { title, ..Outcome::default() }
    }

    fn apply_search_mode(&mut self, root: &mut RenderRoot, mode: SearchMode) {
        let Some(Popup::Search(state)) = &mut self.popup else { return };
        state.mode = mode;
        let toggles = [
            (state.regex_toggle, SearchMode::Regex),
            (state.semantic_toggle, SearchMode::Semantic),
            (state.hybrid_toggle, SearchMode::Hybrid),
        ];
        for (id, toggle_mode) in toggles {
            root.edit_widget(id, |mut button| TextButton::set_pressed(&mut button.downcast(), mode == toggle_mode));
        }
    }

    fn create_from_query(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some(Popup::Search(state)) = &self.popup else { return Outcome::default() };
        let title = state.query.trim().to_owned();
        if title.is_empty() {
            return Outcome::default();
        }
        self.close_lookup(root);
        let opened = self.create_note_titled(root, Some(&title), "");
        Outcome { title: opened, ..Outcome::default() }
    }

    pub fn search_key(&mut self, root: &mut RenderRoot, key: &Key, modifiers: Modifiers) -> Option<Outcome> {
        let Some(Popup::Search(state)) = &self.popup else { return None };
        if matches!(keymap::command(&[Scope::List], key, modifiers), Some(Command::ListCreate)) {
            return Some(self.create_from_query(root));
        }
        let (count, selected) = (state.cards.len(), state.selected);
        match picker_command(count, selected, key, modifiers) {
            Some(PickerCommand::Move(index)) => {
                self.select_result(root, index);
                Some(Outcome::default())
            }
            Some(PickerCommand::Open(new_tab)) => Some(self.open_selected(root, new_tab)),
            Some(PickerCommand::Swallowed) => Some(Outcome::default()),
            None => None,
        }
    }

    pub(in crate::app) fn on_search_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Outcome {
        let Some(Popup::Search(state)) = &self.popup else { return Outcome::default() };
        let (field, clear, cards) = (state.field, state.clear, state.cards.clone());
        let (regex_toggle, semantic_toggle, hybrid_toggle) = (state.regex_toggle, state.semantic_toggle, state.hybrid_toggle);
        let (query, mode) = (state.query.clone(), state.mode);
        if lookup_field_action(id, action, &field, &clear, root, |root, text| self.query_changed(root, text)) {
            return Outcome::default();
        }
        let next = if id == regex_toggle {
            Some(if mode == SearchMode::Regex { SearchMode::Lexical } else { SearchMode::Regex })
        } else if id == semantic_toggle {
            Some(if mode == SearchMode::Semantic { SearchMode::Lexical } else { SearchMode::Semantic })
        } else if id == hybrid_toggle {
            Some(if mode == SearchMode::Hybrid { SearchMode::Lexical } else { SearchMode::Hybrid })
        } else {
            None
        };
        if let Some(next) = next {
            if action.downcast_ref::<Pressed>().is_some() {
                self.apply_search_mode(root, next);
                root.focus_on(Some(field.id()));
                self.query_changed(root, query);
            }
            return Outcome::default();
        }
        let Some(pick) = card_pick(&cards, id, action) else { return Outcome::default() };
        match pick {
            CardPick::Hover(index) => {
                self.select_result(root, index);
                Outcome::default()
            }
            CardPick::Open { index, new_tab } => {
                if let Some(Popup::Search(state)) = &mut self.popup {
                    state.selected = index;
                }
                self.open_selected(root, new_tab)
            }
        }
    }
}

pub(in crate::app) enum PickerCommand {
    Move(usize),
    Open(bool),
    Swallowed,
}

pub(in crate::app) fn picker_command(count: usize, selected: usize, key: &Key, modifiers: Modifiers) -> Option<PickerCommand> {
    let command = keymap::command(&[Scope::List], key, modifiers)?;
    match command {
        Command::ListNext | Command::ListPrevious => {
            if count > 0 {
                Some(PickerCommand::Move(keymap::cycle(selected, count, command == Command::ListNext)))
            } else {
                Some(PickerCommand::Swallowed)
            }
        }
        Command::ListOpen | Command::ListOpenInNewTab => Some(PickerCommand::Open(command == Command::ListOpenInNewTab)),
        _ => None,
    }
}

pub(in crate::app) enum CardPick {
    Hover(usize),
    Open { index: usize, new_tab: bool },
}

pub(in crate::app) fn card_pick(cards: &[WidgetId], id: WidgetId, action: &ErasedAction) -> Option<CardPick> {
    let index = cards.iter().position(|card| *card == id)?;
    match action.downcast_ref::<CardAction>() {
        Some(CardAction::Hover) => Some(CardPick::Hover(index)),
        Some(CardAction::Open { new_tab }) => Some(CardPick::Open { index, new_tab: *new_tab }),
        None => None,
    }
}

pub(in crate::app) fn lookup_field_action(id: WidgetId, action: &ErasedAction, field: &Handle<TextEditor>, clear: &Handle<crate::ui::widgets::IconButton>, root: &mut RenderRoot, mut on_change: impl FnMut(&mut RenderRoot, String)) -> bool {
    if id == field.id() {
        if let Some(TextAction::Changed(text)) = action.downcast_ref::<TextAction>() {
            on_change(root, text.clone());
        }
        return true;
    }
    if id == clear.id() && action.downcast_ref::<Pressed>().is_some() {
        let field = *field;
        field.edit(root, |mut f| TextEditor::reset_text(&mut f, ""));
        root.focus_on(Some(field.id()));
        on_change(root, String::new());
        return true;
    }
    false
}
