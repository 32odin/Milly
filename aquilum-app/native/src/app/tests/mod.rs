mod adaptive;
mod vault_safety;
mod vault_trust;
mod damage;
mod dataview_scroll;
mod dialogs;
mod dictation;
mod dictation_away;
mod dictation_place;
mod external;
mod extensions;
mod feed;
mod focus_mode;
mod focus_nav;
mod folder_colors;
mod goto;
mod graph;
mod graph_reset;
mod harness;
mod keys;
mod mcp;
mod menu_keys;
#[cfg(feature = "memory-probe")]
mod memory;
mod misc;
mod navigation;
mod notices;
mod notes;
mod open_file;
mod palette;
mod panels;
mod plugin_tabs;
mod plugins;
mod plugins_gating;
mod perf;
mod reader;
mod replace_folder;
mod snapshots;
mod sync_snapshot;
mod syncthing;
mod support;
mod tab_list;
mod templates;
mod text_files;
mod tree_files;
mod tree_menu;
mod tree_filter;
mod tree_focus;
mod tree_keys;
mod tree_pins;
mod tree_toolbar;
mod updater;
mod whats_new;
mod wide;
mod wiki;
mod window_drag;
mod windows;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use aquilum_core::settings::models::AppConfig;
use masonry::app::{RenderRoot, RenderRootOptions, RenderRootSignal, WindowSizePolicy};
use masonry::core::keyboard::{Code, Key, KeyState, Location, Modifiers, NamedKey};
use masonry::core::{KeyboardEvent, PointerButton, PointerButtonEvent, PointerEvent, PointerInfo, PointerState, TextEvent};
use masonry::dpi::{PhysicalPosition, PhysicalSize};
use masonry::kurbo::Size;

use super::{App, Outcome, Popup};
use crate::ui::settings::schema::Section;
use crate::ui::theme;
use crate::workspace::Workspace;
use crate::test_dir::{MOUSE, TOUCH, moved, pointer_at, primary};
use support::*;

const W: u32 = 1000;
const H: u32 = 600;

fn bench_size() -> Option<(u32, u32)> {
    let size = std::env::var("AQUILUM_BENCH_SIZE").ok()?;
    let (w, h) = size.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

struct Harness {
    app: App,
    root: RenderRoot,
    signals: Rc<RefCell<Vec<RenderRootSignal>>>,
    vault: tempfile::TempDir,
    copied: Option<String>,
    _data: tempfile::TempDir,
    _theme: std::sync::MutexGuard<'static, ()>,
}
