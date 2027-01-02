#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use uuid::Uuid;

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Empty,
    Note(PathBuf),
    Graph,
    Book(Box<Book>),
    Feed,
    PluginTab(PluginTab),
    /// Non-markdown viewable file (image, video, base, canvas) shown inside
    /// the editor area as a regular tab.
    Preview(PathBuf),
}

/// A main-area tab rendered by a plugin tab renderer (ADR-0067). The host owns
/// the tab chrome and omnibox; the tab id selects the registered renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginTab {
    pub id: String,
    pub title: String,
    pub query: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub file: PathBuf,
    pub page: Option<PathBuf>,
    pub target: Option<PathBuf>,
    pub quote: Option<String>,
}

impl Book {
    pub fn label(&self) -> String {
        crate::reader::title(&self.file).or_else(|| self.file.file_stem().map(|stem| stem.to_string_lossy().into_owned())).unwrap_or_else(|| crate::i18n::t("reader.book"))
    }

    pub fn rename(&mut self, from: &Path, to: &Path) -> bool {
        [Some(&mut self.file), self.page.as_mut(), self.target.as_mut()].into_iter().flatten().fold(false, |changed, path| follow(path, from, to) | changed)
    }
}

fn follow(path: &mut PathBuf, from: &Path, to: &Path) -> bool {
    let Some(moved) = aquilum_core::files::rebase(path, from, to).filter(|moved| moved != path) else { return false };
    *path = moved;
    true
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: Uuid,
    pub content: Content,
    pub document_id: Option<Uuid>,
}

impl Tab {
    pub fn empty() -> Self {
        Tab::new(Content::Empty)
    }

    fn new(content: Content) -> Self {
        Tab { id: Uuid::new_v4(), content, document_id: None }
    }

    pub fn path(&self) -> Option<&Path> {
        match &self.content {
            Content::Note(path) => Some(path),
            _ => None,
        }
    }

    pub fn book(&self) -> Option<&Book> {
        match &self.content {
            Content::Book(book) => Some(book),
            _ => None,
        }
    }

    pub fn preview_path(&self) -> Option<&Path> {
        match &self.content {
            Content::Preview(path) => Some(path),
            _ => None,
        }
    }

    pub fn is_preview(&self) -> bool {
        matches!(self.content, Content::Preview(_))
    }

    pub fn plugin_tab(&self) -> Option<&PluginTab> {
        match &self.content {
            Content::PluginTab(tab) => Some(tab),
            _ => None,
        }
    }

    pub fn plugin_tab_mut(&mut self) -> Option<&mut PluginTab> {
        match &mut self.content {
            Content::PluginTab(tab) => Some(tab),
            _ => None,
        }
    }

    pub fn is_graph(&self) -> bool {
        self.content == Content::Graph
    }

    pub fn is_feed(&self) -> bool {
        self.content == Content::Feed
    }

    pub fn is_plugin_tab(&self) -> bool {
        matches!(self.content, Content::PluginTab(_))
    }

    pub fn document(&self) -> Option<&Path> {
        self.path().or_else(|| self.book().filter(|book| book.quote.is_none()).map(|book| book.page.as_deref().unwrap_or(&book.file)))
    }

    pub fn label(&self) -> String {
        match &self.content {
            Content::Empty => crate::i18n::t("tabs.newTab"),
            Content::Note(path) => path.file_stem().map_or_else(|| crate::i18n::t("tabs.newTab"), |s| s.to_string_lossy().into_owned()),
            Content::Graph => crate::i18n::t("tabs.graph"),
            Content::Book(book) => book.label(),
            Content::Feed => crate::i18n::t("tabs.feed"),
            Content::PluginTab(tab) => tab.title.clone(),
            Content::Preview(path) => path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| crate::i18n::t("tabs.newTab")),
        }
    }
}

const CLOSED_LIMIT: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct Tabs {
    tabs: Vec<Tab>,
    active: Uuid,
    selected: Vec<Uuid>,
    anchor: Option<Uuid>,
    closed: Vec<Tab>,
}

impl Default for Tabs {
    fn default() -> Self {
        let tab = Tab::empty();
        Tabs { active: tab.id, tabs: vec![tab], selected: Vec::new(), anchor: None, closed: Vec::new() }
    }
}

impl Tabs {
    pub fn restore(tabs: Vec<Tab>, active: Option<Uuid>) -> Self {
        if tabs.is_empty() {
            return Tabs::default();
        }
        let active = active.filter(|id| tabs.iter().any(|t| t.id == *id)).unwrap_or(tabs[0].id);
        Tabs { tabs, active, selected: Vec::new(), anchor: None, closed: Vec::new() }
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn active_id(&self) -> Uuid {
        self.active
    }

    pub fn active_index(&self) -> usize {
        self.tabs.iter().position(|t| t.id == self.active).unwrap_or(0)
    }

    pub fn active(&self) -> &Tab {
        &self.tabs[self.active_index()]
    }

    pub fn active_mut_plugin_tab(&mut self) -> Option<&mut PluginTab> {
        let active = self.active;
        self.tab_mut(active)?.plugin_tab_mut()
    }

    pub fn selected(&self) -> &[Uuid] {
        &self.selected
    }

    pub fn is_selected(&self, id: Uuid) -> bool {
        self.selected.contains(&id)
    }

    pub fn clear_selection(&mut self) -> bool {
        let changed = !self.selected.is_empty();
        self.selected.clear();
        self.anchor = None;
        changed
    }

    fn activate(&mut self, id: Uuid) {
        self.active = id;
        self.selected.clear();
        self.anchor = Some(id);
    }

    pub fn tab_mut(&mut self, id: Uuid) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn find_path(&self, path: &Path) -> Option<Uuid> {
        self.tabs.iter().find(|t| t.path() == Some(path)).map(|t| t.id)
    }

    pub fn select(&mut self, id: Uuid) -> bool {
        self.plain_click(id)
    }

    pub fn plain_click(&mut self, id: Uuid) -> bool {
        if !self.tabs.iter().any(|t| t.id == id) {
            return false;
        }
        let changed = self.active != id || !self.selected.is_empty();
        self.activate(id);
        changed
    }

    pub fn toggle_selected(&mut self, id: Uuid) -> bool {
        if !self.tabs.iter().any(|t| t.id == id) {
            return false;
        }
        if let Some(index) = self.selected.iter().position(|selected| *selected == id) {
            self.selected.remove(index);
        } else {
            self.selected.push(id);
        }
        self.anchor = Some(id);
        true
    }

    pub fn extend_selection(&mut self, id: Uuid) -> bool {
        let Some(target) = self.tabs.iter().position(|tab| tab.id == id) else { return false };
        let anchor_id = self
            .anchor
            .filter(|anchor| self.tabs.iter().any(|tab| tab.id == *anchor))
            .unwrap_or(self.active);
        let Some(anchor) = self.tabs.iter().position(|tab| tab.id == anchor_id) else { return false };
        let (from, to) = if anchor <= target { (anchor, target) } else { (target, anchor) };
        let found: Vec<Uuid> = self.tabs[from..=to].iter().map(|tab| tab.id).collect();
        let changed = found != self.selected;
        self.selected = found;
        self.anchor = Some(anchor_id);
        changed
    }

    pub fn ensure_selected(&mut self, id: Uuid) -> bool {
        if !self.tabs.iter().any(|tab| tab.id == id) || self.is_selected(id) {
            return false;
        }
        self.selected.clear();
        self.selected.push(id);
        self.anchor = Some(id);
        true
    }

    pub fn open(&mut self, path: PathBuf) {
        self.clear_selection();
        if let Some(id) = self.find_path(&path) {
            self.activate(id);
            return;
        }
        if self.tab_mut(self.active).is_none() {
            let tab = Tab::empty();
            self.active = tab.id;
            self.tabs.push(tab);
        }
        self.replace(self.active, path);
    }

    pub fn replace(&mut self, id: Uuid, path: PathBuf) {
        self.clear_selection();
        if let Some(tab) = self.tab_mut(id) {
            *tab = Tab { id, content: Content::Note(path), document_id: None };
        }
    }

    pub fn open_new(&mut self, path: PathBuf) {
        self.clear_selection();
        if let Some(id) = self.find_path(&path) {
            self.activate(id);
            return;
        }
        self.push(Tab::new(Content::Note(path)));
    }

    pub fn find_preview(&self, path: &Path) -> Option<Uuid> {
        self.tabs
            .iter()
            .find(|tab| tab.preview_path().is_some_and(|open| open == path))
            .map(|tab| tab.id)
    }

    /// Open a non-markdown preview file like a note tab: replace the active
    /// tab by default, or open a new tab beside it.
    pub fn open_preview(&mut self, path: PathBuf, new_tab: bool) {
        self.clear_selection();
        if let Some(id) = self.find_preview(&path) {
            self.activate(id);
            return;
        }
        let tab = Tab::new(Content::Preview(path));
        if !new_tab && self.tab_mut(self.active).is_some() {
            let active = self.active;
            *self.tab_mut(active).expect("active tab exists") = Tab { id: active, ..tab };
            return;
        }
        self.push(tab);
    }

    pub fn open_graph(&mut self) {
        self.clear_selection();
        if let Some(tab) = self.tabs.iter().find(|t| t.is_graph()) {
            self.activate(tab.id);
            return;
        }
        self.push(Tab::new(Content::Graph));
    }

    pub fn has_graph(&self) -> bool {
        self.tabs.iter().any(Tab::is_graph)
    }

    pub fn open_feed(&mut self) {
        self.clear_selection();
        if let Some(tab) = self.tabs.iter().find(|t| t.is_feed()) {
            self.activate(tab.id);
            return;
        }
        self.push(Tab::new(Content::Feed));
    }

    pub fn has_feed(&self) -> bool {
        self.tabs.iter().any(Tab::is_feed)
    }

    pub fn close_feed(&mut self) -> bool {
        let ids: Vec<Uuid> = self.tabs.iter().filter(|t| t.is_feed()).map(|t| t.id).collect();
        let changed = !ids.is_empty();
        for id in ids {
            self.close(id);
        }
        changed
    }

    /// Open a plugin tab or focus the existing tab with the same plugin id.
    pub fn open_plugin_tab(&mut self, id: String, title: String) {
        self.clear_selection();
        let existing = self
            .tabs
            .iter_mut()
            .find(|t| t.plugin_tab().is_some_and(|open| open.id == id))
            .map(|tab| {
                if let Some(open) = tab.plugin_tab_mut() {
                    open.title = title.clone();
                }
                tab.id
            });
        if let Some(id) = existing {
            self.activate(id);
            return;
        }
        self.push(Tab::new(Content::PluginTab(PluginTab {
            id,
            title,
            query: String::new(),
        })));
    }

    /// Close plugin tabs whose renderer is no longer registered (for example
    /// after the owning vault pack was disabled or removed).
    pub fn retain_plugin_tabs(&mut self, mut keep: impl FnMut(&str) -> bool) -> bool {
        let ids: Vec<Uuid> = self
            .tabs
            .iter()
            .filter(|tab| {
                tab.plugin_tab()
                    .is_some_and(|open| !keep(open.id.as_str()))
            })
            .map(|tab| tab.id)
            .collect();
        let changed = !ids.is_empty();
        for id in ids {
            self.close(id);
        }
        changed
    }

    pub fn find_book(&self, file: &Path) -> Option<Uuid> {
        self.tabs.iter().find(|tab| tab.book().is_some_and(|open| open.file == file && open.quote.is_none())).map(|tab| tab.id)
    }

    pub fn open_book(&mut self, book: Book, new_tab: bool) {
        self.clear_selection();
        let same = |tab: &Tab| tab.book().is_some_and(|open| open.file == book.file && open.quote.is_some() == book.quote.is_some());
        if let Some(index) = self.tabs.iter().position(same) {
            let id = self.tabs[index].id;
            if self.tabs[index].book().and_then(|open| open.page.as_ref()) != book.page.as_ref() {
                self.tabs[index].document_id = None;
            }
            self.tabs[index].content = Content::Book(Box::new(book));
            self.activate(id);
            return;
        }
        let tab = Tab::new(Content::Book(Box::new(book)));
        if !new_tab && let Some(active) = self.tab_mut(self.active) {
            *active = Tab { id: active.id, ..tab };
            return;
        }
        let at = (self.active_index() + 1).min(self.tabs.len());
        self.active = tab.id;
        self.tabs.insert(at, tab);
    }

    pub fn new_tab(&mut self) {
        self.push(Tab::empty());
    }

    fn push(&mut self, tab: Tab) {
        self.active = tab.id;
        self.selected.clear();
        self.anchor = Some(tab.id);
        self.tabs.push(tab);
    }

    pub fn close(&mut self, id: Uuid) {
        let Some(index) = self.tabs.iter().position(|t| t.id == id) else { return };
        let removed = self.tabs.remove(index);
        if !matches!(removed.content, Content::Empty) {
            if self.closed.len() >= CLOSED_LIMIT {
                self.closed.remove(0);
            }
            self.closed.push(removed);
        }
        self.selected.retain(|selected| *selected != id);
        if self.anchor == Some(id) {
            self.anchor = None;
        }
        if self.tabs.is_empty() {
            self.tabs.push(Tab::empty());
        }
        if id == self.active {
            self.active = self.tabs[index.saturating_sub(1).min(self.tabs.len() - 1)].id;
        }
    }

    /// Take the most recently closed tab (oldest entries survive).
    pub fn pop_closed(&mut self) -> Option<Tab> {
        self.closed.pop()
    }

    pub fn has_reopenable(&self, valid: impl Fn(&Tab) -> bool) -> bool {
        self.closed.iter().any(valid)
    }

    /// Restore a closed tab, or focus the equivalent already-open tab instead
    /// of creating a duplicate. Returns true when the tab state changed.
    pub fn reopen(&mut self, tab: Tab) -> bool {
        self.clear_selection();
        match &tab.content {
            Content::Empty => return false,
            Content::Note(path) => {
                if let Some(id) = self.find_path(path) {
                    self.activate(id);
                    return true;
                }
            }
            Content::Graph => {
                if let Some(id) = self.tabs.iter().find(|tab| tab.is_graph()).map(|tab| tab.id) {
                    self.activate(id);
                    return true;
                }
            }
            Content::Feed => {
                if let Some(id) = self.tabs.iter().find(|tab| tab.is_feed()).map(|tab| tab.id) {
                    self.activate(id);
                    return true;
                }
            }
            Content::PluginTab(open) => {
                if let Some(id) = self
                    .tabs
                    .iter()
                    .find(|tab| tab.plugin_tab().is_some_and(|candidate| candidate.id == open.id))
                    .map(|tab| tab.id)
                {
                    self.activate(id);
                    return true;
                }
            }
            Content::Book(book) => {
                if let Some(id) = self.find_book(&book.file) {
                    self.activate(id);
                    return true;
                }
            }
            Content::Preview(path) => {
                if let Some(id) = self.find_preview(path) {
                    self.activate(id);
                    return true;
                }
            }
        }
        if matches!(self.tabs.get(self.active_index()).map(|tab| &tab.content), Some(Content::Empty)) {
            let active = self.active;
            let Tab { content, document_id, .. } = tab;
            if let Some(slot) = self.tab_mut(active) {
                *slot = Tab { id: active, content, document_id };
            }
            self.anchor = Some(active);
            return true;
        }
        self.push(tab);
        true
    }

    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        if from == to || from >= self.tabs.len() || to >= self.tabs.len() {
            return false;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        true
    }

    pub fn rename(&mut self, from: &Path, to: &Path) -> bool {
        let mut changed = false;
        for tab in &mut self.tabs {
            changed |= match &mut tab.content {
                Content::Note(path) => follow(path, from, to),
                Content::Book(book) => book.rename(from, to),
                Content::Preview(path) => follow(path, from, to),
                _ => false,
            };
        }
        changed
    }

    pub fn forget(&mut self, gone: impl Fn(&Path) -> bool) {
        for tab in &mut self.tabs {
            if let Content::Book(book) = &mut tab.content
                && [&book.page, &book.target].into_iter().flatten().any(|note| gone(note))
            {
                book.page = book.page.take().filter(|page| !gone(page));
                book.target = book.target.take().filter(|target| !gone(target));
                tab.document_id = None;
            }
        }
    }
}
