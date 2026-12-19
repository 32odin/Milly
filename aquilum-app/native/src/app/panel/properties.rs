use std::path::PathBuf;

use aquilum_core::history::Source;
use aquilum_core::search::fields::{note_fields, FieldKind};
use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};

use super::super::App;
use crate::frontmatter;
use crate::links::Mode;
use crate::ui::backlinks::{self, PropertiesModel, PropertyBindings, PropertyItem};
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::settings::controls::{Changed, Committed};
use crate::ui::widgets::{Pressed, Slot};

pub(in crate::app) struct PropertyPanel {
    bindings: PropertyBindings,
    add_open: bool,
    new_key: String,
    new_value: String,
    error: Option<String>,
    path: Option<PathBuf>,
}

impl Default for PropertyPanel {
    fn default() -> Self {
        Self {
            bindings: PropertyBindings::default(),
            add_open: false,
            new_key: String::new(),
            new_value: String::new(),
            error: None,
            path: None,
        }
    }
}

impl PropertyPanel {
    pub(in crate::app) fn bindings(&self) -> &PropertyBindings {
        &self.bindings
    }

    pub(in crate::app) fn add_open(&self) -> bool {
        self.add_open
    }

    pub(in crate::app) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    fn close_add(&mut self) {
        self.add_open = false;
        self.new_key.clear();
        self.new_value.clear();
        self.error = None;
    }
}

fn kind_label(kind: FieldKind) -> String {
    let key = match kind {
        FieldKind::Text => "properties.kind.text",
        FieldKind::Number => "properties.kind.number",
        FieldKind::Bool => "properties.kind.bool",
        FieldKind::List => "properties.kind.list",
        FieldKind::Date => "properties.kind.date",
        FieldKind::Link => "properties.kind.link",
    };
    crate::i18n::t(key)
}

fn title(key: &str) -> String {
    let mappings: [(&str, &str); 14] = [
        (frontmatter::BOOK_COVER, "properties.field.bookCover"),
        (frontmatter::BOOK_FILE, "properties.field.bookFile"),
        (frontmatter::PAGE_COVER, "properties.field.pageCover"),
        (frontmatter::PAGE_COVER_POSITION, "properties.field.pageCoverPosition"),
        (frontmatter::COVER, "properties.field.cover"),
        (frontmatter::TYPE, "properties.field.type"),
        (frontmatter::TAGS, "properties.field.tags"),
        ("aliases", "properties.field.aliases"),
        (frontmatter::CREATED, "properties.field.created"),
        (frontmatter::AUTHOR, "properties.field.author"),
        (frontmatter::STATUS, "properties.field.status"),
        (frontmatter::PAGES, "properties.field.pages"),
        (frontmatter::RATING, "properties.field.rating"),
        (frontmatter::READ_PERCENT, "properties.field.readPercent"),
    ];
    mappings
        .iter()
        .find(|(canonical, _)| frontmatter::is_key(key, canonical))
        .map_or_else(|| key.to_owned(), |(_, label)| crate::i18n::t(label))
}

fn list_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        "[]".to_owned()
    } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
        trimmed.to_owned()
    } else {
        let items: Vec<&str> = trimmed.split(',').map(str::trim).filter(|item| !item.is_empty()).collect();
        format!("[{}]", items.join(", "))
    }
}

fn encode_value(kind: Option<FieldKind>, raw: &str) -> String {
    let value = raw.trim();
    if value.starts_with("[[") && value.ends_with("]]") {
        return format!("\"{value}\"");
    }
    match kind {
        Some(FieldKind::List) => list_value(value),
        None if value.starts_with('[') && value.ends_with(']') => value.to_owned(),
        None if value.contains(',') => list_value(value),
        _ => value.to_owned(),
    }
}

fn field_text(root: &RenderRoot, id: Option<WidgetId>) -> Option<String> {
    let id = id?;
    root.get_widget(id)
        .and_then(|widget| widget.downcast::<TextEditor>())
        .map(|widget| widget.inner().text())
}

impl App {
    pub(super) fn render_properties(&mut self, root: &mut RenderRoot) {
        let path = self.note.as_ref().map(|note| note.path.clone());
        if self.properties.path != path {
            self.properties.path = path;
            self.properties.close_add();
        }
        let text = self.text.to_string();
        let fields: Vec<PropertyItem> = note_fields(&text)
            .into_iter()
            .map(|field| {
                let value = match field.kind {
                    FieldKind::List => field.items.join(", "),
                    _ => field.text,
                };
                let title = title(&field.key);
                let kind = kind_label(field.kind);
                let subtitle = if title == field.key { kind } else { format!("{} \u{00b7} {kind}", field.key) };
                PropertyItem {
                    key: field.key,
                    title,
                    subtitle,
                    kind: field.kind,
                    value,
                }
            })
            .collect();
        let editable = self.note.is_some();
        let model = PropertiesModel {
            fields: &fields,
            add_open: self.properties.add_open,
            new_key: &self.properties.new_key,
            new_value: &self.properties.new_value,
            error: self.properties.error.as_deref(),
            editable,
        };
        let (body, bindings) = backlinks::properties_body(model);
        self.properties.bindings = bindings;
        self.panel_body = None;
        if let Some(chrome) = &self.chrome {
            chrome.panel_parts.body.edit(root, |mut slot| Slot::set_child(&mut slot, body));
        }
    }

    fn set_property(&mut self, root: &mut RenderRoot, key: &str, value: Option<String>) -> Result<bool, ()> {
        let Some(path) = self.note.as_ref().map(|note| note.path.clone()) else { return Ok(false) };
        let text = self.text.to_string();
        let Some((range, insert)) = frontmatter::set(&text, &[(key, value.unwrap_or_default())]) else {
            let malformed = text.lines().next().is_some_and(frontmatter::fence) && frontmatter::end(&text).is_none();
            return if malformed { Err(()) } else { Ok(false) };
        };
        let creating = !self.has_frontmatter();
        if creating && self.shows(&path) {
            self.interface.set_metadata_expanded(&path, true);
        }
        let change = (range, insert);
        let written = self.change_note(root, &path, Source::Me, |_| Some(change.clone()));
        if written && self.shows(&path) {
            self.hero_shown = None;
            self.refresh_hero(root);
            Ok(true)
        } else {
            Ok(written)
        }
    }

    fn commit_property(&mut self, root: &mut RenderRoot, key: &str, value: String) {
        if value.trim().is_empty() {
            self.properties.error = Some(crate::i18n::t("properties.valueRequired"));
            self.render_panel(root);
            return;
        }
        let kind = note_fields(&self.text.to_string()).into_iter().find(|field| field.key == key).map(|field| field.kind);
        let value = encode_value(kind, &value);
        match self.set_property(root, key, Some(value)) {
            Ok(_) => self.properties.error = None,
            Err(()) => self.properties.error = Some(crate::i18n::t("properties.writeFailed")),
        }
        if self.panel_mode() == Mode::Properties {
            self.render_panel(root);
        }
    }

    fn remove_property(&mut self, root: &mut RenderRoot, key: &str) {
        match self.set_property(root, key, None) {
            Ok(_) => self.properties.error = None,
            Err(()) => self.properties.error = Some(crate::i18n::t("properties.writeFailed")),
        }
        if self.panel_mode() == Mode::Properties {
            self.render_panel(root);
        }
    }

    fn toggle_property(&mut self, root: &mut RenderRoot, key: &str, on: bool) {
        let value = if on { "true" } else { "false" }.to_owned();
        match self.set_property(root, key, Some(value)) {
            Ok(_) => self.properties.error = None,
            Err(()) => self.properties.error = Some(crate::i18n::t("properties.writeFailed")),
        }
        if self.panel_mode() == Mode::Properties {
            self.render_panel(root);
        }
    }

    fn add_property(&mut self, root: &mut RenderRoot, key: &str, value: &str) {
        let key = key.trim();
        self.properties.new_key = key.to_owned();
        self.properties.new_value = value.to_owned();
        let duplicate = note_fields(&self.text.to_string()).into_iter().any(|field| {
            field.key.eq_ignore_ascii_case(key) || frontmatter::is_key(&field.key, key) || frontmatter::is_key(key, &field.key)
        });
        let error = if key.is_empty() {
            Some(crate::i18n::t("properties.keyRequired"))
        } else if key.contains([':', '\n', '\r']) || key.starts_with('#') {
            Some(crate::i18n::t("properties.keyInvalid"))
        } else if value.trim().is_empty() {
            Some(crate::i18n::t("properties.valueRequired"))
        } else if duplicate {
            Some(crate::i18n::t("properties.keyExists"))
        } else {
            None
        };
        if let Some(error) = error {
            self.properties.error = Some(error);
            if self.panel_mode() == Mode::Properties {
                self.render_panel(root);
            }
            return;
        }
        let encoded = encode_value(None, value);
        match self.set_property(root, key, Some(encoded)) {
            Ok(true) => self.properties.close_add(),
            _ => self.properties.error = Some(crate::i18n::t("properties.writeFailed")),
        }
        if self.panel_mode() == Mode::Properties {
            self.render_panel(root);
        }
    }

    fn submit_new_property(&mut self, root: &mut RenderRoot, key: Option<String>, value: Option<String>) {
        let key = key
            .or_else(|| field_text(root, self.properties.bindings.new_key))
            .unwrap_or_else(|| self.properties.new_key.clone());
        let value = value
            .or_else(|| field_text(root, self.properties.bindings.new_value))
            .unwrap_or_else(|| self.properties.new_value.clone());
        self.add_property(root, &key, &value);
    }

    pub(super) fn on_properties_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> bool {
        if self.panel_mode() != Mode::Properties {
            return false;
        }
        let (new_key_id, new_value_id) = (self.properties.bindings.new_key, self.properties.bindings.new_value);
        if Some(id) == new_key_id || Some(id) == new_value_id {
            match action.downcast_ref::<TextAction>() {
                Some(TextAction::Entered(text)) => {
                    let key = (Some(id) == new_key_id).then(|| text.clone());
                    let value = (Some(id) == new_value_id).then(|| text.clone());
                    self.submit_new_property(root, key, value);
                    return true;
                }
                Some(TextAction::Changed(_) | TextAction::Edited(_)) => {
                    if let Some(text) = field_text(root, Some(id)) {
                        if Some(id) == new_key_id {
                            self.properties.new_key = text;
                        } else {
                            self.properties.new_value = text;
                        }
                    }
                    return true;
                }
                Some(TextAction::Cancelled) => {
                    self.properties.close_add();
                    self.render_panel(root);
                    return true;
                }
                _ => {}
            }
        }
        if action.downcast_ref::<Pressed>().is_some() {
            if self.properties.bindings.add.contains(&id) {
                self.properties.add_open = true;
                self.properties.error = None;
                self.render_panel(root);
                return true;
            }
            if self.properties.bindings.cancel == Some(id) {
                self.properties.close_add();
                self.render_panel(root);
                return true;
            }
            if self.properties.bindings.submit == Some(id) {
                self.submit_new_property(root, None, None);
                return true;
            }
            if let Some(key) = self
                .properties
                .bindings
                .deletes
                .iter()
                .find(|(widget, _)| *widget == id)
                .map(|(_, key)| key.clone())
            {
                self.remove_property(root, &key);
                return true;
            }
        }
        if let Some(Changed::Bool(on)) = action.downcast_ref::<Changed>() {
            if let Some(key) = self
                .properties
                .bindings
                .switches
                .iter()
                .find(|(widget, _)| *widget == id)
                .map(|(_, key)| key.clone())
            {
                self.toggle_property(root, &key, *on);
                return true;
            }
        }
        if let Some(TextAction::Entered(value)) = action.downcast_ref::<TextAction>() {
            if let Some(key) = self
                .properties
                .bindings
                .inputs
                .iter()
                .find(|(widget, _)| *widget == id)
                .map(|(_, key)| key.clone())
            {
                self.commit_property(root, &key, value.clone());
                return true;
            }
        }
        if action.downcast_ref::<Committed>().is_some() {
            if let Some((field, key)) = self
                .properties
                .bindings
                .commits
                .iter()
                .find(|(widget, _, _)| *widget == id)
                .map(|(_, field, key)| (*field, key.clone()))
            {
                if let Some(value) = field_text(root, Some(field)) {
                    self.commit_property(root, &key, value);
                }
                return true;
            }
        }
        false
    }
}
