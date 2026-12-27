use super::*;

#[test]
fn the_close_button_sits_four_pixels_inside_the_hover_and_the_active_tab() {
    let bounds = Rect::new(0.0, 0.0, 160.0, size::TABS_HEIGHT);
    for active in [false, true] {
        let tab = TabButton::new(Uuid::nil(), "Заметка", active, false, true, None).widget;
        let close = tab.close_rect(bounds);
        let body = tab_body(bounds);
        let inner = if active { Rect::new(body.x0, body.y0 + size::BORDER_1, body.x1 - size::BORDER_1, body.y1) } else { hover(body) };
        assert_eq!((close.y0 - inner.y0, inner.x1 - close.x1), (size::PADDING_2XS, size::PADDING_2XS), "активная: {active}");
        assert_eq!(close.center().y, content_y(bounds), "крестик не на общей линии, активная: {active}");
    }
    let pill = hover(tab_body(bounds));
    assert_eq!((pill.center().y, pill.height()), (content_y(bounds), size::TAB_CONTENT_HEIGHT + size::PADDING_2XS * 2.0), "подсветка не вокруг линии текста");
    assert_eq!(size::TAB_RADIUS - size::PADDING_2XS, size::ROUNDED_LG, "углы крестика и вкладки не концентричны");
}

#[test]
fn tabs_accept_focus_and_select_from_the_keyboard() {
    use masonry::app::RenderRootSignal;
    use masonry::core::keyboard::{Key, Modifiers, NamedKey};

    let _theme = crate::ui::theme::test_lock();
    let id = uuid::Uuid::new_v4();
    let tab = TabButton::new(id, "Note", false, false, true, None);
    let widget = tab.id();
    let (mut root, signals) = crate::test_dir::watched(tab.erased(), 240, 40);
    let _ = root.redraw();
    assert!(root.get_widget(widget).unwrap().downcast::<TabButton>().unwrap().inner().accepts_focus());
    root.focus_on(Some(widget));
    crate::test_dir::key(&mut root, Key::Named(NamedKey::Enter), Modifiers::empty());
    let _ = root.redraw();
    let selected = std::mem::take(&mut *signals.borrow_mut()).into_iter().any(|signal| {
        matches!(signal, RenderRootSignal::Action(action, _) if action.downcast_ref::<TitlebarAction>() == Some(&TitlebarAction::Select(id)))
    });
    assert!(selected, "Enter must select the focused tab");

    for (key, modifiers) in [
        (Key::Named(NamedKey::ContextMenu), Modifiers::empty()),
        (Key::Named(NamedKey::F10), Modifiers::SHIFT),
    ] {
        crate::test_dir::key(&mut root, key, modifiers);
        let _ = root.redraw();
        let menu = std::mem::take(&mut *signals.borrow_mut()).into_iter().any(|signal| {
            matches!(signal, RenderRootSignal::Action(action, _) if matches!(action.downcast_ref::<TitlebarAction>(), Some(TitlebarAction::Menu(shown, _)) if *shown == id))
        });
        assert!(menu, "the context menu key must open the tab menu");
    }
}
