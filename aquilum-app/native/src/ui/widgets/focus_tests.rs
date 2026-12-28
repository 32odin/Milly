use masonry::app::{RenderRoot, RenderRootSignal};
use masonry::core::keyboard::{Key, Modifiers, NamedKey};
use masonry::core::{NewWidget, PointerButton, PointerEvent, Widget, WidgetId};

use super::document_item::ItemAction;
use super::*;
use crate::ui::tokens::size;
use crate::ui::dictation::Chip as DictationChip;
use crate::ui::titlebar::{TitlebarAction, WindowButton, WindowButtonKind};
use crate::ui::workspaces::{RowAction, WorkspaceRow};

fn mount(widget: NewWidget<dyn Widget>, id: WidgetId) -> (RenderRoot, crate::test_dir::Signals) {
    let (mut root, signals) = crate::test_dir::watched(widget, 320, 80);
    let _ = root.redraw();
    root.focus_on(Some(id));
    (root, signals)
}

fn press(root: &mut RenderRoot, key: Key) {
    crate::test_dir::key(root, key, Modifiers::empty());
    let _ = root.redraw();
}

fn actions<A: 'static + std::fmt::Debug>(signals: &crate::test_dir::Signals) -> usize {
    std::mem::take(&mut *signals.borrow_mut())
        .into_iter()
        .filter(|signal| match signal {
            RenderRootSignal::Action(action, _) => action.downcast_ref::<A>().is_some(),
            _ => false,
        })
        .count()
}

#[test]
fn item_buttons_accept_focus_and_activate_with_enter_or_space() {
    let _theme = crate::ui::theme::test_lock();
    let item = NewWidget::new(ItemButton::new(crate::ui::icons::SEARCH, "Search"));
    let id = item.id();
    let (mut root, signals) = mount(item.erased(), id);
    assert_eq!(root.focused_widget(), Some(id));
    press(&mut root, Key::Named(NamedKey::Enter));
    press(&mut root, Key::Character(" ".into()));
    assert_eq!(actions::<Pressed>(&signals), 2);
}

#[test]
fn document_items_accept_focus_and_open_with_enter_or_space() {
    let _theme = crate::ui::theme::test_lock();
    let item = DocumentItem::new("Note", None);
    let id = item.id();
    let (mut root, signals) = mount(item.erased(), id);
    assert_eq!(root.focused_widget(), Some(id));
    press(&mut root, Key::Named(NamedKey::Enter));
    press(&mut root, Key::Character(" ".into()));
    let opens = std::mem::take(&mut *signals.borrow_mut())
        .into_iter()
        .filter(|signal| match signal {
            RenderRootSignal::Action(action, _) => matches!(
                action.downcast_ref::<ItemAction>(),
                Some(ItemAction::Open { new_tab: false })
            ),
            _ => false,
        })
        .count();
    assert_eq!(opens, 2);
}

#[test]
fn plain_document_rows_do_not_take_focus_or_emit_actions() {
    let _theme = crate::ui::theme::test_lock();
    let row = DocumentItem::plain("a.md", Some("2".into()));
    let id = row.id();
    let (mut root, signals) = crate::test_dir::watched(row.erased(), 240, 80);
    let _ = root.redraw();
    let item = root.get_widget(id).unwrap().downcast::<DocumentItem>().unwrap().inner();
    assert!(!item.is_interactive() && !item.accepts_focus());

    let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
    let mut state = crate::test_dir::pointer_at(bounds.center().x, bounds.center().y, 1.0);
    root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, state.clone()));
    state.buttons.insert(PointerButton::Primary);
    root.handle_pointer_event(PointerEvent::Down(crate::test_dir::primary(state.clone())));
    state.buttons.remove(PointerButton::Primary);
    root.handle_pointer_event(PointerEvent::Up(crate::test_dir::primary(state)));
    let _ = root.redraw();
    assert_eq!(actions::<ItemAction>(&signals), 0, "a read-only row emitted an action");
}

#[test]
fn disabled_buttons_ignore_pointer_keyboard_and_focus() {
    let _theme = crate::ui::theme::test_lock();
    let widgets: [NewWidget<dyn Widget>; 2] = [
        NewWidget::new(TextButton::new("Save", Variant::Primary)).disabled(true).erased(),
        NewWidget::new(IconButton::new(crate::ui::icons::PLUS, "Add")).disabled(true).erased(),
    ];
    for widget in widgets {
        let id = widget.id();
        let (mut root, signals) = crate::test_dir::watched(widget, 160, 48);
        let _ = root.redraw();
        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), None, "a disabled button took focus");
        press(&mut root, Key::Named(NamedKey::Enter));
        press(&mut root, Key::Character(" ".into()));
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        let mut state = crate::test_dir::pointer_at(bounds.center().x, bounds.center().y, 1.0);
        root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, state.clone()));
        state.buttons.insert(PointerButton::Primary);
        root.handle_pointer_event(PointerEvent::Down(crate::test_dir::primary(state.clone())));
        state.buttons.remove(PointerButton::Primary);
        root.handle_pointer_event(PointerEvent::Up(crate::test_dir::primary(state)));
        let _ = root.redraw();
        assert_eq!(actions::<Pressed>(&signals), 0, "a disabled button emitted an action");
    }
}

#[test]
fn mode_icon_buttons_mark_the_active_state_with_accent_colour() {
    let _theme = crate::ui::theme::test_lock();
    let render = |pressed: bool| {
        let button = NewWidget::new(IconButton::mode(crate::ui::icons::SQUARE_PEN, "Mode", pressed));
        let (mut root, _) = crate::test_dir::watched(button.erased(), 48, 48);
        let (layers, _) = root.redraw();
        let mut renderer = crate::render::Renderer::new(1);
        renderer.render(&layers, 48, 48, 1.0, crate::ui::theme::background()).unwrap();
        renderer.frame_pixels().to_vec()
    };
    let inactive = render(false);
    let active = render(true);
    let tinted = |pixels: &[u32]| {
        pixels
            .iter()
            .filter(|&&pixel| {
                let (r, b) = ((pixel >> 16) & 0xff, pixel & 0xff);
                b > r + 8
            })
            .count()
    };
    assert!(tinted(&active) > tinted(&inactive) + 40, "active mode button is not accent-tinted: {} vs {}", tinted(&active), tinted(&inactive));
    assert!(inactive.iter().zip(&active).filter(|(a, b)| a != b).count() > 100, "active and inactive mode buttons look identical");
}

#[test]
fn all_chips_share_one_pill_height_and_primitive() {
    let _theme = crate::ui::theme::test_lock();
    let heights: Vec<f64> = [
        Chip::new("Tag", true),
        Chip::new("Tag", false),
        Chip::badge("Enabled", ChipTone::Success),
        DictationChip::warning(crate::ui::icons::MIC_OFF, "off".into()),
        DictationChip::link("Note".into()),
    ]
    .into_iter()
    .map(|chip| {
        let id = chip.id();
        let row = NewWidget::new(masonry::widgets::Flex::row().with_fixed(chip));
        let (mut root, _) = crate::test_dir::watched(row.erased(), 320, 80);
        let _ = root.redraw();
        root.get_widget(id).unwrap().ctx().bounding_box().height()
    })
    .collect();
    assert!(heights.iter().all(|height| (*height - size::CHIP_HEIGHT).abs() < 0.01), "chip heights: {heights:?}");
}

#[test]
fn property_chips_use_the_compact_height_and_keep_their_text() {
    let _theme = crate::ui::theme::test_lock();
    let chip = Chip::compact_removable("Тег");
    let id = chip.id();
    let row = NewWidget::new(masonry::widgets::Flex::row().with_fixed(chip));
    let (mut root, _) = crate::test_dir::watched(row.erased(), 320, 80);
    let _ = root.redraw();
    let height = root.get_widget(id).unwrap().ctx().bounding_box().height();
    assert!((height - size::PROPERTY_CHIP_HEIGHT).abs() < 0.01, "property chip height: {height}");
    let tm = crate::ui::theme::current();
    let tinted = Chip::compact_tinted("Длинный тег", tm.bg_accent, tm.text_on_accent);
    assert_eq!(tinted.widget.label(), "Длинный тег");
}

#[test]
fn chips_accept_focus_and_activate_with_enter_or_space() {
    let _theme = crate::ui::theme::test_lock();
    let chip = Chip::new("Tag", true);
    let id = chip.id();
    let (mut root, signals) = mount(chip.erased(), id);
    assert_eq!(root.focused_widget(), Some(id));
    press(&mut root, Key::Named(NamedKey::Enter));
    press(&mut root, Key::Character(" ".into()));
    assert_eq!(actions::<Pressed>(&signals), 2);

    let badge = Chip::badge("Enabled", ChipTone::Success);
    let badge_id = badge.id();
    let (mut root, _) = crate::test_dir::watched(badge.erased(), 320, 80);
    let _ = root.redraw();
    let badge_widget = root.get_widget(badge_id).unwrap();
    assert!(!badge_widget.downcast::<Chip>().unwrap().inner().accepts_focus(), "a status badge must not take focus");

    let warning = DictationChip::warning(crate::ui::icons::MIC_OFF, "off".into());
    let warning_id = warning.id();
    let (mut root, _) = crate::test_dir::watched(warning.erased(), 320, 80);
    let _ = root.redraw();
    let warning_widget = root.get_widget(warning_id).unwrap();
    assert!(!warning_widget.downcast::<DictationChip>().unwrap().inner().accepts_focus(), "a non-interactive dictation chip must not take focus");

    let link = DictationChip::link("Note".into());
    let link_id = link.id();
    let (mut root, signals) = mount(link.erased(), link_id);
    assert_eq!(root.focused_widget(), Some(link_id));
    press(&mut root, Key::Named(NamedKey::Enter));
    assert_eq!(actions::<Pressed>(&signals), 1);
}

#[test]
fn workspace_rows_accept_focus_and_open_with_enter() {
    let _theme = crate::ui::theme::test_lock();
    let row = WorkspaceRow::new("/tmp/vault", false, false);
    let id = row.id();
    let (mut root, signals) = mount(row.erased(), id);
    assert_eq!(root.focused_widget(), Some(id));
    press(&mut root, Key::Named(NamedKey::Enter));
    let opens = std::mem::take(&mut *signals.borrow_mut())
        .into_iter()
        .filter(|signal| match signal {
            RenderRootSignal::Action(action, _) => matches!(action.downcast_ref::<RowAction>(), Some(RowAction::Open)),
            _ => false,
        })
        .count();
    assert_eq!(opens, 1);
}

#[test]
fn window_buttons_accept_focus_and_activate_with_keyboard() {
    let _theme = crate::ui::theme::test_lock();
    let button = WindowButton::new(WindowButtonKind::Close, false);
    let id = button.id();
    let (mut root, signals) = mount(button.erased(), id);
    assert_eq!(root.focused_widget(), Some(id));
    press(&mut root, Key::Named(NamedKey::Enter));
    press(&mut root, Key::Character(" ".into()));
    let closes = std::mem::take(&mut *signals.borrow_mut())
        .into_iter()
        .filter(|signal| match signal {
            RenderRootSignal::Action(action, _) => matches!(
                action.downcast_ref::<TitlebarAction>(),
                Some(TitlebarAction::CloseWindow)
            ),
            _ => false,
        })
        .count();
    assert_eq!(closes, 2);
}
