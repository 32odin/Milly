use super::*;
use crate::updater::Attempt;

#[test]
fn app_starts_with_manual_update_popup_after_repeated_failures() {
    let h = Harness::new();
    let data_dir = h.app.workspace.data_dir.clone();

    // Симулируем 2 неудачные попытки обновления до новой версии
    Attempt::record(&data_dir, "99.0.0", "https://example.com/download");
    Attempt::record(&data_dir, "99.0.0", "https://example.com/download");

    // Перезапуск приложения с тем же каталогом данных
    let mut h = h.restarted(1.0);
    h.app.on_core_events(&mut h.root);
    let _ = h.root.redraw();

    // Проверяем, что открылся диалог предложения скачать вручную
    assert!(
        matches!(h.app.popup, Some(Popup::Info(_, crate::app::confirm::Confirmed::ManualUpdate(_)))),
        "диалог ручного обновления не открылся после неудачных попыток"
    );

    // Закрытие по Escape
    h.escape();
    assert!(h.app.popup.is_none(), "диалог ручного обновления не закрылся по Escape");
}

#[test]
fn a_dismissed_update_leaves_only_the_settings_row() {
    let mut h = Harness::new();
    h.app.updater.offer("99.0.0");
    h.app.on_core_events(&mut h.root);
    let close = h.app.update.bar.as_ref().map(|(_, bar)| bar.close).expect("полоса обновления показана");
    h.act(close, crate::ui::widgets::Pressed);
    assert!(h.app.update.bar.is_none(), "полоса не закрылась");
    assert!(h.app.interface.update_dismissed("99.0.0"));
    h.app.rebuild(&mut h.root);
    assert!(h.app.update.bar.is_none(), "закрытая версия снова предложена");
}

#[test]
fn test_version_override_applies_to_updater_and_about() {
    use crate::ui::settings::schema::{blocks, Context, Section, Setter, Value};

    let mut h = Harness::new();
    let config = h.config();
    let mut ctx = Context::new(1.0);
    ctx.update = Some(crate::updater::Status::Idle);
    let row = blocks(Section::System, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == crate::i18n::t("settings.system.testVersion"))
        .expect("System exposes the test version field");
    let setter = row.setter.expect("test version row writes config");
    assert!(matches!(setter, Setter::Config(_)));
    h.app.apply(setter, Value::Text("0.4.9".into()));
    assert_eq!(h.config().updates.version_override, "0.4.9");
    assert_eq!(h.app.updater.current_version(), "0.4.9");

    let expected = crate::i18n::t_with("settings.system.version", &[("version", "0.4.9")]);
    assert!(
        blocks(Section::System, &h.config(), &ctx)
            .into_iter()
            .flat_map(|block| block.rows)
            .any(|row| row.label == expected),
        "About shows the overridden version"
    );

    h.app.apply(setter, Value::Text(String::new()));
    assert_eq!(h.app.updater.current_version(), crate::updater::actual_version());
    let config = h.config();
    assert!(config.updates.version_override.is_empty());
}

#[test]
fn startup_uses_a_persisted_test_version_override() {
    let h = Harness::new();
    let mut config = h.config();
    config.updates.version_override = "0.4.9".into();
    h.app.workspace.core.settings.update_config(config).unwrap();
    let h = h.restarted(1.0);
    assert_eq!(h.app.updater.current_version(), "0.4.9");
}
