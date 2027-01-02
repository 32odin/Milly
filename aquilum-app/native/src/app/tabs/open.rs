use std::path::{Path, PathBuf};

use aquilum_core::search::paths::{is_markdown, is_plain_text, same_path, strip_root};
use masonry::app::RenderRoot;
use masonry::widgets::IndexedStack;

use super::super::{App, Outcome};
use crate::reader::quotes;
use crate::tabs::Content;
use crate::ui::Page;
use crate::ui::widgets::Slot;

pub(in crate::app) enum Reveal {
    At(usize),
    Quote(String),
}

impl App {
    pub(in crate::app) fn show_active(&mut self, root: &mut RenderRoot) {
        if !self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) && self.tabs.has_feed() {
            self.tabs.close_feed();
            self.feed_back = None;
        }
        self.close_disabled_plugin_tabs();
        self.set_drawer(root, None);
        self.show_suggest(root, None);
        self.close_editor_menu(root);
        let tab = self.tabs.active();
        let stays = match &tab.content {
            Content::Empty => false,
            Content::Note(path) => self.shows(path),
            Content::Graph => self.graph_shown(),
            Content::Book(_) => self.reads(tab),
            Content::Feed => self.feed_active(),
            Content::PluginTab(_) => true,
            Content::Preview(path) => path.is_file(),
        };
        if !self.show_tab(root) {
            self.refresh_tabs(root);
            self.sync_tree_open(root);
            return;
        }
        if !stays {
            self.forget(super::super::Moment::Tab, root);
        }
        self.show_version(root);
        self.refresh_tabs(root);
        self.sync_tree_open(root);
        self.sync_feed_button(root);
        self.sync_note_watch();
        self.request_panel(root);
        self.workspace.core.active_note.set(self.note.as_ref().map(|n| n.path.clone()));
        if let Some(scope) = self.note_scope() {
            self.plugin_host.set_vault_root(scope);
        }
        self.start_quick(root);
    }

    pub(in crate::app) fn page(&self) -> Page {
        match self.tabs.active().content {
            Content::Note(_) => Page::Note,
            _ if self.tree.root().is_none() => Page::NoVault,
            Content::Empty => Page::Empty,
            Content::Graph => Page::Graph,
            Content::Book(_) => Page::Reader,
            Content::Feed => Page::Feed,
            Content::PluginTab(_) => Page::PluginTab,
            Content::Preview(_) => Page::Preview,
        }
    }

    fn show_tab(&mut self, root: &mut RenderRoot) -> bool {
        let tab = self.tabs.active().clone();
        if self.pending_mention.as_ref().is_some_and(|edit| tab.path().is_none_or(|path| !same_path(path, &edit.path))) {
            self.pending_mention = None;
        }
        let opened = self.opened(tab.path().filter(|path| !self.shows(path)));
        let page = self.page();
        match tab.content {
            Content::Note(path) if self.shows(&path) => self.reveal_pending(root, &path, true),
            Content::Note(path) => {
                let Some(opened) = opened else { return false };
                self.leave_note(root);
                match opened {
                    Ok((note, text)) => {
                        self.open_error = None;
                        self.open_error_ids = None;
                        self.text = text;
                        self.note = Some(note);
                        let _zone = aq_trace::zone("открытие: страница заметки");
                        self.render_note(root);
                        self.reveal_pending(root, &path, false);
                    }
                    Err(error) => {
                        let err_str = format!("{error}");
                        report!("заметка {} не прочитана: {err_str}", path.display());
                        self.open_error = Some((path.clone(), err_str.clone()));
                        self.show_open_error(root, &path, &err_str);
                    }
                }
                self.tree.set_active(root, Some(path));
            }
            Content::Book(_) if self.reads(&tab) => {}
            Content::Book(book) if page == Page::Reader => {
                self.leave_page(root);
                if !self.show_reader(root, tab.id, *book) {
                    self.tabs.close(tab.id);
                    return self.show_tab(root);
                }
            }
            Content::Preview(path) => {
                let already = self.preview_shown.as_ref().is_some_and(|(id, shown)| {
                    *id == tab.id && same_path(shown, &path)
                });
                if !already {
                    self.leave_page(root);
                    if !self.show_preview(root, tab.id, &path) {
                        self.tabs.close(tab.id);
                        return self.show_tab(root);
                    }
                }
                self.tree.set_active(root, Some(path));
            }
            _ => self.leave_page(root),
        }
        self.finish_pending_mention(root);
        if page == Page::Graph {
            self.show_graph(root);
        }
        if page == Page::Feed {
            self.show_feed(root);
        }
        if page == Page::PluginTab {
            self.show_plugin_tab(root);
        } else {
            self.clear_plugin_tab_page(root);
        }
        if page != Page::Preview {
            self.drop_preview_page(root);
        }
        self.show_page(root, page);
        true
    }

    fn leave_page(&mut self, root: &mut RenderRoot) {
        self.leave_note(root);
        self.drop_note_page(root);
        self.drop_preview_page(root);
        self.tree.set_active(root, None);
    }

    pub(in crate::app) fn show_open_error(&mut self, root: &mut RenderRoot, path: &Path, error: &str) {
        self.text = crop::Rope::new();
        self.note = None;
        self.note_ids = None;
        self.embeds = None;
        let (page, ids) = crate::ui::note::open_error_page(path, error);
        self.open_error_ids = Some(ids);
        if let Some(chrome) = &self.chrome {
            chrome.note_page.edit(root, |mut slot| Slot::set_child(&mut slot, page.erased()));
        }
    }

    fn drop_note_page(&mut self, root: &mut RenderRoot) {
        self.embeds = None;
        if self.note_ids.take().is_none() {
            return;
        }
        self.text = crop::Rope::new();
        if let Some(chrome) = &self.chrome {
            chrome.note_page.edit(root, |mut slot| Slot::clear(&mut slot));
        }
    }

    pub(in crate::app) fn leave_note(&mut self, root: &RenderRoot) {
        self.flush_view();
        self.view = None;
        self.restore = None;
        let note = self.note.take();
        self.keep_dictating(root, note);
    }

    pub(in crate::app) fn show_page(&mut self, root: &mut RenderRoot, page: Page) {
        if let Some(chrome) = &self.chrome {
            chrome.pages.edit(root, |mut pages| {
                if pages.widget.active_child() != page as usize {
                    IndexedStack::set_active_child(&mut pages, page as usize);
                }
            });
        }
        self.refresh_dictation_controls(root);
    }

    pub(crate) fn open(&mut self, root: &mut RenderRoot, path: PathBuf) -> bool {
        self.open_in(root, path, false)
    }

    fn reveal_pending(&mut self, root: &mut RenderRoot, path: &Path, glide: bool) {
        let Some((_, reveal)) = self.pending_reveal.take().filter(|(target, _)| same_path(target, path)) else { return };
        let spot = match reveal {
            Reveal::At(units) => self.byte_of(units)..self.byte_of(units),
            Reveal::Quote(cfi) => {
                let Some(quote) = quotes::find(&crate::rope::Text(&self.text)).into_iter().find(|q| q.cfi == cfi) else { return };
                quote.text
            }
        };
        let hidden = self.hidden;
        self.jump_to(root, spot.start.saturating_sub(hidden)..spot.end.saturating_sub(hidden), glide);
    }

    pub(in crate::app) fn open_in(&mut self, root: &mut RenderRoot, path: PathBuf, new_tab: bool) -> bool {
        self.open_at(root, path, new_tab, None)
    }

    pub(in crate::app) fn open_at(&mut self, root: &mut RenderRoot, path: PathBuf, new_tab: bool, reveal: Option<Reveal>) -> bool {
        self.plugin_events.pending_open_parent = self.plugin_events.active_parent.clone();
        let book = super::super::book::is_book(&path);
        if book && !self.plugin_enabled("milly.books") {
            return false;
        }
        let preview = !book
            && !is_markdown(&path)
            && !is_plain_text(&path)
            && super::super::preview::preview_kind(&path).is_some();
        if !book && !preview && !is_markdown(&path) && !is_plain_text(&path) {
            return self.open_attachment_preview(root, &path);
        }
        if !self.holds(&path)
            && let Some(base) = self.workspace.core.root_of(&path)
        {
            self.switch_workspace(root, base);
            if !self.holds(&path) {
                return false;
            }
        }
        if preview && !self.preview_supported(&path) {
            return false;
        }
        let current = self.note.as_ref().map(|n| n.path.clone());
        self.pending_reveal = reveal.map(|reveal| (path.clone(), reveal));
        if book {
            self.read_file(path.clone(), new_tab);
        } else if preview {
            self.tabs.open_preview(path.clone(), new_tab);
        } else if new_tab {
            self.tabs.open_new(path.clone());
        } else {
            self.tabs.open(path.clone());
        }
        self.show_active(root);
        if self.workspace.core.root_of(&path).is_none() {
            self.prepare_note_scope(&path);
            self.interface.remember_loose(&path);
        }
        for visited in current.iter().chain([&path]) {
            self.navigation.push(visited);
        }
        if self.panel_mode() == crate::links::Mode::Path && self.panel_visible() {
            self.request_panel(root);
        }
        true
    }

    fn holds(&self, path: &Path) -> bool {
        self.tree.root().is_some_and(|home| strip_root(home, path).is_some())
    }

    /// `.base` files are read-only queries: render them through the Bases
    /// plugin in a modal view instead of opening a text tab.
    pub(in crate::app) fn open_base(&mut self, root: &mut RenderRoot, path: &Path) -> bool {
        let Ok(body) = std::fs::read_to_string(path) else {
            report!("файл {} не прочитан", path.display());
            return false;
        };
        if self.render_file_scene("base", &body).is_none() {
            report!("файл {} не отрисован плагином Bases", path.display());
            return false;
        }
        self.open_preview_from_plugin(root, path)
    }

    fn open_preview_from_plugin(&mut self, root: &mut RenderRoot, path: &Path) -> bool {
        if self
            .preview_shown
            .as_ref()
            .is_some_and(|(_, shown)| same_path(shown, path))
        {
            return self.refresh_preview(root);
        }
        self.tabs.open_preview(path.to_path_buf(), false);
        self.show_active(root);
        self.tabs.active().preview_path().is_some_and(|open| same_path(open, path))
    }

    /// `.canvas` files are JSON Canvas boards rendered and edited through the
    /// built-in Canvas plugin in the plugin view.
    pub(in crate::app) fn open_canvas(&mut self, root: &mut RenderRoot, path: &Path) -> bool {
        if !self.plugin_enabled("milly.canvas") {
            report!("файл {} не открыт: плагин Canvas выключен", path.display());
            return false;
        }
        let Ok(body) = std::fs::read_to_string(path) else {
            report!("файл {} не прочитан", path.display());
            self.notify_error(
                root,
                crate::i18n::t_with(
                    "canvas.readFailed",
                    &[("path", &path.display().to_string())],
                ),
            );
            return false;
        };
        if self.render_file_scene("canvas", &body).is_none() {
            report!("файл {} не отрисован плагином Canvas", path.display());
            return false;
        }
        self.open_preview_from_plugin(root, path)
    }

    pub(in crate::app) fn highlight_canvas_selection(
        &self,
        scene: &mut milly_api::Scene,
        body: &str,
        selected: &str,
    ) {
        let node = milly_plugin_canvas::parse(body)
            .ok()
            .and_then(|canvas| canvas.nodes.into_iter().find(|node| node.id == selected));
        let (rect, radius) = match node {
            Some(node) => (
                milly_api::Rect::new(node.x, node.y, node.width, node.height),
                10.0,
            ),
            None => {
                let hit_id = format!("canvas:{selected}|select");
                let Some(hit) = scene.hits.iter().find(|hit| hit.id == hit_id) else {
                    return;
                };
                let pad = 6.0;
                (
                    milly_api::Rect::new(
                        hit.rect.x - pad,
                        hit.rect.y - pad,
                        hit.rect.width + pad * 2.0,
                        hit.rect.height + pad * 2.0,
                    ),
                    8.0,
                )
            }
        };
        scene.items.push(milly_api::SceneItem::Rect {
            rect,
            radius,
            fill: None,
            stroke: Some(milly_api::Stroke::new(
                2.0,
                milly_api::Brush::Token("accent".into()),
            )),
        });
    }

    pub(in crate::app) fn render_file_scene(&self, language: &str, body: &str) -> Option<milly_api::Scene> {
        let notes = self.tree.root().map(milly_kernel::scan_notes).unwrap_or_default();
        let width = (self.room().width() - 64.0).max(240.0);
        let size = crate::ui::theme::editor_font_settings().size;
        self.plugin_host
            .block_renderers()
            .render(language, body, width, size, &notes, None)
    }

    pub(in crate::app) fn new_tab(&mut self, root: &mut RenderRoot) -> Outcome {
        self.tabs.new_tab();
        self.show_active(root);
        Outcome { title: true, ..Outcome::default() }
    }

    pub(in crate::app) fn close_active_tab(&mut self, root: &mut RenderRoot) -> Outcome {
        self.tabs.close(self.tabs.active_id());
        self.show_active(root);
        Outcome { title: true, ..Outcome::default() }
    }

    fn tab_reopenable(&self, tab: &crate::tabs::Tab) -> bool {
        match &tab.content {
            Content::Empty => false,
            Content::Note(path) => path.is_file(),
            Content::Graph => true,
            Content::Book(book) => book.file.is_file() && self.plugin_enabled("milly.books"),
            Content::Feed => self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID),
            Content::PluginTab(open) => self.plugin_host.tab_renderers().tab(open.id.as_str()).is_some(),
            Content::Preview(path) => {
                path.is_file()
                    && match super::super::preview::preview_kind(path) {
                        Some(super::super::preview::PreviewKind::Base) => self.plugin_enabled("milly.bases"),
                        Some(super::super::preview::PreviewKind::Canvas) => self.plugin_enabled("milly.canvas"),
                        Some(_) => true,
                        None => false,
                    }
            }
        }
    }

    /// Whether a reopen command has at least one closed tab that would actually
    /// come back (its file and plugin are still available).
    pub(in crate::app) fn can_reopen_last_closed_tab(&self) -> bool {
        self.tabs.has_reopenable(|tab| self.tab_reopenable(tab))
    }

    /// Reopen the most recently closed tab, skipping entries whose file or
    /// plugin disappeared while closed.
    pub(in crate::app) fn reopen_last_closed_tab(&mut self, root: &mut RenderRoot) -> Outcome {
        loop {
            let Some(tab) = self.tabs.pop_closed() else {
                return Outcome::default();
            };
            if !self.tab_reopenable(&tab) {
                continue;
            }
            if self.tabs.reopen(tab) {
                self.show_active(root);
                return Outcome { title: true, ..Outcome::default() };
            }
        }
    }
}
