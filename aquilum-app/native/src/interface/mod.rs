mod graph;
mod update;
mod metadata;
mod screen;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ui::editor::FocusScope;
use crate::ui::note::{FOCUS_NAV_OPACITY_DEFAULT, FOCUS_NAV_OPACITY_MAX, FOCUS_NAV_OPACITY_MIN};

pub use graph::GraphPrefs;
pub use screen::{Screen, WidthClass, drawer_width};

pub const MIN_SCALE: f64 = 0.7;
pub const MAX_SCALE: f64 = 1.5;
pub const SCALE_STEP: f64 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Sidebar,
    Panel,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Widths {
    sidebar: Option<f64>,
    panel: Option<f64>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct State {
    scale: f64,
    sidebar_open: bool,
    right_open: bool,
    widths: Widths,
    panel_mode: Option<String>,
    analysis_method: Option<String>,
    settings_section: Option<String>,
    metadata_expanded: Vec<String>,
    recent_loose: Vec<PathBuf>,
    bookmarks: Vec<PathBuf>,
    focus_mode: bool,
    focus_outline: bool,
    focus_map: bool,
    focus_nav_opacity: f64,
    focus_scope: String,
    wide: bool,
    graph: GraphPrefs,
    graph_positions: BTreeMap<String, [f32; 2]>,
    dismissed_update: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        State {
            scale: 1.0,
            sidebar_open: true,
            right_open: true,
            widths: Widths::default(),
            panel_mode: None,
            analysis_method: None,
            settings_section: None,
            metadata_expanded: Vec::new(),
            recent_loose: Vec::new(),
            bookmarks: Vec::new(),
            focus_mode: false,
            focus_outline: true,
            focus_map: true,
            focus_nav_opacity: FOCUS_NAV_OPACITY_DEFAULT,
            focus_scope: String::new(),
            wide: false,
            graph: GraphPrefs::default(),
            graph_positions: BTreeMap::new(),
            dismissed_update: None,
        }
    }
}

pub struct Interface {
    path: PathBuf,
    state: State,
    screen: Screen,
}

impl Interface {
    #[cfg(test)]
    pub fn load(data_dir: &Path) -> Self {
        Self::load_keyed(data_dir, crate::session::DEFAULT_WINDOW_ID)
    }

    /// Window geometry and panel layout are per window. The first window keeps
    /// `interface.json`; later windows start from it and then save to
    /// `interface-<key>.json`, so two windows never overwrite each other's state.
    pub fn load_keyed(data_dir: &Path, key: &str) -> Self {
        let shared = data_dir.join("interface.json");
        let (path, state) = if key == crate::session::DEFAULT_WINDOW_ID {
            let path = shared.clone();
            let state = crate::state_file::load::<State>(&path);
            (path, state)
        } else {
            let path = data_dir.join(format!("interface-{key}.json"));
            let state = crate::state_file::load::<State>(&path).or_else(|| crate::state_file::load::<State>(&shared));
            (path, state)
        };
        let mut state = state.unwrap_or_default();
        if !(MIN_SCALE..=MAX_SCALE).contains(&state.scale) {
            state.scale = 1.0;
        }
        state.focus_nav_opacity = normalize_opacity(state.focus_nav_opacity);
        Interface { path, state, screen: Screen::default() }
    }

    pub fn right_open(&self) -> bool {
        self.state.right_open
    }

    pub fn set_right_open(&mut self, open: bool) {
        self.state.right_open = open;
        self.save();
    }

    pub fn panel_mode(&self) -> Option<&str> {
        self.state.panel_mode.as_deref()
    }

    pub fn set_panel_mode(&mut self, mode: &str) {
        self.state.panel_mode = Some(mode.to_owned());
        self.save();
    }

    pub fn analysis_method(&self) -> Option<&str> {
        self.state.analysis_method.as_deref()
    }

    pub fn set_analysis_method(&mut self, method: &str) {
        self.state.analysis_method = Some(method.to_owned());
        self.save();
    }

    pub fn settings_section(&self) -> Option<&str> {
        self.state.settings_section.as_deref()
    }

    pub fn set_settings_section(&mut self, section: &str) {
        if self.state.settings_section.as_deref() != Some(section) {
            self.state.settings_section = Some(section.to_owned());
            self.save();
        }
    }

    pub fn scale(&self) -> f64 {
        self.state.scale
    }

    pub fn recent_loose(&self) -> &[PathBuf] {
        &self.state.recent_loose
    }

    pub fn remember_loose(&mut self, path: &Path) {
        let kept: Vec<PathBuf> = self.state.recent_loose.iter().filter(|known| known.as_path() != path).cloned().collect();
        self.state.recent_loose.clear();
        self.state.recent_loose.push(path.to_path_buf());
        self.state.recent_loose.extend(kept.into_iter().take(7));
        self.save();
    }

    pub fn set_scale(&mut self, scale: f64) -> bool {
        let next = ((scale * 100.0).round() / 100.0).clamp(MIN_SCALE, MAX_SCALE);
        if next == self.state.scale {
            return false;
        }
        self.state.scale = next;
        self.save();
        true
    }

    pub fn sidebar_open(&self) -> bool {
        self.state.sidebar_open
    }

    pub fn set_sidebar_open(&mut self, open: bool) {
        self.state.sidebar_open = open;
        self.save();
    }

    pub fn focus_mode(&self) -> bool {
        self.state.focus_mode && !self.screen.compact
    }

    pub fn set_focus_mode(&mut self, focus: bool) {
        self.state.focus_mode = focus;
        self.save();
    }

    pub fn focus_outline(&self) -> bool {
        self.state.focus_outline
    }

    pub fn set_focus_outline(&mut self, show: bool) {
        self.state.focus_outline = show;
        self.save();
    }

    pub fn focus_map(&self) -> bool {
        self.state.focus_map
    }

    pub fn set_focus_map(&mut self, show: bool) {
        self.state.focus_map = show;
        self.save();
    }

    pub fn focus_scope(&self) -> FocusScope {
        FocusScope::from_key(&self.state.focus_scope)
    }

    pub fn set_focus_scope(&mut self, scope: FocusScope) {
        let key = scope.key();
        if self.state.focus_scope != key {
            self.state.focus_scope = key.to_owned();
            self.save();
        }
    }

    pub fn focus_nav_opacity(&self) -> f64 {
        self.state.focus_nav_opacity
    }

    #[cfg(test)]
    pub fn set_focus_nav_opacity(&mut self, opacity: f64) {
        let opacity = normalize_opacity(opacity);
        if opacity != self.state.focus_nav_opacity {
            self.state.focus_nav_opacity = opacity;
            self.save();
        }
    }

    pub fn wide(&self) -> bool {
        self.state.wide
    }

    pub fn set_wide(&mut self, wide: bool) {
        self.state.wide = wide;
        self.save();
    }

    pub fn width(&self, side: Side) -> Option<f64> {
        let widths = &self.state.widths;
        match side {
            Side::Sidebar => widths.sidebar,
            Side::Panel => widths.panel,
        }
        .filter(|width| width.is_finite() && *width > 0.0)
    }

    pub fn set_width(&mut self, side: Side, width: Option<f64>) {
        let widths = &mut self.state.widths;
        *match side {
            Side::Sidebar => &mut widths.sidebar,
            Side::Panel => &mut widths.panel,
        } = width;
        self.save();
    }

    fn save(&self) {
        let (path, state) = (self.path.clone(), self.state.clone());
        crate::disk::run(move || crate::state_file::save(&path, &state, "состояние интерфейса"));
    }
}

fn normalize_opacity(opacity: f64) -> f64 {
    if opacity.is_finite() {
        opacity.clamp(FOCUS_NAV_OPACITY_MIN, FOCUS_NAV_OPACITY_MAX)
    } else {
        FOCUS_NAV_OPACITY_DEFAULT
    }
}
