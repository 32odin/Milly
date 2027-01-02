use super::*;

impl App {
    pub fn on_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: ErasedAction) -> Outcome {
        let outcome = self.handle_action(root, id, action);
        self.sync_notices(root);
        outcome
    }

    fn handle_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: ErasedAction) -> Outcome {
        if let Some(choice) = action.downcast_ref::<crate::ui::menu::MenuChoice>() {
            match choice {
                crate::ui::menu::MenuChoice::Next => {
                    crate::ui::menu::Menu::step(root, id, true);
                    return Outcome::default();
                }
                crate::ui::menu::MenuChoice::Previous => {
                    crate::ui::menu::Menu::step(root, id, false);
                    return Outcome::default();
                }
                crate::ui::menu::MenuChoice::Open => return self.open_menu_choice(root, id),
                crate::ui::menu::MenuChoice::CloseSub => {
                    crate::ui::menu::Menu::leave_sub(root, id);
                    return Outcome::default();
                }
                _ => {}
            }
        }
        if action.downcast_ref::<DialogAnswer>() == Some(&DialogAnswer::Closed) {
            root.remove_layer(id);
            return Outcome::default();
        }
        let view_hit = self.view_buttons.iter().find(|(button, _, _)| *button == id).map(|(_, view, hit)| (view.clone(), hit.clone()));
        if let Some((view, hit)) = view_hit {
            self.plugin_host.emit_view(&milly_api::ViewEvent { view: milly_api::ViewId::from(view), hit, kind: milly_api::ViewEventKind::Click });
            return Outcome::default();
        }
        if let Some((_, command)) = self.ribbon_buttons.iter().find(|(button, _)| *button == id).cloned() {
            return self.run_plugin_command_id(&mut *root, &command);
        }
        if self.on_suggest_pick(root, id, &action) || self.on_editor_menu(root, id, &action) || self.on_find_action(root, id, &action) || self.on_sash(root, id, &action) {
            return Outcome::default();
        }
        if self.owns_reader_widget(id) {
            return self.on_reader_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::Settings { .. })) {
            return self.on_settings_action(root, id, &action);
        }
        if self.lookup_layer() == Some(id) && action.downcast_ref::<DialogAnswer>() == Some(&DialogAnswer::Cancel) {
            self.close_lookup(root);
            return Outcome::default();
        }
        if self.lookup_close() == Some(id) && action.downcast_ref::<Pressed>().is_some() {
            self.close_lookup(root);
            return Outcome::default();
        }
        if matches!(self.popup, Some(Popup::Search(_))) {
            return self.on_search_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::Files(_))) {
            return self.on_files_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::Palette(_))) {
            return self.on_palette_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::Replace(_))) {
            return self.on_replace_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::Templates(_))) {
            return self.on_templates_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::OpenVault(_))) {
            return self.on_open_vault_action(root, id, &action);
        }
        if matches!(self.popup, Some(Popup::Workspaces(_))) {
            return self.on_workspaces_action(root, id, &action);
        }
        if self.popup.is_some() {
            return self.on_popup_action(root, id, &action);
        }
        if let Some(plugin_action) = action.downcast_ref::<crate::ui::plugin_view::PluginViewAction>()
            && self.active_preview_scene().is_some()
        {
            return self.on_preview_plugin_action(root, plugin_action);
        }
        if let Some(expanded) = action.downcast_ref::<crate::ui::viewer::ViewerExpanded>()
            && self.tabs.active().is_preview()
        {
            if let Some(owner) = self.chrome.as_ref().map(|chrome| chrome.pages.id()) {
                self.open_viewer(root, crate::ui::viewer::Viewer::video(expanded.0.clone(), owner));
            }
            return Outcome::default();
        }
        if action.downcast_ref::<crate::ui::viewer::ViewerClosed>().is_some()
            && self.tabs.active().is_preview()
        {
            return self.close_preview_tab(root);
        }
        if let Some(outcome) = self.on_plugin_tab_action(root, id, &action) {
            return outcome;
        }
        if let Some(outcome) = self.on_notice_action(root, id, &action) {
            return outcome;
        }
        if self.on_dictation_button(root, id, &action) {
            return Outcome::default();
        }
        if self.is_graph_widget(id) {
            let title = self.on_graph_action(root, id, &action);
            return Outcome { title, ..Outcome::default() };
        }
        if let Some(outcome) = self.on_feed_action(root, id, &action) {
            return outcome;
        }
        if let Some(outcome) = self.on_panel_action(root, id, &action) {
            return outcome;
        }
        if let Some(outcome) = self.on_history_action(root, id, &action) {
            return outcome;
        }
        if let Some(outcome) = self.on_book_action(root, id, &action) {
            return outcome;
        }
        if let Some(outcome) = self.on_note_action(root, id, &action) {
            return outcome;
        }
        if let Some(titlebar) = action.downcast_ref::<TitlebarAction>() {
            return self.on_titlebar(root, titlebar);
        }
        if self.is_tab_rename_field(id) {
            match action.downcast_ref::<TextAction>() {
                Some(TextAction::Entered(text)) => self.finish_tab_rename(root, Some(text)),
                Some(TextAction::Cancelled) => self.cancel_tab_rename(root),
                _ => {}
            }
            return Outcome::default();
        }
        if self.renaming_tab.is_some() && action.downcast_ref::<TextAction>().is_none() {
            self.finish_tab_rename(root, None);
        }
        if let Some(chrome) = &self.chrome
            && action.downcast_ref::<Pressed>().is_some()
        {
            if id == chrome.new_tab {
                return self.new_tab(root);
            }
            if id == chrome.create_note {
                let title = self.create_note_titled(root, None, "");
                return Outcome { title, ..Outcome::default() };
            }
            if id == chrome.open_file {
                self.open_file_dialog();
                return Outcome::default();
            }
            if id == chrome.workspaces {
                self.open_workspaces(root);
                return Outcome::default();
            }
            if id == chrome.vault_buttons.create {
                self.create_vault();
                return Outcome::default();
            }
            if id == chrome.vault_buttons.open {
                self.pick_workspace();
                return Outcome::default();
            }
        }
        let title = self.on_main_action(root, id, &action);
        Outcome { title, ..Outcome::default() }
    }

    pub fn new_note(&mut self, root: &mut RenderRoot) -> bool {
        self.create_note_titled(root, None, "")
    }

    pub(in crate::app) fn made(&mut self, root: &mut RenderRoot, path: &Path) {
        self.files_undo.record(vec![file_ops::Step::Made(path.to_path_buf())]);
        self.tree.paths_changed(root, &[path.to_path_buf()]);
    }

    pub(super) fn create_note_titled(&mut self, root: &mut RenderRoot, title: Option<&str>, content: &str) -> bool {
        let Some(workspace) = self.tree.root() else { return false };
        let folder = crate::vault_files::notes_dir(&self.workspace.core, workspace);
        match file_ops::create_note(&self.workspace.core, &folder, title, content) {
            Ok(path) => {
                self.made(root, &path);
                self.open(root, path)
            }
            Err(error) => {
                report!("заметка не создана: {error}");
                self.fail(root, file_ops::error_text(&error));
                false
            }
        }
    }

    pub(super) fn create_note_in(&mut self, root: &mut RenderRoot, folder: &Path) -> bool {
        let folder = match self.tree.root() {
            Some(vault) if vault == folder => crate::vault_files::notes_dir(&self.workspace.core, vault),
            _ => folder.to_path_buf(),
        };
        match file_ops::create_note(&self.workspace.core, &folder, None, "") {
            Ok(path) => {
                self.made(root, &path);
                self.tree.reveal(root, &path);
                let opened = self.open(root, path.clone());
                self.tree.start_rename(root, path);
                opened
            }
            Err(error) => {
                report!("заметка не создана: {error}");
                self.fail(root, file_ops::error_text(&error));
                false
            }
        }
    }

    pub fn pointer_event(&mut self, root: &mut RenderRoot, event: masonry::core::PointerEvent) {
        let mut menu = None;
        if let masonry::core::PointerEvent::Down(press) = &event {
            let at = press.state.position.to_logical::<f64>(press.state.scale_factor);
            let at = masonry::kurbo::Point::new(at.x, at.y);
            self.tree.press_outside(root, at);
            menu = self.tree.empty_menu(root, at).filter(|_| crate::ui::keymap::pointer::context(press.button));
        }
        root.handle_pointer_event(event);
        if let Some(TreeAction::ContextMenu { targets, clicked, folder, at }) = menu {
            self.open_file_menu(root, targets, clicked, folder, at, None);
        }
    }

    pub(super) fn new_folder(&mut self, root: &mut RenderRoot, folder: &Path, inside: Vec<PathBuf>) {
        let untitled = file_ops::untitled_note();
        match file_ops::create_folder(folder, &untitled, 0) {
            Ok(path) if inside.is_empty() => {
                self.files_undo.record(vec![file_ops::Step::Made(path.clone())]);
                self.show_new_folder(root, path);
            }
            Ok(path) => {
                self.commit_note();
                let text = super::notice::moved_text(&inside);
                let after = self.files_undo.version();
                file_ops::move_all(&self.workspace.core, &self.files_undo, inside, path.clone(), Some(path.clone()));
                self.notify_undo(root, text, after);
                self.show_new_folder(root, path);
            }
            Err(error) => {
                report!("папка не создана: {error}");
                self.fail(root, file_ops::error_text(&error));
            }
        }
    }

    fn show_new_folder(&mut self, root: &mut RenderRoot, path: PathBuf) {
        self.tree.paths_changed(root, std::slice::from_ref(&path));
        self.tree.reveal(root, &path);
        self.tree.start_rename(root, path);
    }

    pub(super) fn undo_files(&mut self, root: &mut RenderRoot) -> bool {
        self.undo_files_inner(root, None)
    }

    pub(super) fn undo_files_after(&mut self, root: &mut RenderRoot, after: u64) -> bool {
        self.undo_files_inner(root, Some(after))
    }

    fn undo_files_inner(&mut self, root: &mut RenderRoot, after: Option<u64>) -> bool {
        let workspace = self.tree.root().map(Path::to_path_buf);
        if workspace.is_none() {
            return false;
        }
        crate::disk::wait();
        if let Some(after) = after
            && self.files_undo.version() <= after
        {
            return false;
        }
        let Some(workspace) = workspace.filter(|_| self.files_undo.any()) else { return false };
        self.commit_note();
        self.files_undo.undo(&self.workspace.core, workspace);
        if self.notices.dismiss_undo() {
            self.sync_notices(root);
        }
        true
    }

    /// Действие в основном окне; `true` — сменилась открытая заметка (и заголовок окна).
    pub(super) fn on_main_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> bool {
        match self.tree.on_action(root, id, action) {
            Some(TreeAction::Open { path, new_tab }) => return self.open_in(root, path, new_tab),
            Some(TreeAction::Rename { from, to }) => {
                self.rename_file(root, from, to);
                return false;
            }
            Some(TreeAction::CreateNote) => return self.create_note_titled(root, None, ""),
            Some(TreeAction::NewNote { folder }) => return self.create_note_in(root, &folder),
            Some(TreeAction::NewFolder { folder }) => {
                self.new_folder(root, &folder, Vec::new());
                return false;
            }
            Some(TreeAction::SortMenu { button }) => {
                self.open_sort_menu(root, button);
                return false;
            }
            Some(TreeAction::Move { sources, target }) => {
                self.commit_note();
                let text = super::notice::moved_text(&sources);
                let after = self.files_undo.version();
                file_ops::move_all(&self.workspace.core, &self.files_undo, sources, target, None);
                self.notify_undo(root, text, after);
                return false;
            }
            Some(TreeAction::ContextMenu { targets, clicked, folder, at }) => {
                self.open_file_menu(root, targets, clicked, folder, at, None);
                return false;
            }
            None => {}
        }
        let Some(chrome) = &self.chrome else { return false };
        if id == chrome.toggle_sidebar {
            self.interface.set_sidebar_open(!self.visible_panels().0);
            self.apply_panels(root, true);
        } else if (id == chrome.settings || id == chrome.rail_settings) && action.downcast_ref::<Pressed>().is_some() {
            self.open_settings(root);
        } else if id == chrome.search_button && action.downcast_ref::<Pressed>().is_some() {
            self.open_search(root);
        } else if (id == chrome.tab_list && action.downcast_ref::<Pressed>().is_some()) || (id == chrome.tab_select.id() && action.downcast_ref::<crate::ui::settings::controls::Changed>().is_some()) {
            self.open_tabs_menu(root, id);
        } else if id == chrome.windows && action.downcast_ref::<Pressed>().is_some() {
            self.open_windows_menu(root, id);
        } else if Some(id) == chrome.graph_button && action.downcast_ref::<Pressed>().is_some() {
            self.open_graph(root);
            return true;
        } else if Some(id) == chrome.feed_button && action.downcast_ref::<Pressed>().is_some() {
            self.toggle_feed(root);
            return true;
        } else if Some(id) == chrome.home_button
            && action.downcast_ref::<Pressed>().is_some()
            && let Some(home) = self.home.clone()
        {
            return self.open_in(root, home, true);
        }
        false
    }
}
