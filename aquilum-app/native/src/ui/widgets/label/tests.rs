use std::cell::RefCell;
use std::rc::Rc;

use masonry::app::{RenderRoot, RenderRootSignal};
use masonry::core::keyboard::Key;
use masonry::core::{NewWidget, PointerButton, PointerEvent, PointerState};
use masonry::dpi::PhysicalPosition;

use super::Label;
use crate::test_dir::command;

const TEXT: &str = "Привет мир";
const WIDTH: u32 = 400;
const HEIGHT: u32 = 60;

type Signals = Rc<RefCell<Vec<RenderRootSignal>>>;

fn mount(label: Label) -> (RenderRoot, Signals) {
    let signals = Signals::default();
    let sink = signals.clone();
    let options = crate::test_dir::options(WIDTH, HEIGHT, 1.0);
    let mut root = RenderRoot::new(NewWidget::new(label).erased(), move |signal| sink.borrow_mut().push(signal), options);
    let _ = root.redraw();
    (root, signals)
}

fn label() -> Label {
    Label::new(TEXT, |t| t.text_primary)
}

fn gesture(root: &mut RenderRoot, from: (f64, f64), to: (f64, f64), count: u8) {
    let mut state = PointerState { count, ..crate::test_dir::pointer_at(from.0, from.1, 1.0) };
    state.buttons.insert(PointerButton::Primary);
    root.handle_pointer_event(PointerEvent::Down(crate::test_dir::primary(state.clone())));
    state.position = PhysicalPosition::new(to.0, to.1);
    root.handle_pointer_event(crate::test_dir::moved(crate::test_dir::MOUSE, state.clone()));
    state.buttons.remove(PointerButton::Primary);
    root.handle_pointer_event(PointerEvent::Up(crate::test_dir::primary(state)));
    let _ = root.redraw();
}

fn command_key(root: &mut RenderRoot, letter: &str) {
    crate::test_dir::key(root, Key::Character(letter.into()), command());
    let _ = root.redraw();
}

fn copied(signals: &Signals) -> Vec<String> {
    signals
        .borrow()
        .iter()
        .filter_map(|signal| match signal {
            RenderRootSignal::ClipboardStore(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn pixels(root: &mut RenderRoot) -> Vec<u32> {
    let (layers, _) = root.redraw();
    let mut renderer = crate::render::Renderer::new(1);
    renderer.render(&layers, WIDTH as u16, HEIGHT as u16, 1.0, crate::ui::theme::background()).unwrap();
    renderer.frame_pixels().to_vec()
}

#[test]
fn dragging_over_a_selectable_label_and_copying_puts_its_text_on_the_clipboard() {
    let (mut root, signals) = mount(label().selectable());
    gesture(&mut root, (1.0, 8.0), (WIDTH as f64 - 2.0, 8.0), 1);
    command_key(&mut root, "c");
    assert_eq!(copied(&signals), [TEXT]);
}

#[test]
fn a_double_click_selects_one_word_and_select_all_selects_everything() {
    let (mut root, signals) = mount(label().selectable());
    gesture(&mut root, (6.0, 8.0), (6.0, 8.0), 2);
    command_key(&mut root, "c");
    assert_eq!(copied(&signals), ["Привет"]);
    command_key(&mut root, "a");
    command_key(&mut root, "c");
    assert_eq!(copied(&signals).last().map(String::as_str), Some(TEXT));
}

#[test]
fn a_plain_label_neither_selects_nor_copies() {
    let (mut root, signals) = mount(label());
    gesture(&mut root, (1.0, 8.0), (WIDTH as f64 - 2.0, 8.0), 1);
    command_key(&mut root, "c");
    assert!(copied(&signals).is_empty());
}

#[test]
fn the_selection_is_painted_and_goes_away_when_focus_is_lost() {
    let _theme = crate::ui::theme::test_lock();
    let (mut root, _) = mount(label().selectable());
    let before = pixels(&mut root);
    gesture(&mut root, (1.0, 8.0), (WIDTH as f64 - 2.0, 8.0), 1);
    let selected = pixels(&mut root);
    let changed = before.iter().zip(&selected).filter(|(a, b)| a != b).count();
    assert!(changed > 200, "выделение не нарисовано: изменилось {changed} точек");
    root.focus_on(None);
    let after = pixels(&mut root);
    assert_eq!(after, before, "после потери фокуса выделение осталось");
}

#[test]
fn text_roles_define_the_typography_levels_and_follow_the_ui_font_size() {
    use crate::ui::text::{self, TextRole};

    let _theme = crate::ui::theme::test_lock();
    let previous = crate::ui::theme::ui_font_settings();
    let set = |size| {
        crate::ui::theme::set_ui_font(crate::ui::theme::UiFont {
            family: previous.family.clone(),
            size,
            weight: 400.0,
        });
    };
    set(14.0);
    let t = crate::ui::theme::current();
    let cases = [
        (TextRole::Title, 16.0, 600.0, 19.0, t.text_primary),
        (TextRole::Section, 12.0, 600.0, 17.0, t.text_secondary),
        (TextRole::Label, 14.0, 400.0, 19.0, t.text_primary),
        (TextRole::Description, 14.0, 400.0, 21.0, t.text_tertiary),
        (TextRole::Error, 14.0, 400.0, 21.0, t.text_danger),
        (TextRole::Caption, 12.0, 400.0, 17.0, t.text_tertiary),
    ];
    for (role, size, weight, line, color) in cases {
        let label = Label::role("Text", role);
        let (_, style) = label.style();
        assert_eq!((style.size, style.weight, style.line_height), (size, weight, line), "{role:?}");
        assert_eq!((label.paint)(&t), color, "{role:?}");
    }
    let heading = crate::ui::text::heading("Heading");
    let (_, style) = heading.style();
    assert_eq!((style.size, style.weight), (16.0, 600.0));
    assert_eq!(heading.text(), "Heading");
    let section = crate::ui::text::section("Section");
    let (_, style) = section.style();
    assert_eq!((style.size, style.weight), (12.0, 600.0));

    set(32.0);
    let (_, title) = Label::role("Title", TextRole::Title).style();
    let (_, section) = Label::role("Section", TextRole::Section).style();
    let (_, description) = Label::role("Description", TextRole::Description).style();
    let (_, caption) = Label::role("Caption", TextRole::Caption).style();
    assert_eq!((title.line_height, section.line_height, description.line_height, caption.line_height), (44.0, 37.0, 48.0, 37.0));
    assert_eq!(text::Style::ui(20.0).line_height, 38.0);
    assert_eq!(crate::ui::widgets::ControlSize::S.text().size, 32.0);
    assert_eq!(crate::ui::widgets::ControlSize::S.height(), 50.0);

    crate::ui::theme::set_ui_font(crate::ui::theme::UiFont {
        family: previous.family.clone(),
        size: previous.size,
        weight: previous.weight,
    });
}

#[test]
fn typography_scale_grows_controls_without_clipping_across_12_to_32() {
    use crate::ui::text::{self, TextRole};
    use crate::ui::theme::{UiFont, set_ui_font, test_lock, ui_font_settings};
    use crate::ui::widgets::{ControlSize, Label};

    let _theme = test_lock();
    let previous = ui_font_settings();
    struct Restore(UiFont);
    impl Drop for Restore {
        fn drop(&mut self) {
            set_ui_font(UiFont { family: self.0.family.clone(), size: self.0.size, weight: self.0.weight });
        }
    }
    let _restore = Restore(UiFont { family: previous.family.clone(), size: previous.size, weight: previous.weight });
    for size in [12.0, 16.0, 24.0, 32.0] {
        set_ui_font(UiFont { family: previous.family.clone(), size, weight: 400.0 });
        let control = text::Style::ui(crate::ui::tokens::size::SIZE_20);
        assert_eq!(control.size, size);
        assert!(control.line_height >= f64::from(size), "line height at {size}: {}", control.line_height);
        let compact = ControlSize::S.height();
        assert!(compact >= ControlSize::S.text().line_height, "S height at {size}: {compact}");
        let small = ControlSize::Xs.height();
        assert!(small >= control.line_height, "Xs height at {size}: {small}");
        for role in [TextRole::Title, TextRole::Section, TextRole::Label, TextRole::Description, TextRole::Caption, TextRole::Error] {
            let (_, style) = Label::role("Text", role).style();
            assert!(style.line_height >= f64::from(style.size), "{role:?} at {size}: {style:?}");
        }
    }
}
