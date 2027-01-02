mod drawer;
mod open;
mod outline;
mod path;
mod properties;
mod screen;

pub(super) use properties::PropertyPanel;

use std::sync::Arc;

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};

use aquilum_core::files::document::head;

use super::{App, Outcome, jobs};
use crate::links::{self, Listing, Method, Mode, Request, Target};
use crate::ui::backlinks;
use crate::ui::widgets::{IconButton, ItemAction, Pressed, Slot};

impl App {
    pub(crate) fn bind_sync(&self) {
        let core = &self.workspace.core;
        let Some(root) = self.workspace.root.folder().map(aquilum_core::search::paths::canonical_path) else { return };
        match core.ui_state.workspace(&root) {
            Some(known) => core.sync.register_vault(root, known.sync, crate::dates::offset_seconds()),
            None => core.sync.unregister_vault(&root),
        }
    }

    pub(super) fn start_index(&mut self) {
        self.bind_sync();
        self.sync_note_watch();
        let Some(root) = self.workspace.root.folder().map(std::path::Path::to_path_buf) else { return };
        let core = Arc::clone(&self.workspace.core);
        self.own(jobs::detach("индекс базы", move || {
            let canonical = aquilum_core::search::paths::canonical_path(&root);
            if let Err(error) = core.watcher.watch(&canonical) {
                report!("наблюдение за базой не запущено: {error}");
            }
            if let Err(error) = core.search.prepare(&root.to_string_lossy()) {
                report!("индекс базы не подготовлен: {error:?}");
            }
        }));
    }

    /// Stop watching this window's vault and loose folder (window closing or switching vault).
    pub fn release_index(&mut self) {
        if self.settings_only {
            return;
        }
        if let Some(root) = self.workspace.root.folder() {
            let canonical = aquilum_core::search::paths::canonical_path(root);
            self.workspace.core.watcher.unwatch(&canonical);
            self.workspace.core.sync.unregister_vault(&canonical);
        }
        if let Some(guest) = self.guest_watch.take() {
            self.workspace.core.watcher.unwatch(&guest);
        }
    }

    pub(super) fn panel_visible(&self) -> bool {
        self.visible_panels().1
    }

    pub(super) fn panel_methods(&self) -> Vec<Method> {
        Method::enabled(&self.workspace.core.settings.get_config())
    }

    pub(super) fn panel_modes(&self) -> Vec<Mode> {
        let mut modes = Mode::visible(&self.workspace.core.settings.get_config());
        if !self.plugin_enabled("milly.git") {
            modes.retain(|mode| *mode != Mode::Git);
        } else if !modes.contains(&Mode::Git) {
            modes.push(Mode::Git);
            modes.sort_by_key(|mode| Mode::ALL.iter().position(|item| item == mode).unwrap_or(usize::MAX));
        }
        if self.panel_methods().is_empty() {
            modes.retain(|mode| *mode != Mode::Analysis);
        }
        if modes.is_empty() {
            modes.push(Mode::Properties);
        }
        modes
    }

    pub(super) fn panel_mode(&self) -> Mode {
        let visible = self.panel_modes();
        match self.interface.panel_mode().and_then(Mode::from_key) {
            Some(mode) if visible.contains(&mode) => mode,
            Some(_) => visible[0],
            None if visible.contains(&Mode::Backlinks) => Mode::Backlinks,
            None => visible[0],
        }
    }

    fn panel_method(&self) -> Method {
        let methods = self.panel_methods();
        let stored = self.interface.analysis_method().and_then(Method::from_key).unwrap_or(Method::Bm25f);
        if methods.contains(&stored) { stored } else { methods.first().copied().unwrap_or(stored) }
    }

    pub(super) fn request_panel(&mut self, root: &mut RenderRoot) {
        self.panel_generation += 1;
        let key = self.tabs.active().path().map(ToOwned::to_owned).map(|path| (path, self.panel_mode(), self.panel_method()));
        let refresh = self.listing.is_some() && key.is_some() && key == self.panel_key && self.panel_visible();
        self.panel_key = key;
        if !refresh {
            self.listing = None;
        }
        self.panel_loading = false;
        if self.panel_mode() == Mode::Properties {
            self.listing = None;
            self.update_mode_buttons(root);
            self.render_panel(root);
            return;
        }
        if self.panel_mode() == Mode::History {
            self.update_mode_buttons(root);
            if self.panel_visible() {
                self.load_history(root);
            }
            return;
        }
        if self.panel_mode() == Mode::Path {
            self.listing = Some(self.path_listing());
            self.panel_loading = false;
            self.render_panel(root);
            return;
        }
        if self.panel_mode() == Mode::Git {
            if self.panel_visible() {
                self.load_git_panel();
            }
            self.render_panel(root);
            return;
        }
        if matches!(self.panel_mode(), Mode::Bookmarks | Mode::Tags) {
            if self.panel_visible() {
                let workspace = self
                    .note_scope()
                    .or_else(|| self.tree.root().map(std::path::Path::to_path_buf))
                    .unwrap_or_else(|| self.workspace.data_dir.clone());
                let request = Request {
                    generation: self.panel_generation,
                    workspace,
                    document: std::path::PathBuf::new(),
                    mode: self.panel_mode(),
                    method: self.panel_method(),
                    text: String::new(),
                    bookmarks: self.interface.bookmarks().to_vec(),
                };
                let core = Arc::clone(&self.workspace.core);
                self.panel_loading = jobs::deliver("фон: панель", self.panel_tx.clone(), &self.workspace.wake, move || {
                    Some(links::run(&core, &request))
                })
                .is_some();
            }
            if !refresh {
                self.render_panel(root);
            }
            return;
        }
        let document = self.tabs.active().path().map(ToOwned::to_owned);
        let mut requested = false;
        if self.panel_mode() == Mode::Outline {
            requested = self.request_outline();
        } else if let (true, Some(workspace), Some(document)) = (self.panel_visible(), self.note_scope(), document) {
            let (mode, method) = (self.panel_mode(), self.panel_method());
            let text = match (mode, method) {
                (Mode::Analysis, Method::Wikixiv) => head(&crate::rope::Text(&self.text)).unwrap_or_default(),
                (Mode::Figures | Mode::Footnotes, _) => self.text.to_string(),
                _ => String::new(),
            };
            let request = Request { generation: self.panel_generation, workspace: workspace.to_path_buf(), document, mode, method, text, bookmarks: Vec::new() };
            let core = Arc::clone(&self.workspace.core);
            requested = jobs::deliver("фон: панель ссылок", self.panel_tx.clone(), &self.workspace.wake, move || Some(links::run(&core, &request))).is_some();
        }
        self.panel_loading = requested;
        if !refresh {
            self.render_panel(root);
        }
    }

    fn update_mode_buttons(&self, root: &mut RenderRoot) {
        let Some(chrome) = &self.chrome else { return };
        let mode = self.panel_mode();
        for (button, item) in &chrome.panel_parts.modes {
            button.edit(root, |mut b| IconButton::set_pressed(&mut b, *item == mode));
        }
    }

    pub(super) fn render_panel(&mut self, root: &mut RenderRoot) {
        self.update_mode_buttons(root);
        let mode = self.panel_mode();
        if mode == Mode::History {
            self.render_history(root);
            return;
        }
        if mode == Mode::Properties {
            self.render_properties(root);
            return;
        }
        if mode == Mode::Git {
            self.render_git_panel(root);
            return;
        }
        let Some(chrome) = &self.chrome else { return };
        let (body, bindings) = backlinks::body(mode, &self.panel_methods(), self.panel_method(), self.listing.as_ref(), self.panel_loading);
        chrome.panel_parts.body.edit(root, |mut slot| Slot::set_child(&mut slot, body));
        self.panel_body = Some(bindings);
    }

    pub(super) fn on_panel_results(&mut self, root: &mut RenderRoot) {
        let latest: Option<Listing> = self.panel_rx.try_iter().filter(|l| l.generation == self.panel_generation).last();
        if let Some(listing) = latest {
            let kept = self.keep_rows(root, &listing);
            self.listing = Some(listing);
            self.panel_loading = false;
            if !kept {
                self.render_panel(root);
            }
        }
    }

    fn toggle_panel(&mut self, root: &mut RenderRoot) {
        if self.compact() {
            self.toggle_drawer(root, crate::interface::Side::Panel);
        } else {
            let open = !self.panel_visible();
            self.interface.set_right_open(open);
            if open && !self.panel_visible() {
                self.interface.set_sidebar_open(false);
            }
            self.apply_panels(root, true);
        }
        self.request_panel(root);
    }

    pub(super) fn on_panel_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Option<Outcome> {
        if self.on_drawer_action(root, id, action) {
            return Some(Outcome::default());
        }
        if self.on_properties_action(root, id, action) {
            return Some(Outcome::default());
        }
        let chrome = self.chrome.as_ref()?;
        if action.downcast_ref::<Pressed>().is_some() {
            if id == chrome.panel_toggle {
                self.toggle_panel(root);
                return Some(Outcome::default());
            }
            let clicked_mode = chrome.panel_parts.modes.iter().find(|(b, _)| b.id() == id).map(|&(_, mode)| mode);
            if let Some(mode) = clicked_mode {
                self.interface.set_panel_mode(mode.key());
                self.request_panel(root);
                return Some(Outcome::default());
            }
            if let Some((_, method)) = self
                .panel_body
                .as_ref()
                .and_then(|body| body.chips.iter().find(|(chip, _)| *chip == id).copied())
            {
                self.interface.set_analysis_method(method.key());
                self.request_panel(root);
                return Some(Outcome::default());
            }
            let edit = self
                .panel_body
                .as_ref()
                .and_then(|body| body.converts.iter().find(|(widget, _)| *widget == id).map(|(_, edit)| edit.clone()));
            if let Some(edit) = edit {
                self.convert_mention(root, edit);
                return Some(Outcome::default());
            }
            if self.panel_mode() == Mode::Git
                && let Some(git_action) = self
                    .git_body
                    .as_ref()
                    .and_then(|body| body.actions.iter().find(|(widget, _)| *widget == id).map(|(_, action)| *action))
            {
                self.on_git_action(root, git_action);
                return Some(Outcome::default());
            }
        }
        if let Some(ItemAction::Open { new_tab }) = action.downcast_ref::<ItemAction>()
            && self.panel_mode() == Mode::Git
        {
            let path = self
                .git_body
                .as_ref()
                .and_then(|body| body.rows.iter().find(|(widget, _)| *widget == id).map(|(_, path)| path.clone()));
            if let Some(path) = path {
                return Some(self.open_git_row(root, path, *new_tab));
            }
            return Some(Outcome::default());
        }
        if let Some(ItemAction::Open { new_tab }) = action.downcast_ref::<ItemAction>()
            && let Some((_, target, _)) = self.panel_body.as_ref()?.items.iter().find(|(item, _, _)| *item == id)
        {
            let target = target.clone();
            if let Target::Tag(tag) = target {
                let trigger = root
                    .get_widget(id)
                    .map(|widget| widget.ctx().bounding_box())
                    .unwrap_or(masonry::kurbo::Rect::ZERO);
                self.open_tag_notes(root, &tag, trigger);
                return Some(Outcome::default());
            }
            let title = self.open_target(root, target, *new_tab);
            return Some(Outcome { title, ..Outcome::default() });
        }
        if let Some(ItemAction::Hover(hovered)) = action.downcast_ref::<ItemAction>()
            && let Some((_, _, reasons)) = self.panel_body.as_ref()?.items.iter().find(|(item, _, _)| *item == id)
        {
            let terms = if *hovered { reasons.clone() } else { Vec::new() };
            if let Some(ids) = &self.note_ids {
                ids.body.edit(root, |mut ed| crate::ui::editor::TextEditor::set_hover_terms(&mut ed, terms));
            }
            return Some(Outcome::default());
        }
        None
    }

}
