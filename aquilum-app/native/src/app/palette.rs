//! Command palette (`Ctrl/Cmd+Shift+P`): one searchable list of application
//! and active plugin commands with their current shortcut hints.

use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers};
use masonry::core::{ErasedAction, NewWidget, Widget, WidgetId};
use masonry::widgets::Flex;

use super::search::{
    CardPick, LookupKind, card_pick, finish_lookup_body, lookup_field_action, lookup_shell,
    select_card,
};
use super::editor_requests::{EditorCommand, FormatCommand};
use super::{App, Outcome, Popup};
use crate::i18n::t;
use crate::ui::editor::{Mode, TextEditor};
use crate::ui::handle::Handle;
use crate::ui::icons::{self, Icon};
use crate::ui::keymap::{self, Command};
use crate::ui::scroll::ScrollArea;
use crate::ui::search::{self, CardData, CardKind, Placeholder, ResultCard};
use crate::ui::settings::schema::Section;
use crate::ui::widgets::Slot;

const LIMIT: usize = 200;

const APP_COMMANDS: &[(Command, Icon)] = &[
    (Command::NewNote, icons::FILE_TEXT),
    (Command::NewTab, icons::PLUS),
    (Command::NewWindow, icons::APP_WINDOW),
    (Command::QuickOpen, icons::SEARCH),
    (Command::GotoAnything, icons::FOLDER_SEARCH),
    (Command::OpenFile, icons::FOLDER_OPEN),
    (Command::RecentFiles, icons::HISTORY),
    (Command::Templates, icons::FILE_TEXT),
    (Command::FindInNote, icons::SEARCH),
    (Command::ReplaceInFolder, icons::PENCIL),
    (Command::OpenSettings, icons::SETTINGS),
    (Command::FindSetting, icons::SETTINGS_2),
    (Command::ShowShortcuts, icons::KEYBOARD),
    (Command::ToggleSource, icons::CODE_XML),
    (Command::ToggleReading, icons::BOOK_OPEN),
    (Command::FocusMode, icons::MAXIMIZE),
    (Command::WideMode, icons::MOVE_HORIZONTAL),
    (Command::CloseTab, icons::X),
    (Command::ReopenTab, icons::ROTATE_CCW),
    (Command::NextTab, icons::CHEVRON_RIGHT),
    (Command::PreviousTab, icons::CHEVRON_LEFT),
    (Command::NextWindow, icons::APP_WINDOW),
    (Command::PreviousWindow, icons::APP_WINDOW),
    (Command::Back, icons::ARROW_LEFT),
    (Command::Forward, icons::ARROW_RIGHT),
    (Command::CloseWindow, icons::X),
    (Command::Dictate, icons::MIC),
    (Command::DeleteFiles, icons::TRASH),
    (Command::UndoFiles, icons::UNDO),
    (Command::ZoomIn, icons::PLUS),
    (Command::ZoomOut, icons::MINUS),
    (Command::ZoomReset, icons::ROTATE_CCW),
];

const INSERT_COMMANDS: &[EditorCommand] = &[
    EditorCommand::UploadImage,
    EditorCommand::InsertTable,
    EditorCommand::InsertFrontmatter,
];

const FORMAT_COMMANDS: &[(Command, FormatCommand, Icon)] = &[
    (Command::Bold, FormatCommand::Bold, icons::BOLD),
    (Command::Italic, FormatCommand::Italic, icons::ITALIC),
    (Command::Strike, FormatCommand::Strike, icons::TYPE),
    (Command::Code, FormatCommand::Code, icons::BRACKETS),
    (
        Command::Highlight,
        FormatCommand::Highlight(milly_content::highlight::HighlightColor::Default),
        icons::PALETTE,
    ),
];

#[derive(Clone)]
enum PaletteAction {
    App(Command),
    Plugin(String),
    Format(FormatCommand),
    Editor(EditorCommand),
    Undo(bool),
    Settings(Section),
    Inert,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::app) enum PaletteMode {
    Commands,
    Shortcuts,
}

struct PaletteEntry {
    label: String,
    group: String,
    shortcut: String,
    icon: Icon,
    action: PaletteAction,
    haystack: String,
}

pub(in crate::app) struct PaletteState {
    pub(super) layer: WidgetId,
    pub(super) close: WidgetId,
    field: Handle<TextEditor>,
    placeholder: Handle<Placeholder>,
    clear: Handle<crate::ui::widgets::IconButton>,
    body: Handle<Slot>,
    list: Option<Handle<ScrollArea<Flex>>>,
    query: String,
    entries: Vec<PaletteEntry>,
    results: Vec<usize>,
    selected: usize,
    cards: Vec<WidgetId>,
    mode: PaletteMode,
}

#[cfg(test)]
impl PaletteState {
    pub fn field_id(&self) -> WidgetId {
        self.field.id()
    }

    pub fn mode(&self) -> PaletteMode {
        self.mode
    }

    pub fn result_count(&self) -> usize {
        self.results.len()
    }

    pub fn selected_label(&self) -> &str {
        self.results
            .get(self.selected)
            .map_or("", |&index| self.entries[index].label.as_str())
    }

    pub fn labels(&self) -> Vec<&str> {
        self.results
            .iter()
            .map(|&index| self.entries[index].label.as_str())
            .collect()
    }

    pub fn card_ids(&self) -> &[WidgetId] {
        &self.cards
    }

    pub fn shortcut_of(&self, label: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.label == label)
            .map(|entry| entry.shortcut.as_str())
    }
}

impl PaletteState {
    pub(super) fn picker_counts(&self) -> (usize, usize) {
        (self.cards.len(), self.selected)
    }

    fn selected_action(&self) -> Option<PaletteAction> {
        let &index = self.results.get(self.selected)?;
        Some(self.entries[index].action.clone())
    }
}

fn command_binding(command: Command) -> Option<&'static keymap::Binding> {
    keymap::BINDINGS
        .iter()
        .find(|binding| binding.command == command)
}

fn command_label(command: Command) -> String {
    let Some(binding) = command_binding(command) else {
        return String::new();
    };
    t(&format!("settings.shortcuts.{}", binding.label))
}

fn command_shortcut(command: Command) -> String {
    let Some(binding) = command_binding(command) else {
        return String::new();
    };
    keymap::label(binding.scope, command)
}

fn palette_entry(label: String, group: String, shortcut: String, icon: Icon, action: PaletteAction) -> PaletteEntry {
    let haystack = format!("{label} {group} {shortcut}").to_lowercase();
    PaletteEntry {
        label,
        group,
        shortcut,
        icon,
        action,
        haystack,
    }
}

fn filter_entries(entries: &[PaletteEntry], query: &str) -> Vec<usize> {
    let trimmed = query.trim().to_lowercase();
    let terms: Vec<&str> = trimmed.split_whitespace().collect();
    let mut ranked: Vec<(usize, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            if !terms.iter().all(|term| entry.haystack.contains(term)) {
                return None;
            }
            let label = entry.label.to_lowercase();
            let score = if trimmed.is_empty() || label == trimmed {
                0
            } else if label.starts_with(&trimmed) {
                1
            } else if label.split_whitespace().any(|word| word == trimmed) {
                2
            } else if label.split_whitespace().any(|word| word.starts_with(&trimmed)) {
                3
            } else if label.contains(&trimmed) {
                4
            } else {
                5
            };
            Some((score, index))
        })
        .collect();
    ranked.sort_by_key(|&(score, index)| (score, index));
    ranked.truncate(LIMIT);
    ranked.into_iter().map(|(_, index)| index).collect()
}

impl App {
    fn palette_entries(&mut self, root: &RenderRoot) -> Vec<PaletteEntry> {
        let mut entries = Vec::new();
        let hints = self.shortcut_hints_visible();
        let hint = |command| if hints { command_shortcut(command) } else { String::new() };
        let app_group = t("settings.shortcuts.global");
        for &(command, icon) in APP_COMMANDS {
            let relevant = match command {
                Command::DeleteFiles => !self.tree.selection().is_empty(),
                Command::UndoFiles => self.files_undo.any(),
                _ => true,
            };
            if !relevant {
                continue;
            }
            let label = command_label(command);
            if label.is_empty() {
                continue;
            }
            let shortcut = hint(command);
            entries.push(palette_entry(
                label,
                app_group.clone(),
                shortcut,
                icon,
                PaletteAction::App(command),
            ));
        }
        let plugin_group = t("commandPalette.plugins");
        for spec in self.plugin_command_specs() {
            let id = spec.id.as_str();
            if !self.plugin_host.available(id) {
                continue;
            }
            entries.push(palette_entry(
                spec.title.clone(),
                plugin_group.clone(),
                String::new(),
                icons::ZAP,
                PaletteAction::Plugin(id.to_owned()),
            ));
        }
        if self.note_ids.is_some()
            && self.reader.is_none()
            && self.editor_mode() != Mode::Reading
        {
            let format_group = t("editor.formatting");
            for &(command, format, icon) in FORMAT_COMMANDS {
                entries.push(palette_entry(
                    command_label(command),
                    format_group.clone(),
                    hint(command),
                    icon,
                    PaletteAction::Format(format),
                ));
            }
            let editor_group = t("editor.actions");
            for &command in INSERT_COMMANDS {
                if command == EditorCommand::InsertFrontmatter && self.has_frontmatter() {
                    continue;
                }
                let (label, icon) = command.entry();
                let keys = if hints { command.shortcut().unwrap_or_default() } else { String::new() };
                entries.push(palette_entry(
                    label,
                    editor_group.clone(),
                    keys,
                    icon,
                    PaletteAction::Editor(command),
                ));
            }
            let body = self.note_ids.as_ref().and_then(|ids| ids.body.get(root));
            if body.as_ref().is_some_and(|body| body.inner().can_undo(false)) {
                entries.push(palette_entry(
                    command_label(Command::Undo),
                    editor_group.clone(),
                    hint(Command::Undo),
                    icons::UNDO,
                    PaletteAction::Undo(false),
                ));
            }
            if body.as_ref().is_some_and(|body| body.inner().can_undo(true)) {
                entries.push(palette_entry(
                    command_label(Command::Redo),
                    editor_group,
                    hint(Command::Redo),
                    icons::REDO,
                    PaletteAction::Undo(true),
                ));
            }
        }
        let settings_group = t("commandPalette.settings");
        let mut sections: Vec<Section> = Section::APP_SECTIONS.to_vec();
        for plugin in ["milly.speech", "milly.books"] {
            if self.plugin_enabled(plugin)
                && let Some(section) = Section::for_builtin_plugin(plugin)
            {
                sections.push(section);
            }
        }
        for section in sections {
            entries.push(palette_entry(
                section.label(),
                settings_group.clone(),
                String::new(),
                section.icon(),
                PaletteAction::Settings(section),
            ));
        }
        entries
    }

    fn shortcut_sheet_entries() -> Vec<PaletteEntry> {
        let mut entries = Vec::new();
        for (group, rows) in keymap::groups() {
            let group = t(&format!("settings.shortcuts.{group}"));
            for (label, keys) in rows {
                let label = t(&format!("settings.shortcuts.{label}"));
                entries.push(palette_entry(
                    label,
                    group.clone(),
                    keys,
                    icons::KEYBOARD,
                    PaletteAction::Inert,
                ));
            }
        }
        entries
    }

    pub fn open_palette(&mut self, root: &mut RenderRoot) {
        self.open_palette_mode(root, PaletteMode::Commands);
    }

    pub fn open_shortcuts(&mut self, root: &mut RenderRoot) {
        self.open_palette_mode(root, PaletteMode::Shortcuts);
    }

    fn open_palette_mode(&mut self, root: &mut RenderRoot, mode: PaletteMode) {
        if matches!(self.popup, Some(Popup::Palette(_))) {
            return;
        }
        self.commit_note();
        let (title_key, placeholder_key) = match mode {
            PaletteMode::Commands => ("commandPalette.title", "commandPalette.placeholder"),
            PaletteMode::Shortcuts => ("shortcutsSheet.title", "shortcutsSheet.placeholder"),
        };
        let search_box = search::search_box_with("", t(placeholder_key));
        let show_keys = self.shortcut_hints_visible();
        let (footer, close) = match mode {
            PaletteMode::Commands => search::command_footer(show_keys),
            PaletteMode::Shortcuts => search::shortcuts_footer(show_keys),
        };
        let (layer, body) = lookup_shell(
            root,
            search_box.widget,
            search_box.field.id(),
            footer,
            &t(title_key),
        );
        let entries = match mode {
            PaletteMode::Commands => self.palette_entries(root),
            PaletteMode::Shortcuts => Self::shortcut_sheet_entries(),
        };
        let results = filter_entries(&entries, "");
        self.popup = Some(Popup::Palette(PaletteState {
            layer,
            close,
            field: search_box.field,
            placeholder: search_box.placeholder,
            clear: search_box.clear,
            body,
            list: None,
            query: String::new(),
            entries,
            results,
            selected: 0,
            cards: Vec::new(),
            mode,
        }));
        self.render_palette(root);
    }

    pub(super) fn render_palette(&mut self, root: &mut RenderRoot) {
        let Some(Popup::Palette(state)) = &mut self.popup else {
            return;
        };
        state.list = None;
        state.cards.clear();
        let widget: NewWidget<dyn Widget> = if state.results.is_empty() {
            let (title_key, hint_key) = match state.mode {
                PaletteMode::Commands => ("commandPalette.noResults", "commandPalette.noResultsHint"),
                PaletteMode::Shortcuts => ("shortcutsSheet.noResults", "shortcutsSheet.noResultsHint"),
            };
            search::empty_state(icons::SEARCH_X, &t(title_key), &t(hint_key)).erased()
        } else {
            let widgets: Vec<_> = state
                .results
                .iter()
                .enumerate()
                .map(|(position, &index)| {
                    let entry = &state.entries[index];
                    let data = CardData {
                        title: entry.label.clone(),
                        extension: String::new(),
                        snippet: entry.group.clone(),
                        count: entry.shortcut.clone(),
                        title_marks: Vec::new(),
                        extension_marks: Vec::new(),
                        snippet_marks: Vec::new(),
                        open: false,
                        icon: Some(entry.icon),
                    };
                    ResultCard::command(data, position == state.selected)
                })
                .collect();
            search::finish_list(widgets, &mut state.cards, &mut state.list)
        };
        finish_lookup_body(root, state.placeholder, state.body, state.query.is_empty(), widget);
    }

    pub(super) fn select_command(&mut self, root: &mut RenderRoot, index: usize) {
        let Some(Popup::Palette(state)) = &mut self.popup else {
            return;
        };
        select_card(
            root,
            CardKind::Command,
            &state.cards,
            state.list,
            &mut state.selected,
            index,
        );
    }

    pub(super) fn run_selected_command(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some(Popup::Palette(state)) = &self.popup else {
            return Outcome::default();
        };
        let Some(action) = state.selected_action() else {
            return Outcome::default();
        };
        if matches!(action, PaletteAction::Inert) {
            return Outcome::default();
        }
        self.close_lookup(root);
        match action {
            PaletteAction::App(command) => self.command(root, command).unwrap_or_default(),
            PaletteAction::Plugin(id) => self.run_plugin_command_id(root, &id),
            PaletteAction::Format(command) => {
                if let Some(editor) = self.editor_id() {
                    self.format_command(root, editor, command);
                }
                Outcome::default()
            }
            PaletteAction::Editor(command) => {
                if let Some(editor) = self.editor_id() {
                    self.editor_command(root, editor, command);
                }
                Outcome::default()
            }
            PaletteAction::Undo(redo) => {
                if let Some(ids) = &self.note_ids {
                    ids.body.edit(root, |mut body| TextEditor::undo(&mut body, redo));
                }
                Outcome::default()
            }
            PaletteAction::Settings(section) => {
                self.show_settings(root, section);
                Outcome::default()
            }
            PaletteAction::Inert => Outcome::default(),
        }
    }

    pub fn palette_key(&mut self, root: &mut RenderRoot, key: &Key, modifiers: Modifiers) -> Option<Outcome> {
        self.handle_lookup_key(root, key, modifiers, LookupKind::Palette)
    }

    pub(in crate::app) fn on_palette_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Outcome {
        let Some(Popup::Palette(state)) = &self.popup else {
            return Outcome::default();
        };
        let (field, clear, cards) = (state.field, state.clear, state.cards.clone());
        if lookup_field_action(id, action, &field, &clear, root, |root, text| {
            self.palette_query_changed(root, text)
        }) {
            return Outcome::default();
        }
        let Some(pick) = card_pick(&cards, id, action) else {
            return Outcome::default();
        };
        match pick {
            CardPick::Hover(index) => {
                self.select_command(root, index);
                Outcome::default()
            }
            CardPick::Open { index, .. } => {
                if let Some(Popup::Palette(state)) = &mut self.popup {
                    state.selected = index;
                }
                self.run_selected_command(root)
            }
        }
    }

    fn palette_query_changed(&mut self, root: &mut RenderRoot, query: String) {
        let Some(Popup::Palette(state)) = &mut self.popup else {
            return;
        };
        state.query = query;
        state.selected = 0;
        state.results = filter_entries(&state.entries, &state.query);
        self.render_palette(root);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(label: &str, group: &str, shortcut: &str) -> PaletteEntry {
        palette_entry(
            label.to_owned(),
            group.to_owned(),
            shortcut.to_owned(),
            icons::FILE,
            PaletteAction::App(Command::NewNote),
        )
    }

    #[test]
    fn empty_query_keeps_source_order() {
        let entries = vec![entry("New note", "Global", "Ctrl+N"), entry("Open settings", "Global", "Ctrl+,")];
        assert_eq!(filter_entries(&entries, ""), [0, 1]);
        assert_eq!(filter_entries(&entries, "   "), [0, 1]);
    }

    #[test]
    fn filtering_prefers_prefixes_then_contains_and_matches_shortcuts() {
        let entries = vec![
            entry("Open settings", "Global", "Ctrl+,"),
            entry("Find a setting", "Global", "Ctrl+Shift+,"),
            entry("Reopen closed tab", "Global", "Ctrl+Shift+T"),
        ];
        assert_eq!(filter_entries(&entries, "setting"), [1, 0]);
        assert_eq!(filter_entries(&entries, "ctrl+shift"), [1, 2]);
        assert_eq!(filter_entries(&entries, "missing"), Vec::<usize>::new());
        assert_eq!(filter_entries(&entries, "reopen tab"), [2]);
    }

    #[test]
    fn every_palette_command_has_a_translated_label_and_icon() {
        for &(command, _) in APP_COMMANDS {
            assert!(!command_label(command).is_empty(), "{command:?} has no label");
        }
    }
}
