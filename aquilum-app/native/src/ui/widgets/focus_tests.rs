use masonry::app::{RenderRoot, RenderRootSignal};
use masonry::core::keyboard::{Key, Modifiers, NamedKey};
use masonry::core::{NewWidget, Widget, WidgetId};

use super::document_item::ItemAction;
use super::*;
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
fn chips_accept_focus_and_activate_with_enter_or_space() {
    let _theme = crate::ui::theme::test_lock();
    let chip = Chip::new("Tag", true);
    let id = chip.id();
    let (mut root, signals) = mount(chip.erased(), id);
    assert_eq!(root.focused_widget(), Some(id));
    press(&mut root, Key::Named(NamedKey::Enter));
    press(&mut root, Key::Character(" ".into()));
    assert_eq!(actions::<Pressed>(&signals), 2);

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
