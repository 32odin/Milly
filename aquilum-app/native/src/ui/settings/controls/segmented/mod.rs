mod paint;

use super::*;

pub struct Segmented {
    options: Vec<String>,
    selected: usize,
    hovered: Option<usize>,
    lines: Vec<text::Line>,
    rects: Vec<Rect>,
    shown: f64,
    option_nodes: Vec<masonry::accesskit::NodeId>,
}

pub(super) const SEGMENT_PAD: f64 = size::SPACE_4;
pub(super) const SEGMENT_GAP: f64 = size::SPACE_2;
pub(super) const SEGMENT_HEIGHT: f64 = size::SIZE_24;

impl Segmented {
    pub fn new(options: Vec<String>, selected: usize) -> NewWidget<Self> {
        let lines = options.iter().map(|_| text::Line::default()).collect();
        let option_nodes = (0..options.len()).map(|_| AccessCtx::next_node_id()).collect();
        NewWidget::new(Segmented {
            options,
            selected,
            hovered: None,
            lines,
            rects: Vec::new(),
            shown: selected as f64,
            option_nodes,
        })
    }

    pub fn set(this: &mut WidgetMut<'_, Self>, selected: usize) {
        if selected < this.widget.options.len() && this.widget.selected != selected {
            this.widget.selected = selected;
            this.ctx.request_anim_frame();
            this.ctx.request_paint_only();
            this.ctx.request_accessibility_update();
        }
    }

    pub fn travel(&self) -> f64 {
        self.shown
    }

    pub fn resume(this: &mut WidgetMut<'_, Self>, travel: f64) {
        this.widget.shown = travel;
        if travel != this.widget.selected as f64 {
            this.ctx.request_anim_frame();
            this.ctx.request_paint_only();
        }
    }

    fn style() -> text::Style {
        text::Style::ui(size::SIZE_20)
    }

    fn segment_height() -> f64 {
        (ControlSize::S.fit().height() - SEGMENT_PAD * 2.0).max(SEGMENT_HEIGHT)
    }

    fn naturals(&mut self, fcx: &mut masonry::parley::FontContext, lcx: &mut masonry::parley::LayoutContext<masonry::core::BrushIndex>) -> Vec<f64> {
        self.lines.iter_mut().zip(&self.options).map(|(line, o)| line.width(fcx, lcx, o, Self::style()).ceil() + size::PADDING_XS * 2.0).collect()
    }

    fn total(widths: &[f64]) -> f64 {
        widths.iter().sum::<f64>() + SEGMENT_GAP * widths.len().saturating_sub(1) as f64 + SEGMENT_PAD * 2.0
    }

    fn segment_at(&self, p: Point) -> Option<usize> {
        self.rects.iter().position(|r| r.inflate(SEGMENT_GAP / 2.0, SEGMENT_PAD).contains(p))
    }

    fn choose(&mut self, ctx: &mut EventCtx<'_>, index: usize) {
        if !ctx.is_disabled() && index != self.selected && index < self.options.len() {
            self.selected = index;
            ctx.request_anim_frame();
            ctx.request_paint_only();
            ctx.request_accessibility_update();
            ctx.submit_action::<Changed>(Changed::Choice(index));
        }
    }

    fn indicator(&self) -> Option<Rect> {
        let last = self.rects.len().checked_sub(1)?;
        let at = self.shown.clamp(0.0, last as f64);
        let (i, t) = (at.floor() as usize, at.fract());
        let (a, b) = (self.rects[i], self.rects[(i + 1).min(last)]);
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Some(Rect::new(mix(a.x0, b.x0), a.y0, mix(a.x1, b.x1), a.y1))
    }
}

impl Widget for Segmented {
    type Action = Changed;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if ctx.is_disabled() {
            return;
        }
        match event {
            PointerEvent::Move(update) => {
                let hovered = self.segment_at(ctx.local_position(update.current.position));
                if hovered != self.hovered {
                    self.hovered = hovered;
                    ctx.request_paint_only();
                }
            }
            PointerEvent::Leave(_) => {
                self.hovered = None;
                ctx.request_paint_only();
            }
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                if let Some(index) = self.segment_at(ctx.local_position(e.state.position)) {
                    self.choose(ctx, index);
                    ctx.set_handled();
                }
            }
            _ => {}
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &masonry::core::TextEvent) {
        use crate::ui::keymap::{self, Command, Scope};
        if ctx.is_disabled() {
            return;
        }
        let last = self.options.len().saturating_sub(1);
        let index = match keymap::pressed(&[Scope::Choice], event) {
            Some(Command::Decrease) => self.selected.saturating_sub(1),
            Some(Command::Increase) => (self.selected + 1).min(last),
            Some(Command::First) => 0,
            Some(Command::Last) => last,
            _ => return,
        };
        self.choose(ctx, index);
        ctx.set_handled();
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, interval: u64) {
        let goal = self.selected as f64;
        // A zero-length first frame must not freeze the indicator, and the
        // gentle motion profile must still reach the "Мягкий"/"Soft" thumb.
        let seconds = (interval as f64 / 1e9).max(1.0 / 120.0);
        let step = motion::step(seconds, motion::MEDIUM).max(0.12).min(1.0);
        self.shown = motion::approach(self.shown, goal, step);
        ctx.request_paint_only();
        if self.shown != goal {
            ctx.request_anim_frame();
        }
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::FontsChanged => {
                self.lines.iter_mut().for_each(text::Line::clear);
                ctx.request_layout();
            }
            Update::FocusChanged(_) => ctx.request_paint_only(),
            _ => {}
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        match axis {
            Axis::Vertical => Length::px(Self::segment_height() + SEGMENT_PAD * 2.0),
            Axis::Horizontal => {
                let (fcx, lcx) = ctx.text_contexts();
                let natural = Self::total(&self.naturals(fcx, lcx));
                match len_req {
                    LenReq::FitContent(space) => Length::px(space.get().max(natural)),
                    _ => Length::px(natural),
                }
            }
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        let (fcx, lcx) = ctx.text_contexts();
        let natural = self.naturals(fcx, lcx);
        let extra = ((size.width - Self::total(&natural)) / natural.len().max(1) as f64).max(0.0);
        let mut left = SEGMENT_PAD;
        self.rects = natural
            .iter()
            .map(|w| {
                let rect = Rect::new(left, SEGMENT_PAD, left + w + extra, size.height - SEGMENT_PAD);
                left = rect.x1 + SEGMENT_GAP;
                rect
            })
            .collect();
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        if ctx.is_disabled() {
            let group = masonry::imaging::GroupRef::new().with_composite(masonry::imaging::Composite::new(
                masonry::peniko::BlendMode::default(),
                number::OPACITY_50 as f32,
            ));
            painter.with_group(group, |painter| self.draw(ctx, painter));
        } else {
            self.draw(ctx, painter);
        }
    }

    fn get_cursor(&self, ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if ctx.is_disabled() { CursorIcon::Default } else { CursorIcon::Pointer }
    }

    fn accessibility_role(&self) -> Role {
        Role::RadioGroup
    }

    fn accessibility(&mut self, ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        let disabled = ctx.is_disabled();
        node.set_children(self.option_nodes.clone());
        if let Some(option) = self.options.get(self.selected) {
            node.set_value(option.clone());
        }
        if disabled {
            node.set_disabled();
        }
        for (index, option) in self.options.iter().enumerate() {
            let Some(id) = self.option_nodes.get(index).copied() else { continue };
            let mut child = Node::new(Role::RadioButton);
            child.set_label(option.clone());
            child.set_toggled(if index == self.selected { Toggled::True } else { Toggled::False });
            if disabled {
                child.set_disabled();
            }
            if let Some(rect) = self.rects.get(index) {
                child.set_bounds(masonry::accesskit::Rect::new(rect.x0, rect.y0, rect.x1, rect.y1));
            }
            ctx.tree_update().nodes.push((id, child));
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

#[cfg(test)]
mod tests {
    use masonry::app::RenderRootSignal;
    use masonry::core::keyboard::{Key, Modifiers, NamedKey};
    use masonry::core::{NewWidget, WidgetId};
    use masonry::properties::types::CrossAxisAlignment;
    use masonry::widgets::Flex;

    use super::*;

    fn mount(widget: NewWidget<Segmented>) -> (masonry::app::RenderRoot, crate::test_dir::Signals, WidgetId) {
        let id = widget.id();
        let row = NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Start).with_fixed(widget));
        let (mut root, signals) = crate::test_dir::watched(row.erased(), 240, 48);
        let _ = root.redraw();
        (root, signals, id)
    }

    fn choices(signals: &crate::test_dir::Signals) -> Vec<usize> {
        std::mem::take(&mut *signals.borrow_mut())
            .into_iter()
            .filter_map(|signal| match signal {
                RenderRootSignal::Action(action, _) => action.downcast_ref::<Changed>().and_then(|changed| match changed {
                    Changed::Choice(index) => Some(*index),
                    _ => None,
                }),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn segmented_exposes_radio_group_options_to_accessibility() {
        let _theme = crate::ui::theme::test_lock();
        let active = Segmented::new(vec!["A".into(), "B".into(), "C".into()], 1);
        let id = active.id();
        let option_nodes = active.widget.option_nodes.clone();
        assert_eq!(option_nodes.len(), 3);
        let (mut root, _signals) = crate::test_dir::watched(active.erased(), 240, 48);
        root.handle_window_event(masonry::core::WindowEvent::EnableAccessTree);
        let (_, update) = root.redraw();
        let update = update.expect("accessibility tree update");
        let find = |node_id: masonry::accesskit::NodeId| {
            update.nodes.iter().find(|(id, _)| *id == node_id).map(|(_, node)| node).expect("accessibility node")
        };
        let group = find(id.into());
        assert_eq!(group.role(), Role::RadioGroup);
        let debug = format!("{group:?}");
        assert!(debug.contains(&format!("children: {option_nodes:?}")), "radio group children: {debug}");
        for (index, child_id) in option_nodes.iter().enumerate() {
            let child = find(*child_id);
            assert_eq!(child.role(), Role::RadioButton);
            let debug = format!("{child:?}");
            assert!(debug.contains(&format!("label: {:?}", ["A", "B", "C"][index])), "radio label: {debug}");
            let expected = if index == 1 { Toggled::True } else { Toggled::False };
            assert!(debug.contains(&format!("toggled: {expected:?}")), "radio selection: {debug}");
        }
    }

    #[test]
    fn gentle_motion_still_moves_the_indicator_to_the_last_option() {
        let _theme = crate::ui::theme::test_lock();
        crate::ui::motion::apply(true, "gentle");
        let active = Segmented::new(vec!["Crisp".into(), "Balanced".into(), "Soft".into()], 1);
        let id = active.id();
        let (mut root, _signals) = crate::test_dir::watched(active.erased(), 240, 48);
        let _ = root.redraw();
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        let last = Point::new(bounds.x1 - 20.0, bounds.center().y);
        let mut state = crate::test_dir::pointer_at(last.x, last.y, 1.0);
        state.buttons.insert(masonry::core::PointerButton::Primary);
        root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, state.clone()));
        root.handle_pointer_event(masonry::core::PointerEvent::Down(masonry::core::PointerButtonEvent {
            pointer: crate::test_dir::MOUSE,
            ..crate::test_dir::primary(state)
        }));
        for _ in 0..120 {
            root.handle_window_event(masonry::core::WindowEvent::AnimFrame(std::time::Duration::from_millis(16)));
            if root.get_widget(id).unwrap().downcast::<Segmented>().unwrap().inner().travel() == 2.0 {
                break;
            }
        }
        let shown = root.get_widget(id).unwrap().downcast::<Segmented>().unwrap().inner().travel();
        assert_eq!(shown, 2.0, "the thumb must reach the Soft option under gentle motion");
        crate::ui::motion::apply(true, "balanced");
    }

    #[test]
    fn segmented_choice_keys_work_and_disabled_controls_stay_inert() {
        let _theme = crate::ui::theme::test_lock();
        let active = Segmented::new(vec!["A".into(), "B".into(), "C".into()], 0);
        let id = active.id();
        let (mut root, signals, _) = mount(active);
        root.focus_on(Some(id));
        crate::test_dir::key(&mut root, Key::Named(NamedKey::ArrowRight), Modifiers::empty());
        let _ = root.redraw();
        assert_eq!(choices(&signals), [1]);
        crate::test_dir::key(&mut root, Key::Named(NamedKey::End), Modifiers::empty());
        let _ = root.redraw();
        assert_eq!(choices(&signals), [2]);

        let locked = Segmented::new(vec!["A".into(), "B".into()], 0).disabled(true);
        let id = locked.id();
        let (mut root, signals, _) = mount(locked);
        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), None, "a disabled segmented control took focus");
        crate::test_dir::key(&mut root, Key::Named(NamedKey::ArrowRight), Modifiers::empty());
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        let mut state = crate::test_dir::pointer_at(bounds.center().x, bounds.center().y, 1.0);
        root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, state.clone()));
        state.buttons.insert(masonry::core::PointerButton::Primary);
        root.handle_pointer_event(masonry::core::PointerEvent::Down(masonry::core::PointerButtonEvent {
            pointer: crate::test_dir::MOUSE,
            ..crate::test_dir::primary(state)
        }));
        let _ = root.redraw();
        assert!(choices(&signals).is_empty(), "a disabled segmented control emitted a choice");
    }
}
