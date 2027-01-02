use super::*;
use crate::i18n::t;
use crate::ui::dialog::DialogAnswer;
use crate::ui::menu::MenuChoice;

#[test]
fn a_picture_in_the_tree_has_a_menu_and_goes_to_the_trash_as_a_file() {
    let mut h = Harness::new();
    let picture = h.vault.path().join("картинка.png");
    std::fs::write(&picture, [0u8; 8]).unwrap();
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&picture));
    let _ = h.root.redraw();
    let row = h.app.tree.row_id("картинка.png").expect("строки картинки нет");
    let at = h.root.get_widget(row).unwrap().ctx().bounding_box().center();
    h.press(pointer_at(at.x, at.y, 1.0), PointerButton::Secondary, MOUSE);
    let Some(Popup::FileMenu { layer, .. }) = &h.app.popup else { panic!("у картинки нет меню") };
    let layer = *layer;
    let delete = h.app.menu_item(crate::app::file_menu::FileCommand::Delete);
    h.act(layer, MenuChoice::Item(delete));
    let Some(Popup::Confirm(dialog, _)) = &h.app.popup else { panic!("удаление не спросило подтверждения") };
    let dialog = dialog.layer;
    let shown = texts(h.root.get_widget(dialog).unwrap());
    assert!(shown.contains(&t("confirm.fileTitle")) && shown.iter().any(|text| text.contains("картинка.png")), "{shown:?}");
    h.act(dialog, DialogAnswer::Confirm);
    assert!(h.wait_for(|_| !picture.exists()), "картинка не ушла в корзину");
}

#[test]
fn clicking_an_image_attachment_in_the_tree_previews_it_in_the_editor() {
    let mut h = Harness::new();
    let picture = h.vault.path().join("attachments").join("photo.png");
    std::fs::create_dir_all(picture.parent().unwrap()).unwrap();
    image::RgbaImage::from_pixel(16, 16, image::Rgba([200, 30, 30, 255])).save(&picture).unwrap();
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&picture));
    h.app.tree.reveal(&mut h.root, &picture);
    let _ = h.root.redraw();
    let row = h.app.tree.row_id("photo.png").expect("attachment row is in the tree");
    let at = h.root.get_widget(row).unwrap().ctx().bounding_box().center();
    h.click(at.x, at.y);
    assert!(h.app.popup.is_none(), "the preview does not take over the whole window");
    assert_eq!(
        h.app.tabs.active().preview_path(),
        Some(picture.as_path()),
        "clicking an image attachment previews it in the editor area"
    );
    assert_eq!(h.app.page(), crate::ui::Page::Preview);
    h.escape();
    h.settle();
    assert!(
        h.app.tabs.active().preview_path().is_none(),
        "Escape closes the editor attachment preview"
    );
}

#[test]
fn base_and_canvas_files_are_listed_in_the_tree_and_open_as_previews() {
    let mut h = Harness::new();
    let base = h.vault.path().join("Projects.base");
    let canvas = h.vault.path().join("Board.canvas");
    let guide = h.vault.path().join("Guide.markdown");
    std::fs::write(&guide, "# Guide\n").unwrap();
    std::fs::write(&base, "filters: 'file.hasTag(\"project\")'\nviews:\n  - type: table\n").unwrap();
    std::fs::write(
        &canvas,
        r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":120,"height":60,"text":"Milly"}],"edges":[]}"#,
    )
    .unwrap();
    h.app.tree.paths_changed(&mut h.root, &[base.clone(), canvas.clone(), guide.clone()]);
    let _ = h.root.redraw();
    let open_row = |h: &mut Harness, name: &str, path: &std::path::Path| {
        h.app.tree.reveal(&mut h.root, path);
        let _ = h.root.redraw();
        let row = h.app.tree.row_id(name).unwrap_or_else(|| panic!("missing tree row {name}"));
        let at = h.root.get_widget(row).unwrap().ctx().bounding_box().center();
        h.click(at.x, at.y);
    };
    open_row(&mut h, "Projects.base", &base);
    assert!(h.app.popup.is_none(), "a base opens in the editor area, not in a modal");
    assert_eq!(h.app.tabs.active().preview_path(), Some(base.as_path()));
    assert_eq!(h.app.page(), crate::ui::Page::Preview);
    open_row(&mut h, "Board.canvas", &canvas);
    assert!(h.app.popup.is_none(), "a canvas opens in the editor area, not in a modal");
    assert_eq!(h.app.tabs.active().preview_path(), Some(canvas.as_path()));
    assert_eq!(h.app.page(), crate::ui::Page::Preview);
    open_row(&mut h, "Guide", &guide);
    assert_eq!(h.app.tabs.active().path(), Some(guide.as_path()), "the .markdown alias is a note in the tree");
    assert_eq!(h.app.page(), crate::ui::Page::Note);
}

#[test]
fn previews_keep_the_tree_usable_to_pick_the_next_file() {
    let mut h = Harness::new();
    let first = h.vault.path().join("one.png");
    let second = h.vault.path().join("two.png");
    let note = h.vault.path().join("next.md");
    for (path, color) in [(&first, [200, 30, 30, 255]), (&second, [30, 150, 60, 255])] {
        image::RgbaImage::from_pixel(16, 16, image::Rgba(color)).save(path).unwrap();
    }
    std::fs::write(&note, "# Следующий файл\n").unwrap();
    h.app.tree.paths_changed(&mut h.root, &[first.clone(), second.clone(), note.clone()]);
    let click_row = |h: &mut Harness, name: &str| {
        h.app.tree.reveal(&mut h.root, &h.vault.path().join(name));
        let _ = h.root.redraw();
        let row = h.app.tree.row_id(name).unwrap_or_else(|| panic!("missing tree row {name}"));
        let at = h.root.get_widget(row).unwrap().ctx().bounding_box().center();
        h.click(at.x, at.y);
    };

    click_row(&mut h, "one.png");
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().preview_path(), Some(first.as_path()));

    click_row(&mut h, "two.png");
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().preview_path(), Some(second.as_path()));
    assert_eq!(h.app.page(), crate::ui::Page::Preview);

    click_row(&mut h, "next");
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()));
    assert_eq!(h.app.page(), crate::ui::Page::Note);
}

#[test]
fn a_wiki_link_to_an_image_opens_the_in_app_viewer() {
    let mut h = Harness::new();
    let picture = h.vault.path().join("attachments").join("photo.png");
    std::fs::create_dir_all(picture.parent().unwrap()).unwrap();
    image::RgbaImage::from_pixel(16, 16, image::Rgba([30, 30, 200, 255])).save(&picture).unwrap();
    h.open(h.write_note("note.md", "text"));
    assert!(h.app.open_target(&mut h.root, crate::links::Target::Wiki("attachments/photo.png".into()), false));
    assert!(h.app.popup.is_none(), "attachment wiki links preview inside the editor area");
    assert_eq!(h.app.tabs.active().preview_path(), Some(picture.as_path()));
}

#[test]
fn bare_attachment_names_and_relative_links_open_existing_files_without_creating_notes() {
    let mut h = Harness::new();
    let photo = h.vault.path().join("Files").join("photo.png");
    let pdf = h.vault.path().join("Files").join("Договор.pdf");
    std::fs::create_dir_all(photo.parent().unwrap()).unwrap();
    image::RgbaImage::from_pixel(16, 16, image::Rgba([30, 30, 200, 255])).save(&photo).unwrap();
    std::fs::write(&pdf, b"%PDF-1.4").unwrap();
    std::fs::write(h.vault.path().join("note.md"), "[[photo.png]] [pdf](Files/Договор.pdf)").unwrap();
    h.open(h.vault.path().join("note.md"));

    assert!(h.app.open_target(&mut h.root, crate::links::Target::Wiki("photo.png".into()), false));
    assert!(h.app.popup.is_none(), "a bare attachment name resolves in Files");
    assert_eq!(h.app.tabs.active().preview_path(), Some(photo.as_path()));
    h.escape();
    assert!(
        h.app.attachment_at(h.vault.path(), "Договор.pdf").is_some_and(|path| path == pdf),
        "the bare attachment name resolves to the existing document",
    );
    assert!(!h.vault.path().join("Договор.pdf.md").exists(), "no note is created for an existing attachment");
    assert!(
        h.app.open_relative_link(&mut h.root, "photo.png", false),
        "relative Markdown links resolve attachments by name",
    );
    assert!(h.app.popup.is_none(), "the relative attachment link opens the file in the editor area");
    assert_eq!(h.app.tabs.active().preview_path(), Some(photo.as_path()));
}


#[test]
fn the_delete_key_asks_about_the_files_selected_in_the_tree() {
    use crate::ui::keymap::{self, Command, Scope};
    let delete = Key::Named(NamedKey::Delete);
    assert_eq!(keymap::command(&[Scope::Files], &delete, Modifiers::empty()), Some(Command::DeleteFiles));
    assert_eq!(keymap::command(&[Scope::Global], &delete, Modifiers::empty()), None, "Delete в тексте должен стирать символ");
    let mut h = Harness::new();
    let picture = h.vault.path().join("картинка.png");
    std::fs::write(&picture, [0u8; 8]).unwrap();
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&picture));
    let _ = h.root.redraw();
    assert!(h.app.command(&mut h.root, Command::DeleteFiles).is_none(), "без выделения Delete ничего не удаляет");
    let row = h.app.tree.row_id("картинка.png").expect("строки картинки нет");
    let at = h.root.get_widget(row).unwrap().ctx().bounding_box().center();
    h.click_with(at.x, at.y, crate::test_dir::command());
    assert_eq!(h.app.tree.selection(), [picture.clone()]);
    assert!(h.app.command(&mut h.root, Command::DeleteFiles).is_some());
    assert!(matches!(h.app.popup, Some(Popup::Confirm(..))), "Delete не спросил подтверждения");
    h.escape();
    assert!(picture.exists(), "отмена удалила файл");
}

#[test]
fn destructive_confirmation_starts_on_cancel_and_enter_never_deletes() {
    use crate::ui::keymap::Command;
    fn open_delete(h: &mut Harness, picture: &std::path::Path) -> (masonry::core::WidgetId, masonry::core::WidgetId, masonry::core::WidgetId) {
        let row = h.app.tree.row_id(picture.file_name().unwrap().to_str().unwrap()).expect("строка файла в дереве");
        let at = h.root.get_widget(row).unwrap().ctx().bounding_box().center();
        h.click_with(at.x, at.y, crate::test_dir::command());
        assert_eq!(h.app.tree.selection(), [picture.to_path_buf()], "row click selects the file");
        assert!(h.app.command(&mut h.root, Command::DeleteFiles).is_some(), "DeleteFiles command needs tree focus");
        let Some(Popup::Confirm(dialog, _)) = &h.app.popup else { panic!("Delete не спросил подтверждения") };
        (dialog.layer, dialog.cancel(), dialog.confirm())
    }
    let mut h = Harness::new();
    let picture = h.vault.path().join("картинка.png");
    std::fs::write(&picture, [0u8; 8]).unwrap();
    h.app.tree.paths_changed(&mut h.root, std::slice::from_ref(&picture));
    let _ = h.root.redraw();

    let (_, cancel, _) = open_delete(&mut h, &picture);
    assert_eq!(h.root.focused_widget(), Some(cancel), "destructive confirmation focuses Cancel");
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    assert!(picture.exists(), "Enter on Cancel must not delete the file");
    assert!(h.app.popup.is_none(), "Enter on Cancel closes the dialog without confirming");

    h.app.tree.clear_selection(&mut h.root);
    let (layer, _, confirm) = open_delete(&mut h, &picture);
    h.root.focus_on(Some(layer));
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    assert!(picture.exists(), "Enter on the danger modal layer must not delete the file");
    assert!(matches!(h.app.popup, Some(Popup::Confirm(..))), "the danger dialog stays open");
    h.root.focus_on(Some(confirm));
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    assert!(h.wait_for(|_| !picture.exists()), "the explicitly focused confirm button still works");
}

#[test]
fn a_cancelled_or_abandoned_tree_drag_leaves_no_ghost() {
    let mut h = Harness::new();
    let at = h.root.get_widget(h.app.tree.row_id("a").unwrap()).unwrap().ctx().bounding_box().center();
    let pressed = |x: f64, y: f64| {
        let mut state = pointer_at(x, y, 1.0);
        state.buttons.insert(PointerButton::Primary);
        state
    };
    for end in [PointerEvent::Cancel(MOUSE), PointerEvent::Down(PointerButtonEvent { pointer: MOUSE, ..primary(pressed(at.x, at.y)) })] {
        h.root.handle_pointer_event(moved(MOUSE, pointer_at(at.x, at.y, 1.0)));
        h.root.handle_pointer_event(PointerEvent::Down(PointerButtonEvent { pointer: MOUSE, ..primary(pressed(at.x, at.y)) }));
        h.root.handle_pointer_event(moved(MOUSE, pressed(at.x, at.y + 40.0)));
        h.deliver();
        assert!(h.app.tree.dragging());
        if matches!(end, PointerEvent::Cancel(_)) {
            h.root.handle_pointer_event(end);
        } else {
            h.app.pointer_event(&mut h.root, end);
        }
        h.deliver();
        assert!(!h.app.tree.dragging(), "плашка перетаскивания осталась");
        h.root.handle_pointer_event(PointerEvent::Cancel(MOUSE));
        h.deliver();
    }
}
