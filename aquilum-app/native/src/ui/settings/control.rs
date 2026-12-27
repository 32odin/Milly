use std::collections::HashMap;

use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::Gap;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{Flex, FlexBasis, FlexParams, SizedBox};

use super::Binding;
use super::controls::{DropdownButton, InputBox, SecretField, Segmented, Swatch, Switch};
use super::schema::{self, Action, ButtonIcon, Control, Indicator, Row, Tone};
use crate::i18n::t;
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::text::{self, TextRole, selectable};
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{ControlSize, IconButton, IconView, Label, Leading, Paint, TextButton, Variant};
use crate::ui::{icons, style};

pub(super) const LEADING: Leading = Leading::Times(number::FONT_LINE_HEIGHT_TIGHT as f32);

pub(super) fn status(text: &str, tone: Tone) -> NewWidget<Label> {
    if tone == Tone::Danger {
        return NewWidget::new(Label::role(text, TextRole::Error).selectable());
    }
    let paint: Paint = match tone {
        Tone::Muted => |t| t.text_tertiary,
        Tone::Secondary => |t| t.text_secondary,
        Tone::Danger => unreachable!(),
        Tone::Success => |t| t.icon_success,
    };
    selectable(text, paint, None, LEADING)
}

fn text_field(value: &str, centered: bool) -> NewWidget<TextEditor> {
    let mut field = TextEditor::single_line(value).styled(|| style::ui_text(text::control_line_height(size::INPUT_CONTENT_HEIGHT) as f32));
    if centered {
        field = field.centered();
    }
    NewWidget::new(field).with_class(style::FIELD)
}

fn plain_input(
    bindings: &mut HashMap<WidgetId, Binding>,
    field: NewWidget<TextEditor>,
    binding: Option<Binding>,
    commit: bool,
) -> NewWidget<dyn Widget> {
    let handle = Handle::of(&field);
    let bound = binding.is_some();
    if let Some(binding) = binding {
        bindings.insert(field.id(), binding);
    }
    let input = InputBox::new(field, size::INPUT_WIDTH);
    if commit && bound {
        bindings.insert(input.id(), Binding::Commit(handle));
    }
    input.erased()
}

fn stepper_input(bindings: &mut HashMap<WidgetId, Binding>, setter: Option<schema::Setter>, number: &schema::Number) -> NewWidget<dyn Widget> {
    let field = text_field(&schema::format_number(number.value), true);
    let handle = Handle::of(&field);
    let field_id = field.id();
    let step = |icon, label: &str, enabled: bool| NewWidget::new(IconButton::new(icon, t(label)).stepper()).disabled(!enabled);
    let minus = step(icons::MINUS, "common.decrease", number.value > number.min);
    let plus = step(icons::PLUS, "common.increase", number.value < number.max);
    let (minus_id, plus_id) = (minus.id(), plus.id());
    if let Some(setter) = setter {
        bindings.insert(field_id, Binding::Number { setter, number: number.clone(), minus: Some(minus_id), plus: Some(plus_id) });
        bindings.insert(minus_id, Binding::Step { field: field_id, direction: -1.0 });
        bindings.insert(plus_id, Binding::Step { field: field_id, direction: 1.0 });
    }
    let control = ControlSize::M.fit();
    let width = 4.0 * size::FONT_SIZE_UI_BASE * 0.6 + 2.0 * control.field_padding().0;
    let input = InputBox::new(field, width.ceil());
    if setter.is_some() && number.commit {
        bindings.insert(input.id(), Binding::Commit(handle));
    }
    let row = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(minus)
        .with_fixed(input)
        .with_fixed(plus);
    NewWidget::new(row)
        .with_props(PropertySet::new().with(Gap::new(Length::px(size::INPUT_GAP))))
        .erased()
}

fn color_input(bindings: &mut HashMap<WidgetId, Binding>, setter: Option<schema::Setter>, hex: &str, label: &str) -> NewWidget<dyn Widget> {
    let field = text_field(&hex.to_uppercase(), false);
    let swatch = Swatch::new(hex, label);
    if let Some(setter) = setter {
        bindings.insert(field.id(), Binding::Text { setter, commit: false, value: hex.to_owned() });
        bindings.insert(swatch.id(), Binding::Color(setter));
    }
    let inner = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with_fixed(swatch).with(field, 1.0);
    let inner = NewWidget::new(inner).with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_MD))));
    InputBox::new(inner, size::INPUT_WIDTH).erased()
}

fn secret_input(bindings: &mut HashMap<WidgetId, Binding>, setter: Option<schema::Setter>, saved: bool, available: bool) -> NewWidget<dyn Widget> {
    let field = SecretField::new(saved);
    let handle = Handle::of(&field);
    if let Some(setter) = setter {
        bindings.insert(field.id(), Binding::Secret { setter, field: handle });
    }
    let field = if available { field } else { field.disabled(true) };
    let input = InputBox::new(field, size::INPUT_WIDTH);
    let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(input, 1.0);
    let actions = match setter {
        Some(schema::Setter::Plugin(index)) => {
            Some((Action::PluginSecretSave(index), Action::PluginSecretClear(index)))
        }
        Some(schema::Setter::GithubToken) => {
            Some((Action::GithubTokenSave, Action::GithubTokenClear))
        }
        _ => None,
    };
    if let Some((save_action, clear_action)) = actions {
        let save = NewWidget::new(TextButton::new(t("settings.plugins.secretSave"), Variant::Secondary)).disabled(!available).erased();
        bindings.insert(save.id(), Binding::Button(save_action));
        let clear = NewWidget::new(TextButton::new(t("settings.plugins.secretClear"), Variant::Secondary)).disabled(!available || !saved).erased();
        bindings.insert(clear.id(), Binding::Button(clear_action));
        row = row.with_fixed(save).with_fixed(clear);
    }
    NewWidget::new(row).with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_MD)))).erased()
}

pub(super) fn button_widget(button: &schema::Button, bindings: &mut HashMap<WidgetId, Binding>) -> (NewWidget<dyn Widget>, f64) {
    let (widget, grow) = match button.icon {
        Some(icon) => {
            let icon = match icon {
                ButtonIcon::Folder => icons::FOLDER,
                ButtonIcon::Trash => icons::TRASH,
                ButtonIcon::Upload => icons::UPLOAD,
                ButtonIcon::Copy => icons::COPY,
                ButtonIcon::Copied => icons::CHECK,
                ButtonIcon::More => icons::MORE_HORIZONTAL,
                ButtonIcon::Undo => icons::UNDO,
                ButtonIcon::Settings => icons::SETTINGS,
            };
            (NewWidget::new(IconButton::new(icon, &button.label)).disabled(!button.enabled).erased(), 0.0)
        }
        None => {
            let text = TextButton::new(&button.label, Variant::Secondary);
            let text = if matches!(button.action, Action::OpenUrl(_)) { text.icon_after(icons::ARROW_UP_RIGHT) } else { text };
            (NewWidget::new(text).disabled(!button.enabled).erased(), 1.0)
        }
    };
    bindings.insert(widget.id(), Binding::Button(button.action.clone()));
    (widget, grow)
}

fn buttons_row(buttons: &[schema::Button], indicator: Option<Indicator>, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<dyn Widget> {
    let mut flex = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    if let Some(indicator) = indicator {
        let (icon, color): (_, crate::ui::widgets::Paint) = match indicator {
            Indicator::Syncing => (icons::REFRESH_CW, |t| t.icon_warning),
            Indicator::Failed => (icons::TRIANGLE_ALERT, |t| t.icon_muted),
        };
        let view = IconView::new(icon, size::SIZE_32, size::ICON_M_SIZE, number::ICON_M_STROKE, color);
        flex = flex.with_fixed(if indicator == Indicator::Syncing { IconView::spinning(view) } else { view });
    }
    for button in buttons {
        let (widget, grow) = button_widget(button, bindings);
        flex = flex.with(widget, FlexParams::new(grow, FlexBasis::Auto, None));
    }
    NewWidget::new(flex).with_props(PropertySet::new().with(Gap::new(Length::px(size::GAP_MD)))).erased()
}

pub(super) fn control_widget(row: &Row, bindings: &mut HashMap<WidgetId, Binding>) -> NewWidget<dyn Widget> {
    let setter = row.setter;
    match &row.control {
        Control::Switch(on) => {
            let widget = Switch::new(*on, &row.label);
            if let Some(setter) = setter {
                bindings.insert(widget.id(), Binding::Switch(setter));
            }
            widget.erased()
        }
        Control::Locked(on) => Switch::locked(*on, &row.label).erased(),
        Control::Buttons(buttons) => buttons_row(buttons, None, bindings),
        Control::Indicated(buttons, indicator) => buttons_row(buttons, Some(*indicator), bindings),
        Control::Status { .. } | Control::Note => NewWidget::new(SizedBox::empty()).erased(),
        Control::Segmented { options, selected } => {
            let widget = Segmented::new(options.clone(), *selected);
            if let Some(setter) = setter {
                bindings.insert(widget.id(), Binding::Choice(setter));
            }
            widget.erased()
        }
        Control::Dropdown { options, selected } => {
            let widget = DropdownButton::new(options.get(*selected).map_or("", String::as_str));
            if let Some(setter) = setter {
                bindings.insert(widget.id(), Binding::Dropdown { setter, options: options.clone(), selected: *selected });
            }
            widget.erased()
        }
        Control::Number(number) if number.stepper => stepper_input(bindings, setter, number),
        Control::Number(number) => {
            let field = text_field(&schema::format_number(number.value), false);
            let binding = setter.map(|setter| Binding::Number { setter, number: number.clone(), minus: None, plus: None });
            plain_input(bindings, field, binding, number.commit)
        }
        Control::Text { value, commit } => {
            let binding = setter.map(|setter| Binding::Text { setter, commit: *commit, value: value.clone() });
            plain_input(bindings, text_field(value, false), binding, *commit)
        }
        Control::Secret { saved, available } => secret_input(bindings, setter, *saved, *available),
        Control::Color(hex) => color_input(bindings, setter, hex, &row.label),
        Control::Shortcut { keys, binding, capturing } => {
            let variant = if *capturing { Variant::Primary } else { Variant::Secondary };
            let widget = NewWidget::new(TextButton::new(keys.clone(), variant));
            bindings.insert(widget.id(), Binding::Button(Action::ShortcutCapture(binding.clone())));
            widget.erased()
        }
    }
}
