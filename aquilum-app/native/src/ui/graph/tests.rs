use super::*;
use masonry::core::keyboard::{Key, Modifiers, NamedKey};

fn synthetic(count: usize) -> Graph {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let side = (count as f64).sqrt() * 0.6;
    let mut positions: Vec<[f32; 2]> = Vec::with_capacity(count);
    let mut edges = Vec::new();
    for node in 0..count {
        if node % 50 == 0 {
            positions.push([(next() * side) as f32, (next() * side) as f32]);
            continue;
        }
        let other = node - 1 - (next() * (node % 50) as f64) as usize;
        let [x, y] = positions[other];
        positions.push([x + (next() - 0.5) as f32 * 3.0, y + (next() - 0.5) as f32 * 3.0]);
        edges.push([other as u32, node as u32]);
        if next() < 0.3 {
            edges.push([(node - 1) as u32, node as u32]);
        }
    }
    let mut degrees = vec![0u32; count];
    for &[a, b] in &edges {
        degrees[a as usize] += 1;
        degrees[b as usize] += 1;
    }
    let days = vec![20_000.0f32; count];
    let paths = (0..count).map(|i| format!("Заметка {i}.md")).collect();
    Graph::new(positions, days.clone(), days, degrees, edges, paths)
}

#[test]
fn a_failed_graph_notice_uses_a_focusable_retry_button() {
    use crate::ui::widgets::TextButton;

    let _theme = crate::ui::theme::test_lock();
    let view = GraphView::new(None, Status::Failed("порча".into()), Display::default(), None, None);
    let view_id = view.id();
    let (mut root, signals) = crate::test_dir::watched(view.erased(), 640, 480);
    let _ = root.redraw();
    let button = root.get_widget(view_id).unwrap().downcast::<GraphView>().unwrap().inner().notice_button.id();
    assert!(root.get_widget(button).unwrap().downcast::<TextButton>().is_some(), "notice action must be a real button widget");
    root.focus_on(Some(button));
    crate::test_dir::key(&mut root, Key::Named(NamedKey::Enter), Modifiers::empty());
    let _ = root.redraw();
    let signals = std::mem::take(&mut *signals.borrow_mut());
    assert!(
        signals.into_iter().any(|signal| match signal {
            masonry::app::RenderRootSignal::Action(action, _) => action.downcast_ref::<GraphAction>().is_some_and(|action| matches!(action, GraphAction::Retry)),
            _ => false,
        }),
        "Enter on the focused retry button must submit GraphAction::Retry",
    );
}

#[test]
fn dragging_a_node_moves_it_without_panning_and_clicking_the_moved_node_opens_it() {
    use masonry::core::{PointerButton, PointerButtonEvent, PointerEvent};

    let _theme = crate::ui::theme::test_lock();
    let graph = Arc::new(synthetic(12));
    let paths = graph.paths.clone();
    let view = GraphView::new(Some(graph.clone()), Status::Ready, Display::default(), None, None);
    let id = view.id();
    let (mut root, signals) = crate::test_dir::watched(view.erased(), 640, 480);
    let _ = root.redraw();
    let drag = |root: &mut masonry::app::RenderRoot, from: Point, to: Point| {
        let at = |p: Point, pressed: bool| {
            let mut state = crate::test_dir::pointer_at(p.x, p.y, 1.0);
            if pressed {
                state.buttons.insert(PointerButton::Primary);
            }
            state
        };
        root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, at(from, false)));
        root.handle_pointer_event(PointerEvent::Down(crate::test_dir::primary(at(from, true))));
        for step in 1..=8 {
            let t = step as f64 / 8.0;
            root.handle_pointer_event(crate::test_dir::moved(
                crate::test_dir::MOUSE,
                at(Point::new(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t), true),
            ));
        }
        let mut state = at(to, false);
        state.buttons.remove(PointerButton::Primary);
        root.handle_pointer_event(PointerEvent::Up(PointerButtonEvent { pointer: crate::test_dir::MOUSE, button: Some(PointerButton::Primary), state }));
        let _ = root.redraw();
    };

    let (start, before, camera) = {
        let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
        (view.screen(0), view.positions[0], (view.camera.center_x, view.camera.center_y, view.camera.scale))
    };
    let neighbours: Vec<usize> = graph.neighbors(0).iter().map(|&n| n as usize).collect();
    let neighbour_before = neighbours.first().map(|&n| {
        let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
        view.positions[n]
    });
    drag(&mut root, start, Point::new(start.x + 40.0, start.y + 30.0));
    let (moved_to, moved_camera, moved_screen) = {
        let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
        assert_ne!(view.positions[0], before, "dragging a node moves it");
        if let (Some(&n), Some(before)) = (neighbours.first(), neighbour_before) {
            assert_ne!(view.positions[n], before, "connected neighbours follow the dragged node");
            assert!(view.dragged.contains(&n), "pulled neighbours keep their new position");
        }
        assert_eq!((view.camera.center_x, view.camera.center_y, view.camera.scale), camera, "dragging a node does not pan the camera");
        assert!(view.moved.contains_key(&paths[0]), "the dragged position is remembered by note path");
        assert!(view.dragged.contains(&0), "the moved node uses its dragged position for hit testing");
        (view.positions[0], (view.camera.center_x, view.camera.center_y, view.camera.scale), view.screen(0))
    };
    let taken = std::mem::take(&mut *signals.borrow_mut());
    assert!(
        !taken.iter().any(|signal| matches!(
            signal,
            masonry::app::RenderRootSignal::Action(action, _) if matches!(action.downcast_ref::<GraphAction>(), Some(GraphAction::Open(_)))
        )),
        "finishing a node drag does not open the note"
    );
    assert!(
        taken.iter().any(|signal| matches!(
            signal,
            masonry::app::RenderRootSignal::Action(action, _) if matches!(action.downcast_ref::<GraphAction>(), Some(GraphAction::Moved(moved)) if moved.get(&paths[0]) == Some(&moved_to))
        )),
        "finishing a node drag publishes the moved positions for persistence"
    );
    assert_ne!(moved_to, before);
    assert_eq!(moved_camera, camera);

    drag(&mut root, moved_screen, moved_screen);
    let taken = std::mem::take(&mut *signals.borrow_mut());
    assert!(
        taken.iter().any(|signal| matches!(
            signal,
            masonry::app::RenderRootSignal::Action(action, _) if matches!(action.downcast_ref::<GraphAction>(), Some(GraphAction::Open(target)) if target == &paths[0])
        )),
        "a click on the moved node opens its note"
    );

    let empty = {
        let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
        (0..64)
            .flat_map(|row| (0..80).map(move |col| Point::new(10.0 + f64::from(col) * 8.0, 10.0 + f64::from(row) * 7.0)))
            .find(|&point| view.node_at(point).is_none())
            .expect("empty graph spot")
    };
    let camera = {
        let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
        (view.camera.center_x, view.camera.center_y, view.camera.scale)
    };
    drag(&mut root, empty, Point::new(empty.x + 20.0, empty.y + 15.0));
    let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
    assert_ne!((view.camera.center_x, view.camera.center_y), (camera.0, camera.1), "dragging empty space still pans the graph");
    assert_eq!(view.positions[0], moved_to, "panning leaves the dragged node at its chosen place");
}

#[test]
fn a_dragged_node_is_still_painted_outside_its_original_rows() {
    let _theme = crate::ui::theme::test_lock();
    let graph = Arc::new(synthetic(12));
    let mut display = Display::default();
    display.labels = false;
    let mut view = GraphView::build(Some(graph), Status::Ready, display, None, None);
    view.size = Size::new(320.0, 240.0);
    view.scale_factor = 1.0;
    view.positions[0][1] += 5000.0;
    view.dragged.insert(0);
    let moved = view.positions[0];
    let s = view.display.spread;
    view.camera.move_to(f64::from(moved[0]) * s, f64::from(moved[1]) * s, 100.0);
    let (image, _) = view.scene().expect("scene");
    let backing = crate::ui::theme::current().graph_backdrop.to_rgba8();
    let data = image.image.data.data();
    let at = (120 * 320 + 160) * 4;
    let pixel = [data[at], data[at + 1], data[at + 2]];
    assert_ne!(pixel, [backing.r, backing.g, backing.b], "the dragged node must be painted at its new position, not culled by original rows");
}

#[test]
fn restored_node_positions_are_applied_before_the_first_frame() {
    let _theme = crate::ui::theme::test_lock();
    let graph = Arc::new(synthetic(12));
    let path = graph.paths[0].clone();
    let saved = [4.5f32, -3.25f32];
    let view = GraphView::new_restored(
        Some(graph),
        Status::Ready,
        Display::default(),
        HashMap::from([(path.clone(), saved)]),
        None,
        None,
    );
    let id = view.id();
    let (mut root, _) = crate::test_dir::watched(view.erased(), 640, 480);
    let _ = root.redraw();
    let view = root.get_widget(id).unwrap().downcast::<GraphView>().unwrap().inner();
    assert_eq!(view.positions[0], saved, "the restored graph uses the saved node position");
    assert!(view.dragged.contains(&0), "the restored node is picked at its saved position");
    assert_eq!(view.moved.get(&path), Some(&saved));
}

#[test]
#[ignore]
fn million_notes_frame() {
    aq_trace::start();
    for count in [10_000usize, 1_000_000] {
        let started = Instant::now();
        let graph = Arc::new(synthetic(count));
        eprintln!("{count}: граф собран за {:?}", started.elapsed());
        let mut view = GraphView::build(Some(graph), Status::Ready, Display::default(), None, None);
        view.size = Size::new(1400.0, 900.0);
        view.scale_factor = 1.5;
        view.camera.jump_to(view.bounds(), view.size.width, view.size.height);
        for (name, zoom) in [("целиком", 1.0), ("ближе", 40.0)] {
            view.camera.move_to(view.camera.center_x, view.camera.center_y, view.camera.scale * zoom);
            let started = Instant::now();
            let frames = 5;
            for _ in 0..frames {
                view.camera.pan_by(3.0, 2.0);
                view.step(1.0 / 60.0);
                assert!(view.scene().is_some());
            }
            eprintln!("{count} {name}: кадр {:?}", started.elapsed() / frames);
            let started = Instant::now();
            let hit = view.node_at(Point::new(700.0, 450.0));
            eprintln!("{count} {name}: поиск узла {:?} -> {hit:?}", started.elapsed());
        }
    }
    if let Ok(out) = std::env::var("AQ_TRACE") {
        aq_trace::write(std::path::Path::new(&out)).unwrap();
    }
}
