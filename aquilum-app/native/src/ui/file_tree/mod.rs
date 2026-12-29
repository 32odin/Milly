mod actions;
mod build;
mod drag;
mod filter;
mod ghost;
pub mod model;
mod parts;
mod pinned;
mod pins;
mod row;
mod scan;
mod store;
#[cfg(test)]
mod testing;
mod window;

use std::path::{Path, PathBuf};

use masonry::app::RenderRoot;
use masonry::core::WidgetId;
use masonry::widgets::Flex;

use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::scroll::ScrollArea;
use crate::ui::tokens::size;
use crate::workspace::Root;

use drag::Drag;
use model::{Counts, Lists, TreeModel};
pub use model::{Decor, Press, Sort};
use parts::Toolbar;
use pinned::Pinned;
pub(crate) use store::is_decor_path;
use store::{ExpandedStore, save_vault_decor};

pub enum TreeAction {
    ContextMenu { targets: Vec<PathBuf>, clicked: PathBuf, folder: bool, at: masonry::kurbo::Point },
    Open { path: PathBuf, new_tab: bool },
    Rename { from: PathBuf, to: PathBuf },
    Move { sources: Vec<PathBuf>, target: PathBuf },
    CreateNote,
    NewNote { folder: PathBuf },
    NewFolder { folder: PathBuf },
    SortMenu { button: WidgetId },
}

pub struct FileTree {
    model: TreeModel,
    drag: Option<Drag>,
    create_button: Option<WidgetId>,
    row_ids: Vec<WidgetId>,
    scroll: Option<Handle<ScrollArea<Flex>>>,
    pinned: Option<Handle<Pinned>>,
    counting: Option<std::sync::mpsc::Receiver<Counts>>,
    indexing: Option<std::sync::mpsc::Receiver<Lists>>,
    wake: std::sync::Arc<dyn Fn() + Send + Sync>,
    rename: Option<Handle<TextEditor>>,
    store: ExpandedStore,
    first: usize,
    offset: f64,
    toolbar: Option<Toolbar>,
}

const SPAN: usize = 160;
const MARGIN: usize = 40;

pub(super) fn row_height() -> f64 {
    let base = size::SIDEBAR_ITEM_PADDING * 2.0 + size::SIDEBAR_ICON_SIZE;
    base.max(crate::ui::text::control_line_height(size::SIDEBAR_ICON_SIZE) + (base - size::SIDEBAR_ICON_SIZE))
        .max(crate::ui::widgets::ControlSize::Xs.fit().height())
}

fn step() -> f64 {
    row_height() + size::SPACE_2
}

impl FileTree {
    pub fn new(root: Root, data_dir: &Path, wake: std::sync::Arc<dyn Fn() + Send + Sync>) -> Self {
        let store = ExpandedStore::load(data_dir);
        let folder = root.folder();
        let expanded = folder.map(|r| store.get(r)).unwrap_or_default();
        let sort = folder.map(|r| store.sort(r)).unwrap_or_default();
        let offset = folder.map_or(0.0, |r| store.offset(r));
        let mut model = TreeModel::new(folder.map(Path::to_path_buf), expanded);
        model.set_sort(sort);
        for decor in Decor::ALL {
            let entries = decor_for(&store, model.root(), decor);
            model.load_decor(decor, entries);
        }
        let mut tree = FileTree {
            model,
            drag: None,
            create_button: None,
            row_ids: Vec::new(),
            scroll: None,
            pinned: None,
            counting: None,
            indexing: None,
            wake,
            rename: None,
            store,
            first: Self::first_near(offset),
            offset,
            toolbar: None,
        };
        tree.count_notes();
        tree
    }

    pub fn sort(&self) -> Sort {
        self.model.sort()
    }

    pub fn set_sort(&mut self, root: &mut RenderRoot, sort: Sort) {
        if !self.model.set_sort(sort) {
            return;
        }
        if let Some(workspace) = self.model.root().map(Path::to_path_buf) {
            self.store.set_sort(&workspace, sort);
        }
        self.refresh(root);
    }

    pub fn root(&self) -> Option<&Path> {
        self.model.root()
    }

    pub fn reveal(&mut self, root: &mut RenderRoot, path: &Path) {
        if self.model.filtering() && self.model.index_of(path).is_none() {
            self.filter(root, "");
        }
        self.model.expand_to(path);
        self.save_expanded();
        let index = self.model.index_of(path);
        self.show_row(root, index);
    }

    /// Reveal a note in the tree, move the row cursor to it and focus the row.
    pub fn show_in_vault(&mut self, root: &mut RenderRoot, path: &Path) {
        if self.model.filtering() && self.model.index_of(path).is_none() {
            self.filter(root, "");
        }
        self.model.expand_to(path);
        self.save_expanded();
        let Some(index) = self.model.index_of(path) else { return };
        self.model.focus(index);
        self.show_row(root, Some(index));
        self.focus_row(root, index);
    }

    pub fn set_active(&mut self, root: &mut RenderRoot, path: Option<PathBuf>) {
        self.model.set_active(path);
        let index = self.model.rows().iter().position(|r| r.active);
        self.show_row(root, index);
    }

    pub fn set_open(&mut self, root: &mut RenderRoot, paths: &[PathBuf]) {
        if self.model.set_open(paths) {
            self.refresh(root);
        }
    }

    pub fn selection(&self) -> Vec<PathBuf> {
        self.model.selection()
    }

    pub fn clear_selection(&mut self, root: &mut RenderRoot) {
        self.model.clear_selection();
        self.refresh(root);
    }

    pub fn paths_changed(&mut self, root: &mut RenderRoot, paths: &[PathBuf]) {
        self.model.refresh_paths(paths);
        self.reindex();
        self.refresh(root);
    }

    pub fn decor(&self, decor: Decor, path: &Path) -> Option<&'static str> {
        self.model.decor(decor, path)
    }

    pub fn decorate(&mut self, root: &mut RenderRoot, decor: Decor, paths: &[PathBuf], name: Option<&'static str>) {
        self.model.decorate(decor, paths, name);
        self.save_decor();
        self.refresh(root);
    }

    /// Reload decor from the vault file after a synced or external change.
    pub fn reload_decor(&mut self, root: &mut RenderRoot) {
        self.refresh_decor();
        self.refresh(root);
    }

    fn refresh_decor(&mut self) {
        let workspace = self.model.root().map(Path::to_path_buf);
        for decor in Decor::ALL {
            self.model.replace_decor(decor, decor_for(&self.store, workspace.as_deref(), decor));
        }
    }

    fn save_decor(&mut self) {
        if let Some(root) = self.model.root().map(Path::to_path_buf) {
            for decor in Decor::ALL {
                self.store.set_decor(&root, decor, &self.model.decor_entries(decor));
            }
            let colors = self.model.decor_entries(Decor::Color);
            let icons = self.model.decor_entries(Decor::Icon);
            save_vault_decor(&root, &colors, &icons);
        }
    }

    fn save_expanded(&mut self) {
        if let Some(root) = self.model.root().map(Path::to_path_buf) {
            self.store.set(&root, &self.model.expanded_paths());
        }
    }

    pub fn keep_offset(&mut self) {
        if let Some(root) = self.model.root().filter(|_| !self.model.filtering()).map(Path::to_path_buf) {
            self.store.set_offset(&root, self.offset);
        }
    }
}

fn decor_for(store: &ExpandedStore, root: Option<&Path>, decor: Decor) -> Vec<(PathBuf, String)> {
    let Some(root) = root else { return Vec::new() };
    store.vault_decor(root, decor).unwrap_or_else(|| store.decor(root, decor))
}
