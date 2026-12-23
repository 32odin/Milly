use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Interface;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GraphPrefs {
    pub node_size: f64,
    pub spread: f64,
    pub highlight_depth: usize,
    pub labels: bool,
    pub heatmap_axis: u8,
    pub panel: bool,
}

impl Default for GraphPrefs {
    fn default() -> Self {
        GraphPrefs { node_size: 1.0, spread: 1.0, highlight_depth: 1, labels: true, heatmap_axis: 0, panel: true }
    }
}

impl Interface {
    pub fn graph(&self) -> GraphPrefs {
        self.state.graph
    }

    pub fn set_graph(&mut self, prefs: GraphPrefs) {
        if self.state.graph != prefs {
            self.state.graph = prefs;
            self.save();
        }
    }

    pub fn graph_positions(&self) -> &BTreeMap<String, [f32; 2]> {
        &self.state.graph_positions
    }

    pub fn remember_graph_positions(&mut self, positions: impl IntoIterator<Item = (String, [f32; 2])>) {
        let mut changed = false;
        for (path, position) in positions {
            if self.state.graph_positions.get(&path).is_none_or(|old| *old != position) {
                self.state.graph_positions.insert(path, position);
                changed = true;
            }
        }
        if changed {
            self.save();
        }
    }

    pub fn forget_graph_positions<'a>(&mut self, paths: impl IntoIterator<Item = &'a str>) {
        let mut changed = false;
        for path in paths {
            changed |= self.state.graph_positions.remove(path).is_some();
        }
        if changed {
            self.save();
        }
    }
}
