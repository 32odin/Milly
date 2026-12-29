use std::collections::HashMap;

use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{BorderWidth, CornerRadius, Gap, Padding};
use masonry::widgets::Flex;

use super::Binding;
use super::control::{LEADING, button_widget, control_widget, status};
use super::controls::Segmented;
use super::row::SettingRow;
use super::schema::{Block, Control, Crumb, Row, SectionIntro, Tabs};
use crate::ui::scroll::ScrollArea;
use crate::ui::style;
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{Chip, ChipTone, ControlSize, Countdown, Font, Label, Leading, LogoView, PluginTile, Rule, Scale, TextButton, ThemePreview, Variant, Wrap};

pub(super) fn breadcrumb_widget(crumbs: Vec<Crumb>, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<Wrap> {
    let mut children: Vec<NewWidget<dyn Widget>> = Vec::new();
    for (index, crumb) in crumbs.into_iter().enumerate() {
        if index > 0 {
            children.push(NewWidget::new(Label::role("›", TextRole::Caption)).erased());
        }
        if let Some(action) = crumb.action {
            let button = NewWidget::new(TextButton::new(crumb.label, Variant::Secondary).size(ControlSize::Xs));
            bindings.insert(button.id(), Binding::Button(action));
            children.push(button.erased());
        } else {
            children.push(
                NewWidget::new(
                    Label::role(&crumb.label, TextRole::Caption).weight(number::FONT_WEIGHT_UI_STRONG as f32),
                )
                .erased(),
            );
        }
    }
    Wrap::new(children, size::GAP_SM).with_props(PropertySet::new().with(Padding {
        top: Length::ZERO,
        bottom: Length::ZERO,
        left: Length::px(size::GAP_LG),
        right: Length::ZERO,
    }))
}

pub(super) fn tabs_widget(tabs: Tabs, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<Flex> {
    let widget = Segmented::new(tabs.options, tabs.selected);
    bindings.insert(widget.id(), Binding::Choice(tabs.setter));
    let row = NewWidget::new(Flex::row().with_fixed(widget));
    NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Start).with_fixed(row)).with_props(PropertySet::new().with(Padding {
        top: Length::ZERO,
        bottom: Length::px(size::GAP_MD),
        left: Length::px(size::GAP_LG),
        right: Length::px(size::GAP_LG),
    }))
}

pub(super) fn intro_widget(intro: SectionIntro, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<Flex> {
    let mut column = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(NewWidget::new(Label::role(&intro.description, TextRole::Description).selectable()));
    if !intro.actions.is_empty() {
        let buttons = intro.actions.iter().map(|button| button_widget(button, bindings).0).collect();
        column = column.with_fixed(Wrap::new(buttons, size::GAP_SM));
    }
    NewWidget::new(column)
        .with_class(style::CARD)
        .with_props(
            PropertySet::new()
                .with(Gap::new(Length::px(size::GAP_LG)))
                .with(Padding::all(Length::px(size::SPACE_20)))
                .with(CornerRadius { radius: Length::px(size::RADIUS_2XL) }),
        )
}

pub(super) fn rows_column(rows: Vec<Row>, bindings: &mut HashMap<WidgetId, Binding>) -> Flex {
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let count = rows.len();
    for (i, row) in rows.into_iter().enumerate() {
        column = column.with_fixed(row_widget(row, bindings));
        if i + 1 < count {
            column = column.with_fixed(Rule::divider());
        }
    }
    column
}

pub(crate) fn block_widget(block: Block, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<Flex> {
    let card = NewWidget::new(rows_column(block.rows, bindings)).with_class(style::CARD).with_props(
        PropertySet::new()
            .with(CornerRadius { radius: Length::px(size::RADIUS_2XL) })
            .with(Padding { top: Length::ZERO, bottom: Length::ZERO, left: Length::px(size::SPACE_20), right: Length::px(size::SPACE_20) }),
    );
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    if !block.title.trim().is_empty() {
        let title = NewWidget::new(Flex::row().with(NewWidget::new(text::section(&block.title).selectable()), 1.0))
            .with_props(PropertySet::new().with(Padding {
                top: Length::px(size::SPACE_16),
                bottom: Length::px(size::SPACE_12),
                left: Length::px(size::SPACE_20),
                right: Length::px(size::SPACE_20),
            }));
        column = column.with_fixed(title);
    }
    NewWidget::new(column.with_fixed(card))
}

fn chip_tone(tone: super::schema::Tone) -> ChipTone {
    match tone {
        super::schema::Tone::Success => ChipTone::Success,
        super::schema::Tone::Danger => ChipTone::Danger,
        super::schema::Tone::Muted => ChipTone::Muted,
        super::schema::Tone::Secondary => ChipTone::Neutral,
    }
}

fn row_widget(row: Row, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<dyn Widget> {
    let code = row.code.clone();
    let mut text = Flex::column().main_axis_alignment(MainAxisAlignment::Center).cross_axis_alignment(CrossAxisAlignment::Stretch);
    let name = NewWidget::new(Label::role(&row.label, TextRole::Label).selectable());
    text = match &row.tag {
        Some((tag, tone)) => text.with_fixed(
            NewWidget::new(Flex::row().with_fixed(name).with_fixed(Chip::badge(tag, chip_tone(*tone))))
                .with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_LG)))),
        ),
        None => text.with_fixed(name),
    };
    if let Some(description) = &row.description {
        text = text.with_fixed(NewWidget::new(Label::role(description, TextRole::Description).selectable()));
    }
    if let Some(error) = &row.error {
        text = text.with_fixed(status(error, super::schema::Tone::Danger));
    }
    if let Some((at, format)) = row.countdown {
        text = text.with_fixed(Countdown::new(at, format, |t| t.text_tertiary, LEADING));
    }
    if let Control::Status { text: line, tone } = &row.control {
        text = text.with_fixed(status(line, *tone));
    }
    let text = NewWidget::new(text).with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_MD))));
    let text = match (row.icon, row.logo) {
        (Some(icon), _) => NewWidget::new(
            Flex::row()
                .with_fixed(PluginTile::new(icon.icon, icon.tone, if icon.large { size::SIZE_40 } else { size::SIZE_32 }))
                .with(text, 1.0),
        )
        .with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_LG)))),
        (None, Some(logo)) => NewWidget::new(Flex::row().with_fixed(LogoView::new(logo)).with(text, 1.0)).with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_LG)))),
        (None, None) => text,
    };
    let text = match row.preview.as_deref().and_then(|path| crate::images::load(path)) {
        Some(image) => NewWidget::new(
            Flex::row()
                .cross_axis_alignment(CrossAxisAlignment::Center)
                .with_fixed(ThemePreview::new(image))
                .with(text, 1.0),
        )
        .with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_XL)))),
        None => text,
    };
    let mut control = control_widget(&row, bindings);
    if !row.extra.is_empty() {
        // Keep switches at the row's trailing edge: action buttons that appear
        // and disappear next to them must not shift the switch itself.
        let leading = matches!(row.control, Control::Switch(_) | Control::Locked(_));
        let mut group = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
        if leading {
            for button in &row.extra {
                let (widget, _) = button_widget(button, bindings);
                group = group.with_fixed(widget);
            }
            group = group.with_fixed(control);
        } else {
            group = group.with_fixed(control);
            for button in &row.extra {
                let (widget, _) = button_widget(button, bindings);
                group = group.with_fixed(widget);
            }
        }
        control = NewWidget::new(group)
            .with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_MD))))
            .erased();
    }
    let line = SettingRow::new(text, control);
    let Some(code) = code else {
        return line.with_props(PropertySet::new().with(Padding::from_vh(Length::px(size::GAP_XL), Length::ZERO))).erased();
    };
    let line = line.with_props(PropertySet::new().with(Padding {
        top: Length::px(size::GAP_XL),
        bottom: Length::px(size::GAP_XL),
        left: Length::ZERO,
        right: Length::ZERO,
    }));
    let column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(line).with_fixed(code_block(&code));
    NewWidget::new(column)
        .with_props(PropertySet::new().with(Padding {
            top: Length::ZERO,
            bottom: Length::px(size::GAP_XL),
            left: Length::ZERO,
            right: Length::ZERO,
        }))
        .erased()
}

fn code_block(code: &str) -> NewWidget<Flex> {
    let text = Label::new(code, |t| t.text_secondary)
        .selectable()
        .font(Font::Mono)
        .scale(Scale::Small)
        .leading(Leading::Times(number::FONT_LINE_HEIGHT_NORMAL as f32))
        .nowrap();
    let text = NewWidget::new(text).with_props(PropertySet::new().with(Padding::all(Length::px(size::GAP_LG))));
    NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(NewWidget::new(ScrollArea::horizontal(text))))
        .with_props(PropertySet::new().with(BorderWidth { width: Length::px(size::BORDER_1) }).with(CornerRadius { radius: Length::px(size::BLOCK_RADIUS) }))
        .with_class(style::BLOCK)
}
