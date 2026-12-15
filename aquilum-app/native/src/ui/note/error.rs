use std::path::Path;

use masonry::core::{NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{Gap, Padding};
use masonry::widgets::{Flex, SizedBox};

use crate::i18n::{t, t_with};
use crate::ui::icons;
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{ControlSize, IconView, Label, TextButton, Variant};

pub struct SaveErrorIds {
    pub retry: WidgetId,
}

pub struct OpenErrorIds {
    pub retry: WidgetId,
    pub reveal: WidgetId,
    pub close: WidgetId,
}

/// Баннер об ошибке сохранения, размещаемый над заголовком открытой заметки.
pub fn save_error_banner(text: &str) -> (NewWidget<Flex>, SaveErrorIds) {
    let retry = NewWidget::new(TextButton::new(t("editor.saveRetry"), Variant::Primary).size(ControlSize::S));
    let retry_id = retry.id();

    let label = NewWidget::new(Label::role(text, TextRole::Error));
    let mut row = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
    row = row.with(label, 1.0).with_fixed(retry);

    let banner = NewWidget::new(row)
        .with_props(PropertySet::new().with(Padding::all(Length::px(size::SPACE_8))).with(Gap::new(Length::px(size::SPACE_8))))
        .with_class(crate::ui::style::DANGER);

    (banner, SaveErrorIds { retry: retry_id })
}

/// Полноразмерный экран ошибки, если заметку не удалось прочитать с диска.
pub fn open_error_page(path: &Path, error: &str) -> (NewWidget<Flex>, OpenErrorIds) {
    let file_str = path.to_string_lossy();
    let desc = t_with("editor.openFailed", &[("path", &file_str), ("reason", error)]);

    let retry = NewWidget::new(TextButton::new(t("error.retry"), Variant::Primary).size(ControlSize::S));
    let reveal = NewWidget::new(TextButton::new(t("editor.revealFile"), Variant::Ghost).size(ControlSize::S));
    let close = NewWidget::new(TextButton::new(t("editor.close"), Variant::Ghost).size(ControlSize::S));

    let (retry_id, reveal_id, close_id) = (retry.id(), reveal.id(), close.id());

    let actions = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .main_axis_alignment(MainAxisAlignment::Center)
        .with_fixed(retry)
        .with_fixed(reveal)
        .with_fixed(close);
    let actions = NewWidget::new(actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));

    let icon = IconView::new(icons::FILE_X, size::SIZE_32, size::ICON_S_SIZE, number::ICON_S_STROKE, |t| t.icon_muted);
    let title = NewWidget::new(text::heading(&t("editor.openFailedTitle")));
    let desc_w = NewWidget::new(Label::role(&desc, TextRole::Error));

    let content = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .main_axis_alignment(MainAxisAlignment::Center)
        .with_fixed(icon)
        .with_fixed(NewWidget::new(SizedBox::empty().height(Length::px(size::SPACE_12))))
        .with_fixed(title)
        .with_fixed(NewWidget::new(SizedBox::empty().height(Length::px(size::SPACE_8))))
        .with_fixed(desc_w)
        .with_fixed(NewWidget::new(SizedBox::empty().height(Length::px(size::SPACE_20))))
        .with_fixed(actions);

    let page = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .main_axis_alignment(MainAxisAlignment::Center)
        .with(NewWidget::new(content), 1.0);

    let page = NewWidget::new(page).with_class(crate::ui::style::EDITOR);

    (page, OpenErrorIds { retry: retry_id, reveal: reveal_id, close: close_id })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme;

    #[test]
    fn save_and_open_error_retries_share_one_button_size() {
        let _theme = theme::test_lock();
        let (banner, save) = save_error_banner("Не удалось сохранить");
        let (mut root, _) = crate::test_dir::watched(banner.erased(), 480, 120);
        let _ = root.redraw();
        let save_height = root.get_widget(save.retry).unwrap().ctx().bounding_box().height();

        let dir = crate::test_dir::tempdir();
        let path = dir.path().join("a.md");
        let (page, open) = open_error_page(&path, "нет доступа");
        let (mut root, _) = crate::test_dir::watched(page.erased(), 640, 480);
        let _ = root.redraw();
        let open_height = root.get_widget(open.retry).unwrap().ctx().bounding_box().height();
        assert_eq!((save_height, open_height), (ControlSize::S.height(), ControlSize::S.height()), "retry buttons in save and open errors use one size");
    }
}
