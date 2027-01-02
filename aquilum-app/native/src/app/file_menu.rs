use super::*;
use crate::ui::menu::{Entry, Submenu, Swatch};
use crate::ui::settings::controls::{Changed, DropdownButton};
use crate::ui::file_tree::Decor;
use crate::ui::palette;
use crate::ui::icons::{self, Icon};
use aquilum_core::search::paths::is_markdown;
use masonry::kurbo::Rect;

/// Build menu entries from the shared `FileCommand` metadata. Groups become
/// dividers, disabled state comes from the caller, and Reopen gets the live
/// shortcut hint when present.
pub(in crate::app) fn command_menu_entries<'a>(
    commands: &[FileCommand],
    labels: &'a [(String, Icon)],
    disabled: impl Fn(usize, FileCommand) -> bool,
    shortcut: Option<&'a str>,
) -> Vec<Entry<'a>> {
    let reopen_index = commands.iter().position(|command| *command == FileCommand::ReopenTab);
    labels
        .iter()
        .enumerate()
        .map(|(index, (label, icon))| {
            let mut entry = Entry::new(label)
                .icon(*icon)
                .disabled(disabled(index, commands[index]))
                .divided(index > 0 && commands[index].group() != commands[index - 1].group());
            if Some(index) == reopen_index
                && let Some(keys) = shortcut.filter(|keys| !keys.is_empty())
            {
                entry = entry.shortcut(keys);
            }
            entry
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::app) enum FileCommand {
    NewNote,
    NewFolder,
    OpenTab,
    CopyLink,
    Wrap,
    Dissolve,
    Rename,
    Duplicate,
    Delete,
    Close,
    CloseSelected,
    CloseOthers,
    ReopenTab,
    Color,
    Symbol,
    Undo,
    Plugin(usize),
}

impl FileCommand {
    fn menu(folder: bool, vault: bool, tab: bool, undo: bool) -> Vec<Self> {
        let files = !tab;
        let mut commands = Vec::new();
        if folder && files {
            commands.extend([Self::NewNote, Self::NewFolder]);
        }
        if !vault {
            commands.extend((!folder && files).then_some([Self::OpenTab, Self::CopyLink]).into_iter().flatten());
            commands.extend(files.then_some(Self::Wrap));
            commands.extend((folder && files).then_some(Self::Dissolve));
            commands.extend([Self::Rename, Self::Duplicate]);
            commands.extend(files.then_some([Self::Color, Self::Symbol]).into_iter().flatten());
            commands.push(Self::Delete);
            commands.extend(tab.then_some([Self::Close, Self::CloseSelected, Self::CloseOthers, Self::ReopenTab]).into_iter().flatten());
        }
        commands.extend((undo && files).then_some(Self::Undo));
        commands
    }

    pub(in crate::app) fn group(self) -> u8 {
        match self {
            Self::NewNote | Self::NewFolder => 0,
            Self::OpenTab | Self::CopyLink => 1,
            Self::Wrap | Self::Dissolve => 2,
            Self::Rename | Self::Duplicate => 3,
            Self::Color | Self::Symbol => 4,
            Self::Delete => 5,
            Self::Close | Self::CloseSelected | Self::CloseOthers | Self::ReopenTab => 6,
            Self::Undo => 7,
            Self::Plugin(_) => 8,
        }
    }

    fn decor(self) -> Option<Decor> {
        match self {
            Self::Color => Some(Decor::Color),
            Self::Symbol => Some(Decor::Icon),
            _ => None,
        }
    }

    pub(in crate::app) fn label(self, note: bool) -> (String, Icon) {
        match self {
            Self::NewNote => (t("fileTree.newNote"), icons::SQUARE_PEN),
            Self::NewFolder => (t("fileTree.newFolder"), icons::FOLDER_PLUS),
            Self::OpenTab => (t("fileTree.openTab"), icons::ARROW_UP_RIGHT),
            Self::CopyLink => (t(if note { "fileTree.copyNoteLink" } else { "fileTree.copyFileLink" }), icons::OUTGOING_LINKS),
            Self::Wrap => (t("fileTree.wrap"), icons::FOLDER_INPUT),
            Self::Dissolve => (t("fileTree.dissolve"), icons::FOLDER_OUTPUT),
            Self::Rename => (t("common.rename"), icons::PENCIL),
            Self::Duplicate => (t("common.duplicate"), icons::COPY),
            Self::Delete => (t("common.delete"), icons::TRASH),
            Self::Close => (t("tabs.close"), icons::X),
            Self::CloseSelected => (t("tabs.closeSelected"), icons::X),
            Self::CloseOthers => (t("tabs.closeOthers"), icons::X),
            Self::ReopenTab => (t("tabs.reopenClosed"), icons::HISTORY),
            Self::Color => (t("palette.color"), icons::PALETTE),
            Self::Symbol => (t("fileTree.icon"), icons::STAR),
            Self::Undo => (t("fileTree.undo"), icons::UNDO),
            Self::Plugin(_) => (String::new(), icons::ZAP),
        }
    }
}

fn dropdown_menu(
    title: &str,
    items: &[&str],
    checked: usize,
    trigger: Rect,
    window: masonry::kurbo::Size,
) -> (masonry::core::NewWidget<Menu>, masonry::kurbo::Point) {
    let width = crate::ui::tokens::size::TAB_LIST_WIDTH;
    let origin = Menu::dropdown_origin(trigger, window, width);
    let menu = Menu::dropdown(title, items, checked, trigger, window, width);
    (menu, origin)
}

fn preview_highlight_color(root: &mut RenderRoot, editor: WidgetId, hex: &str, finish: bool) -> bool {
    let Some([r, g, b]) = crate::ui::theme::parse_hex(hex) else { return false };
    if !root.has_widget(editor) {
        return false;
    }
    root.edit_widget(editor, |mut w| {
        TextEditor::preview_highlight(&mut w.downcast(), milly_content::highlight::HighlightColor::Custom([r, g, b]));
        if finish {
            TextEditor::finish_highlight_preview(&mut w.downcast());
        }
    });
    true
}

impl App {
    /// Desktop hotkey hints are hidden on touch platforms and compact layouts.
    pub(in crate::app) fn shortcut_hints_visible(&self) -> bool {
        !self.interface.screen().compact && crate::ui::platform::Platform::CURRENT.shortcut_hints()
    }

    pub(in crate::app) fn reopen_shortcut_hint(&self) -> Option<String> {
        self.shortcut_hints_visible().then(|| {
            crate::ui::keymap::label(
                crate::ui::keymap::Scope::Global,
                crate::ui::keymap::Command::ReopenTab,
            )
        })
    }

    pub(super) fn open_file_menu(&mut self, root: &mut RenderRoot, targets: Vec<PathBuf>, clicked: PathBuf, folder: bool, at: Point, tab: Option<Uuid>) {
        let label = if tab.is_some() {
            t("tabs.actions")
        } else if folder {
            t("fileTree.folderActions")
        } else {
            t("fileTree.fileActions")
        };
        let vault = tab.is_none() && self.tree.root() == Some(clicked.as_path());
        let mut commands = FileCommand::menu(folder, vault, tab.is_some(), self.files_undo.any());
        let note = is_markdown(&clicked);
        let mut labels: Vec<(String, Icon)> = commands.iter().map(|command| command.label(note)).collect();
        let can_reopen = self.can_reopen_last_closed_tab();
        let mut disabled_flags: Vec<bool> = commands
            .iter()
            .map(|command| *command == FileCommand::ReopenTab && !can_reopen)
            .collect();
        if !folder && tab.is_none() {
            self.plugin_host
                .editor_queue()
                .set_note(Some(clicked.display().to_string()));
            let specs: Vec<milly_api::CommandSpec> = self
                .plugin_host
                .commands()
                .list()
                .into_iter()
                .filter(|spec| spec.shown_in(milly_api::CommandMenu::File))
                .cloned()
                .collect();
            let mut ids = Vec::new();
            for spec in specs {
                let disabled = !self.plugin_host.available(spec.id.as_str());
                ids.push(spec.id.as_str().to_owned());
                commands.push(FileCommand::Plugin(ids.len() - 1));
                labels.push((spec.title, icons::ZAP));
                disabled_flags.push(disabled);
            }
            self.plugin_menu = ids;
        }
        let reopen_shortcut = self.reopen_shortcut_hint();
        let items = command_menu_entries(
            &commands,
            &labels,
            |index, _| disabled_flags.get(index).copied().unwrap_or(false),
            reopen_shortcut.as_deref(),
        );
        let names: Vec<String> = std::iter::once(t("palette.none")).chain(palette::NAMES.iter().map(|name| palette::label(name))).collect();
        let theme = crate::ui::theme::current();
        let colors = std::iter::once(None).chain(palette::NAMES.iter().map(|name| palette::color(name, &theme)));
        let swatches: Vec<Swatch<'_>> = names.iter().zip(colors).map(|(label, color)| Swatch { label, color, icon: None }).collect();
        let (none, hint) = (t("fileTree.noIcon"), t("fileTree.findIcon"));
        let symbols = [Swatch { label: &none, color: None, icon: Some(icons::BAN) }];
        let subs: Vec<Submenu<'_>> = commands
            .iter()
            .enumerate()
            .filter_map(|(at, command)| {
                let decor = command.decor()?;
                let current = self.tree.decor(decor, &clicked).and_then(|name| decor.names().iter().position(|known| *known == name)).map_or(0, |at| at + 1);
                let (items, columns, search) = if decor == Decor::Color { (&swatches[..], 1, None) } else { (&symbols[..], 6, Some(hint.as_str())) };
                Some(Submenu { at, items, checked: current, columns, search })
            })
            .collect();
        let menu = Menu::with_submenus(&label, &items, &subs);
        self.show_menu(root, menu, Rect::from_points(at, at), |layer| Popup::FileMenu { layer, targets, clicked, tab, commands });
    }

    #[cfg(test)]
    pub(in crate::app) fn menu_item(&self, command: FileCommand) -> usize {
        let Some(Popup::FileMenu { commands, .. }) = &self.popup else { panic!("меню файла не открыто") };
        commands.iter().position(|each| *each == command).unwrap_or(usize::MAX)
    }

    fn file_command(&mut self, root: &mut RenderRoot, command: FileCommand, targets: Vec<PathBuf>, clicked: PathBuf, tab: Option<Uuid>) -> Outcome {
        match command {
            FileCommand::Plugin(index) => {
                let Some(id) = self.plugin_menu.get(index).cloned() else {
                    return Outcome::default();
                };
                return self.run_plugin_command_at(root, &id, Some(&clicked));
            }
            FileCommand::NewNote => return Outcome { title: self.create_note_in(root, &clicked), ..Outcome::default() },
            FileCommand::NewFolder => self.new_folder(root, &clicked, Vec::new()),
            FileCommand::OpenTab => return Outcome { title: self.open_in(root, clicked, true), ..Outcome::default() },
            FileCommand::CopyLink => {
                let name = if is_markdown(&clicked) { clicked.file_stem() } else { clicked.file_name() };
                crate::clipboard::copy(format!("[[{}]]", name.unwrap_or_default().to_string_lossy()));
            }
            FileCommand::Wrap => {
                if let Some(parent) = clicked.parent() {
                    self.new_folder(root, parent, targets);
                }
            }
            FileCommand::Dissolve => {
                self.commit_note();
                let folders: Vec<PathBuf> = targets.into_iter().filter(|path| path.is_dir()).collect();
                if !folders.is_empty() {
                    let text = super::notice::dissolved_text(&folders);
                    let after = self.files_undo.version();
                    file_ops::dissolve(&self.workspace.core, &self.files_undo, folders);
                    self.notify_undo(root, text, after);
                }
            }
            FileCommand::Rename if tab.is_some() => self.start_tab_rename(root, &clicked),
            FileCommand::Rename => self.tree.start_rename(root, clicked),
            FileCommand::Duplicate => {
                let text = super::notice::duplicated_text(&targets);
                let after = self.files_undo.version();
                file_ops::duplicate_all(&self.workspace.core, &self.files_undo, targets);
                self.notify_undo(root, text, after);
            }
            FileCommand::Delete => self.confirm_delete(root, targets),
            FileCommand::Close => {
                if let Some(tab) = tab {
                    self.tabs.close(tab);
                    self.show_active(root);
                    return Outcome { title: true, ..Outcome::default() };
                }
            }
            FileCommand::CloseSelected => {
                if let Some(tab) = tab {
                    return self.close_selected_tabs(root, tab);
                }
            }
            FileCommand::CloseOthers => {
                if let Some(tab) = tab {
                    return self.close_other_tabs(root, tab);
                }
            }
            FileCommand::ReopenTab => return self.reopen_last_closed_tab(root),
            FileCommand::Undo => {
                self.undo_files(root);
            }
            FileCommand::Color | FileCommand::Symbol => {}
        }
        Outcome::default()
    }

    pub(super) fn open_sort_menu(&mut self, root: &mut RenderRoot, button: WidgetId) {
        let Some(trigger) = root.get_widget(button).map(|w| w.ctx().bounding_box()) else { return };
        let labels: Vec<String> = crate::ui::file_tree::Sort::ALL.iter().map(|s| t(s.label())).collect();
        let items: Vec<&str> = labels.iter().map(String::as_str).collect();
        let checked = crate::ui::file_tree::Sort::ALL.iter().position(|s| *s == self.tree.sort()).unwrap_or(0);
        let menu = Menu::list(&t("fileTree.sort"), &items, checked, trigger);
        mark_trigger(root, button, true);
        self.show_menu(root, menu, trigger, |layer| Popup::SortMenu { layer, button });
    }

    pub(super) fn open_tabs_menu(&mut self, root: &mut RenderRoot, button: WidgetId) {
        let Some(trigger) = root.get_widget(button).map(|w| w.ctx().bounding_box()) else { return };
        let titles: Vec<String> = self.tabs.tabs().iter().map(crate::tabs::Tab::label).collect();
        let items: Vec<&str> = titles.iter().map(String::as_str).collect();
        let checked = self.tabs.tabs().iter().position(|tab| tab.id == self.tabs.active_id()).unwrap_or(0);
        let (menu, origin) = dropdown_menu(&t("tabs.list"), &items, checked, trigger, self.window);
        mark_trigger(root, button, true);
        self.show_layer(root, menu, origin, |layer| Popup::TabsMenu { layer, button });
    }

    pub(super) fn open_windows_menu(&mut self, root: &mut RenderRoot, button: WidgetId) {
        let entries = self.window_entries();
        if entries.is_empty() {
            return;
        }
        let Some(trigger) = root.get_widget(button).map(|w| w.ctx().bounding_box()) else { return };
        let titles: Vec<String> = entries.iter().map(|entry| entry.label.clone()).collect();
        let items: Vec<&str> = titles.iter().map(String::as_str).collect();
        let checked = entries.iter().position(|entry| entry.id == self.window_id).unwrap_or(0);
        let (menu, origin) = dropdown_menu(&t("window.list"), &items, checked, trigger, self.window);
        let ids = entries.into_iter().map(|entry| entry.id).collect();
        mark_trigger(root, button, true);
        self.show_layer(root, menu, origin, |layer| Popup::WindowsMenu { layer, button, ids });
    }

    fn popup_menu_layer(&self) -> Option<WidgetId> {
        match &self.popup {
            Some(Popup::FileMenu { layer, .. })
            | Some(Popup::SortMenu { layer, .. })
            | Some(Popup::TabsMenu { layer, .. })
            | Some(Popup::WindowsMenu { layer, .. }) => Some(*layer),
            Some(Popup::Settings { menu: Some(menu), .. }) => Some(menu.layer),
            Some(Popup::Workspaces(state)) => state.menu_layer(),
            _ => None,
        }
    }

    pub(crate) fn popup_menu_key(&mut self, root: &mut RenderRoot, key: &masonry::core::keyboard::Key, modifiers: masonry::core::keyboard::Modifiers) -> Option<Outcome> {
        use crate::ui::keymap::{self, Command, Scope};
        let layer = self.popup_menu_layer()?;
        match keymap::command(&[Scope::List, Scope::Dialog], key, modifiers)? {
            Command::ListNext => {
                crate::ui::menu::Menu::step(root, layer, true);
                Some(Outcome::default())
            }
            Command::ListPrevious => {
                crate::ui::menu::Menu::step(root, layer, false);
                Some(Outcome::default())
            }
            Command::ListOpen => Some(self.open_menu_choice(root, layer)),
            _ => None,
        }
    }

    pub(super) fn open_menu_choice(&mut self, root: &mut RenderRoot, layer: WidgetId) -> Outcome {
        if let Some((at, index)) = crate::ui::menu::Menu::chosen_sub(root, layer) {
            return self.on_action(root, layer, ErasedAction::from(Box::new(MenuChoice::Sub(at, index))));
        }
        let Some(item) = crate::ui::menu::Menu::chosen(root, layer) else { return Outcome::default() };
        let has_sub = root
            .get_widget(layer)
            .and_then(|widget| widget.downcast::<crate::ui::menu::Menu>())
            .is_some_and(|menu| menu.inner().has_sub(item));
        if has_sub {
            crate::ui::menu::Menu::enter_sub(root, layer, item);
            return Outcome::default();
        }
        self.on_action(root, layer, ErasedAction::from(Box::new(MenuChoice::Item(item))))
    }

    fn dropdown_answer(&mut self, root: &mut RenderRoot, layer: WidgetId, button: WidgetId, id: WidgetId, action: &ErasedAction) -> Option<Option<usize>> {
        if id == button && (action.downcast_ref::<crate::ui::widgets::Pressed>().is_some() || action.downcast_ref::<Changed>().is_some()) {
            root.remove_layer(layer);
            mark_trigger(root, button, false);
            return Some(None);
        }
        let choice = action.downcast_ref::<MenuChoice>()?;
        if let MenuChoice::Item(_) = choice {
            root.remove_layer(layer);
        }
        mark_trigger(root, button, false);
        Some(match choice {
            MenuChoice::Item(index) => Some(*index),
            MenuChoice::Dismissed | MenuChoice::Hover(_) | MenuChoice::Sub(..) | MenuChoice::CloseSub | MenuChoice::Next | MenuChoice::Previous | MenuChoice::Open => None,
        })
    }

    fn pick_tab(&mut self, root: &mut RenderRoot, index: usize) -> Outcome {
        let Some(id) = self.tabs.tabs().get(index).map(|tab| tab.id) else { return Outcome::default() };
        self.on_titlebar(root, &crate::ui::titlebar::TitlebarAction::Select(id))
    }

    pub(super) fn on_popup_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Outcome {
        match self.popup.take() {
            Some(Popup::FileMenu { layer, targets, clicked, tab, commands }) => {
                let Some(choice) = action.downcast_ref::<MenuChoice>() else {
                    if let Some(crate::ui::editor::TextAction::Changed(query)) = action.downcast_ref() {
                        Menu::search(root, layer, query);
                    }
                    self.popup = Some(Popup::FileMenu { layer, targets, clicked, tab, commands });
                    return Outcome::default();
                };
                if let MenuChoice::Hover(index) = choice {
                    if root.get_widget(layer).is_some() {
                        root.edit_widget(layer, |mut menu| Menu::show_sub(&mut menu.downcast(), *index));
                        self.popup = Some(Popup::FileMenu { layer, targets, clicked, tab, commands });
                    }
                    return Outcome::default();
                }
                if let MenuChoice::Item(_) | MenuChoice::Sub(..) = choice {
                    root.remove_layer(layer);
                }
                match choice {
                    MenuChoice::Sub(at, index) => {
                        if let Some(decor) = commands.get(*at).and_then(|command| command.decor()) {
                            self.tree.decorate(root, decor, &targets, index.checked_sub(1).and_then(|at| decor.names().get(at).copied()));
                        }
                    }
                    MenuChoice::Item(index) => {
                        if let Some(&command) = commands.get(*index) {
                            return self.file_command(root, command, targets, clicked, tab);
                        }
                    }
                    MenuChoice::Dismissed | MenuChoice::Hover(_) | MenuChoice::CloseSub | MenuChoice::Next | MenuChoice::Previous | MenuChoice::Open => {}
                }
            }
            Some(Popup::Confirm(dialog, then)) => self.on_confirm(root, dialog, then, id, action),
            Some(Popup::Info(dialog, then)) => self.on_info(root, dialog, then, id, action),
            Some(Popup::WhatsNew(dialog)) => self.on_whats_new(root, dialog, id, action),
            Some(Popup::Extensions(dialog)) => return self.on_extensions(root, dialog, id, action),
            Some(Popup::Menu { layer, commands }) => return self.on_menu(root, layer, commands, id, action),
            Some(Popup::SortMenu { layer, button }) => match self.dropdown_answer(root, layer, button, id, action) {
                None => self.popup = Some(Popup::SortMenu { layer, button }),
                Some(chosen) => {
                    if let Some(sort) = chosen.and_then(|index| crate::ui::file_tree::Sort::ALL.get(index)) {
                        self.tree.set_sort(root, *sort);
                    }
                }
            },
            Some(Popup::TabsMenu { layer, button }) => match self.dropdown_answer(root, layer, button, id, action) {
                None => self.popup = Some(Popup::TabsMenu { layer, button }),
                Some(chosen) => return chosen.map_or_else(Outcome::default, |index| self.pick_tab(root, index)),
            },
            Some(Popup::WindowsMenu { layer, button, ids }) => match self.dropdown_answer(root, layer, button, id, action) {
                None => self.popup = Some(Popup::WindowsMenu { layer, button, ids }),
                Some(chosen) => {
                    if let Some(target) = chosen.and_then(|index| ids.get(index)) {
                        return Outcome { window: Some(WindowCommand::Focus(target.clone())), ..Outcome::default() };
                    }
                }
            },
            Some(Popup::Viewer { layer }) => {
                if action.downcast_ref::<crate::ui::viewer::ViewerClosed>().is_some() {
                    root.remove_layer(layer);
                    self.restore_preview_focus(root);
                } else {
                    self.popup = Some(Popup::Viewer { layer });
                }
            }
            Some(Popup::PluginView { layer }) => match action.downcast_ref::<crate::ui::plugin_view::PluginViewAction>() {
                Some(crate::ui::plugin_view::PluginViewAction::Closed) => {
                    root.remove_layer(layer);
                    self.plugin_view_file = None;
                }
                Some(crate::ui::plugin_view::PluginViewAction::Hit(hit)) => {
                    let hit = hit.clone();
                    let source = self.plugin_view_file.clone();
                    root.remove_layer(layer);
                    let outcome = self.open_plugin_hit(root, &hit, source.as_deref());
                    if !matches!(self.popup, Some(Popup::PluginView { .. })) {
                        self.plugin_view_file = None;
                        self.canvas_selection = None;
                    }
                    return outcome;
                }
                Some(crate::ui::plugin_view::PluginViewAction::Drag { id, dx, dy }) => {
                    let (id, dx, dy) = (id.clone(), *dx, *dy);
                    // A successful edit reloads and replaces this layer itself;
                    // ignored drags (edge midpoint) must leave the view open.
                    self.canvas_drag(root, &id, dx, dy);
                    return Outcome::default();
                }
                None => self.popup = Some(Popup::PluginView { layer }),
            },
            Some(Popup::Caption(state)) => return self.on_caption_action(root, state, id, action),
            Some(Popup::HighlightPicker { layer, editor }) => match action.downcast_ref::<crate::ui::settings::controls::Picked>() {
                Some(crate::ui::settings::controls::Picked::Color(hex)) => {
                    preview_highlight_color(root, editor, hex, false);
                    self.popup = Some(Popup::HighlightPicker { layer, editor });
                }
                Some(crate::ui::settings::controls::Picked::Closed(hex)) => {
                    if root.has_widget(layer) {
                        root.remove_layer(layer);
                    }
                    root.focus_on(Some(editor));
                    if !preview_highlight_color(root, editor, hex, true) && root.has_widget(editor) {
                        root.edit_widget(editor, |mut w| TextEditor::cancel_highlight_preview(&mut w.downcast()));
                    }
                }
                _ => self.popup = Some(Popup::HighlightPicker { layer, editor }),
            },
            Some(popup @ (Popup::Settings { .. } | Popup::Search(_) | Popup::Files(_) | Popup::Palette(_) | Popup::Replace(_) | Popup::Templates(_) | Popup::Workspaces(_) | Popup::OpenVault(_))) => self.popup = Some(popup),
            None => {}
        }
        Outcome::default()
    }

    fn on_menu(&mut self, root: &mut RenderRoot, layer: WidgetId, commands: Vec<MenuCommand>, id: WidgetId, action: &ErasedAction) -> Outcome {
        match action.downcast_ref::<MenuChoice>() {
            Some(&MenuChoice::Item(item)) => self.menu_choice(root, layer, &commands, item),
            Some(MenuChoice::Hover(index)) => {
                if root.get_widget(layer).is_some_and(|menu| menu.downcast::<crate::ui::menu::Menu>().is_some_and(|menu| menu.inner().has_sub(*index))) {
                    root.edit_widget(layer, |mut menu| crate::ui::menu::Menu::show_sub(&mut menu.downcast(), *index));
                }
                self.popup = Some(Popup::Menu { layer, commands });
                Outcome::default()
            }
            Some(&MenuChoice::Sub(at, index)) => {
                let colors: Vec<_> = std::iter::once(milly_content::highlight::HighlightColor::Default)
                    .chain(milly_content::highlight::HighlightColor::NAMED)
                    .collect();
                if let Some(&MenuCommand::Format { editor, command: crate::app::editor_requests::FormatCommand::Highlight(_) }) = commands.get(at) {
                    if let Some(&color) = colors.get(index) {
                        root.remove_layer(layer);
                        self.format_command(root, editor, crate::app::editor_requests::FormatCommand::Highlight(color));
                    } else if index == colors.len() {
                        let anchor = root.get_widget(layer).map(|w| w.ctx().bounding_box()).unwrap_or(Rect::from_points(Point::ZERO, Point::ZERO));
                        root.remove_layer(layer);
                        self.close_editor_menu(root);
                        self.open_highlight_picker(root, editor, anchor);
                    } else {
                        self.popup = Some(Popup::Menu { layer, commands });
                    }
                } else {
                    self.popup = Some(Popup::Menu { layer, commands });
                }
                Outcome::default()
            }
            Some(MenuChoice::Dismissed) => {
                if let Some(&MenuCommand::Slash { editor, .. }) = commands.first()
                    && root.focused_widget().is_none_or(|focused| !root.has_widget(focused))
                {
                    root.focus_on(Some(editor));
                }
                Outcome::default()
            }
            Some(_) => Outcome::default(),
            None => {
                let field = root.get_widget(layer).and_then(|menu| menu.downcast::<Menu>()?.inner().search_field());
                if let Some(crate::ui::editor::TextAction::Changed(query)) = action.downcast_ref().filter(|_| field == Some(id)) {
                    Menu::search(root, layer, query);
                    if Menu::chosen(root, layer).is_none() && matches!(commands.first(), Some(MenuCommand::Slash { .. })) {
                        self.leave_commands(root, layer, &commands, query);
                        return Outcome::default();
                    }
                }
                self.popup = Some(Popup::Menu { layer, commands });
                Outcome::default()
            }
        }
    }

    pub(super) fn menu_choice(&mut self, root: &mut RenderRoot, layer: WidgetId, commands: &[MenuCommand], item: usize) -> Outcome {
        root.remove_layer(layer);
        match commands.get(item) {
            Some(&MenuCommand::Version(index, command)) => self.version_command(root, index, command),
            Some(&MenuCommand::DictationSource(key)) => self.choose_dictation_source(root, key),
            Some(&MenuCommand::Table(command)) => self.table_command(root, command),
            Some(&MenuCommand::Note(command)) => return self.note_command(root, command),
            Some(&MenuCommand::Plugin(index)) => return self.run_plugin_command(root, index),
            Some(&MenuCommand::TagNote(index)) => {
                if let Some(path) = self.tag_notes.get(index).cloned() {
                    return Outcome {
                        title: self.open_at(root, path, false, None),
                        ..Outcome::default()
                    };
                }
            }
            Some(&MenuCommand::Tab(tab, command)) => return self.tab_command(root, tab, command),
            Some(&MenuCommand::Cover(action)) => self.cover_action(root, action),
            Some(&MenuCommand::Book(command)) => self.book_command(root, command),
            Some(&MenuCommand::Slash { editor, slash, index }) => self.slash_command(root, editor, slash, index),
            Some(&MenuCommand::Format { editor, command }) => self.format_command(root, editor, command),
            Some(&MenuCommand::PropertyKey(key)) => self.choose_property_key(root, key),
            Some(&MenuCommand::TransferVault(index)) => {
                let vault = self.transfer_vaults.get(index).cloned();
                let pending = self.transfer_pending.take();
                self.transfer_vaults.clear();
                if let (Some(vault), Some((note, mode))) = (vault, pending) {
                    self.open_transfer_menu(root, note, vault, mode);
                }
            }
            Some(&MenuCommand::TransferFolder(index)) => {
                let folder = self.transfer_folders.get(index).cloned();
                let target = self.transfer_target.take();
                self.transfer_folders.clear();
                if let (Some(folder), Some((note, vault, mode))) = (folder, target) {
                    self.start_transfer(note, vault, folder, mode);
                }
            }
            None => {}
        }
        Outcome::default()
    }
}

fn mark_trigger(root: &mut RenderRoot, button: WidgetId, open: bool) {
    root.edit_widget(button, |mut w| {
        if let Some(mut icon) = w.try_downcast::<crate::ui::widgets::IconButton>() {
            crate::ui::widgets::IconButton::set_pressed(&mut icon, open);
        } else if let Some(mut field) = w.try_downcast::<DropdownButton>() {
            DropdownButton::set_open(&mut field, open);
        }
    });
}
