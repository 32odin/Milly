use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{CornerRadius, Gap, Padding};
use masonry::widgets::Flex;

use super::icons;
use super::keymap::{self, Command, Scope};
use super::scroll::ScrollArea;
use super::search;
use super::style;
use super::text::{self, TextRole};
use super::tokens::{number, size};
use super::widgets::{ControlSize, IconView, Label, MaxWidth, Paint, Rule, TextButton, Variant};
use crate::i18n::{t, t_with};
use crate::interface::OnboardingStep;

#[derive(Clone, Copy)]
pub(crate) struct OnboardingIds {
    pub(crate) hide: WidgetId,
    pub(crate) search: WidgetId,
    pub(crate) tags: WidgetId,
    pub(crate) graph: WidgetId,
    pub(crate) plugins: WidgetId,
}

pub(crate) struct NewTabIds {
    pub(crate) create: WidgetId,
    pub(crate) open: WidgetId,
    pub(crate) onboarding: Option<OnboardingIds>,
}

fn small_button(label: String, variant: Variant) -> NewWidget<TextButton> {
    NewWidget::new(TextButton::new(label, variant).size(ControlSize::Xs))
}

fn step_row(done: bool, title: &str, hint: &str, action: Option<NewWidget<dyn Widget>>) -> NewWidget<Flex> {
    let mark = if done { icons::CIRCLE_CHECK } else { icons::CIRCLE };
    let paint: Paint = if done { |t| t.icon_success } else { |t| t.icon_muted };
    let icon = IconView::new(mark, size::ICON_M_SIZE, size::ICON_M_SIZE, number::ICON_M_STRONG_STROKE, paint);
    let text = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(NewWidget::new(Label::role(title, TextRole::Label)))
        .with_fixed(NewWidget::new(Label::role(hint, TextRole::Description)));
    let mut row = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(icon)
        .with(NewWidget::new(text), 1.0);
    if let Some(action) = action {
        row = row.with_fixed(action);
    }
    NewWidget::new(row).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::SPACE_12)))
            .with(Padding::from_vh(Length::px(size::SPACE_4), Length::ZERO)),
    )
}

fn onboarding_view(progress: u8) -> (NewWidget<Flex>, NewTabIds) {
    let done_count = OnboardingStep::ALL.iter().filter(|step| progress & step.bit() != 0).count();
    let hide = small_button(t("onboarding.hide"), Variant::Secondary);
    let hide_id = hide.id();
    let header = NewWidget::new(
        Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with(NewWidget::new(text::heading(&t("onboarding.title"))), 1.0)
            .with_fixed(hide),
    );
    let shortcut = keymap::label(Scope::Global, Command::QuickOpen);
    let search = small_button(t("onboarding.searchAction"), Variant::Secondary);
    let search_id = search.id();
    let tags = small_button(t("onboarding.tagsAction"), Variant::Secondary);
    let tags_id = tags.id();
    let graph = small_button(t("onboarding.graphAction"), Variant::Secondary);
    let graph_id = graph.id();
    let plugins = small_button(t("onboarding.pluginsAction"), Variant::Secondary);
    let plugins_id = plugins.id();
    let rows = [
        step_row(progress & OnboardingStep::Note.bit() != 0, &t("onboarding.noteTitle"), &t("onboarding.noteHint"), None),
        step_row(
            progress & OnboardingStep::Search.bit() != 0,
            &t("onboarding.searchTitle"),
            &t_with("onboarding.searchHint", &[("shortcut", &shortcut)]),
            Some(search.erased()),
        ),
        step_row(
            progress & OnboardingStep::Tags.bit() != 0,
            &t("onboarding.tagsTitle"),
            &t("onboarding.tagsHint"),
            Some(tags.erased()),
        ),
        step_row(
            progress & OnboardingStep::Graph.bit() != 0,
            &t("onboarding.graphTitle"),
            &t("onboarding.graphHint"),
            Some(graph.erased()),
        ),
        step_row(
            progress & OnboardingStep::Plugins.bit() != 0,
            &t("onboarding.pluginsTitle"),
            &t("onboarding.pluginsHint"),
            Some(plugins.erased()),
        ),
    ];
    let mut steps = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            steps = steps.with_fixed(Rule::divider());
        }
        steps = steps.with_fixed(row);
    }
    let progress_text = t_with(
        "onboarding.progress",
        &[("done", &done_count.to_string()), ("total", &OnboardingStep::ALL.len().to_string())],
    );
    let create = NewWidget::new(TextButton::new(t("editor.createNote"), Variant::Primary).size(ControlSize::S));
    let open = NewWidget::new(TextButton::new(t("editor.openFile"), Variant::Secondary).size(ControlSize::S));
    let (create_id, open_id) = (create.id(), open.id());
    let footer = NewWidget::new(
        Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(create)
            .with_fixed(open),
    )
    .with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));
    let card = NewWidget::new(
        Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(header)
            .with_fixed(NewWidget::new(Label::role(&t("onboarding.subtitle"), TextRole::Description)))
            .with_fixed(NewWidget::new(Label::role(&progress_text, TextRole::Caption)))
            .with_fixed(NewWidget::new(steps))
            .with_fixed(Rule::divider())
            .with_fixed(footer),
    )
    .with_class(style::CARD)
    .with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::SPACE_6)))
            .with(Padding::from_vh(Length::px(size::SPACE_12), Length::px(size::SPACE_16)))
            .with(CornerRadius { radius: Length::px(size::RADIUS_2XL) }),
    );
    let outer = Flex::column()
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(MaxWidth::new(card, size::ONBOARDING_WIDTH));
    let view = NewWidget::new(outer).with_props(
        PropertySet::new().with(Padding::from_vh(Length::px(size::SPACE_8), Length::px(size::SPACE_16))),
    );
    let ids = NewTabIds {
        create: create_id,
        open: open_id,
        onboarding: Some(OnboardingIds {
            hide: hide_id,
            search: search_id,
            tags: tags_id,
            graph: graph_id,
            plugins: plugins_id,
        }),
    };
    (view, ids)
}

fn empty_view() -> (NewWidget<Flex>, NewTabIds) {
    let create = NewWidget::new(TextButton::new(t("editor.createNote"), Variant::Primary));
    let open = NewWidget::new(TextButton::new(t("editor.openFile"), Variant::Secondary));
    let (create_id, open_id) = (create.id(), open.id());
    let actions = Flex::row()
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(create)
        .with_fixed(open);
    let actions = NewWidget::new(actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));
    let view = search::empty_state_with(
        icons::FILE_TEXT,
        &t("editor.newTabTitle"),
        Some(&t("editor.newTabHint")),
        Some(actions.erased()),
    );
    (view, NewTabIds { create: create_id, open: open_id, onboarding: None })
}

pub(crate) fn new_tab_view(onboarding: Option<u8>) -> (NewWidget<dyn Widget>, NewTabIds) {
    let (view, ids) = match onboarding {
        Some(progress) => onboarding_view(progress),
        None => empty_view(),
    };
    (NewWidget::new(ScrollArea::new(view).fill(true)).erased(), ids)
}
