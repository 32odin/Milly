use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{CornerRadius, Gap, Padding};
use masonry::widgets::Flex;

use super::{heading_label, heading_row};
use crate::i18n::t;
use crate::ui::editor::TextEditor;
use crate::ui::scroll::ScrollArea;
use crate::ui::search::empty_state_with;
use crate::ui::settings::controls::{InputBox, Switch};
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::size;
use crate::ui::widgets::{IconButton, Label, TextButton, Variant};
use crate::ui::{icons, style};

pub struct PropertyItem {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub kind: aquilum_core::search::fields::FieldKind,
    pub value: String,
}

pub struct PropertiesModel<'a> {
    pub fields: &'a [PropertyItem],
    pub add_open: bool,
    pub new_key: &'a str,
    pub new_value: &'a str,
    pub error: Option<&'a str>,
    pub editable: bool,
}

#[derive(Default)]
pub struct PropertyBindings {
    /// Text editor field id -> property key.
    pub inputs: Vec<(WidgetId, String)>,
    /// InputBox id -> (text editor id, property key) for commit on focus loss.
    pub commits: Vec<(WidgetId, WidgetId, String)>,
    /// Boolean switch id -> property key.
    pub switches: Vec<(WidgetId, String)>,
    /// Delete icon button id -> property key.
    pub deletes: Vec<(WidgetId, String)>,
    /// Header and empty-state add buttons.
    pub add: Vec<WidgetId>,
    pub new_key: Option<WidgetId>,
    pub new_value: Option<WidgetId>,
    pub submit: Option<WidgetId>,
    pub cancel: Option<WidgetId>,
}

fn text_field(value: &str) -> NewWidget<TextEditor> {
    let field = TextEditor::single_line(value).styled(|| style::ui_text(text::control_line_height(size::INPUT_CONTENT_HEIGHT) as f32));
    NewWidget::new(field).with_class(style::FIELD)
}

fn field_input(value: &str, key: &str, bindings: &mut PropertyBindings) -> NewWidget<dyn Widget> {
    let field = text_field(value);
    let field_id = field.id();
    let input = InputBox::new(field, size::INPUT_WIDTH);
    bindings.inputs.push((field_id, key.to_owned()));
    bindings.commits.push((input.id(), field_id, key.to_owned()));
    input.erased()
}

fn row_label(text: &str, role: TextRole) -> NewWidget<Label> {
    NewWidget::new(Label::role(text, role))
}

pub fn body(model: PropertiesModel<'_>) -> (NewWidget<dyn Widget>, PropertyBindings) {
    let mut bindings = PropertyBindings::default();
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let mut head = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    head = head.with(heading_label(&t("properties.title")), 1.0);
    if model.editable && !model.add_open && !model.fields.is_empty() {
        let add = NewWidget::new(IconButton::new(icons::PLUS, t("properties.add")).small());
        bindings.add.push(add.id());
        head = head.with_fixed(add);
    }
    column = column.with_fixed(heading_row(head));
    if let Some(error) = model.error {
        let notice = NewWidget::new(
            Flex::row()
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .with(row_label(error, TextRole::Error), 1.0),
        )
        .with_props(PropertySet::new().with(Padding {
            left: Length::px(size::SPACE_8),
            right: Length::px(size::SPACE_8),
            top: Length::px(size::SPACE_2),
            bottom: Length::px(size::SPACE_2),
        }));
        column = column.with_fixed(notice);
    }
    if model.add_open {
        let mut form = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
        form = form.with_fixed(row_label(&t("properties.newKey"), TextRole::Caption));
        let key_field = text_field(model.new_key);
        bindings.new_key = Some(key_field.id());
        form = form.with_fixed(InputBox::new(key_field, size::INPUT_WIDTH).erased());
        form = form.with_fixed(row_label(&t("properties.newValue"), TextRole::Caption));
        let value_field = text_field(model.new_value);
        bindings.new_value = Some(value_field.id());
        form = form.with_fixed(InputBox::new(value_field, size::INPUT_WIDTH).erased());
        let submit = NewWidget::new(TextButton::new(t("properties.addSubmit"), Variant::Primary));
        bindings.submit = Some(submit.id());
        let cancel = NewWidget::new(TextButton::new(t("common.cancel"), Variant::Secondary));
        bindings.cancel = Some(cancel.id());
        let actions = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(submit)
            .with_fixed(cancel);
        let actions = NewWidget::new(actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_6))));
        form = form.with_fixed(actions);
        let form = NewWidget::new(form).with_props(
            PropertySet::new()
                .with(Padding::all(Length::px(size::SPACE_8)))
                .with(Gap::new(Length::px(size::SPACE_6))),
        );
        column = column.with_fixed(form);
    }
    let mut list = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    if model.fields.is_empty() && !model.add_open {
        let action = if model.editable {
            let button = NewWidget::new(TextButton::new(t("properties.add"), Variant::Primary).icon_before(icons::PLUS));
            bindings.add.push(button.id());
            Some(button.erased())
        } else {
            None
        };
        let empty = empty_state_with(icons::FILE_TEXT, &t("properties.emptyTitle"), Some(&t("properties.emptyHint")), action);
        let empty = NewWidget::new(ScrollArea::new(empty).fill(true)).erased();
        let page = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(NewWidget::new(column)).with(empty, 1.0);
        return (NewWidget::new(page).erased(), bindings);
    }
    for item in model.fields {
        let mut top = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
        let mut title_column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
        title_column = title_column.with_fixed(row_label(&item.title, TextRole::Label));
        title_column = title_column.with_fixed(row_label(&item.subtitle, TextRole::Caption));
        top = top.with(NewWidget::new(title_column), 1.0);
        if model.editable {
            let remove = NewWidget::new(IconButton::new(icons::TRASH, t("properties.delete")).small());
            bindings.deletes.push((remove.id(), item.key.clone()));
            top = top.with_fixed(remove);
        }
        let control: NewWidget<dyn Widget> = match item.kind {
            aquilum_core::search::fields::FieldKind::Bool => {
                let on = item.value.eq_ignore_ascii_case("true");
                let switch = if model.editable { Switch::new(on, &item.title) } else { Switch::locked(on, &item.title) };
                if model.editable {
                    bindings.switches.push((switch.id(), item.key.clone()));
                }
                NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with_fixed(switch)).erased()
            }
            _ => {
                if model.editable {
                    field_input(&item.value, &item.key, &mut bindings)
                } else {
                    row_label(&item.value, TextRole::Description).erased()
                }
            }
        };
        let card = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(NewWidget::new(top))
            .with_fixed(control);
        let card = NewWidget::new(card).with_class(style::CARD).with_props(
            PropertySet::new()
                .with(CornerRadius { radius: Length::px(size::RADIUS_XL) })
                .with(Padding::all(Length::px(size::SPACE_8)))
                .with(Gap::new(Length::px(size::SPACE_6))),
        );
        list = list.with_fixed(card);
    }
    let list = NewWidget::new(list).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::SPACE_8)))
            .with(Padding {
                left: Length::px(size::SPACE_8),
                right: Length::px(size::SPACE_8),
                top: Length::px(size::SPACE_4),
                bottom: Length::px(size::SPACE_16),
            }),
    );
    column = column.with(NewWidget::new(ScrollArea::new(list)), 1.0);
    (NewWidget::new(column).erased(), bindings)
}
