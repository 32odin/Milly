use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PropertiesRef, PropertySet, RegisterCtx, Widget, WidgetId, WidgetMut, WidgetPod, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Size};
use masonry::layout::{LenReq, Length};
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::marked::marked_layout;
use crate::i18n::t;
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::tokens::{number, size};
use crate::ui::settings::controls::InputBox;
use crate::ui::widgets::{ControlSize, IconButton, IconView, Slot, TextButton, Variant, fit_height, fixed_height};
use crate::ui::{icons, style, text, theme};

pub struct Placeholder {
    field: WidgetPod<TextEditor>,
    hint: String,
    empty: bool,
    height: f64,
    hug: Option<text::Line>,
}

impl Placeholder {
    /// Let a wrapping row size the field to its hint instead of a fixed width.
    pub fn hug(mut child: NewWidget<Self>) -> NewWidget<Self> {
        child.widget.hug = Some(text::Line::default());
        child
    }

    pub fn set_empty(this: &mut WidgetMut<'_, Self>, empty: bool) {
        if this.widget.empty != empty {
            this.widget.empty = empty;
            this.ctx.request_paint_only();
        }
    }
}

impl Widget for Placeholder {
    type Action = masonry::core::NoAction;

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.field);
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        fixed_height(axis, len_req, self.height, || {
            let Some(line) = &mut self.hug else { return 0.0 };
            let (fcx, lcx) = ctx.text_contexts();
            line.width(fcx, lcx, &self.hint, text::Style::ui(size::SIZE_20)).ceil()
        })
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size_: Size) {
        let child = Size::new(size_.width, fit_height(ctx, &mut self.field, size_.width, size_.into()));
        ctx.run_layout(&mut self.field, child);
        ctx.place_child(&mut self.field, Point::new(0.0, ((size_.height - child.height) / 2.0).round()));
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        if !self.empty {
            return;
        }
        let t = theme::current();
        let bounds = ctx.content_box();
        let line = text::control_line_height(size::SIZE_20) as f32;
        let layout = marked_layout(ctx, &self.hint, &[], line, None);
        render_text(painter, Affine::translate((bounds.x0, bounds.center().y - f64::from(line) / 2.0)), &layout, &[t.text_tertiary.into()], true);
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, _node: &mut Node) {}

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::from_slice(&[self.field.id()])
    }
}

pub struct SearchBox {
    pub widget: NewWidget<Flex>,
    pub field: Handle<TextEditor>,
    pub placeholder: Handle<Placeholder>,
    pub clear: Handle<IconButton>,
    pub regex: Option<WidgetId>,
    pub semantic: Option<WidgetId>,
    pub hybrid: Option<WidgetId>,
}

pub fn field(query: &str, hint: String, height: f64) -> (NewWidget<Placeholder>, Handle<TextEditor>, Handle<Placeholder>) {
    let field = NewWidget::new(TextEditor::single_line(query).styled(|| style::ui_text(size::SIZE_20 as f32))).with_class(style::FIELD);
    let field_handle = Handle::of(&field);
    let height = height.max(text::control_line_height(size::SIZE_20));
    let placeholder = NewWidget::new(Placeholder { field: field.to_pod(), hint, empty: query.is_empty(), height, hug: None });
    let placeholder_handle = Handle::of(&placeholder);
    (placeholder, field_handle, placeholder_handle)
}

fn padded(child: NewWidget<impl Widget>, left: f64, right: f64) -> NewWidget<Flex> {
    let padding = Padding { top: Length::ZERO, bottom: Length::ZERO, left: Length::px(left), right: Length::px(right) };
    NewWidget::new(Flex::row().with_fixed(child)).with_props(PropertySet::new().with(padding))
}

pub fn after_gap(child: NewWidget<impl Widget>) -> NewWidget<Flex> {
    padded(child, size::INPUT_GAP, 0.0)
}

pub fn input_row(icon: NewWidget<IconView>, placeholder: NewWidget<Placeholder>, trailing: Option<NewWidget<dyn Widget>>) -> NewWidget<Flex> {
    let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with_fixed(padded(icon, 0.0, size::INPUT_GAP)).with(placeholder, 1.0);
    if let Some(trailing) = trailing {
        row = row.with_fixed(trailing);
    }
    NewWidget::new(row)
}

pub struct FilterBox {
    pub widget: NewWidget<InputBox<Flex>>,
    pub field: Handle<TextEditor>,
    pub placeholder: Handle<Placeholder>,
    pub clear: Handle<IconButton>,
    pub clear_slot: Handle<Slot>,
}

pub fn filter_box(query: &str, hint: String) -> FilterBox {
    let (placeholder, field, placeholder_handle) = field(query, hint, size::INPUT_CONTENT_HEIGHT);
    let glyph = ControlSize::Xs.fit().field_icon();
    let icon = IconView::new(icons::SEARCH, glyph, glyph, number::FIELD_ICON_STROKE, |t| t.icon_faint);
    let clear = NewWidget::new(IconButton::new(icons::X, t("search.clear")).inline());
    let clear_handle = Handle::of(&clear);
    let clear_slot = Slot::shown(after_gap(clear), !query.is_empty());
    let clear_slot_handle = Handle::of(&clear_slot);
    let widget = InputBox::unfilled(InputBox::compact(input_row(icon, placeholder, Some(clear_slot.erased()))));
    FilterBox { widget, field, placeholder: placeholder_handle, clear: clear_handle, clear_slot: clear_slot_handle }
}

pub struct FindBox {
    pub widget: NewWidget<Flex>,
    pub field: Handle<TextEditor>,
    pub placeholder: Handle<Placeholder>,
}

fn row(query: &str, hint: String, clear: Option<NewWidget<IconButton>>, extra: Option<NewWidget<dyn Widget>>, (height, horizontal): (f64, f64), hug: bool) -> FindBox {
    let (mut placeholder, field, placeholder_handle) = field(query, hint, size::SIZE_24);
    placeholder.widget.hug = hug.then(text::Line::default);
    let has_clear = clear.is_some();
    let mut row = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(IconView::new(icons::SEARCH, size::ICON_M_SIZE, size::ICON_M_SIZE, number::FIELD_ICON_STROKE, |t| t.icon_secondary))
        .with(placeholder, 1.0);
    if let Some(extra) = extra {
        row = row.with_fixed(extra);
    }
    if let Some(clear) = clear {
        row = row.with_fixed(clear);
    }
    let line = text::control_line_height(size::SIZE_20);
    let base = if has_clear { size::SIZE_32 } else { size::SIZE_24 };
    let content = base.max(line);
    let height = height + (content - base);
    let widget = NewWidget::new(row).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::SPACE_6)))
            .with(Padding::from_vh(Length::px((height - content) / 2.0), Length::px(horizontal))),
    );
    FindBox { widget, field, placeholder: placeholder_handle }
}

pub fn find_box(hint: String) -> FindBox {
    row("", hint, None, None, (size::SEARCH_BOX_HEIGHT, size::SPACE_16), false)
}

pub fn menu_box(hint: String) -> FindBox {
    row("", hint, None, None, (size::SIZE_20 + 2.0 * size::PADDING_2XS, size::PADDING_2XS + size::PADDING_XS), true)
}

pub fn search_box_with(query: &str, hint: String) -> SearchBox {
    search_box_impl(query, hint, None, None)
}

pub fn search_box_with_regex(query: &str, hint: String, regex: bool) -> SearchBox {
    search_box_impl(query, hint, Some(regex), None)
}

pub fn search_box_modes(query: &str, regex: bool, semantic: bool, hybrid: bool) -> SearchBox {
    search_box_impl(query, t("search.title"), Some(regex), Some((semantic, hybrid)))
}

fn search_box_impl(query: &str, hint: String, regex: Option<bool>, modes: Option<(bool, bool)>) -> SearchBox {
    let clear = NewWidget::new(IconButton::new(icons::X, t("search.clear")));
    let clear_handle = Handle::of(&clear);
    let mut buttons = Vec::new();
    let regex_id = regex.map(|regex| {
        let button = NewWidget::new(TextButton::new(t("search.regex"), Variant::Secondary).pressed(regex));
        let id = button.id();
        buttons.push(button.erased());
        id
    });
    let (semantic_id, hybrid_id) = match modes {
        Some((semantic, hybrid)) => {
            let semantic = NewWidget::new(TextButton::new(t("search.semantic"), Variant::Secondary).pressed(semantic));
            let semantic_id = semantic.id();
            buttons.push(semantic.erased());
            let hybrid = NewWidget::new(TextButton::new(t("search.hybrid"), Variant::Secondary).pressed(hybrid));
            let hybrid_id = hybrid.id();
            buttons.push(hybrid.erased());
            (Some(semantic_id), Some(hybrid_id))
        }
        None => (None, None),
    };
    let has_buttons = !buttons.is_empty();
    let mut bar = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    for button in buttons {
        bar = bar.with_fixed(button);
    }
    let extra = if modes.is_some() && has_buttons {
        let modes = NewWidget::new(bar).with_props(
            PropertySet::new()
                .with(Gap::new(Length::px(size::SPACE_6)))
                .with(Padding {
                    top: Length::ZERO,
                    bottom: Length::px(size::SPACE_8),
                    left: Length::px(size::SPACE_16),
                    right: Length::px(size::SPACE_16),
                }),
        );
        let FindBox { widget, field, placeholder } = row(query, hint, Some(clear), None, (size::SEARCH_BOX_HEIGHT, size::SPACE_16), false);
        let widget = NewWidget::new(
            Flex::column()
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .with_fixed(widget)
                .with_fixed(modes),
        );
        return SearchBox { widget, field, placeholder, clear: clear_handle, regex: regex_id, semantic: semantic_id, hybrid: hybrid_id };
    } else if !has_buttons {
        None
    } else {
        Some(NewWidget::new(bar).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_6)))).erased())
    };
    let FindBox { widget, field, placeholder } = row(query, hint, Some(clear), extra, (size::SEARCH_BOX_HEIGHT, size::SPACE_16), false);
    SearchBox { widget, field, placeholder, clear: clear_handle, regex: regex_id, semantic: semantic_id, hybrid: hybrid_id }
}
