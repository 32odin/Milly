//! Extensions window: one-click catalog window for plugins and themes.

use std::collections::HashMap;

use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::Gap;
use masonry::widgets::Flex;

use super::layout::block_widget;
use super::schema::{Action, Block, Button, CatalogPresetRow, CatalogStatus, CatalogThemeRow, ConfirmKind, Control, Indicator, Row, Tone};
use super::Binding;
use crate::i18n::{t, t_with};
use crate::ui::dialog::{
    CardSize, DialogAnswer, DialogIds, Modal, card, header, window_body_padding, window_card_size,
    window_footer_padding,
};
use crate::ui::icons;
use crate::ui::scroll::ScrollArea;
use crate::ui::tokens::size;
use crate::ui::widgets::{IconButton, TextButton, Variant};

fn row(
    label: String,
    description: Option<String>,
    control: Control,
    tag: Option<(String, Tone)>,
) -> Row {
    Row {
        label,
        description,
        error: None,
        control,
        setter: None,
        code: None,
        countdown: None,
        icon: None,
        logo: None,
        preview: None,
        tag,
        extra: Vec::new(),
    }
}

fn action_button(label: String, action: Action, enabled: bool) -> Button {
    Button {
        label,
        action,
        enabled,
        icon: None,
    }
}

fn action_control(action: Button, busy: bool, failed: bool) -> Control {
    if busy {
        Control::Indicated(vec![action], Indicator::Syncing)
    } else if failed {
        Control::Indicated(vec![action], Indicator::Failed)
    } else {
        Control::Buttons(vec![action])
    }
}

fn catalog_status_block(ctx: &super::schema::Context) -> Option<Block> {
    let (text, tone) = if let Some(error) = &ctx.catalog.error {
        (error.clone(), Tone::Danger)
    } else if matches!(&ctx.catalog.status, CatalogStatus::Loading) {
        (t("settings.plugins.loading"), Tone::Muted)
    } else {
        return None;
    };
    let mut status = row(
        t("settings.plugins.status"),
        None,
        Control::Status { text, tone },
        None,
    );
    if ctx.catalog.error.is_some() {
        status.extra.push(action_button(t("common.retry"), Action::CatalogRefresh, true));
    }
    Some(Block {
        title: String::new(),
        rows: vec![status],
    })
}

fn plugin_rows(ctx: &super::schema::Context) -> Vec<Row> {
    if ctx.catalog.entries.is_empty() {
        return vec![row(
            t("extensions.emptyPlugins"),
            None,
            Control::Note,
            None,
        )];
    }
    ctx.catalog
        .entries
        .iter()
        .map(|entry| {
            let installed = entry.installed.as_deref();
            let busy = matches!(&ctx.catalog.status, CatalogStatus::Installing(id) if id == &entry.id)
                || matches!(&ctx.catalog.status, CatalogStatus::RollingBack(id) if id == &entry.id);
            let (tag, tone) = match installed {
                Some(version) if version == entry.version.as_str() => {
                    (t("settings.plugins.installedShort"), Tone::Success)
                }
                Some(_) => (
                    t_with(
                        "extensions.updateAvailable",
                        &[("version", entry.version.as_str())],
                    ),
                    Tone::Secondary,
                ),
                None => (t("settings.plugins.state.notInstalled"), Tone::Muted),
            };
            let description = if entry.description.trim().is_empty() {
                format!("{} · {}", entry.id, entry.version)
            } else {
                format!("{} · {} · {}", entry.id, entry.version, entry.description)
            };
            let action = if installed == Some(entry.version.as_str()) {
                action_button(t("settings.plugins.installedShort"), Action::CatalogRefresh, false)
            } else if installed.is_some() {
                action_button(t("settings.plugins.update"), Action::CatalogInstall(entry.id.clone()), true)
            } else {
                action_button(t("settings.plugins.install"), Action::CatalogInstall(entry.id.clone()), true)
            };
            let failed = ctx.catalog.error.as_deref().is_some_and(|error| error.contains(&entry.id));
            let control = action_control(action, busy, failed);
            let mut row = row(
                format!("{} {}", entry.name, entry.version),
                Some(description),
                control,
                Some((tag, tone)),
            );
            if failed {
                row.error = ctx.catalog.error.clone();
            }
            row
        })
        .collect()
}

fn theme_rows(ctx: &super::schema::Context) -> Vec<Row> {
    if ctx.catalog.themes.is_empty() {
        return vec![row(t("extensions.emptyThemes"), None, Control::Note, None)];
    }
    ctx.catalog
        .themes
        .iter()
        .map(|theme: &CatalogThemeRow| {
            let mode = if theme.mode == "dark" {
                t("extensions.dark")
            } else {
                t("extensions.light")
            };
            let busy = matches!(&ctx.catalog.status, CatalogStatus::Installing(id) if id == &theme.id);
            let (tag, tone) = if theme.active {
                (t("extensions.applied"), Tone::Success)
            } else if theme.installed {
                (t("extensions.installed"), Tone::Secondary)
            } else {
                (mode.clone(), Tone::Muted)
            };
            let description = if theme.description.trim().is_empty() {
                format!("{} · {mode}", theme.id)
            } else {
                format!("{} · {mode} · {}", theme.id, theme.description)
            };
            let label = if theme.active {
                t("extensions.applied")
            } else if theme.installed {
                t("extensions.apply")
            } else {
                t("extensions.install")
            };
            let failed = ctx.catalog.error.as_deref().is_some_and(|error| error.contains(&theme.id));
            let action = action_button(label, Action::ThemeInstall(theme.id.clone()), !theme.active);
            let control = action_control(action, busy, failed);
            let mut row = row(theme.name.clone(), Some(description), control, Some((tag, tone)));
            row.preview = theme.preview.clone();
            if failed {
                row.error = ctx.catalog.error.clone();
            }
            row
        })
        .collect()
}

fn preset_rows(ctx: &super::schema::Context) -> Vec<Row> {
    if ctx.catalog.presets.is_empty() {
        return vec![row(t("extensions.emptyPresets"), None, Control::Note, None)];
    }
    ctx.catalog
        .presets
        .iter()
        .map(|preset: &CatalogPresetRow| {
            let busy = matches!(&ctx.catalog.status, CatalogStatus::Installing(id) if id == &preset.id);
            let description = if preset.description.trim().is_empty() {
                preset.id.clone()
            } else {
                format!("{} - {}", preset.id, preset.description)
            };
            let action = action_button(t("extensions.applyPreset"), Action::PresetInstall(preset.id.clone()), true);
            let control = if busy {
                Control::Indicated(vec![action], Indicator::Syncing)
            } else {
                Control::Buttons(vec![action])
            };
            row(preset.name.clone(), Some(description), control, Some((t("extensions.presetTag"), Tone::Muted)))
        })
        .collect()
}

/// Build the Extensions card and its button bindings. The layer id is added by
/// [`dialog`]; rebuilding keeps the layer and calls `Modal::set_card`.
pub fn build(
    ctx: &super::schema::Context,
) -> (NewWidget<Flex>, HashMap<WidgetId, Binding>, WidgetId, WidgetId) {
    let mut bindings = HashMap::new();
    let close = NewWidget::new(IconButton::new(icons::X, t("common.close")));
    let close_id = close.id();
    let head = header(&t("extensions.title"), Some(close));

    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    if let Some(status) = catalog_status_block(ctx) {
        column = column.with_fixed(block_widget(status, &mut bindings));
    }
    column = column.with_fixed(block_widget(
        Block { title: t("extensions.plugins"), rows: plugin_rows(ctx) },
        &mut bindings,
    ));
    column = column.with_fixed(block_widget(
        Block { title: t("extensions.themes"), rows: theme_rows(ctx) },
        &mut bindings,
    ));
    column = column.with_fixed(block_widget(
        Block { title: t("extensions.presets"), rows: preset_rows(ctx) },
        &mut bindings,
    ));
    let content =
        NewWidget::new(column).with_props(PropertySet::new().with(window_body_padding()));
    let body = NewWidget::new(ScrollArea::new(content).fill(true).announcing());

    let refresh = NewWidget::new(TextButton::new(
        t("settings.plugins.refresh"),
        Variant::Secondary,
    ))
    .disabled(matches!(&ctx.catalog.status, CatalogStatus::Loading));
    bindings.insert(refresh.id(), Binding::Button(Action::CatalogRefresh));
    let done = NewWidget::new(TextButton::new(t("extensions.done"), Variant::Primary));
    let done_id = done.id();
    let footer = NewWidget::new(
        Flex::row()
            .main_axis_alignment(MainAxisAlignment::End)
            .with_fixed(refresh)
            .with_fixed(done),
    )
    .with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::GAP_MD)))
            .with(window_footer_padding()),
    );
    let card = card(head, body, footer);
    (card, bindings, close_id, done_id)
}

pub fn dialog(ctx: &super::schema::Context) -> (NewWidget<Modal>, ExtensionsIds) {
    let (card, bindings, close, done) = build(ctx);
    let layer = Modal::new(
        card,
        &t("extensions.title"),
        CardSize::Window(window_card_size),
        Role::Dialog,
        true,
    );
    let ids = ExtensionsIds { layer: layer.id(), close, done, bindings, confirm: None };
    (layer, ids)
}

pub struct ExtensionsIds {
    pub layer: WidgetId,
    close: WidgetId,
    done: WidgetId,
    pub bindings: HashMap<WidgetId, Binding>,
    pub confirm: Option<(DialogIds, ConfirmKind)>,
}

impl ExtensionsIds {
    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
        crate::ui::dialog::close_answer(self.layer, self.close, self.done, id, action)
    }

    pub fn set_bindings(&mut self, close: WidgetId, done: WidgetId, bindings: HashMap<WidgetId, Binding>) {
        self.close = close;
        self.done = done;
        self.bindings = bindings;
    }
}
