use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::peniko::Color;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Background, BorderColor, BorderWidth, CornerRadius, Gap, Padding};
use masonry::widgets::{Flex, SizedBox};

use super::{heading_label, heading_row};
use crate::frontmatter;
use crate::i18n::t;
use crate::ui::icons::{self, Icon};
use crate::ui::palette;
use crate::ui::scroll::ScrollArea;
use crate::ui::search;
use crate::ui::settings::controls::{InputBox, Switch};
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::{Theme, number, size};
use crate::ui::widgets::{Chip, IconButton, IconView, Label, TextButton, Variant, Wrap};
use crate::ui::theme;

/// Common YAML property names offered by the add-property picker, with the
/// icon shown in both the picker and the compact property row.
pub const PRESETS: &[(&str, Icon)] = &[
    ("tags", icons::TAG),
    ("aliases", icons::ARROW_RIGHT),
    ("cssclasses", icons::LIST),
    ("created", icons::CALENDAR),
    ("updated", icons::CALENDAR),
    ("type", icons::ALIGN_LEFT),
    ("category", icons::ALIGN_LEFT),
    ("summary", icons::ALIGN_LEFT),
    ("status", icons::ALIGN_LEFT),
    ("author", icons::ALIGN_LEFT),
    ("source", icons::OUTGOING_LINKS),
    ("rating", icons::SIGMA),
    ("rating_strength", icons::SIGMA),
    ("pages", icons::SIGMA),
    ("read_percent", icons::SIGMA),
    ("cover", icons::CIRCLE_CHECK),
    ("Page_cover", icons::CROP),
    ("Book_cover", icons::BOOK_OPEN),
    (frontmatter::BOOK_FILE, icons::BOOK_OPEN),
];

pub struct PropertyItem {
    pub key: String,
    pub kind: aquilum_core::search::fields::FieldKind,
    pub value: String,
    /// Present for YAML lists and for the special tag/alias fields even when
    /// stored as a scalar, so the compact row can render removable chips.
    pub list: Option<Vec<String>>,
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
    /// Inline add-item text field id -> property key.
    pub list_inputs: Vec<(WidgetId, String)>,
    /// Inline add-item InputBox id -> (text editor id, property key).
    pub list_commits: Vec<(WidgetId, WidgetId, String)>,
    /// Underlying text editor id -> placeholder id.
    pub placeholders: Vec<(WidgetId, WidgetId)>,
    /// Boolean switch id -> property key.
    pub switches: Vec<(WidgetId, String)>,
    /// Delete icon button id -> property key.
    pub deletes: Vec<(WidgetId, String)>,
    /// Removable chip id -> (property key, item index).
    pub removes: Vec<(WidgetId, String, usize)>,
    /// Header and empty-state add buttons.
    pub add: Vec<WidgetId>,
    /// Preset property-name picker in the add-property row.
    pub key_menu: Option<WidgetId>,
    pub new_key: Option<WidgetId>,
    pub new_value: Option<WidgetId>,
    pub submit: Option<WidgetId>,
    pub cancel: Option<WidgetId>,
}

fn is_tags(key: &str) -> bool {
    frontmatter::is_key(key, frontmatter::TAGS)
}

fn is_aliases(key: &str) -> bool {
    key.eq_ignore_ascii_case("aliases")
}

fn key_icon(key: &str, kind: aquilum_core::search::fields::FieldKind) -> Icon {
    use aquilum_core::search::fields::FieldKind;
    if is_tags(key) {
        return icons::TAG;
    }
    if is_aliases(key) {
        return icons::ARROW_RIGHT;
    }
    if frontmatter::is_key(key, frontmatter::CREATED) || key.eq_ignore_ascii_case("updated") || kind == FieldKind::Date {
        return icons::CALENDAR;
    }
    if kind == FieldKind::Bool {
        return icons::CIRCLE_CHECK;
    }
    if kind == FieldKind::List || key.eq_ignore_ascii_case("cssclasses") {
        return icons::LIST;
    }
    if kind == FieldKind::Number || matches!(key.to_ascii_lowercase().as_str(), "rating" | "rating_strength" | "pages" | "read_percent") {
        return icons::SIGMA;
    }
    if kind == FieldKind::Link {
        return icons::OUTGOING_LINKS;
    }
    if frontmatter::is_key(key, frontmatter::BOOK_FILE) || frontmatter::is_key(key, frontmatter::BOOK_COVER) {
        return icons::BOOK_OPEN;
    }
    icons::ALIGN_LEFT
}

fn blend(color: Color, text: Color, share: f32) -> Color {
    let [r, g, b, _] = color.components;
    let [tr, tg, tb, _] = text.components;
    Color::new([r + (tr - r) * share, g + (tg - g) * share, b + (tb - b) * share, 1.0])
}

fn tag_colors(name: &str, tm: &Theme) -> (Color, Color) {
    let slot = palette::tag(name);
    let base = palette::color(palette::NAMES[slot], tm).unwrap_or(tm.bg_accent);
    let fill = base.multiply_alpha(number::PROPERTY_TAG_ALPHA as f32);
    (fill, blend(base, tm.text_primary, 0.3))
}

fn row_props() -> PropertySet {
    let tm = theme::current();
    PropertySet::new()
        .with(Background::Color(tm.bg_surface))
        .with(BorderColor { color: tm.border_subtle })
        .with(BorderWidth::all(Length::px(size::BORDER_1)))
        .with(CornerRadius { radius: Length::px(size::RADIUS_XL) })
        .with(Padding::all(Length::px(size::SPACE_4)))
        .with(Gap::new(Length::px(size::SPACE_4)))
}

fn key_cell_props() -> PropertySet {
    let tm = theme::current();
    PropertySet::new()
        .with(Background::Color(tm.bg_surface_subtle))
        .with(BorderColor { color: tm.border_subtle })
        .with(BorderWidth::all(Length::px(size::BORDER_1)))
        .with(CornerRadius { radius: Length::px(size::RADIUS_LG) })
        .with(Padding {
            left: Length::px(size::SPACE_6),
            right: Length::px(size::SPACE_4),
            top: Length::px(size::SPACE_4),
            bottom: Length::px(size::SPACE_4),
        })
        .with(Gap::new(Length::px(size::SPACE_4)))
}

fn placeholder_field(value: &str, hint: &str) -> (NewWidget<search::Placeholder>, WidgetId, WidgetId) {
    let line = text::control_line_height(size::SIZE_20);
    let (placeholder, field, placeholder_handle) = search::field(value, hint.to_owned(), line);
    (placeholder, field.id(), placeholder_handle.id())
}

fn scalar_input(value: &str, hint: String, key: Option<&str>, bindings: &mut PropertyBindings) -> NewWidget<dyn Widget> {
    let (placeholder, field_id, placeholder_id) = placeholder_field(value, &hint);
    bindings.placeholders.push((field_id, placeholder_id));
    if let Some(key) = key {
        bindings.inputs.push((field_id, key.to_owned()));
    }
    let input = InputBox::compact(placeholder);
    if let Some(key) = key {
        bindings.commits.push((input.id(), field_id, key.to_owned()));
    }
    NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(input, 1.0)).erased()
}

fn list_input(key: &str, hint: String, bindings: &mut PropertyBindings) -> NewWidget<dyn Widget> {
    let (placeholder, field_id, placeholder_id) = placeholder_field("", &hint);
    bindings.placeholders.push((field_id, placeholder_id));
    bindings.list_inputs.push((field_id, key.to_owned()));
    let input = InputBox::unfilled(InputBox::compact_width(placeholder, size::PROPERTY_ADD_WIDTH));
    bindings.list_commits.push((input.id(), field_id, key.to_owned()));
    input.erased()
}

fn key_cell(key: &str, kind: aquilum_core::search::fields::FieldKind) -> NewWidget<SizedBox> {
    let icon = IconView::new(key_icon(key, kind), size::ICON_M_SIZE, size::ICON_S_SIZE, number::ICON_S_STROKE, |t| t.icon_muted);
    let label = Label::new(key, |t| t.text_secondary).weight(number::FONT_WEIGHT_UI_MEDIUM as f32);
    let inner = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(icon)
        .with(NewWidget::new(label), 1.0);
    let inner = NewWidget::new(inner).with_props(key_cell_props());
    NewWidget::new(SizedBox::new(inner).width(Length::px(size::PROPERTY_KEY_WIDTH)))
}

fn row_label(text: &str, role: TextRole) -> NewWidget<Label> {
    NewWidget::new(Label::role(text, role))
}

fn list_value(item: &PropertyItem, editable: bool, bindings: &mut PropertyBindings) -> NewWidget<dyn Widget> {
    let items = item.list.as_deref().unwrap_or_default();
    let tags = is_tags(&item.key);
    let tm = theme::current();
    let mut children: Vec<NewWidget<dyn Widget>> = Vec::new();
    for (index, value) in items.iter().enumerate() {
        let chip = if tags {
            let (fill, ink) = tag_colors(value, &tm);
            Chip::tinted(value, fill, ink)
        } else {
            Chip::removable(value)
        };
        if editable {
            bindings.removes.push((chip.id(), item.key.clone(), index));
        }
        children.push(chip.erased());
    }
    if editable {
        let hint = if tags {
            t("properties.addTag")
        } else if is_aliases(&item.key) {
            t("properties.addAlias")
        } else {
            t("properties.addItem")
        };
        children.push(list_input(&item.key, hint, bindings));
    }
    let wrap = Wrap::new(children, size::SPACE_4);
    NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(wrap, 1.0)).erased()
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
        let (key_placeholder, key_id, key_placeholder_id) = placeholder_field(model.new_key, &t("properties.keyPlaceholder"));
        bindings.placeholders.push((key_id, key_placeholder_id));
        bindings.new_key = Some(key_id);
        let key_input = InputBox::compact(key_placeholder);
        let picker = NewWidget::new(IconButton::new(icons::CHEVRON_DOWN, t("properties.chooseKey")).small());
        bindings.key_menu = Some(picker.id());
        let key_row = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with(key_input, 1.0)
            .with_fixed(picker);
        let key_cell = NewWidget::new(SizedBox::new(NewWidget::new(key_row).with_props(key_cell_props())).width(Length::px(size::PROPERTY_KEY_WIDTH)));

        let (value_placeholder, value_id, value_placeholder_id) = placeholder_field(model.new_value, &t("properties.emptyValue"));
        bindings.placeholders.push((value_id, value_placeholder_id));
        bindings.new_value = Some(value_id);
        let value_input = NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(InputBox::compact(value_placeholder), 1.0));
        let submit = NewWidget::new(IconButton::new(icons::CHECK, t("properties.addSubmit")).small());
        bindings.submit = Some(submit.id());
        let cancel = NewWidget::new(IconButton::new(icons::X, t("common.cancel")).small());
        bindings.cancel = Some(cancel.id());
        let form = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(key_cell)
            .with(value_input, 1.0)
            .with_fixed(submit)
            .with_fixed(cancel);
        let form = NewWidget::new(form).with_props(row_props());
        let form = NewWidget::new(Flex::row().with_fixed(form)).with_props(Padding {
            left: Length::px(size::SPACE_8),
            right: Length::px(size::SPACE_8),
            top: Length::px(size::SPACE_4),
            bottom: Length::px(size::SPACE_4),
        });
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
        let empty = crate::ui::search::empty_state_with(icons::FILE_TEXT, &t("properties.emptyTitle"), Some(&t("properties.emptyHint")), action);
        let empty = NewWidget::new(ScrollArea::new(empty).fill(true)).erased();
        let page = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(NewWidget::new(column)).with(empty, 1.0);
        return (NewWidget::new(page).erased(), bindings);
    }
    for item in model.fields {
        let is_list = item.list.is_some();
        let control: NewWidget<dyn Widget> = if is_list {
            list_value(item, model.editable, &mut bindings)
        } else if item.kind == aquilum_core::search::fields::FieldKind::Bool {
            let on = item.value.eq_ignore_ascii_case("true");
            let switch = if model.editable { Switch::new(on, &item.key) } else { Switch::locked(on, &item.key) };
            if model.editable {
                bindings.switches.push((switch.id(), item.key.clone()));
            }
            NewWidget::new(Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with_fixed(switch)).erased()
        } else if model.editable {
            scalar_input(&item.value, t("properties.emptyValue"), Some(&item.key), &mut bindings)
        } else {
            row_label(&item.value, TextRole::Description).erased()
        };
        let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Stretch);
        row = row.with_fixed(key_cell(&item.key, item.kind)).with(control, 1.0);
        if model.editable {
            let remove = NewWidget::new(IconButton::new(icons::TRASH, t("properties.delete")).small());
            bindings.deletes.push((remove.id(), item.key.clone()));
            row = row.with_fixed(remove);
        }
        let card = NewWidget::new(row).with_props(row_props());
        list = list.with_fixed(card);
    }
    let list = NewWidget::new(list).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::SPACE_4)))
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
