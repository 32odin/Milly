pub mod backlinks;
pub mod book;
pub mod dialog;
pub mod dictation;
pub mod file_tree;
pub mod handle;
pub mod menu;
pub mod note;
pub mod editor;
pub mod scroll;
pub mod update;
pub mod notice;
pub mod search;
pub mod find;
pub mod settings;
pub mod style;
pub mod icons;
pub mod keymap;
pub mod text;
pub mod theme;
pub mod titlebar;
pub mod timer;
pub mod graph;
pub mod motion;
pub mod palette;
pub mod platform;
pub mod player;
pub mod plugin_view;
pub mod reader;
mod scene_paint;
pub mod viewer;
pub mod tokens;
pub mod widgets;
pub mod workspaces;
pub mod whats_new;

mod frame;
mod header;
pub(crate) mod new_tab;
mod rail;
mod shell;
mod sidebar;
#[cfg(test)]
mod lint;
#[cfg(test)]
pub(crate) mod snapshot;

use masonry::core::WidgetTag;

pub use header::{controls_width, panel_label};
pub use rail::{home_widget, sidebar_label};
pub use shell::{Chrome, Page, RootParts, root};

pub const ROOT_TAG: WidgetTag<widgets::Slot> = WidgetTag::named("root");

pub fn rescale(root: &mut masonry::app::RenderRoot, scale: f64) {
    let size = root.size();
    root.handle_window_event(masonry::core::WindowEvent::Rescale(scale));
    root.handle_window_event(masonry::core::WindowEvent::Resize(size));
}
