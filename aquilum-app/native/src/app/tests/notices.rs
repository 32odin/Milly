use super::*;
use crate::ui::widgets::Pressed;

fn notice_text(h: &Harness) -> Option<String> {
    let slot = h.app.chrome.as_ref()?.notice.get(&h.root)?;
    slot.children().into_iter().flat_map(texts).next()
}

fn close_notice(h: &mut Harness) {
    let close = h.app.notices.test_ids().close.expect("кнопка закрытия уведомления");
    h.act(close, Pressed);
}

#[test]
fn update_bar_and_errors_are_queued_without_overwriting_each_other() {
    let mut h = Harness::new();
    h.app.updater.offer("99.0.0");
    h.app.on_core_events(&mut h.root);
    h.settle();
    assert!(h.app.update.bar.is_some(), "панель обновления не показана");

    h.app.notify_error(&mut h.root, "Сбой действия");
    h.settle();
    assert!(h.app.update.bar.is_none(), "ошибка не перекрыла панель обновления");
    assert_eq!(notice_text(&h).as_deref(), Some("Сбой действия"));
    assert_eq!(h.app.notices.head(), Some(&crate::app::notice::NoticeKey::Flash("Сбой действия".into())));

    close_notice(&mut h);
    h.settle();
    assert_eq!(h.app.update.bar.as_ref().map(|(version, _)| version.as_str()), Some("99.0.0"), "панель обновления вернулась после закрытия ошибки");
    let close = h.app.update.bar.as_ref().unwrap().1.close;
    h.act(close, Pressed);
    h.settle();
    assert!(h.app.update.bar.is_none(), "панель обновления не закрылась");
    assert!(h.app.interface.update_dismissed("99.0.0"));
    h.app.rebuild(&mut h.root);
    assert!(h.app.update.bar.is_none(), "закрытая панель обновления вернулась после пересборки");
}

#[test]
fn dictation_errors_and_update_bar_share_the_queue() {
    let mut h = Harness::new();
    h.app.updater.offer("99.0.0");
    h.app.on_core_events(&mut h.root);
    h.app.set_dictation_error_for_test(&mut h.root, Some("Нет микрофона"));
    h.settle();
    assert!(h.app.update.bar.is_none(), "ошибка диктовки должна быть на переднем плане");
    assert_eq!(notice_text(&h).as_deref(), Some("Нет микрофона"));

    close_notice(&mut h);
    h.settle();
    assert_eq!(h.app.update.bar.as_ref().map(|(version, _)| version.as_str()), Some("99.0.0"), "панель обновления вернулась после ошибки диктовки");

    h.app.set_dictation_error_for_test(&mut h.root, Some("Ошибка диктовки"));
    h.settle();
    assert_eq!(notice_text(&h).as_deref(), Some("Ошибка диктовки"));
    h.app.set_dictation_error_for_test(&mut h.root, None);
    h.settle();
    assert_eq!(h.app.update.bar.as_ref().map(|(version, _)| version.as_str()), Some("99.0.0"), "исчезнувшая ошибка диктовки вернула панель обновления");
}

#[test]
fn error_notices_keep_the_order_they_were_raised() {
    let mut h = Harness::new();
    h.app.notify_error(&mut h.root, "Первая ошибка");
    h.app.notify_error(&mut h.root, "Вторая ошибка");
    h.settle();
    assert_eq!(notice_text(&h).as_deref(), Some("Вторая ошибка"));
    close_notice(&mut h);
    h.settle();
    assert_eq!(notice_text(&h).as_deref(), Some("Первая ошибка"));
    close_notice(&mut h);
    h.settle();
    assert_eq!(notice_text(&h), None);
}
