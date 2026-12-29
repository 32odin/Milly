use masonry::app::RenderRoot;
use masonry::kurbo::Rect;

use super::super::{App, MenuCommand, Outcome, Popup};
use crate::i18n::t;
use crate::transfer::TransferMode;
use crate::ui::book::CoverAction;
use crate::ui::editor::TextEditor;
use crate::ui::icons;
use crate::ui::menu::{Entry, Menu};

#[derive(Clone, Copy, PartialEq)]
pub(in crate::app) enum NoteCommand {
    CommandPalette,
    Undo,
    Redo,
    Wide,
    InsertDayPhotos,
    FocusOutline,
    FocusMap,
    FocusParagraph,
    FocusSentence,
    Reading,
    BookNote,
    ReaderContents,
    ReaderSources,
    ReaderLinkPage,
    ReaderLinkChapter,
    ReaderLinkTimestamp,
    ExportPdf,
    ExportHtml,
    ExportDocx,
    ShowInVault,
    Reveal,
    CopyPath,
    Bookmark,
    Duplicate,
    TransferMove,
    TransferCopy,
    Delete,
    Close,
}

const NOTE_COMMANDS: [NoteCommand; 21] = [
    NoteCommand::CommandPalette,
    NoteCommand::Undo,
    NoteCommand::Redo,
    NoteCommand::Wide,
    NoteCommand::InsertDayPhotos,
    NoteCommand::FocusOutline,
    NoteCommand::FocusMap,
    NoteCommand::FocusParagraph,
    NoteCommand::FocusSentence,
    NoteCommand::ExportPdf,
    NoteCommand::ExportHtml,
    NoteCommand::ExportDocx,
    NoteCommand::ShowInVault,
    NoteCommand::Reveal,
    NoteCommand::CopyPath,
    NoteCommand::Bookmark,
    NoteCommand::Duplicate,
    NoteCommand::TransferMove,
    NoteCommand::TransferCopy,
    NoteCommand::Delete,
    NoteCommand::Close,
];

impl NoteCommand {
    fn entry(self, wide: bool, noted: bool) -> (String, icons::Icon) {
        match self {
            NoteCommand::CommandPalette => (t("commandPalette.title"), icons::COMMAND),
            NoteCommand::Undo => (t("settings.shortcuts.undo"), icons::UNDO),
            NoteCommand::Redo => (t("settings.shortcuts.redo"), icons::REDO),
            NoteCommand::Wide => (t(if wide { "editor.normalWidth" } else { "editor.wideMode" }), icons::MOVE_HORIZONTAL),
            NoteCommand::InsertDayPhotos => (t("editor.insertDayPhotos"), icons::IMAGE),
            NoteCommand::FocusOutline => (t("editor.focusOutline"), icons::TABLE_OF_CONTENTS),
            NoteCommand::FocusMap => (t("editor.focusMap"), icons::PANEL_RIGHT),
            NoteCommand::FocusParagraph => (t("editor.focusParagraph"), icons::ALIGN_LEFT),
            NoteCommand::FocusSentence => (t("editor.focusSentence"), icons::TEXT_SELECT),
            NoteCommand::Reading => (t("reader.settings"), icons::SETTINGS_2),
            NoteCommand::BookNote => (t(if noted { "reader.openNote" } else { "reader.createNote" }), icons::FILE_TEXT),
            NoteCommand::ReaderContents => (t("reader.contents"), icons::TABLE_OF_CONTENTS),
            NoteCommand::ReaderSources => (t("reader.sources"), icons::QUOTE),
            NoteCommand::ReaderLinkPage => (t("reader.insertPageLink"), icons::LINK),
            NoteCommand::ReaderLinkChapter => (t("reader.insertChapterLink"), icons::TABLE_OF_CONTENTS),
            NoteCommand::ReaderLinkTimestamp => (t("reader.insertTimestampLink"), icons::LINK),
            NoteCommand::ExportPdf => (t("editor.exportPdf"), icons::FILE_TEXT),
            NoteCommand::ExportHtml => (t("editor.exportHtml"), icons::CODE_XML),
            NoteCommand::ExportDocx => (t("editor.exportDocx"), icons::FILE_TEXT),
            NoteCommand::ShowInVault => (t("editor.showInVault"), icons::PANEL_LEFT),
            NoteCommand::Reveal => (t("editor.revealFile"), icons::FOLDER),
            NoteCommand::CopyPath => (t("editor.copyPath"), icons::CLIPBOARD),
            NoteCommand::Bookmark => (t("editor.bookmark"), icons::STAR),
            NoteCommand::Duplicate => (t("common.duplicate"), icons::COPY),
            NoteCommand::TransferMove => (t("editor.transferMove"), icons::FOLDER),
            NoteCommand::TransferCopy => (t("editor.transferCopy"), icons::COPY),
            NoteCommand::Delete => (t("common.delete"), icons::TRASH),
            NoteCommand::Close => (t("editor.closeNote"), icons::X),
        }
    }
}

impl App {
    pub(in crate::app) fn open_note_actions_menu(&mut self, root: &mut RenderRoot, trigger: Rect) {
        let compact = self.compact();
        let fields = self.fields().unwrap_or_default();
        let covers = if fields.has_page_cover() { Vec::new() } else { CoverAction::list(None, compact && fields.is_book()) };
        let transferable = self.transferable_note().is_some();
        let daily = self.is_daily_note();
        let focus = self.interface.focus_mode();
        let shown = |command: NoteCommand| {
            let transfer = matches!(command, NoteCommand::TransferMove | NoteCommand::TransferCopy);
            let focus_only = matches!(command, NoteCommand::FocusOutline | NoteCommand::FocusMap);
            !((compact && command == NoteCommand::Wide)
                || (!crate::system::DESKTOP && matches!(command, NoteCommand::Reveal | NoteCommand::TransferMove))
                || (transfer && !transferable)
                || (command == NoteCommand::InsertDayPhotos && !daily)
                || (focus_only && !focus))
        };
        let body = self.note_ids.as_ref().and_then(|ids| ids.body.get(root));
        let can = |redo: bool| body.as_ref().is_some_and(|editor| editor.inner().can_undo(redo));
        let wide = self.interface.wide();
        let bookmarked = self
            .note
            .as_ref()
            .is_some_and(|note| self.interface.is_bookmarked(&note.path));
        let notes = NOTE_COMMANDS.into_iter().filter(|&command| shown(command)).map(|command| {
            let disabled = match command {
                NoteCommand::Undo => !can(false),
                NoteCommand::Redo => !can(true),
                _ => false,
            };
            let entry = if command == NoteCommand::Bookmark {
                (
                    t(if bookmarked { "editor.unbookmark" } else { "editor.bookmark" }),
                    icons::STAR,
                )
            } else {
                command.entry(wide, false)
            };
            (MenuCommand::Note(command), entry, disabled)
        });
        let specs: Vec<milly_api::CommandSpec> = self
            .plugin_command_specs()
            .into_iter()
            .filter(|spec| spec.shown_in(milly_api::CommandMenu::Note))
            .collect();
        self.plugin_menu = specs.iter().map(|spec| spec.id.as_str().to_owned()).collect();
        let plugin_commands: Vec<(String, bool)> = specs
            .iter()
            .map(|spec| {
                (
                    spec.title.clone(),
                    !self.plugin_host.available(spec.id.as_str()),
                )
            })
            .collect();
        let plugins = plugin_commands
            .into_iter()
            .enumerate()
            .map(|(index, (title, disabled))| (MenuCommand::Plugin(index), (title, icons::ZAP), disabled));
        let items: Vec<(MenuCommand, (String, icons::Icon), bool)> = covers.into_iter().map(|action| (MenuCommand::Cover(action), action.entry(), false)).chain(notes).chain(plugins).collect();
        let divided = |index: usize| {
            index > 0
                && matches!(
                    (items[index - 1].0, items[index].0),
                    (MenuCommand::Note(NoteCommand::CommandPalette), _)
                        | (MenuCommand::Note(NoteCommand::Redo), _)
                        | (MenuCommand::Cover(_), MenuCommand::Note(_))
                        | (MenuCommand::Note(NoteCommand::Close), MenuCommand::Plugin(_))
                )
        };
        let palette_shortcut = self.shortcut_hints_visible().then(|| {
            crate::ui::keymap::label(
                crate::ui::keymap::Scope::Global,
                crate::ui::keymap::Command::CommandPalette,
            )
        });
        let entries: Vec<Entry<'_>> = items
            .iter()
            .enumerate()
            .map(|(index, (command, (label, icon), disabled))| {
                let mut entry = Entry::new(label).icon(*icon).disabled(*disabled).divided(divided(index));
                if matches!(command, MenuCommand::Note(NoteCommand::CommandPalette))
                    && let Some(keys) = palette_shortcut.as_deref().filter(|keys| !keys.is_empty())
                {
                    entry = entry.shortcut(keys);
                }
                match command {
                    MenuCommand::Note(NoteCommand::FocusOutline) => entry.checked(self.interface.focus_outline()),
                    MenuCommand::Note(NoteCommand::FocusMap) => entry.checked(self.interface.focus_map()),
                    MenuCommand::Note(NoteCommand::FocusParagraph) => {
                        entry.checked(self.interface.focus_scope() == crate::ui::editor::FocusScope::Paragraph)
                    }
                    MenuCommand::Note(NoteCommand::FocusSentence) => {
                        entry.checked(self.interface.focus_scope() == crate::ui::editor::FocusScope::Sentence)
                    }
                    _ => entry,
                }
            })
            .collect();
        let menu = Menu::entries(&t("editor.noteActions"), &entries);
        let commands = items.iter().map(|&(command, ..)| command).collect();
        self.show_menu(root, menu, trigger, |layer| Popup::Menu { layer, commands });
    }

    pub(in crate::app) fn open_reader_menu(&mut self, root: &mut RenderRoot, trigger: Rect) {
        let (wide, noted) = (self.interface.wide(), self.reader_has_note());
        let (has_page, has_chapter, has_timestamp, flow) = self
            .reader
            .as_ref()
            .and_then(|state| state.view.get(root))
            .map_or((false, false, false, false), |view| {
                let view = view.inner();
                (
                    view.page_location().is_some(),
                    view.chapter_location().is_some(),
                    view.timestamp_location().is_some(),
                    !view.is_pdf(),
                )
            });
        let commands: Vec<NoteCommand> = [
            NoteCommand::BookNote,
            NoteCommand::ReaderContents,
            NoteCommand::ReaderSources,
            NoteCommand::ReaderLinkPage,
            NoteCommand::ReaderLinkChapter,
            NoteCommand::ReaderLinkTimestamp,
            NoteCommand::Wide,
            NoteCommand::Reading,
        ]
        .into_iter()
        .filter(|&command| !(self.compact() && command == NoteCommand::Wide))
        .filter(|&command| command != NoteCommand::ReaderContents || flow)
        .collect();
        let labels: Vec<_> = commands.iter().map(|command| command.entry(wide, noted)).collect();
        let entries: Vec<Entry<'_>> = labels
            .iter()
            .zip(&commands)
            .map(|((label, icon), command)| {
                let disabled = match command {
                    NoteCommand::ReaderLinkPage => !has_page,
                    NoteCommand::ReaderLinkChapter => !has_chapter,
                    NoteCommand::ReaderLinkTimestamp => !has_timestamp,
                    _ => false,
                };
                Entry::new(label)
                    .icon(*icon)
                    .disabled(disabled)
                    .divided(matches!(command, NoteCommand::ReaderLinkTimestamp | NoteCommand::Wide | NoteCommand::Reading))
            })
            .collect();
        let menu = Menu::entries(&t("reader.actions"), &entries);
        let commands = commands.into_iter().map(MenuCommand::Note).collect();
        self.show_menu(root, menu, trigger, |layer| Popup::Menu { layer, commands });
    }

    fn show_in_vault(&mut self, root: &mut RenderRoot, path: &std::path::Path) {
        if self.interface.focus_mode() {
            self.interface.set_focus_mode(false);
            self.apply_focus(root);
        }
        self.interface.set_sidebar_open(true);
        if self.compact() {
            self.set_drawer(root, Some(crate::interface::Side::Sidebar));
        }
        self.apply_panels(root, true);
        self.tree.show_in_vault(root, path);
    }

    pub(in crate::app) fn note_command(&mut self, root: &mut RenderRoot, command: NoteCommand) -> Outcome {
        let path = self.note.as_ref().map(|note| note.path.clone());
        match (command, path) {
            (NoteCommand::CommandPalette, _) => self.open_palette(root),
            (NoteCommand::Undo | NoteCommand::Redo, _) => {
                if let Some(ids) = &self.note_ids {
                    ids.body.edit(root, |mut body| TextEditor::undo(&mut body, command == NoteCommand::Redo));
                }
            }
            (NoteCommand::Wide, _) => self.toggle_wide_mode(root),
            (NoteCommand::InsertDayPhotos, _) => self.pick_day_photos(),
            (NoteCommand::FocusOutline, _) => self.toggle_focus_outline(root),
            (NoteCommand::FocusMap, _) => self.toggle_focus_map(root),
            (NoteCommand::FocusParagraph, _) => self.toggle_focus_paragraph(root),
            (NoteCommand::FocusSentence, _) => self.toggle_focus_sentence(root),
            (NoteCommand::Reading, _) => self.show_settings(root, crate::ui::settings::schema::Section::Reader),
            (NoteCommand::BookNote, _) => return self.open_book_note(root),
            (NoteCommand::ReaderContents | NoteCommand::ReaderSources, _) => {
                use crate::ui::reader::{PanelKind, ReaderView};
                let kind = if command == NoteCommand::ReaderContents { PanelKind::Contents } else { PanelKind::Sources };
                let Some(state) = self.reader.take() else { return Outcome::default() };
                let open = state.view.get(root).is_some_and(|view| {
                    let view = view.inner();
                    view.panel_open() && view.panel_kind() == kind
                });
                if open {
                    state.view.edit(root, |mut view| ReaderView::close_panel(&mut view));
                } else {
                    match kind {
                        PanelKind::Contents => {
                            state.view.edit(root, |mut view| {
                                let items = ReaderView::contents(&mut view);
                                ReaderView::set_panel(&mut view, items);
                                ReaderView::set_panel_kind(&mut view, PanelKind::Contents);
                                ReaderView::open_panel(&mut view);
                            });
                        }
                        PanelKind::Sources => {
                            state.view.edit(root, |mut view| ReaderView::set_panel_kind(&mut view, PanelKind::Sources));
                            self.refresh_reader_quotes(root, &state);
                            state.view.edit(root, |mut view| ReaderView::open_panel(&mut view));
                        }
                    }
                }
                self.reader = Some(state);
            }
            (NoteCommand::ReaderLinkPage, _) => {
                self.insert_reader_link(root, crate::app::reader::ReaderLinkKind::Page)
            }
            (NoteCommand::ReaderLinkChapter, _) => {
                self.insert_reader_link(root, crate::app::reader::ReaderLinkKind::Chapter)
            }
            (NoteCommand::ReaderLinkTimestamp, _) => {
                self.insert_reader_link(root, crate::app::reader::ReaderLinkKind::Timestamp)
            }
            (NoteCommand::ExportPdf, _) => self.export_pdf(root),
            (NoteCommand::ExportHtml, _) => self.export_html(root),
            (NoteCommand::ExportDocx, _) => self.export_docx(root),
            (NoteCommand::ShowInVault, Some(path)) => self.show_in_vault(root, &path),
            (NoteCommand::Reveal, Some(path)) => crate::system::reveal(&path),
            (NoteCommand::CopyPath, Some(path)) => {
                crate::clipboard::copy(path.to_string_lossy());
            }
            (NoteCommand::Bookmark, Some(path)) => {
                self.interface.toggle_bookmark(&path);
                self.request_panel(root);
            }
            (NoteCommand::Duplicate, Some(path)) => {
                let text = super::super::notice::duplicated_text(&[path.clone()]);
                let after = self.files_undo.version();
                crate::file_ops::duplicate_all(&self.workspace.core, &self.files_undo, vec![path]);
                self.notify_undo(root, text, after);
            }
            (NoteCommand::TransferMove | NoteCommand::TransferCopy, Some(path)) => {
                let mode = if command == NoteCommand::TransferMove { TransferMode::Move } else { TransferMode::Copy };
                self.transfer_to_vault(root, path, mode);
            }
            (NoteCommand::Delete, Some(path)) => self.confirm_delete(root, vec![path]),
            (NoteCommand::Close, _) => return self.close_active_tab(root),
            _ => {}
        }
        Outcome::default()
    }
}
