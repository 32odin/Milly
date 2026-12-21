use masonry::app::RenderRoot;

use super::super::App;
use crate::links::{self, Target};
use crate::ui::editor::{FocusScope, TextEditor};
use crate::ui::note::{FocusNavLayer, FocusNavState, OutlineHeading};
use crate::ui::widgets::{Collapse, Slot};
use aquilum_core::text::cancel::Cancel;

impl App {
    pub fn toggle_focus_mode(&mut self, root: &mut RenderRoot) {
        if self.compact() {
            return;
        }
        self.interface.set_focus_mode(!self.interface.focus_mode());
        self.apply_focus(root);
        if self.panel_visible() {
            self.request_panel(root);
        }
    }

    pub(in crate::app) fn apply_focus(&mut self, root: &mut RenderRoot) {
        let focus = self.interface.focus_mode();
        if let Some(chrome) = &self.chrome {
            chrome.rail.edit(root, |mut c| Collapse::set_open(&mut c, !focus, true));
            for shown in &chrome.focus_hidden {
                shown.edit(root, |mut v| Slot::set_shown(&mut v, !focus));
            }
            chrome.focus_shown.edit(root, |mut v| Slot::set_shown(&mut v, focus));
        }
        if let Some(ids) = &self.note_ids {
            for shown in &ids.focus_hidden {
                shown.edit(root, |mut v| Slot::set_shown(&mut v, !focus));
            }
            ids.bar.set_focus(root, focus, self.compact());
        }
        if let Some(state) = &self.reader {
            state.bar.set_focus(root, focus, self.compact());
        }
        self.sync_focus_nav(root);
        if focus {
            self.refresh_focus_content(root);
            self.refresh_focus_view(root);
        }
        self.apply_panels(root, true);
    }

    pub fn toggle_focus_outline(&mut self, root: &mut RenderRoot) {
        self.interface.set_focus_outline(!self.interface.focus_outline());
        self.sync_focus_nav(root);
    }

    pub fn toggle_focus_map(&mut self, root: &mut RenderRoot) {
        self.interface.set_focus_map(!self.interface.focus_map());
        self.sync_focus_nav(root);
    }

    pub fn set_focus_nav_opacity(&mut self, root: &mut RenderRoot, opacity: f64) {
        self.interface.set_focus_nav_opacity(opacity);
        self.sync_focus_nav(root);
    }

    pub fn toggle_focus_paragraph(&mut self, root: &mut RenderRoot) {
        let scope = if self.interface.focus_scope() == FocusScope::Paragraph {
            FocusScope::Off
        } else {
            FocusScope::Paragraph
        };
        self.set_focus_scope(root, scope);
    }

    pub fn toggle_focus_sentence(&mut self, root: &mut RenderRoot) {
        let scope = if self.interface.focus_scope() == FocusScope::Sentence {
            FocusScope::Off
        } else {
            FocusScope::Sentence
        };
        self.set_focus_scope(root, scope);
    }

    pub fn set_focus_scope(&mut self, root: &mut RenderRoot, scope: FocusScope) {
        self.interface.set_focus_scope(scope);
        if let Some(ids) = &self.note_ids {
            ids.body.edit(root, |mut body| TextEditor::set_focus_scope(&mut body, scope));
        }
    }

    fn sync_focus_nav(&mut self, root: &mut RenderRoot) {
        let Some(ids) = &self.note_ids else { return };
        let state = FocusNavState {
            focus: self.interface.focus_mode(),
            outline: self.interface.focus_outline(),
            map: self.interface.focus_map(),
            opacity: self.interface.focus_nav_opacity(),
        };
        ids.focus_nav.layer.edit(root, |mut layer| FocusNavLayer::set_state(&mut layer, state));
    }

    pub(super) fn focus_headings(&self) -> Vec<OutlineHeading> {
        let body = self.body();
        let Some(listing) = links::outline(0, body.byte_slice(..), &Cancel::never()) else {
            return Vec::new();
        };
        listing
            .items
            .into_iter()
            .filter_map(|item| match item.target {
                Target::Spot(range) => Some(OutlineHeading {
                    title: item.title,
                    depth: item.depth,
                    level: item.level.unwrap_or(1),
                    start: range.start,
                    end: range.end,
                }),
                _ => None,
            })
            .collect()
    }

    pub(super) fn focus_anchor(&self, root: &RenderRoot) -> Option<usize> {
        let (viewport, editor, _) = self.scroll_geometry(root)?;
        let ids = self.note_ids.as_ref()?;
        let body = ids.body.get(root)?;
        body.inner().anchor_at(viewport - editor).map(|(offset, _)| offset)
    }

    /// Recompute the chapter outline and miniature map after the note text changed.
    pub(in crate::app) fn refresh_focus_content(&mut self, root: &mut RenderRoot) {
        if !self.interface.focus_mode() {
            return;
        }
        let Some(ids) = &self.note_ids else { return };
        let headings = self.focus_headings();
        let anchor = self.focus_anchor(root);
        let text = self.body().to_string();
        ids.focus_nav.layer.edit(root, |mut layer| {
            FocusNavLayer::set_outline(&mut layer, headings, anchor);
            FocusNavLayer::set_map(&mut layer, text);
        });
    }

    /// Sync the current viewport indicator and active chapter after scrolling.
    pub(in crate::app) fn refresh_focus_view(&mut self, root: &mut RenderRoot) {
        if !self.interface.focus_mode() {
            return;
        }
        let Some(ids) = &self.note_ids else { return };
        let anchor = self.focus_anchor(root);
        let viewport = ids.scroll.edit(root, |area| (area.widget.fraction(), area.widget.viewport_ratio()));
        ids.focus_nav.layer.edit(root, |mut layer| {
            FocusNavLayer::set_active(&mut layer, anchor);
            if let Some((fraction, ratio)) = viewport {
                FocusNavLayer::set_viewport(&mut layer, fraction, ratio);
            }
        });
    }
}
