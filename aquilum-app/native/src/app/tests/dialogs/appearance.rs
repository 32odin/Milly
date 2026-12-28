use super::*;
use crate::ui::editor::TextAction;
use crate::ui::settings::Binding;

fn theme_control(h: &Harness) -> masonry::core::WidgetId {
    match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .bindings
            .iter()
            .find_map(|(id, binding)| match binding {
                Binding::Dropdown { options, .. } if options.iter().any(|option| option == &crate::i18n::t("theme.light")) => Some(*id),
                _ => None,
            })
            .expect("переключатель темы"),
        _ => panic!("настройки не открыты"),
    }
}

fn choose_theme(h: &mut Harness, index: usize) {
    let themes = theme_control(h);
    h.act(themes, crate::ui::settings::controls::Changed::OpenMenu(masonry::kurbo::Rect::new(700.0, 300.0, 900.0, 330.0)));
    h.choose(index);
}

fn color_field(h: &Harness) -> masonry::core::WidgetId {
    h.binding("поле основного цвета", |b| matches!(b, Binding::Text { value, .. } if value.starts_with('#')))
}

fn scroll_into_view(h: &mut Harness, id: masonry::core::WidgetId) {
    let Some(Popup::Settings { dialog, .. }) = &h.app.popup else { panic!("настройки не открыты") };
    let view = h.root.get_widget(dialog.content.id()).unwrap().ctx().bounding_box();
    let row = h.root.get_widget(id).unwrap().ctx().bounding_box();
    let margin = 24.0;
    let delta = if row.y1 > view.y1 {
        -(row.y1 - view.y1 + margin)
    } else if row.y0 < view.y0 {
        view.y0 - row.y0 + margin
    } else {
        0.0
    };
    if delta != 0.0 {
        h.scroll((view.center().x, view.center().y), 1.0, (0.0, delta));
        h.settle();
    }
}

#[test]
fn primary_color_field_updates_settings() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    assert_eq!(h.section(), Some(Section::Ui));
    let field = color_field(&h);
    h.send(field, TextAction::Changed("#E05A".into()));
    assert_eq!(h.config().ui.primary_color, AppConfig::default().ui.primary_color);
    h.send(field, TextAction::Changed("#E05A2B".into()));
    assert_eq!(h.config().ui.primary_color, "#e05a2b");
    assert_eq!(h.section(), Some(Section::Ui));
    assert_eq!(theme::current().bg_accent.to_rgba8().to_u8_array(), [0xe0, 0x5a, 0x2b, 0xff]);
}

#[test]
fn compact_density_scales_layout_and_requests_rescale() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let base = h.app.interface.scale();
    assert_eq!(h.app.scale(), base);
    let effect = h.app.apply(Setter::Config(|c, _| c.ui.density = "compact".into()), Value::Index(1));
    let outcome = h.app.finish(&mut h.root, effect);
    assert!(outcome.rescale, "density change must rescale the window");
    assert_eq!(h.config().ui.density, "compact");
    assert_eq!(h.app.scale(), base * crate::ui::theme::Density::Compact.factor());
    assert!((h.app.scale() - base * 0.9).abs() < 1e-9);

    let effect = h.app.apply(Setter::Config(|c, _| c.ui.density = "comfortable".into()), Value::Index(0));
    let outcome = h.app.finish(&mut h.root, effect);
    assert!(outcome.rescale);
    assert_eq!(h.app.scale(), base);
}

#[test]
fn reading_view_follows_the_editor_font_without_a_reading_section() {
    let mut h = Harness::new();
    h.app.open_settings(&mut h.root);
    h.settle();
    assert_eq!(Section::from_key("reading"), Some(Section::Editor), "legacy Reading opens Editor settings");
    let mut config = h.config();
    config.editor.font.font_size_base = 21;
    config.editor.max_width_ch = 58;
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.restyle(&mut h.root, true, None);
    assert_eq!(theme::editor_font_settings().size, 21.0);
    assert_eq!(theme::editor_font_settings().max_width_ch, 58);
}

#[test]
fn high_contrast_profile_restyles_live() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let standard = theme::current();
    let effect = h.app.apply(Setter::Config(|c, _| c.ui.contrast = "high".into()), Value::Index(1));
    h.app.finish(&mut h.root, effect);
    assert_eq!(h.config().ui.contrast, "high");
    let high = theme::current();
    assert_ne!(high.text_primary, standard.text_primary);
    assert_ne!(high.border_default, standard.border_default);
    assert_eq!(high.text_primary.to_rgba8().to_u8_array()[3], 255);
    let effect = h.app.apply(Setter::Config(|c, _| c.ui.contrast = "standard".into()), Value::Index(0));
    h.app.finish(&mut h.root, effect);
    assert_eq!(theme::current().text_primary, standard.text_primary);
}

#[test]
fn motion_profile_changes_the_shared_motion_style() {
    use crate::ui::motion::{self, Style};
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let effect = h.app.apply(Setter::Config(|c, _| c.ui.motion = "swift".into()), Value::Index(0));
    h.app.finish(&mut h.root, effect);
    assert_eq!(h.config().ui.motion, "swift");
    assert_eq!(motion::style(), Style::Swift);
    let effect = h.app.apply(Setter::Config(|c, _| c.ui.motion = "gentle".into()), Value::Index(2));
    h.app.finish(&mut h.root, effect);
    assert_eq!(motion::style(), Style::Gentle);
    let effect = h.app.apply(Setter::Config(|c, _| c.ui.motion = "balanced".into()), Value::Index(1));
    h.app.finish(&mut h.root, effect);
    assert_eq!(motion::style(), Style::Balanced);
}

#[test]
fn system_appearance_updates_live_without_rebuilding_the_editor() {
    let mut h = Harness::new();
    let note = h.write_note("Тема.md", "Текст заметки");
    h.open(note);
    let editor = h.app.note_ids.as_ref().unwrap().body.id();
    let mut config = h.config();
    config.ui.theme = "system".into();
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.restyle(&mut h.root, false, None);
    assert!(!theme::is_dark());
    h.app.system_theme_changed(&mut h.root, true);
    assert!(theme::is_dark());
    let generation = theme::generation();
    h.app.system_theme_changed(&mut h.root, true);
    assert_eq!(theme::generation(), generation, "an unchanged desktop theme restyled the app");
    h.app.system_theme_changed(&mut h.root, false);
    assert!(!theme::is_dark());
    assert_eq!(h.config().ui.theme, "system", "desktop appearance overwrote the user's setting");
    assert_eq!(h.app.note_ids.as_ref().unwrap().body.id(), editor);
}

#[test]
fn explicit_themes_ignore_desktop_changes_but_remember_the_latest_preference() {
    let mut h = Harness::new();
    for setting in ["light", "dark", "night"] {
        let mut config = h.config();
        config.ui.theme = setting.into();
        h.app.workspace.core.settings.update_config(config).unwrap();
        h.app.restyle(&mut h.root, false, None);
        let generation = theme::generation();
        h.app.system_theme_changed(&mut h.root, true);
        h.app.system_theme_changed(&mut h.root, false);
        assert_eq!(theme::is_dark(), setting != "light");
        assert_eq!(theme::generation(), generation);
        assert!(!h.app.system_dark);
    }
    let mut config = h.config();
    config.ui.theme = "system".into();
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.restyle(&mut h.root, false, None);
    assert!(!theme::is_dark());
}

#[test]
fn primary_color_typed_into_field() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    let field = color_field(&h);
    let swatch = h.binding("образец цвета", |b| matches!(b, Binding::Color(_)));
    h.root.focus_on(Some(field));
    h.key(Key::Character("a".into()), crate::test_dir::command());
    h.type_text("#e05a2b");
    assert_eq!(h.config().ui.primary_color, "#e05a2b");
    assert_eq!(theme::current().bg_accent.to_rgba8().to_u8_array(), [0xe0, 0x5a, 0x2b, 0xff]);
    assert_eq!(
        h.root.get_widget(swatch).unwrap().downcast::<crate::ui::settings::controls::Swatch>().unwrap().inner().color(),
        Some([0xe0, 0x5a, 0x2b]),
        "the swatch follows a typed accent value"
    );
}

#[test]
fn color_picker_opens_with_the_typed_value_and_preview_updates_the_swatch() {
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    let field = color_field(&h);
    let swatch = h.binding("образец цвета", |b| matches!(b, Binding::Color(_)));
    h.root.focus_on(Some(field));
    h.key(Key::Character("a".into()), crate::test_dir::command());
    h.type_text("#e05a2b");
    let rect = h.root.get_widget(swatch).unwrap().ctx().bounding_box();
    h.click(rect.center().x, rect.center().y);
    assert!(h.menu_open(), "picker did not open");
    let picker = h.root.focused_widget().expect("picker layer focus");
    assert_eq!(
        h.root
            .get_widget(picker)
            .unwrap()
            .downcast::<crate::ui::settings::controls::ColorPicker>()
            .unwrap()
            .inner()
            .hex_value(),
        "#e05a2b",
        "the picker starts from the field value, not the last saved config"
    );
}

#[test]
fn the_night_theme_offers_its_own_list_and_remembers_the_choice() {
    use crate::ui::settings::controls::Changed;
    let mut h = Harness::new();
    h.click(242.0, 578.0);
    let nights = |h: &Harness| match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.bindings.iter().find_map(|(id, b)| matches!(b, Binding::Dropdown { options, .. } if options.contains(&"Тёплая".to_owned())).then_some(*id)),
        _ => None,
    };
    assert!(nights(&h).is_none(), "список ночных тем виден до выбора ночной темы");

    choose_theme(&mut h, 3);
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("night"));
    assert_eq!(h.config().ui.theme, "dark", "a vault theme does not rewrite the global fallback");
    let list = nights(&h).expect("список ночных тем под темой");
    h.act(list, Changed::OpenMenu(masonry::kurbo::Rect::new(700.0, 300.0, 900.0, 330.0)));
    h.choose(1);
    assert_eq!(h.config().ui.night, "warm");

    choose_theme(&mut h, 2);
    assert!(nights(&h).is_none(), "список ночных тем остался у тёмной темы");
    choose_theme(&mut h, 3);
    let Some(Popup::Settings { dialog, .. }) = &h.app.popup else { panic!("настройки закрылись") };
    assert!(matches!(dialog.bindings.get(&nights(&h).unwrap()), Some(Binding::Dropdown { selected: 1, .. })), "ночная тема забыла тёплый вариант");
}

#[test]
fn calm_themes_apply_from_the_appearance_dropdown() {
    let mut h = Harness::new();
    h.open(h.write_note("note.md", "# Calm\n\nText **bold** and `code`."));
    h.app.open_settings(&mut h.root);
    h.settle();
    choose_theme(&mut h, 4);
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("paper"));
    assert_eq!(h.config().ui.theme, "dark", "a vault theme does not rewrite the global fallback");
    assert!(!theme::is_dark());
    h.escape();
    h.settle();
    h.snapshot("theme-paper.png");
    h.app.open_settings(&mut h.root);
    h.settle();
    choose_theme(&mut h, 5);
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("dusk"));
    assert_eq!(h.config().ui.theme, "dark");
    assert!(theme::is_dark());
    h.escape();
    h.settle();
    h.snapshot("theme-dusk.png");
}

#[test]
fn custom_themes_appear_in_the_theme_dropdown_and_builtin_clears_the_override() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let mut theme = crate::vault_theme::starter(true, &crate::ui::tokens::DARK);
    theme.colors.bg_canvas = Some("#102030".into());
    theme.colors.bg_surface = Some("#182838".into());
    crate::vault_theme::save(&theme, &root, "gruvbox-dark").unwrap();
    let mut profile = h.app.vault_profile.clone();
    profile.appearance.theme = Some("gruvbox-dark".into());
    profile.save(&root).unwrap();
    h.app.reload_vault_profile(&mut h.root);
    h.settle();
    assert_eq!(
        theme::current().bg_canvas.to_rgba8().to_u8_array(),
        [0x10, 0x20, 0x30, 0xff],
        "custom theme is active"
    );

    h.app.open_settings(&mut h.root);
    h.settle();
    let options = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.bindings.values().find_map(|binding| match binding {
            Binding::Dropdown { options, .. } if options.iter().any(|option| option == &crate::i18n::t("theme.light")) => Some(options.clone()),
            _ => None,
        }),
        _ => None,
    }
    .expect("theme dropdown");
    assert!(options.iter().any(|option| option == "gruvbox-dark"), "installed custom theme is listed: {options:?}");
    assert_eq!(options.len(), crate::ui::settings::schema::BUILTIN_THEMES.len() + 1);

    choose_theme(&mut h, 1);
    h.settle();
    assert_eq!(h.config().ui.theme, "dark", "a vault theme does not rewrite the global fallback");
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("light"), "built-in themes are stored per vault");
    let (saved, error) = crate::vault_profile::VaultProfile::load(Some(&root));
    assert_eq!(error, None);
    assert_eq!(saved.appearance.theme.as_deref(), Some("light"));
    assert!(!theme::is_dark(), "built-in light theme applies after the custom one");
    assert_eq!(theme::current().bg_canvas, crate::ui::tokens::LIGHT.bg_canvas);

    choose_theme(&mut h, crate::ui::settings::schema::BUILTIN_THEMES.len());
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("gruvbox-dark"));
    assert_eq!(
        theme::current().bg_canvas.to_rgba8().to_u8_array(),
        [0x10, 0x20, 0x30, 0xff],
        "selecting the custom theme from the dropdown applies it"
    );
}

#[test]
fn switching_vaults_restores_each_vaults_builtin_and_custom_theme() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let vault_a = h.vault_root();
    let other = crate::test_dir::tempdir();
    std::fs::write(other.path().join("b.md"), "b").unwrap();

    let effect = h.app.apply(Setter::Theme, Value::Index(1));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("light"));
    let light_canvas = theme::current().bg_canvas;
    assert_eq!(h.config().ui.theme, "dark", "vault choice stays out of the shared fallback");

    h.app.switch_workspace(&mut h.root, other.path().to_path_buf());
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme, None);
    assert!(theme::is_dark(), "vault B falls back to the shared app theme");

    let effect = h.app.apply(Setter::Theme, Value::Index(4));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("paper"));
    let paper_canvas = theme::current().bg_canvas;
    assert_ne!(paper_canvas, light_canvas);

    h.app.switch_workspace(&mut h.root, vault_a.clone());
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("light"));
    assert_eq!(theme::current().bg_canvas, light_canvas, "vault A restores its own built-in theme");
    assert_eq!(h.config().ui.theme, "dark");

    let mut custom = crate::vault_theme::starter(true, &crate::ui::tokens::DARK);
    custom.colors.bg_canvas = Some("#102030".into());
    crate::vault_theme::save(&custom, &vault_a, "gruvbox-dark").unwrap();
    let effect = h.app.apply(
        Setter::Theme,
        Value::Index(crate::ui::settings::schema::BUILTIN_THEMES.len()),
    );
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("gruvbox-dark"));
    assert_eq!(theme::current().bg_canvas.to_rgba8().to_u8_array()[..3], [0x10, 0x20, 0x30]);

    h.app.switch_workspace(&mut h.root, other.path().to_path_buf());
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("paper"));
    assert_eq!(theme::current().bg_canvas, paper_canvas);

    h.app.switch_workspace(&mut h.root, vault_a);
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.theme.as_deref(), Some("gruvbox-dark"));
    assert_eq!(
        theme::current().bg_canvas.to_rgba8().to_u8_array()[..3],
        [0x10, 0x20, 0x30],
        "vault A restores its installed custom theme"
    );
}

#[test]
fn custom_vault_theme_colors_reach_editor_panels_tabs_and_capsule() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let mut custom = crate::vault_theme::starter(true, &crate::ui::tokens::DARK);
    custom.colors.bg_canvas = Some("#102030".into());
    custom.colors.bg_surface = Some("#182838".into());
    custom.colors.editor_bg = Some("#102030".into());
    custom.colors.editor_text = Some("#e6edf3".into());
    custom.colors.text_primary = Some("#e6edf3".into());
    custom.colors.text_secondary = Some("#9fb0c0".into());
    custom.colors.text_link = Some("#7cc4ff".into());
    custom.colors.border_default = Some("#33475c".into());
    custom.colors.border_subtle = Some("#243546".into());
    custom.colors.bg_accent = Some("#e05a2b".into());
    custom.colors.icon_primary = Some("#d0dae5".into());
    crate::vault_theme::save(&custom, &root, "extras-dark").unwrap();
    let mut profile = h.app.vault_profile.clone();
    profile.appearance.theme = Some("extras-dark".into());
    profile.save(&root).unwrap();
    h.app.reload_vault_profile(&mut h.root);
    h.settle();
    let note = h.write_note("theme.md", "# Theme\n\nBody text.");
    h.open(note);
    h.settle();
    let t = theme::current();
    for (name, actual, expected) in [
        ("editor_bg", t.editor_bg, [0x10, 0x20, 0x30]),
        ("bg_canvas", t.bg_canvas, [0x10, 0x20, 0x30]),
        ("bg_surface", t.bg_surface, [0x18, 0x28, 0x38]),
        ("sidebar_bg", t.sidebar_bg, [0x18, 0x28, 0x38]),
        ("tabs_bg", t.tabs_bg, [0x18, 0x28, 0x38]),
        ("panel_bg", t.panel_bg, [0x18, 0x28, 0x38]),
        ("capsule_bg", t.capsule_bg, [0x18, 0x28, 0x38]),
        ("dialog_bg", t.dialog_bg, [0x10, 0x20, 0x30]),
        ("bg_accent", t.bg_accent, [0xe0, 0x5a, 0x2b]),
    ] {
        assert_eq!(&actual.to_rgba8().to_u8_array()[..3], &expected, "{name} did not follow the custom theme");
    }
    h.snapshot("custom-vault-theme.png");
}

#[test]
fn css_snippets_are_listed_toggled_and_apply_over_the_theme() {
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join(".milly/snippets")).unwrap();
    std::fs::write(
        root.join(".milly/snippets/accent.css"),
        "--background-primary: #102030;\n--text-accent: #123456;\n",
    )
    .unwrap();
    let mut profile = h.app.vault_profile.clone();
    profile.appearance.snippets = vec!["accent".into()];
    profile.save(&root).unwrap();
    h.app.reload_vault_profile(&mut h.root);
    h.settle();
    assert_eq!(
        theme::current().bg_canvas.to_rgba8().to_u8_array()[..3],
        [0x10, 0x20, 0x30],
        "the selected snippet colours the active palette"
    );
    assert_eq!(
        theme::current().text_link.to_rgba8().to_u8_array()[..3],
        [0x12, 0x34, 0x56]
    );

    h.app.open_settings(&mut h.root);
    h.settle();
    let ctx = h.app.settings_context(Section::Ui, None, 0);
    assert_eq!(ctx.vault_snippets, ["accent"]);
    assert_eq!(ctx.vault_snippet_selection, ["accent"]);
    let blocks = crate::ui::settings::schema::blocks(Section::Ui, &h.config(), &ctx);
    let snippets = blocks
        .iter()
        .find(|block| block.title == crate::i18n::t("settings.ui.snippets"))
        .expect("CSS snippets block");
    assert_eq!(snippets.rows.len(), 1);
    assert_eq!(snippets.rows[0].label, "accent");
    assert!(matches!(snippets.rows[0].control, crate::ui::settings::schema::Control::Switch(true)));
    assert!(matches!(snippets.rows[0].setter, Some(Setter::Snippet(0))));

    let effect = h.app.apply(Setter::Snippet(0), Value::Bool(false));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert!(h.app.vault_profile.appearance.snippets.is_empty());
    let (saved, error) = crate::vault_profile::VaultProfile::load(Some(&root));
    assert_eq!(error, None);
    assert!(saved.appearance.snippets.is_empty(), "snippet toggle persists in vault.toml");
    let ctx = h.app.settings_context(Section::Ui, None, 0);
    let blocks = crate::ui::settings::schema::blocks(Section::Ui, &h.config(), &ctx);
    let snippets = blocks
        .iter()
        .find(|block| block.title == crate::i18n::t("settings.ui.snippets"))
        .expect("CSS snippets block stays visible while a snippet file exists");
    assert!(matches!(snippets.rows[0].control, crate::ui::settings::schema::Control::Switch(false)));

    let effect = h.app.apply(Setter::Snippet(0), Value::Bool(true));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert_eq!(h.app.vault_profile.appearance.snippets, ["accent"]);
    assert_eq!(
        theme::current().bg_canvas.to_rgba8().to_u8_array()[..3],
        [0x10, 0x20, 0x30]
    );
    h.escape();
    h.settle();
    h.app.reload_vault_profile(&mut h.root);
}

#[test]
fn right_panel_tabs_can_be_hidden_below_the_last_one_and_restored() {
    use crate::links::Mode;
    use crate::ui::settings::schema::{Setter, Value};
    let mut h = Harness::new();
    h.app.interface.set_panel_mode("backlinks");
    h.app.request_panel(&mut h.root);
    h.settle();
    assert!(h.app.chrome.as_ref().unwrap().panel_parts.modes.iter().any(|(_, mode)| *mode == Mode::Backlinks));

    let effect = h.app.apply(Setter::PanelTab("backlinks"), Value::Bool(false));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert!(!h.config().ui.panel_tabs.iter().any(|key| key == "backlinks"));
    assert_eq!(h.app.panel_mode(), Mode::Properties, "hidden current tab falls back to the first visible one");
    assert!(
        h.app.chrome.as_ref().unwrap().panel_parts.modes.iter().all(|(_, mode)| *mode != Mode::Backlinks),
        "hidden right-sidebar tab is not shown in the panel header"
    );

    let effect = h.app.apply(Setter::PanelTab("backlinks"), Value::Bool(true));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert!(h.config().ui.panel_tabs.iter().any(|key| key == "backlinks"));
    assert!(
        h.app.chrome.as_ref().unwrap().panel_parts.modes.iter().any(|(_, mode)| *mode == Mode::Backlinks),
        "restored tab is back in the panel header"
    );

    let mut only_properties = h.config();
    only_properties.ui.panel_tabs = vec!["properties".into()];
    h.app.workspace.core.settings.update_config(only_properties).unwrap();
    let before = h.config().ui.panel_tabs;
    let effect = h.app.apply(Setter::PanelTab("properties"), Value::Bool(false));
    assert!(matches!(effect, crate::app::settings::Effect::None));
    assert_eq!(h.config().ui.panel_tabs, before, "the last visible tab cannot be disabled");
}

#[test]
fn restyle_matches_fresh_build() {
    let mut h = Harness::new();
    let note = h.write_note("заметка.md", "Текст заметки с [[ссылкой]] и **жирным**.\n\n- пункт\n- [ ] задача");
    h.open(note);
    h.app.open_settings(&mut h.root);
    let templates = h.nav(Section::Data);
    h.act(templates, crate::ui::widgets::Pressed);
    h.settle();
    let mut config = h.config();
    config.ui.theme = "light".into();
    config.ui.primary_color = "#e0457b".into();
    config.ui.font.font_size_base = 16;
    config.ui.font.font_weight = 500;
    config.editor.font.font_size_base = 19;
    config.editor.line_height = 1.8;
    config.editor.max_width_ch = 60;
    h.app.workspace.core.settings.update_config(config).unwrap();
    let ids_before: Vec<_> = h.app.note_ids.as_ref().map(|ids| ids.body.id()).into_iter().collect();
    h.app.restyle(&mut h.root, true, None);
    h.settle();
    let live = h.frame(W as u16, H as u16, 1.0);
    assert_eq!(h.app.note_ids.as_ref().map(|ids| ids.body.id()).into_iter().collect::<Vec<_>>(), ids_before, "restyle пересоздал редактор");
    h.app.rebuild(&mut h.root);
    h.settle();
    let fresh = h.frame(W as u16, H as u16, 1.0);
    dump("restyle-live.png", &live);
    dump("restyle-fresh.png", &fresh);
    let differ = differing_pixels(live.frame_pixels(), fresh.frame_pixels());
    assert_eq!(differ, 0, "после restyle кадр отличается от собранного заново в {differ} пикселях");
}

#[test]
fn color_picker_previews_live_and_saves_on_close() {
    let mut h = Harness::new();
    h.app.open_settings(&mut h.root);
    h.settle();
    let swatch = h.binding("образец цвета", |b| matches!(b, Binding::Color(_)));
    scroll_into_view(&mut h, swatch);
    let rect = h.root.get_widget(swatch).unwrap().ctx().bounding_box();
    h.click(rect.center().x, rect.center().y);
    assert!(h.menu_open(), "колорпикер не открылся");
    let before = h.config().ui.primary_color;
    let accent = theme::current().bg_accent;
    let picker = h.root.focused_widget().expect("фокус в колорпикере");
    let area = h.root.get_widget(picker).unwrap().ctx().bounding_box();
    let mut s = pointer_at(area.x0 + 30.0, area.y0 + 70.0, 1.0);
    s.buttons.insert(PointerButton::Primary);
    h.root.handle_pointer_event(PointerEvent::Down(primary(s.clone())));
    s.position = PhysicalPosition::new(area.x0 + 150.0, area.y0 + 100.0);
    h.root.handle_pointer_event(moved(MOUSE, s.clone()));
    s.buttons.remove(PointerButton::Primary);
    h.root.handle_pointer_event(PointerEvent::Up(primary(s)));
    h.deliver();
    assert_ne!(theme::current().bg_accent, accent, "цвет не применился вживую");
    let preview = theme::current().bg_accent.to_rgba8();
    assert_eq!(
        h.root.get_widget(swatch).unwrap().downcast::<crate::ui::settings::controls::Swatch>().unwrap().inner().color(),
        Some([preview.r, preview.g, preview.b]),
        "the settings swatch previews the picked color live"
    );
    assert_eq!(h.config().ui.primary_color, before, "настройки записаны раньше закрытия");
    h.snapshot("picker.png");
    h.escape();
    assert!(!h.menu_open(), "колорпикер не закрылся");
    assert_ne!(h.config().ui.primary_color, before, "цвет не сохранился при закрытии");
}

#[test]
fn a_preset_swatch_sets_the_accent_at_once_and_is_saved_on_close() {
    let mut h = Harness::new();
    h.app.open_settings(&mut h.root);
    h.settle();
    let swatch = h.binding("образец цвета", |b| matches!(b, Binding::Color(_)));
    scroll_into_view(&mut h, swatch);
    let rect = h.root.get_widget(swatch).unwrap().ctx().bounding_box();
    h.click(rect.center().x, rect.center().y);
    assert!(h.menu_open(), "колорпикер не открылся");
    let picker = h.root.focused_widget().expect("фокус в колорпикере");
    let area = h.root.get_widget(picker).unwrap().ctx().bounding_box();
    h.click(area.x0 + 12.0 + 22.0 + 15.2 + 11.0, area.y0 + 12.0 + 11.0);
    assert_eq!(theme::current().bg_accent.to_rgba8().to_u8_array(), [0x93, 0x33, 0xea, 0xff], "второй готовый цвет не применился");
    h.escape();
    assert_eq!(h.config().ui.primary_color, "#9333ea");
}
