use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use masonry::core::{NewWidget, Widget, WidgetMut, WidgetPod};
use masonry::kurbo::{Rect, Size};

use crate::i18n::t;
use crate::ui::text::Line;
use crate::ui::widgets::{ControlSize, TextButton, Variant};
use super::{Display, GraphView, NoticeAction, Status};
use crate::graph::Graph;
use crate::graph::camera::Camera;

impl GraphView {
    #[cfg(test)]
    pub fn new(graph: Option<Arc<Graph>>, status: Status, display: Display, camera: Option<(f64, f64, f64)>, settings: Option<[NewWidget<dyn Widget>; 2]>) -> NewWidget<Self> {
        Self::new_restored(graph, status, display, HashMap::new(), camera, settings)
    }

    pub fn new_restored(
        graph: Option<Arc<Graph>>,
        status: Status,
        display: Display,
        moved: HashMap<String, [f32; 2]>,
        camera: Option<(f64, f64, f64)>,
        settings: Option<[NewWidget<dyn Widget>; 2]>,
    ) -> NewWidget<Self> {
        NewWidget::new(Self::build_restored(graph, status, display, moved, camera, settings.map(|pods| pods.map(NewWidget::to_pod))))
    }

    pub(super) fn notice_action(&self) -> Option<NoticeAction> {
        match &self.status {
            Status::Failed(_) => Some(NoticeAction::Retry),
            Status::NoWorkspace | Status::Loading => None,
            Status::Ready => (self.graph.as_ref().is_some_and(|graph| graph.len() > 0) && self.visible == 0).then_some(NoticeAction::ShowAll),
        }
    }

    pub(super) fn notice_label(&self) -> Option<String> {
        self.notice_action().map(|action| match action {
            NoticeAction::Retry => t("graph.retry"),
            NoticeAction::ShowAll => t("graph.showAll"),
        })
    }

    pub(super) fn sync_notice_button(this: &mut WidgetMut<'_, Self>) {
        let Some(label) = this.widget.notice_label() else { return };
        let mut button = this.ctx.get_mut(&mut this.widget.notice_button);
        TextButton::set_label(&mut button, &label);
    }

    fn notice_button(label: String) -> WidgetPod<TextButton> {
        NewWidget::new(TextButton::new(label, Variant::Primary).size(ControlSize::S)).to_pod()
    }

    #[cfg(test)]
    pub(super) fn build(graph: Option<Arc<Graph>>, status: Status, display: Display, camera: Option<(f64, f64, f64)>, settings: Option<[WidgetPod<dyn Widget>; 2]>) -> Self {
        Self::build_restored(graph, status, display, HashMap::new(), camera, settings)
    }

    fn build_restored(
        graph: Option<Arc<Graph>>,
        status: Status,
        display: Display,
        moved: HashMap<String, [f32; 2]>,
        camera: Option<(f64, f64, f64)>,
        settings: Option<[WidgetPod<dyn Widget>; 2]>,
    ) -> Self {
        let mut view = GraphView {
            graph: None,
            positions: Vec::new(),
            morph: None,
            camera: Camera::default(),
            stored: camera,
            display,
            status,
            size: Size::ZERO,
            fitted: false,
            marks: Vec::new(),
            intensity: Vec::new(),
            lit: Vec::new(),
            moving: Vec::new(),
            dimming: 0.0,
            dimming_target: 0.0,
            reveal: Vec::new(),
            revealing: false,
            visible: 0,
            hovered: None,
            pointer: None,
            drag: None,
            moved,
            dragged: HashSet::new(),
            fades: HashMap::new(),
            shown_labels: Vec::new(),
            labels: HashMap::new(),
            sprites: HashMap::new(),
            sprite_scale: 0.0,
            moved_at: None,
            status_lines: Vec::new(),
            notice: [Line::default(), Line::default()],
            action_rect: None,
            notice_button: Self::notice_button(t("graph.retry")),
            settings,
            panel: Rect::ZERO,
            animating: false,
            scale_factor: 1.0,
            surfaces: crate::render::Surfaces::default(),
            screen: Vec::new(),
        };
        if let Some(graph) = graph {
            view.adopt(graph, false);
        }
        if let Some(label) = view.notice_label() {
            view.notice_button = Self::notice_button(label);
        }
        view
    }

    fn adopt(&mut self, graph: Arc<Graph>, keep: bool) {
        let morphs = keep && self.graph.as_ref().is_some_and(|g| g.len() == graph.len()) && graph.len() <= 100_000;
        let previous = std::mem::take(&mut self.positions);
        self.positions = if morphs { previous.clone() } else { graph.positions.clone() };
        self.dragged.clear();
        if !self.moved.is_empty() {
            let known: HashSet<String> = graph.paths.iter().cloned().collect();
            self.moved.retain(|path, _| known.contains(path));
            for (index, path) in graph.paths.iter().enumerate() {
                if let Some(&position) = self.moved.get(path) {
                    self.positions[index] = position;
                    self.dragged.insert(index);
                }
            }
        }
        self.morph = morphs.then_some((previous, 0.0));
        let count = graph.len();
        self.marks = vec![0; count];
        self.intensity = vec![0.0; count];
        self.lit.clear();
        self.moving.clear();
        self.dimming = 0.0;
        self.dimming_target = 0.0;
        self.hovered = None;
        self.fades.clear();
        self.shown_labels.clear();
        self.labels.clear();
        self.sprites.clear();
        self.reveal = (0..count).map(|n| if self.shown(&graph, n) { 1.0 } else { 0.0 }).collect();
        self.visible = self.reveal.iter().filter(|&&r| r > 0.0).count();
        self.revealing = false;
        self.fitted = keep && self.fitted;
        self.graph = Some(graph);
        self.status = Status::Ready;
        self.animating = true;
    }

    #[cfg(test)]
    pub fn retained(&self) -> (usize, usize) {
        (self.sprites.len(), self.surfaces.pool_len())
    }

    #[cfg(test)]
    pub(crate) fn moved_position(&self, path: &str) -> Option<[f32; 2]> {
        self.moved.get(path).copied()
    }

    #[cfg(test)]
    pub(crate) fn paths(&self) -> Vec<String> {
        self.graph.as_ref().map(|graph| graph.paths.clone()).unwrap_or_default()
    }

    pub fn reset_positions(mut this: WidgetMut<'_, Self>) {
        let Some(graph) = this.widget.graph.as_ref() else { return };
        this.widget.positions = graph.positions.clone();
        this.widget.moved.clear();
        this.widget.dragged.clear();
        this.widget.morph = None;
        this.widget.glide();
        this.widget.animating = true;
        this.ctx.request_anim_frame();
    }

    pub fn drop_frames(this: &mut WidgetMut<'_, Self>) {
        this.widget.surfaces = crate::render::Surfaces::default();
        this.widget.sprites.clear();
        this.ctx.request_paint_only();
        this.ctx.request_anim_frame();
    }

    pub fn set_graph(this: &mut WidgetMut<'_, Self>, graph: Arc<Graph>, keep: bool) {
        this.widget.adopt(graph, keep);
        Self::sync_notice_button(this);
        this.ctx.request_layout();
        this.ctx.request_anim_frame();
    }

    pub fn set_status(this: &mut WidgetMut<'_, Self>, status: Status) {
        this.widget.status = status;
        Self::sync_notice_button(this);
        this.ctx.request_layout();
    }

    pub fn set_display(this: &mut WidgetMut<'_, Self>, display: Display) {
        let current = this.widget.display;
        if current == display {
            return;
        }
        this.widget.display = display;
        if display.panel != current.panel {
            this.ctx.request_layout();
        }
        if display.spread != current.spread {
            this.widget.camera.rescale_world(display.spread / current.spread);
        }
        if display.created_from != current.created_from
            && let Some(graph) = this.widget.graph.clone()
        {
            this.widget.visible = (0..graph.len()).filter(|&n| this.widget.shown(&graph, n)).count();
            this.widget.revealing = true;
        }
        if display.depth != current.depth {
            this.widget.relight();
        }
        if !display.labels {
            this.widget.fades.clear();
            this.widget.shown_labels.clear();
        }
        Self::sync_notice_button(this);
        this.widget.animating = true;
        this.ctx.request_anim_frame();
    }
}
