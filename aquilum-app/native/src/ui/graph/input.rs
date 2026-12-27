use super::*;
use crate::ui::keymap::gesture::{PINCH_ZOOM, WHEEL_ZOOM};
use crate::ui::keymap::pointer;

impl GraphView {
    pub(super) fn pointer(&mut self, ctx: &mut EventCtx<'_>, event: &PointerEvent) {
        if self.graph.is_none() {
            return;
        }
        let in_panel = |p: Point| self.settings.is_some() && self.panel.contains(p);
        let in_button = |p: Point| self.action_rect.is_some_and(|r| r.contains(p));
        let in_control = |p: Point| in_panel(p) || in_button(p);
        match event {
            PointerEvent::Down(down) if pointer::press(down.button) => {
                let p = ctx.local_position(down.state.position);
                if in_control(p) {
                    return;
                }
                if down.state.count == 2 {
                    self.glide();
                    ctx.request_anim_frame();
                    return;
                }
                let node = self.node_at(p);
                self.drag = Some(Drag { last: p, travelled: 0.0, slop: pointer::drag_slop(down.pointer.pointer_type), node });
                ctx.capture_pointer();
            }
            PointerEvent::Move(update) => {
                let p = ctx.local_position(update.current.position);
                if let Some(drag) = &mut self.drag {
                    let delta = p - drag.last;
                    drag.last = p;
                    drag.travelled += delta.x.abs() + delta.y.abs();
                    let panning = drag.panning();
                    let node = drag.node;
                    if panning {
                        if let Some(node) = node {
                            self.drag_node(node, delta);
                        } else {
                            self.camera.pan_by(delta.x, delta.y);
                            self.hover(None);
                            self.moved();
                        }
                        ctx.request_anim_frame();
                    }
                    return;
                }
                if update.pointer.pointer_type == masonry::core::PointerType::Touch {
                    return;
                }
                if in_control(p) {
                    self.pointer = None;
                    if self.hover(None) {
                        ctx.request_anim_frame();
                    }
                    return;
                }
                self.pointer = Some(p);
                if self.hover(self.node_at(p)) {
                    ctx.request_anim_frame();
                }
            }
            PointerEvent::Up(up) => {
                let Some(drag) = self.drag.take() else { return };
                if drag.panning() {
                    if drag.node.is_some() {
                        ctx.submit_action::<GraphAction>(GraphAction::Moved(self.moved.clone()));
                    }
                    return;
                }
                if let Some(node) = self.node_at(ctx.local_position(up.state.position))
                    && let Some(path) = self.graph.as_ref().map(|g| g.paths[node].clone())
                {
                    ctx.submit_action::<GraphAction>(GraphAction::Open(path));
                }
            }
            PointerEvent::Leave(_) => {
                self.pointer = None;
                if self.drag.is_none() && self.hover(None) {
                    ctx.request_anim_frame();
                }
            }
            PointerEvent::Scroll(PointerScrollEvent { delta, state, .. }) => {
                let p = ctx.local_position(state.position);
                if in_control(p) {
                    return;
                }
                let (cx, cy) = (p.x - self.size.width / 2.0, p.y - self.size.height / 2.0);
                let scale = ctx.scale_factor().max(0.1);
                match delta {
                    ScrollDelta::LineDelta(_, y) => self.camera.zoom_by((f64::from(*y) * WHEEL_ZOOM).exp(), cx, cy),
                    ScrollDelta::PixelDelta(_) if pointer::zoom(state.modifiers) => self.camera.zoom_by((crate::ui::scroll::pixels(delta, scale, 0.0).y * PINCH_ZOOM).exp(), cx, cy),
                    ScrollDelta::PixelDelta(_) => {
                        let d = crate::ui::scroll::pixels(delta, scale, 0.0);
                        self.camera.pan_by(d.x, d.y);
                    }
                    _ => return,
                }
                self.moved();
                ctx.request_anim_frame();
                ctx.set_handled();
            }
            PointerEvent::Gesture(gesture) => {
                if let masonry::core::PointerGesture::Pinch(delta) = gesture.gesture {
                    let p = ctx.local_position(gesture.state.position);
                    if in_control(p) {
                        return;
                    }
                    self.camera.zoom_by((1.0 + f64::from(delta)).max(0.01), p.x - self.size.width / 2.0, p.y - self.size.height / 2.0);
                    self.moved();
                    ctx.request_anim_frame();
                    ctx.set_handled();
                }
            }
            _ => {}
        }
    }

    fn drag_node(&mut self, node: usize, delta: Vec2) {
        let spread = self.display.spread;
        let per_unit = self.camera.scale * spread;
        if per_unit <= 1e-9 {
            return;
        }
        let Some(graph) = self.graph.clone() else { return };
        let full = [(delta.x / per_unit) as f32, -(delta.y / per_unit) as f32];
        // Dragging a node pulls nearby connected nodes with a decaying
        // influence, so neighbours follow like an elastic graph instead of
        // staying frozen or moving rigidly as one block.
        const PULL: f32 = 0.28;
        const DEPTH: usize = 2;
        let mut seen = HashSet::from([node]);
        let mut queue = std::collections::VecDeque::from([(node, 1.0f32, 0usize)]);
        self.apply_drag(node, full, &graph);
        while let Some((source, influence, depth)) = queue.pop_front() {
            if depth >= DEPTH {
                continue;
            }
            for &target in graph.neighbors(source) {
                let target = target as usize;
                if target >= self.positions.len() || !seen.insert(target) {
                    continue;
                }
                let next = influence * PULL;
                self.apply_drag(target, [full[0] * next, full[1] * next], &graph);
                queue.push_back((target, next, depth + 1));
            }
        }
        self.animating = true;
    }

    fn apply_drag(&mut self, node: usize, step: [f32; 2], graph: &Graph) {
        let position = &mut self.positions[node];
        position[0] += step[0];
        position[1] += step[1];
        let position = *position;
        self.dragged.insert(node);
        if let Some(path) = graph.paths.get(node) {
            self.moved.insert(path.clone(), position);
        }
    }
}
