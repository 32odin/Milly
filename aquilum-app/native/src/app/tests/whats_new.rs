use super::*;
use crate::ui::settings::schema::{Action, Section};
use crate::ui::settings::Binding;
use crate::ui::widgets::Pressed;

fn body_pixels(h: &mut Harness, editor: masonry::core::WidgetId) -> (usize, usize) {
    let widget = h.root.get_widget(editor).expect("What's new editor");
    let rect = widget
        .ctx()
        .window_transform()
        .transform_rect_bbox(widget.ctx().border_box());
    let png = h.frame(W as u16, H as u16, 1.0).png();
    let image = image::load_from_memory(&png).expect("frame png").to_rgba8();
    let (x0, y0) = (rect.x0.floor().max(0.0) as u32, rect.y0.floor().max(0.0) as u32);
    let (x1, y1) = (
        (rect.x1.ceil() as u32).min(image.width()),
        (rect.y1.ceil() as u32).min(image.height()),
    );
    let (mut bright, mut dark) = (0usize, 0usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let [r, g, b, _] = image.get_pixel(x, y).0;
            let luma = (u16::from(r) + u16::from(g) + u16::from(b)) / 3;
            if luma > 150 {
                bright += 1;
            } else if luma < 110 {
                dark += 1;
            }
        }
    }
    (bright, dark)
}

#[test]
fn whats_new_body_text_follows_the_dark_and_light_theme() {
    for mode in ["dark", "light"] {
        let mut h = Harness::with_snapshot_theme(mode, 1.0);
        h.app.open_whats_new(&mut h.root);
        h.settle();
        let editor = match &h.app.popup {
            Some(Popup::WhatsNew(ids)) => ids.editor(),
            _ => panic!("What's new dialog did not open"),
        };
        let (bright, dark) = body_pixels(&mut h, editor);
        if mode == "dark" {
            assert!(bright > 400, "dark What's new has readable light text ({bright} bright pixels)");
        } else {
            assert!(dark > 400, "light What's new has readable dark text ({dark} dark pixels)");
        }
    }
}

#[test]
fn settings_system_opens_whats_new_and_escape_closes_it() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::System);
    h.settle();
    let open = h.binding("the What's new button", |binding| {
        matches!(binding, Binding::Button(Action::WhatsNew))
    });
    h.send(open, Pressed);
    h.settle();
    h.snapshot("whats-new.png");
    let done = match &h.app.popup {
        Some(Popup::WhatsNew(ids)) => ids.done_button(),
        _ => panic!("What's new dialog did not open"),
    };
    h.send(done, Pressed);
    assert!(h.app.popup.is_none(), "the Done button closes What's new");

    h.app.open_whats_new(&mut h.root);
    assert!(matches!(h.app.popup, Some(Popup::WhatsNew(_))));
    h.escape();
    assert!(h.app.popup.is_none(), "Escape closes What's new");
}
