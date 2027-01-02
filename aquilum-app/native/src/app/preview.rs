//! In-editor preview tabs for non-markdown viewable files: images, videos,
//! `.base` queries and `.canvas` boards. The preview fills the editor area so
//! the sidebar, tabs and the rest of the app stay usable while browsing files.

use std::path::{Path, PathBuf};

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, Widget};
use masonry::widgets::SizedBox;
use uuid::Uuid;

use super::{App, Outcome};
use crate::ui::plugin_view::PluginViewAction;
use crate::ui::viewer::Viewer;
use crate::ui::widgets::Slot;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::app) enum PreviewKind {
    Image,
    Video,
    Base,
    Canvas,
}

pub(in crate::app) fn preview_kind(path: &Path) -> Option<PreviewKind> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "base" => return Some(PreviewKind::Base),
        "canvas" => return Some(PreviewKind::Canvas),
        _ => {}
    }
    match crate::images::kind(&path.to_string_lossy())? {
        crate::images::MediaKind::Image => Some(PreviewKind::Image),
        crate::images::MediaKind::Video => Some(PreviewKind::Video),
    }
}

impl App {
    pub(in crate::app) fn active_preview_path(&self) -> Option<&Path> {
        self.tabs.active().preview_path()
    }

    /// Path of the active `.base`/`.canvas` preview tab (for plugin hit routing
    /// and live reloads).
    pub(in crate::app) fn active_preview_scene(&self) -> Option<PathBuf> {
        let path = self.active_preview_path()?;
        let extension = path.extension()?.to_str()?;
        if extension.eq_ignore_ascii_case("base") || extension.eq_ignore_ascii_case("canvas") {
            Some(path.to_path_buf())
        } else {
            None
        }
    }

    /// Validate that a preview file can actually be shown before replacing a
    /// tab, preserving fallback to the OS handler for unsupported files.
    pub(in crate::app) fn preview_supported(&self, path: &Path) -> bool {
        match preview_kind(path) {
            Some(PreviewKind::Image) => crate::images::load(path).is_some(),
            Some(PreviewKind::Video) => path.is_file(),
            Some(PreviewKind::Base) => std::fs::read_to_string(path)
                .ok()
                .and_then(|body| self.render_file_scene("base", &body))
                .is_some(),
            Some(PreviewKind::Canvas) => {
                if !self.plugin_enabled("milly.canvas") {
                    return false;
                }
                std::fs::read_to_string(path)
                    .ok()
                    .and_then(|body| self.render_file_scene("canvas", &body))
                    .is_some()
            }
            None => false,
        }
    }

    fn preview_widget(&mut self, path: &Path) -> Option<NewWidget<dyn Widget>> {
        match preview_kind(path)? {
            PreviewKind::Image => {
                let image = crate::images::load(path)?;
                Some(Viewer::image_embedded(image).erased())
            }
            PreviewKind::Video => {
                path.is_file().then(|| Viewer::video_embedded(path.to_path_buf()).erased())
            }
            PreviewKind::Base | PreviewKind::Canvas => {
                let canvas = preview_kind(path) == Some(PreviewKind::Canvas);
                if canvas && !self.plugin_enabled("milly.canvas") {
                    return None;
                }
                let body = std::fs::read_to_string(path).ok()?;
                let language = if canvas { "canvas" } else { "base" };
                let mut scene = self.render_file_scene(language, &body)?;
                if canvas {
                    self.resolve_scene_images(&mut scene, path);
                    if let Some(selected) = self.canvas_selection.clone() {
                        self.highlight_canvas_selection(&mut scene, &body, &selected);
                    }
                }
                Some(Self::plugin_scene_page(scene))
            }
        }
    }

    pub(in crate::app) fn preview_page_widget(&mut self) -> NewWidget<dyn Widget> {
        if let crate::tabs::Content::Preview(path) = &self.tabs.active().content {
            let (tab_id, path) = (self.tabs.active_id(), path.clone());
            if let Some(widget) = self.preview_widget(&path) {
                self.preview_shown = Some((tab_id, path));
                return widget;
            }
        }
        self.preview_shown = None;
        NewWidget::new(SizedBox::empty()).erased()
    }

    pub(in crate::app) fn show_preview(&mut self, root: &mut RenderRoot, tab_id: Uuid, path: &Path) -> bool {
        let switched = self
            .preview_shown
            .as_ref()
            .is_none_or(|(_, shown)| !aquilum_core::search::paths::same_path(shown, path));
        if switched && preview_kind(path) == Some(PreviewKind::Canvas) {
            self.canvas_selection = None;
            self.canvas_undo.clear();
            self.canvas_redo.clear();
        }
        let Some(widget) = self.preview_widget(path) else {
            return false;
        };
        let focusable = matches!(
            preview_kind(path),
            Some(PreviewKind::Image | PreviewKind::Video)
        );
        let widget_id = widget.id();
        let Some(chrome) = &self.chrome else {
            return false;
        };
        chrome
            .preview_page
            .edit(root, |mut slot| Slot::set_child(&mut slot, widget));
        self.preview_shown = Some((tab_id, path.to_path_buf()));
        self.preview_focus = focusable.then_some(widget_id);
        self.tree.set_active(root, Some(path.to_path_buf()));
        if focusable {
            root.focus_on(Some(widget_id));
        }
        true
    }

    pub(in crate::app) fn restore_preview_focus(&mut self, root: &mut RenderRoot) {
        if let Some(id) = self.preview_focus {
            root.focus_on(Some(id));
        }
    }

    pub(in crate::app) fn refresh_preview(&mut self, root: &mut RenderRoot) -> bool {
        let Some((tab_id, path)) = self.preview_shown.clone() else {
            return false;
        };
        let Some(widget) = self.preview_widget(&path) else {
            return false;
        };
        let Some(chrome) = &self.chrome else {
            return false;
        };
        chrome
            .preview_page
            .edit(root, |mut slot| Slot::set_child(&mut slot, widget));
        self.preview_shown = Some((tab_id, path));
        true
    }

    pub(in crate::app) fn drop_preview_page(&mut self, root: &mut RenderRoot) {
        self.preview_focus = None;
        if self.preview_shown.take().is_some()
            && let Some(chrome) = &self.chrome
        {
            chrome.preview_page.edit(root, |mut slot| Slot::clear(&mut slot));
        }
    }

    pub(in crate::app) fn close_preview_tab(&mut self, root: &mut RenderRoot) -> Outcome {
        if !self.tabs.active().is_preview() {
            return Outcome::default();
        }
        let id = self.tabs.active_id();
        self.tabs.close(id);
        self.show_active(root);
        Outcome { title: true, ..Outcome::default() }
    }

    /// Route actions emitted by the embedded base/canvas plugin view.
    pub(in crate::app) fn on_preview_plugin_action(&mut self, root: &mut RenderRoot, action: &PluginViewAction) -> Outcome {
        let Some(file) = self.active_preview_scene() else {
            return Outcome::default();
        };
        match action {
            PluginViewAction::Closed => self.close_preview_tab(root),
            PluginViewAction::Hit(hit) => {
                let hit = hit.clone();
                self.open_plugin_hit(root, &hit, Some(file.as_path()))
            }
            PluginViewAction::Drag { id, dx, dy } => {
                let (id, dx, dy) = (id.clone(), *dx, *dy);
                self.canvas_drag(root, &id, dx, dy);
                Outcome::default()
            }
        }
    }

}
