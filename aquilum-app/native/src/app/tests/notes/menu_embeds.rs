use masonry::kurbo::{Point, Vec2};

use super::menu::{choose, menu, press};
use super::*;
use crate::app::editor_requests::EditorCommand::*;

fn block_at(h: &Harness, offset: usize) -> (Point, f64) {
    let editor = h.app.note_ids.as_ref().unwrap().body.get(&h.root).unwrap();
    (editor.ctx().window_transform() * Point::new(0.0, editor.inner().top_of(offset).unwrap()), editor.ctx().bounding_box().width())
}

#[test]
fn the_edit_menu_copies_an_image_line_and_table_cells() {
    let text = "начало\n\n![](pic.png)\n\n| яблоко | груша |\n| --- | --- |\n| 1 | 2 |\n<!--q-table:{\"merges\":[],\"cols\":[150,150]}-->\n\nконец";
    let mut h = Harness::new();
    image::RgbaImage::from_pixel(120, 80, image::Rgba([200, 60, 60, 255])).save(h.vault.path().join("pic.png")).unwrap();
    h.open(h.write_note("Вставки.md", text));
    h.focus_editor();
    assert!(h.wait_for(|h| h.app.embeds.as_ref().unwrap().cached_media() == 2), "картинка не загрузилась");
    h.settle();
    let (picture, width) = block_at(&h, text.find("![").unwrap());
    press(&mut h, picture + Vec2::new(width / 2.0, 40.0), PointerButton::Secondary, 1);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(vec![Cut, Copy, Paste, SelectAll, Caption]), "правый щелчок по картинке не выбрал её");
    choose(&mut h, 1);
    assert_eq!(h.copied.as_deref(), Some("![](pic.png)"));

    let apple = block_at(&h, text.find("| яблоко").unwrap()).0 + Vec2::new(60.0, 52.0);
    let table = block_at(&h, text.find("| яблоко").unwrap()).0;
    press(&mut h, apple, PointerButton::Primary, 1);
    assert_eq!(block_at(&h, text.find("| яблоко").unwrap()).0, table, "ячейка выбросила картинку из кэша и таблица съехала");
    assert!(menu(&h).is_none(), "тап по ячейке открыл меню без выделения");
    press(&mut h, apple, PointerButton::Secondary, 1);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(vec![Paste, SelectAll, UploadImage]), "в ячейке нет загрузки картинки");
    press(&mut h, apple, PointerButton::Primary, 1);
    press(&mut h, apple, PointerButton::Primary, 2);
    choose(&mut h, 1);
    assert_eq!(h.copied.as_deref(), Some("яблоко"));
    h.drag_with((apple.x, apple.y), (apple.x + 150.0, apple.y), TOUCH);
    choose(&mut h, 1);
    assert_eq!(h.copied.as_deref(), Some("яблоко\tгруша"));
}

#[test]
fn image_context_menu_adds_edits_and_removes_a_centered_caption() {
    let mut h = Harness::new();
    image::RgbaImage::from_pixel(120, 80, image::Rgba([200, 60, 60, 255])).save(h.vault.path().join("pic.png")).unwrap();
    h.open(h.write_note("caption.md", "![[pic.png]]"));
    h.focus_editor();
    assert!(h.wait_for(|h| h.app.embeds.as_ref().unwrap().cached_media() >= 1), "image did not load");
    h.settle();
    let (picture, width) = block_at(&h, 0);
    let point = picture + Vec2::new(width / 2.0, 40.0);

    press(&mut h, point, PointerButton::Secondary, 1);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(vec![Cut, Copy, Paste, SelectAll, Caption]));
    choose(&mut h, 4);
    h.deliver();
    assert!(matches!(h.app.popup, Some(Popup::Caption(_))), "caption dialog is open");
    assert!(h.root.focused_widget().is_some(), "caption field has focus");
    h.type_text("Подпись под картинкой");
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    assert_eq!(h.body_text(), "![[pic.png|Подпись под картинкой]]");
    assert!(h.app.popup.is_none(), "saving closes the caption dialog");

    press(&mut h, point, PointerButton::Secondary, 1);
    assert_eq!(menu(&h).map(|(_, commands)| commands), Some(vec![Cut, Copy, Paste, SelectAll, Caption, RemoveCaption]));
    choose(&mut h, 4);
    h.deliver();
    assert!(matches!(h.app.popup, Some(Popup::Caption(_))));
    h.type_text("Новая");
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    assert_eq!(h.body_text(), "![[pic.png|Новая]]");

    press(&mut h, point, PointerButton::Secondary, 1);
    choose(&mut h, 5);
    h.deliver();
    assert_eq!(h.body_text(), "![[pic.png]]");
    assert!(h.app.popup.is_none());

    press(&mut h, point, PointerButton::Secondary, 1);
    choose(&mut h, 4);
    h.deliver();
    h.type_text("не сохранять");
    h.escape();
    h.deliver();
    assert_eq!(h.body_text(), "![[pic.png]]", "Esc cancels the caption dialog");
    assert!(h.app.popup.is_none());
}
