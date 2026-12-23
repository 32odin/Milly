use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use masonry::core::{BrushIndex, EventCtx, PaintCtx, PointerEvent, PointerScrollEvent, ScrollDelta, Widget, WidgetPod, render_text};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Point, Rect, RoundedRect, Size, Vec2};
use masonry::parley::{FontContext, Layout, LayoutContext, StyleProperty};
use masonry::peniko::ImageBrush;

use super::text::{Line, Style};
use super::theme;
use super::tokens::{number, size};
use crate::graph::camera::{Camera, approach};
use crate::graph::raster::{self, Sprite, Stamp};
use crate::graph::{self, Graph};
use crate::i18n::{plural, t_with};

mod animate;
mod input;
mod labels;
mod overlay;
mod scene;
mod state;
#[cfg(test)]
mod tests;
mod view;
mod widget;

use labels::Label;

const LABEL_GAP: f64 = crate::ui::tokens::size::SPACE_4;
const FADE: f64 = crate::ui::motion::FAST;
const SETTLED: f64 = 0.02;
const SETTINGS_WIDTH: f64 = crate::ui::tokens::size::GRAPH_SETTINGS_WIDTH;
pub const PANEL_PADDING: f64 = crate::ui::tokens::size::SPACE_16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heat {
    None,
    Modified,
    Created,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    pub node_size: f64,
    pub spread: f64,
    pub depth: usize,
    pub labels: bool,
    pub heat: Heat,
    pub created_from: f64,
    pub panel: bool,
}

impl Default for Display {
    fn default() -> Self {
        Display { node_size: 1.0, spread: 1.0, depth: 1, labels: true, heat: Heat::None, created_from: f64::NEG_INFINITY, panel: true }
    }
}

#[derive(Debug)]
pub enum GraphAction {
    Open(String),
    Camera(f64, f64, f64),
    Moved(HashMap<String, [f32; 2]>),
    ShowAll,
    Retry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoticeAction {
    Retry,
    ShowAll,
}

pub enum Status {
    Loading,
    Ready,
    Failed(String),
    NoWorkspace,
}

struct Drag {
    last: Point,
    travelled: f64,
    slop: f64,
    node: Option<usize>,
}

impl Drag {
    fn panning(&self) -> bool {
        self.travelled > self.slop
    }
}

pub struct GraphView {
    graph: Option<Arc<Graph>>,
    positions: Vec<[f32; 2]>,
    morph: Option<(Vec<[f32; 2]>, f64)>,
    camera: Camera,
    stored: Option<(f64, f64, f64)>,
    display: Display,
    status: Status,
    size: Size,
    fitted: bool,
    marks: Vec<u8>,
    intensity: Vec<f32>,
    lit: Vec<usize>,
    moving: Vec<usize>,
    dimming: f64,
    dimming_target: f64,
    reveal: Vec<f32>,
    revealing: bool,
    visible: usize,
    hovered: Option<usize>,
    pointer: Option<Point>,
    drag: Option<Drag>,
    /// Positions moved by dragging, keyed by note path so a graph refresh keeps them.
    moved: HashMap<String, [f32; 2]>,
    dragged: HashSet<usize>,
    fades: HashMap<usize, f64>,
    shown_labels: Vec<(usize, f64, bool)>,
    labels: HashMap<usize, Label>,
    sprites: HashMap<usize, Sprite>,
    sprite_scale: f64,
    moved_at: Option<Instant>,
    status_lines: Vec<Line>,
    notice: [Line; 2],
    pub(super) action_rect: Option<Rect>,
    notice_button: WidgetPod<super::widgets::TextButton>,
    settings: Option<[WidgetPod<dyn Widget>; 2]>,
    panel: Rect,
    animating: bool,
    scale_factor: f64,
    surfaces: crate::render::Surfaces,
    screen: Vec<[f32; 2]>,
}
