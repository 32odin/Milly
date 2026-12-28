use super::*;
use masonry::core::WidgetId;
use crate::ui::settings::Binding;
use crate::ui::settings::schema::{Action, Setter, Value, Wipe};

#[test]
fn settings_dialog_applies_changes() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    assert_eq!(h.section(), Some(Section::Ui));

    let shared_theme = h.config().ui.theme;
    let themes = h.binding("theme dropdown", |binding| {
        matches!(binding, Binding::Dropdown { options, .. } if options.iter().any(|option| option == &crate::i18n::t("theme.light")))
    });
    h.act(themes, crate::ui::settings::controls::Changed::OpenMenu(masonry::kurbo::Rect::new(700.0, 300.0, 900.0, 330.0)));
    h.choose(1);
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("light"));
    assert_eq!(h.config().ui.theme, shared_theme, "a vault theme stays out of the shared fallback");
    assert_eq!(h.section(), Some(Section::Ui));

    let scale_plus = h.binding("scale plus", |b| matches!(b, Binding::Step { direction, .. } if *direction > 0.0));
    let center = super::super::adaptive::bounds(&h, scale_plus).center();
    let outcome = h.click(center.x, center.y);
    assert!(outcome.rescale);
    assert_eq!(h.app.interface.scale(), 1.05);

    h.open_section(Section::History);
    assert_eq!(h.section(), Some(Section::History));
    let retention = h.binding("history retention", |b| matches!(b, Binding::Dropdown { .. }));
    let center = super::super::adaptive::bounds(&h, retention).center();
    h.click(center.x, center.y);
    assert!(h.menu_open());
    h.choose(1);
    assert!(!h.menu_open());
    assert_eq!(h.config().history.retention_days, 30);

    h.open_section(Section::Analysis);
    assert_eq!(h.section(), Some(Section::Analysis));
    assert!(h.config().analysis.enable_bm25f);
    let mut switches: Vec<(f64, WidgetId)> = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .bindings
            .iter()
            .filter(|(_, binding)| matches!(binding, Binding::Switch(_)))
            .map(|(id, _)| (h.root.get_widget(*id).unwrap().ctx().bounding_box().y0, *id))
            .collect(),
        _ => panic!("settings are not open"),
    };
    switches.sort_by(|a, b| a.0.total_cmp(&b.0));
    let center = super::super::adaptive::bounds(&h, switches[0].1).center();
    h.click(center.x, center.y);
    assert!(!h.config().analysis.enable_bm25f);

    h.escape();
    assert_eq!(h.section(), None);
    h.click(242.0, 578.0);
    assert_eq!(h.section(), Some(Section::Analysis));
}

#[test]
fn section_intro_quick_action_creates_the_templates_folder() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Data);
    h.settle();
    let actions: Vec<WidgetId> = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .bindings
            .iter()
            .filter_map(|(id, binding)| matches!(binding, Binding::Button(Action::CreateTemplates)).then_some(*id))
            .collect(),
        _ => panic!("settings are not open"),
    };
    assert_eq!(actions.len(), 2, "the intro quick action and the data row both offer templates");
    h.snapshot("settings-intro-data.png");
    let quick = actions
        .into_iter()
        .min_by(|a, b| {
            let (ay, by) = (h.root.get_widget(*a).unwrap().ctx().bounding_box().y0, h.root.get_widget(*b).unwrap().ctx().bounding_box().y0);
            ay.total_cmp(&by)
        })
        .unwrap();
    let center = super::super::adaptive::bounds(&h, quick).center();
    h.click(center.x, center.y);
    h.settle();
    let dir = h.app.templates_dir().expect("templates folder");
    assert!(dir.join("Note.md").is_file() && dir.join("Book.md").is_file(), "starter templates were not created: {}", dir.display());
}

#[test]
fn trash_section_restores_deleted_note() {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    aquilum_core::files::gate::trash(&h.app.workspace.core, &vault, &vault.join("a.md")).unwrap();
    assert!(!vault.join("a.md").exists());
    h.click(242.0, 578.0);
    h.open_section(Section::Trash);
    assert_eq!(h.section(), Some(Section::Trash));
    let restore = h.binding("в корзине есть заметка", |b| matches!(b, Binding::Button(Action::Restore(_))));
    h.send(restore, crate::ui::widgets::Pressed);
    assert!(vault.join("a.md").exists());
}

#[test]
fn arrows_step_number_fields_like_tauri() {
    let mut h = Harness::new();
    h.app.open_settings(&mut h.root);
    let _ = h.root.redraw();
    let field = h.binding("поле размера шрифта", |b| matches!(b, Binding::Number { number, .. } if number.blank));
    let before = h.config().ui.font.font_size_base;
    h.root.focus_on(Some(field));
    assert!(h.app.settings_key(&mut h.root, &Key::Named(NamedKey::ArrowUp), Modifiers::empty()).is_some());
    assert_eq!(h.config().ui.font.font_size_base, before + 1);
    let _ = h.root.redraw();
    let field = h.root.focused_widget().expect("фокус остался в поле");
    h.root.focus_on(Some(field));
    h.app.settings_key(&mut h.root, &Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    h.app.settings_key(&mut h.root, &Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    assert_eq!(h.config().ui.font.font_size_base, before - 1);
    assert!(h.app.settings_key(&mut h.root, &Key::Named(NamedKey::ArrowLeft), Modifiers::empty()).is_none());
}

#[test]
fn font_size_field_keeps_focus_and_blank_means_default() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    let nav = h.root.get_widget(h.nav(Section::Editor)).unwrap().ctx().bounding_box();
    h.click(nav.center().x, nav.center().y);
    let field = |h: &Harness| h.binding("поле размера шрифта", |b| matches!(b, Binding::Number { number, .. } if number.blank));
    let rect = h.root.get_widget(field(&h)).unwrap().ctx().bounding_box();
    h.click(rect.center().x, rect.center().y);
    h.key(Key::Named(NamedKey::End), Modifiers::empty());
    h.key(Key::Named(NamedKey::Backspace), Modifiers::empty());
    let _ = h.root.redraw();
    assert_eq!(h.config().editor.font.font_size_base, 16, "typing does not apply before Enter or blur");
    assert_eq!(h.root.focused_widget(), Some(field(&h)), "фокус слетел");
    h.key(Key::Named(NamedKey::Backspace), Modifiers::empty());
    let _ = h.root.redraw();
    assert_eq!(h.config().editor.font.font_size_base, 16);
    let text = |h: &Harness| h.root.get_widget(field(h)).and_then(|w| w.downcast::<crate::ui::editor::TextEditor>()).unwrap().inner().text();
    assert_eq!(text(&h), "");
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    let _ = h.root.redraw();
    assert_eq!(h.config().editor.font.font_size_base, 16, "пустое поле — размер по умолчанию");
    assert_eq!(h.root.focused_widget(), Some(field(&h)), "фокус слетел");
    h.type_text("20");
    let _ = h.root.redraw();
    assert_eq!(h.config().editor.font.font_size_base, 16, "typing 20 still waits for commit");
    h.key(Key::Named(NamedKey::Enter), Modifiers::empty());
    let _ = h.root.redraw();
    assert_eq!(h.config().editor.font.font_size_base, 20);
    assert_eq!(h.root.focused_widget(), Some(field(&h)), "фокус слетел");
}

#[test]
fn number_fields_commit_on_blur() {
    let mut h = Harness::new();
    h.app.open_settings(&mut h.root);
    h.settle();
    let field = h.binding("scale field", |b| matches!(b, Binding::Number { number, .. } if number.stepper));
    let rect = h.root.get_widget(field).unwrap().ctx().bounding_box();
    h.click(rect.center().x, rect.center().y);
    h.key(Key::Named(NamedKey::End), Modifiers::empty());
    for _ in 0..4 {
        h.key(Key::Named(NamedKey::Backspace), Modifiers::empty());
    }
    h.type_text("150");
    let _ = h.root.redraw();
    assert_eq!(h.app.interface.scale(), 1.0, "scale text waits for focus loss");
    let other = h.root.get_widget(h.nav(Section::Editor)).unwrap().ctx().bounding_box().center();
    h.click(other.x, other.y);
    let _ = h.root.redraw();
    assert_eq!(h.app.interface.scale(), 1.5, "focus loss commits the number field");
}

#[test]
fn mcp_code_scrolls_sideways() {
    use masonry::core::WidgetId;
    type Sideways = crate::ui::scroll::ScrollArea<crate::ui::widgets::Label>;
    let mut h = Harness::new();
    let mut config = h.config();
    config.mcp.enabled = true;
    config.mcp.token = "0123456789abcdef0123456789abcdef".into();
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.click(242.0, 578.0);
    h.open_section(Section::Mcp);
    assert_eq!(h.section(), Some(Section::Mcp));
    h.scroll((600.0, 400.0), 1.0, (0.0, -2000.0));
    h.settle();
    h.scroll((600.0, 400.0), 1.0, (0.0, 120.0));
    h.settle();
    fn find(root: &RenderRoot, id: WidgetId, out: &mut Vec<WidgetId>) {
        let Some(w) = root.get_widget(id) else { return };
        if w.downcast::<Sideways>().is_some() {
            out.push(id);
        }
        for child in w.children() {
            find(root, child.id(), out);
        }
    }
    let layer = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.layer,
        _ => panic!("настройки закрылись"),
    };
    let mut blocks = Vec::new();
    find(&h.root, layer, &mut blocks);
    assert!(!blocks.is_empty(), "блоков кода нет");
    let offset = |h: &Harness, id| h.root.get_widget(id).unwrap().downcast::<Sideways>().unwrap().inner().offset();
    let visible = blocks.iter().copied().find(|&id| {
        let widget = h.root.get_widget(id).unwrap();
        let r = widget.ctx().bounding_box();
        widget.downcast::<Sideways>().unwrap().inner().viewport_ratio() < 1.0 && r.y0 > 60.0 && r.y1 < f64::from(H) - 20.0
    });
    let id = visible.expect("ни один блок кода не виден");
    let rect = h.root.get_widget(id).unwrap().ctx().bounding_box();
    let (x, y) = (rect.x0 + 20.0, rect.y1 - 8.0);
    h.drag((x, y), (x + 150.0, y));
    h.settle();
    let dragged = offset(&h, id);
    assert!(dragged > 0.0, "перетаскивание ползунка не сдвинуло код");
    h.scroll((rect.center().x, rect.center().y), 1.0, (60.0, 0.0));
    h.settle();
    assert!(offset(&h, id) < dragged, "горизонтальный жест не прокрутил код");
    h.snapshot("mcp-code.png");
}

#[test]
fn appearance_has_no_starter_theme_export_and_saves_builtin_theme_in_the_vault() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let vault = h.vault_root();
    let shared = h.config().ui.theme;
    h.app.show_settings(&mut h.root, Section::Ui);
    h.settle();
    let ctx = h.app.settings_context(Section::Ui, None, 0);
    let rows: Vec<_> = crate::ui::settings::schema::blocks(Section::Ui, &h.config(), &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect();
    assert!(
        rows.iter().all(|row| !row.label.contains("Стартовая тема") && !row.label.contains("Starter theme")),
        "the starter-theme export row is gone"
    );

    let effect = h.app.apply(Setter::Theme, Value::Index(1));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert_eq!(h.config().ui.theme, shared, "a vault theme stays out of the shared fallback");
    let (saved, error) = crate::vault_profile::VaultProfile::load(Some(&vault));
    assert_eq!(error, None);
    assert_eq!(saved.appearance.theme.as_deref(), Some("light"));
    assert!(!vault.join(".milly/themes/starter").exists(), "no starter theme is exported");
}

#[test]
fn animations_switch_turns_motion_off_and_on() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    assert!(h.config().ui.animations && crate::ui::motion::on());
    let switch = h.binding("переключатель анимаций", |b| {
        matches!(b, Binding::Switch(Setter::Config(set)) if {
            let mut config = AppConfig::default();
            set(&mut config, &Value::Bool(false));
            !config.ui.animations
        })
    });
    let content = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.content.id(),
        _ => panic!("настройки открыты"),
    };
    let _ = h.root.redraw();
    let viewport = h.root.get_widget(content).unwrap().ctx().bounding_box();
    let row = h.root.get_widget(switch).unwrap().ctx().bounding_box();
    let dy = row.center().y - viewport.center().y;
    if dy.abs() > 1.0 {
        h.scroll((viewport.center().x, viewport.center().y), 1.0, (0.0, -dy));
        h.settle();
    }
    let center = h.root.get_widget(switch).unwrap().ctx().bounding_box().center();
    h.click(center.x, center.y);
    assert!(!h.config().ui.animations);
    assert!(!crate::ui::motion::on(), "после выключения анимации продолжают идти");
    h.click(center.x, center.y);
    assert!(h.config().ui.animations && crate::ui::motion::on());
}

fn wiped_after_confirmation(section: Section, wipe: Wipe, kept: &str, wiped: &str) -> Harness {
    let mut h = Harness::new();
    let vault = h.vault.path().to_path_buf();
    let file = vault.join(wiped);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "старая версия").unwrap();
    h.click(242.0, 578.0);
    h.open_section(section);
    let confirm_layer = |h: &Harness| match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.confirm.as_ref().expect("окно подтверждения").0.layer,
        _ => panic!("настройки закрылись"),
    };

    let clear = h.binding("кнопка очистки", |b| matches!(b, Binding::Button(Action::Wipe(found)) if *found == wipe));
    h.act(clear, crate::ui::widgets::Pressed);
    h.act(confirm_layer(&h), crate::ui::dialog::DialogAnswer::Cancel);
    assert!(file.exists(), "отмена всё стёрла");

    h.act(clear, crate::ui::widgets::Pressed);
    h.act(confirm_layer(&h), crate::ui::dialog::DialogAnswer::Confirm);
    assert!(!file.exists());
    assert!(vault.join(kept).exists());
    assert_eq!(h.section(), Some(section));
    h
}

#[test]
fn history_section_clears_every_version_only_after_confirmation() {
    let h = wiped_after_confirmation(Section::History, Wipe::History, "a.md", ".aquilum/history/a.md/1_dev_me.md");
    assert!(!h.vault.path().join(".aquilum").join("history").exists());
}

#[test]
fn trash_section_empties_deleted_notes_with_their_history_only_after_confirmation() {
    let h = wiped_after_confirmation(Section::Trash, Wipe::Trash, "a.md", ".trash/.aquilum/history/Старая.md/1_dev_me.md");
    assert_eq!(std::fs::read_dir(h.vault.path().join(".trash")).unwrap().count(), 0);
}

#[test]
fn going_to_the_background_keeps_the_open_settings() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    h.open_section(Section::Editor);
    h.app.save_reader(&mut h.root);
    assert_eq!(h.section(), Some(Section::Editor), "после ухода в фон приложение забыло открытые настройки");
}
