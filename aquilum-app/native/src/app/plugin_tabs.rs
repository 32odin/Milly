//! Main-area plugin tabs (ADR-0067): host-owned tab chrome, optional omnibox,
//! scrolling and hit routing around a neutral plugin scene.

use std::path::Path;

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::Padding;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;
use uuid::Uuid;

use super::{App, Outcome};
use crate::i18n::t;
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::handle::Handle;
use crate::ui::plugin_view::{PluginView, PluginViewAction};
use crate::ui::scroll::ScrollArea;
use crate::ui::search::{self, Placeholder};
use crate::ui::style;
use crate::ui::tokens::size;
use crate::ui::widgets::{IconButton, Slot};

const MIN_TAB_WIDTH: f64 = 280.0;
const MAX_TAB_WIDTH: f64 = 720.0;
const SCENE_PADDING: f64 = size::SPACE_12;

fn page_padding(left: f64, right: f64, top: f64, bottom: f64) -> PropertySet {
    PropertySet::new().with(Padding {
        left: Length::px(left),
        right: Length::px(right),
        top: Length::px(top),
        bottom: Length::px(bottom),
    })
}

/// Handles of the widget currently showing the active plugin tab. Rebuilt when
/// the active tab or plugin renderer changes; `body` is replaced when only the
/// scene or omnibox query changed so the text field keeps focus.
pub(in crate::app) struct PluginTabPage {
    pub tab_id: Uuid,
    field: Option<Handle<TextEditor>>,
    placeholder: Option<Handle<Placeholder>>,
    clear: Option<Handle<IconButton>>,
    body: Handle<Slot>,
    hits: Vec<milly_api::HitRegion>,
}

#[cfg(test)]
impl App {
    pub(in crate::app) fn plugin_tab_field_id(&self) -> Option<WidgetId> {
        self.plugin_tab_page.as_ref()?.field.map(Handle::id)
    }

    pub(in crate::app) fn plugin_tab_body_id(&self) -> Option<WidgetId> {
        self.plugin_tab_page.as_ref().map(|page| page.body.id())
    }

    pub(in crate::app) fn plugin_tab_hit_ids(&self) -> Vec<String> {
        self.plugin_tab_page
            .as_ref()
            .map(|page| page.hits.iter().map(|hit| hit.id.clone()).collect())
            .unwrap_or_default()
    }
}

impl App {
    pub(in crate::app) fn plugin_tab_active(&self) -> bool {
        self.tabs.active().is_plugin_tab()
    }

    pub(in crate::app) fn open_plugin_tab(&mut self, root: &mut RenderRoot, id: &str) -> bool {
        let Some(spec) = self.plugin_host.tab_renderers().tab(id) else {
            report!("plugin tab not found: {id}");
            self.notify_error(root, t("pluginTab.notFound"));
            return false;
        };
        self.tabs
            .open_plugin_tab(spec.id.as_str().to_owned(), spec.title);
        self.show_active(root);
        true
    }

    /// Close plugin tabs whose renderer is no longer registered.
    pub(in crate::app) fn close_disabled_plugin_tabs(&mut self) -> bool {
        let known: Vec<String> = self
            .plugin_host
            .tab_renderers()
            .tabs()
            .into_iter()
            .map(|spec| spec.id.as_str().to_owned())
            .collect();
        let mut changed = self
            .tabs
            .retain_plugin_tabs(|id| known.iter().any(|known| known == id));
        if changed {
            self.plugin_tab_page = None;
        }
        let disabled: Vec<Uuid> = self
            .tabs
            .tabs()
            .iter()
            .filter_map(|tab| {
                let path = tab.preview_path()?;
                let closed = match super::preview::preview_kind(path) {
                    Some(super::preview::PreviewKind::Base) => !self.plugin_enabled("milly.bases"),
                    Some(super::preview::PreviewKind::Canvas) => !self.plugin_enabled("milly.canvas"),
                    _ => false,
                };
                closed.then_some(tab.id)
            })
            .collect();
        for id in disabled {
            self.tabs.close(id);
            changed = true;
        }
        changed
    }

    pub(in crate::app) fn show_plugin_tab(&mut self, root: &mut RenderRoot) {
        if self.tabs.active().plugin_tab().is_none() {
            self.clear_plugin_tab_page(root);
            return;
        }
        let active_id = self.tabs.active_id();
        let stale = self
            .plugin_tab_page
            .as_ref()
            .is_none_or(|page| page.tab_id != active_id || !root.has_widget(page.body.id()));
        if stale {
            let Some(widget) = self.plugin_tab_widget() else {
                self.clear_plugin_tab_page(root);
                return;
            };
            if let Some(chrome) = &self.chrome {
                chrome
                    .plugin_page
                    .edit(root, |mut slot| Slot::set_child(&mut slot, widget));
            }
        } else {
            self.refresh_plugin_tab(root);
        }
    }

    pub(in crate::app) fn clear_plugin_tab_page(&mut self, root: &mut RenderRoot) {
        if self.plugin_tab_page.take().is_some()
            && let Some(chrome) = &self.chrome
        {
            chrome
                .plugin_page
                .edit(root, |mut slot| Slot::clear(&mut slot));
        }
    }

    /// Build the full page widget for the active plugin tab and remember its
    /// handles for later body refreshes.
    pub(in crate::app) fn plugin_tab_widget(&mut self) -> Option<NewWidget<dyn Widget>> {
        let active_id = self.tabs.active_id();
        let tab = self.tabs.active().plugin_tab()?.clone();
        let spec = self.plugin_host.tab_renderers().tab(&tab.id)?;
        let scene = self.render_plugin_tab_scene(&tab.id, &tab.query);
        let hits = scene.hits.clone();
        let body = Slot::new(Self::plugin_tab_scene_widget(scene));
        let body_handle = Handle::of(&body);
        let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
        let (field, placeholder, clear) = if let Some(hint) = spec.omnibox {
            let header = search::search_box_with(&tab.query, hint);
            let field = header.field;
            let placeholder = header.placeholder;
            let clear = header.clear;
            let row = Flex::row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .with(header.widget, 1.0);
            let row = NewWidget::new(row).with_props(page_padding(
                size::EDITOR_PADDING_X,
                size::EDITOR_PADDING_X,
                size::SPACE_12,
                size::SPACE_8,
            ));
            column = column.with_fixed(row).with(body, 1.0);
            (Some(field), Some(placeholder), Some(clear))
        } else {
            column = column.with(body, 1.0);
            (None, None, None)
        };
        let page = NewWidget::new(column).with_class(style::EDITOR).erased();
        self.plugin_tab_page = Some(PluginTabPage {
            tab_id: active_id,
            field,
            placeholder,
            clear,
            body: body_handle,
            hits,
        });
        Some(page)
    }

    fn plugin_tab_scene_widget(scene: milly_api::Scene) -> NewWidget<dyn Widget> {
        Self::plugin_scene_page(scene)
    }

    /// Embedded plugin scene page wrapped with editor padding and scrolling,
    /// shared by plugin tabs and `.base`/`.canvas` preview tabs.
    pub(in crate::app) fn plugin_scene_page(scene: milly_api::Scene) -> NewWidget<dyn Widget> {
        let view = PluginView::new_embedded(scene);
        let scroll = NewWidget::new(ScrollArea::new(view).fill(true).announcing());
        let wrapped = NewWidget::new(Flex::row().with(scroll, 1.0)).with_props(page_padding(
            size::SPACE_4,
            size::SPACE_4,
            SCENE_PADDING,
            size::SPACE_16,
        ));
        NewWidget::new(Flex::column().with(wrapped, 1.0)).erased()
    }

    fn render_plugin_tab_scene(&self, plugin_id: &str, query: &str) -> milly_api::Scene {
        let Some(root) = self.tree.root().map(Path::to_path_buf) else {
            return Self::plugin_tab_error_scene();
        };
        let renders = self.plugin_host.tab_renderers();
        let needs = renders.tab_needs(plugin_id);
        let notes = if needs.notes {
            milly_kernel::scan_notes(&root)
        } else {
            Vec::new()
        };
        let workspace = root.to_string_lossy().into_owned();
        let clock = crate::dates::local_clock();
        let (tz, today, hour) = (clock.offset_minutes, clock.today, clock.hour);
        let tasks = if needs.tasks {
            self.workspace
                .core
                .search
                .run_dataview_query(&workspace, &workspace, "TASK WITHOUT ID", tz)
                .ok()
                .map(milly_kernel::task_entries)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let width = (self.room().width() - 2.0 * size::EDITOR_PADDING_X)
            .clamp(MIN_TAB_WIDTH, MAX_TAB_WIDTH);
        let font_size = crate::ui::theme::editor_font_settings().size;
        renders
            .render_tab(
                plugin_id,
                query,
                width,
                font_size,
                milly_kernel::RenderInputs {
                    notes: &notes,
                    tasks: &tasks,
                    today: &today,
                    hour,
                    ..milly_kernel::RenderInputs::default()
                },
            )
            .unwrap_or_else(Self::plugin_tab_error_scene)
    }

    fn plugin_tab_error_scene() -> milly_api::Scene {
        let mut scene = milly_api::Scene::new();
        scene.push(milly_api::SceneItem::Text {
            spans: vec![milly_api::TextSpan::new(t("pluginTab.renderFailed"))],
            at: milly_api::Point::new(0.0, 0.0),
            size: 14.0,
            brush: milly_api::Brush::Token("text-muted".into()),
        });
        scene
    }

    /// Re-render the active plugin tab scene without rebuilding the omnibox
    /// field, so typing keeps focus and caret position.
    pub(in crate::app) fn refresh_plugin_tab(&mut self, root: &mut RenderRoot) {
        let active_id = self.tabs.active_id();
        let Some(tab) = self.tabs.active().plugin_tab().cloned() else {
            return;
        };
        let Some(page) = self
            .plugin_tab_page
            .as_ref()
            .filter(|page| page.tab_id == active_id)
        else {
            return;
        };
        let body = page.body;
        let scene = self.render_plugin_tab_scene(&tab.id, &tab.query);
        let hits = scene.hits.clone();
        body.edit(root, |mut slot| {
            Slot::set_child(&mut slot, Self::plugin_tab_scene_widget(scene));
        });
        if let Some(page) = self.plugin_tab_page.as_mut() {
            page.hits = hits;
        }
    }

    fn clear_plugin_tab_query(&mut self, root: &mut RenderRoot, field: Handle<TextEditor>) {
        field.edit(root, |mut editor| TextEditor::reset_text(&mut editor, ""));
        self.set_plugin_tab_query(root, String::new());
        root.focus_on(Some(field.id()));
    }

    fn set_plugin_tab_query(&mut self, root: &mut RenderRoot, query: String) -> bool {
        let Some(tab) = self.tabs.active().plugin_tab().cloned() else {
            return false;
        };
        let placeholder = self
            .plugin_tab_page
            .as_ref()
            .and_then(|page| page.placeholder);
        let changed = tab.query != query;
        if changed && let Some(page_tab) = self.tabs.active_mut_plugin_tab() {
            page_tab.query = query.clone();
        }
        if let Some(placeholder) = placeholder {
            placeholder.edit(root, |mut shown| {
                Placeholder::set_empty(&mut shown, query.is_empty())
            });
        }
        if changed {
            self.refresh_plugin_tab(root);
        }
        changed
    }

    fn activate_first_plugin_tab_hit(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some(hit) = self.plugin_tab_page.as_ref().and_then(|page| {
            page.hits
                .iter()
                .find(|hit| {
                    hit.id.starts_with("open:")
                        || hit.id.starts_with("command:")
                        || hit.id.starts_with("task:")
                })
                .map(|hit| hit.id.clone())
        }) else {
            return Outcome::default();
        };
        self.activate_plugin_tab_hit(root, &hit)
    }

    pub(in crate::app) fn activate_plugin_tab_hit(
        &mut self,
        root: &mut RenderRoot,
        hit: &str,
    ) -> Outcome {
        let outcome = self.open_plugin_hit(root, hit, None);
        if self.plugin_tab_active() {
            self.refresh_plugin_tab(root);
        }
        outcome
    }

    pub(in crate::app) fn on_plugin_tab_action(
        &mut self,
        root: &mut RenderRoot,
        id: WidgetId,
        action: &masonry::core::ErasedAction,
    ) -> Option<Outcome> {
        if !self.plugin_tab_active() {
            return None;
        }
        let (field, clear) = self
            .plugin_tab_page
            .as_ref()
            .map(|page| (page.field, page.clear))
            .unwrap_or((None, None));
        if let Some(field) = field {
            if id == field.id() {
                match action.downcast_ref::<TextAction>() {
                    Some(TextAction::Changed(text)) => {
                        self.set_plugin_tab_query(root, text.clone());
                    }
                    Some(TextAction::Entered(text)) => {
                        self.set_plugin_tab_query(root, text.clone());
                        return Some(self.activate_first_plugin_tab_hit(root));
                    }
                    Some(TextAction::Cancelled) => self.clear_plugin_tab_query(root, field),
                    _ => {}
                }
                return Some(Outcome::default());
            }
            if clear.is_some_and(|clear| clear.id() == id)
                && action
                    .downcast_ref::<crate::ui::widgets::Pressed>()
                    .is_some()
            {
                self.clear_plugin_tab_query(root, field);
                return Some(Outcome::default());
            }
        }
        if let Some(PluginViewAction::Hit(hit)) = action.downcast_ref::<PluginViewAction>() {
            return Some(self.activate_plugin_tab_hit(root, hit));
        }
        if action.downcast_ref::<PluginViewAction>().is_some() {
            return Some(Outcome::default());
        }
        None
    }
}
