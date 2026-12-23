use std::collections::HashMap;
use std::path::PathBuf;

use aquilum_core::history::Source;
use aquilum_core::search::fields::{note_fields, FieldKind};
use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};

use super::super::{App, MenuCommand, Popup};
use crate::frontmatter;
use crate::links::Mode;
use crate::ui::backlinks::{self, PropertiesModel, PropertyBindings, PropertyItem};
use crate::ui::editor::{TextAction, TextEditor};
use crate::ui::search::Placeholder;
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
    #[cfg(test)]
    pub(in crate::app) fn bindings(&self) -> &PropertyBindings {
        &self.bindings
    }

    #[cfg(test)]
    pub(in crate::app) fn add_open(&self) -> bool {
        self.add_open
    }

    #[cfg(test)]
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

fn is_tags_key(key: &str) -> bool {
    frontmatter::is_key(key, frontmatter::TAGS)
}

fn is_aliases_key(key: &str) -> bool {
    key.eq_ignore_ascii_case("aliases")
}

fn is_list_key(key: &str) -> bool {
    is_tags_key(key) || is_aliases_key(key)
}

fn split_list_value(value: &str) -> Vec<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Vec::new();
    }
    let inner = trimmed.strip_prefix('[').and_then(|value| value.strip_suffix(']')).unwrap_or(trimmed);
    inner
        .split(',')
        .map(str::trim)
        .map(|item| item.trim_matches('"').trim_matches('\'').trim())
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

fn encode_list_item(item: &str) -> String {
    let plain = !item.is_empty()
        && !item.contains([',', '[', ']', '{', '}', '#', ':', '"', '\'', '\\'])
        && !item.starts_with('-')
        && item.trim() == item;
    if plain {
        item.to_owned()
    } else {
        format!("\"{}\"", item.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

fn encode_list_items(items: &[String]) -> String {
    if items.is_empty() {
        return "[]".to_owned();
    }
    let parts: Vec<String> = items.iter().map(|item| encode_list_item(item)).collect();
    format!("[{}]", parts.join(", "))
}

fn encode_block_list(items: &[String]) -> Option<String> {
    if items.is_empty() {
        return None;
    }
    Some(items.iter().map(|item| format!("\n  - {}", encode_list_item(item))).collect())
}

fn encode_value(kind: Option<FieldKind>, raw: &str) -> String {
    let value = raw.trim();
    if value.starts_with("[[") && value.ends_with("]]") {
        return format!("\"{value}\"");
    }
    match kind {
        Some(FieldKind::List) => encode_list_items(&split_list_value(value)),
        None if value.starts_with('[') && value.ends_with(']') => value.to_owned(),
        None if value.contains(',') => encode_list_items(&split_list_value(value)),
        _ => value.to_owned(),
    }
}

fn encode_new_value(key: &str, raw: &str) -> String {
    if is_list_key(key) {
        let items = split_list_value(raw);
        if !items.is_empty() {
            return encode_list_items(&items);
        }
    }
    encode_value(None, raw)
}

struct RawProperty {
    key: String,
    value: String,
    continuation: Vec<String>,
}

#[derive(Default)]
struct PropertyShape {
    /// Read-only summary for nested mappings and block scalars.
    complex: Option<String>,
    block_list: bool,
}

fn flush_shape(current: &mut Option<RawProperty>, out: &mut HashMap<String, PropertyShape>) {
    let Some(property) = current.take() else { return };
    if property.continuation.is_empty() {
        return;
    }
    let block_scalar = matches!(property.value.as_str(), "|" | ">" | "|-" | ">-" | "|+" | ">+");
    let block_list = property.value.is_empty()
        && property
            .continuation
            .iter()
            .all(|line| line == "-" || line.starts_with("- "));
    let shape = if block_scalar || !block_list {
        PropertyShape { complex: Some(property.continuation.join("\n")), block_list: false }
    } else {
        PropertyShape { complex: None, block_list: true }
    };
    out.insert(property.key, shape);
}

/// Frontmatter keys with their YAML shape: nested mappings / block scalars are
/// read-only, block lists keep their indented form when edited from the panel.
fn property_shapes(text: &str) -> HashMap<String, PropertyShape> {
    let Some(yaml) = frontmatter::yaml_block(text) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    let mut current: Option<RawProperty> = None;
    for line in yaml.lines() {
        let trimmed = line.trim();
        if line.starts_with([' ', '\t']) || trimmed == "-" || trimmed.starts_with("- ") {
            if let Some(property) = &mut current
                && !trimmed.is_empty()
                && !trimmed.starts_with('#')
            {
                property.continuation.push(trimmed.to_owned());
            }
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim().trim_matches(['"', '\'']);
        if key.is_empty() {
            continue;
        }
        flush_shape(&mut current, &mut out);
        current = Some(RawProperty {
            key: key.to_lowercase(),
            value: value.trim().to_owned(),
            continuation: Vec::new(),
        });
    }
    flush_shape(&mut current, &mut out);
    out
}

fn field_text(root: &RenderRoot, id: Option<WidgetId>) -> Option<String> {
    let id = id?;
    root.get_widget(id)
        .and_then(|widget| widget.downcast::<TextEditor>())
        .map(|widget| widget.inner().text())
}

fn commit_binding(entries: &[(WidgetId, WidgetId, String)], id: WidgetId) -> Option<(WidgetId, String)> {
    entries
        .iter()
        .find(|(widget, _, _)| *widget == id)
        .map(|(_, field, key)| (*field, key.clone()))
}

impl App {
    pub(super) fn render_properties(&mut self, root: &mut RenderRoot) {
        let path = self.note.as_ref().map(|note| note.path.clone());
        if self.properties.path != path {
            self.properties.path = path;
            self.properties.close_add();
        }
        let text = self.text.to_string();
        let shapes = property_shapes(&text);
        let fields: Vec<PropertyItem> = note_fields(&text)
            .into_iter()
            .map(|field| {
                let shape = shapes.get(&field.key.to_lowercase());
                let complex_value = shape.and_then(|shape| shape.complex.as_ref());
                let list = if complex_value.is_some() {
                    None
                } else {
                    match field.kind {
                        FieldKind::List => Some(field.items.clone()),
                        _ if is_list_key(&field.key) => Some(split_list_value(&field.text)),
                        _ => None,
                    }
                };
                let value = match (&complex_value, field.kind) {
                    (Some(value), _) => value.as_str().to_owned(),
                    (None, FieldKind::List) => field.items.join(", "),
                    (None, _) => field.text,
                };
                PropertyItem {
                    key: field.key,
                    kind: field.kind,
                    value,
                    list,
                    complex: complex_value.is_some(),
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

    fn apply_property_write(&mut self, result: Result<bool, ()>, require_change: bool) -> bool {
        let written = match result {
            Ok(changed) => !require_change || changed,
            Err(()) => false,
        };
        self.properties.error = (!written).then(|| crate::i18n::t("properties.writeFailed"));
        written
    }

    fn refresh_properties(&mut self, root: &mut RenderRoot) {
        if self.panel_mode() == Mode::Properties {
            self.render_panel(root);
        }
    }

    fn commit_property(&mut self, root: &mut RenderRoot, key: &str, value: String) {
        if value.trim().is_empty() {
            self.properties.error = Some(crate::i18n::t("properties.valueRequired"));
            self.refresh_properties(root);
            return;
        }
        let kind = note_fields(&self.text.to_string()).into_iter().find(|field| field.key == key).map(|field| field.kind);
        let value = encode_value(kind, &value);
        let result = self.set_property(root, key, Some(value));
        self.apply_property_write(result, false);
        self.refresh_properties(root);
    }

    fn remove_property(&mut self, root: &mut RenderRoot, key: &str) {
        let result = self.set_property(root, key, None);
        self.apply_property_write(result, false);
        self.refresh_properties(root);
    }

    fn toggle_property(&mut self, root: &mut RenderRoot, key: &str, on: bool) {
        let value = if on { "true" } else { "false" }.to_owned();
        let result = self.set_property(root, key, Some(value));
        self.apply_property_write(result, false);
        self.refresh_properties(root);
    }

    fn current_items(&self, key: &str) -> Option<(String, Vec<String>)> {
        let field = note_fields(&self.text.to_string()).into_iter().find(|field| {
            field.key.eq_ignore_ascii_case(key) || frontmatter::is_key(&field.key, key) || frontmatter::is_key(key, &field.key)
        })?;
        let items = if matches!(field.kind, FieldKind::List) {
            field.items
        } else if is_list_key(&field.key) {
            split_list_value(&field.text)
        } else {
            Vec::new()
        };
        Some((field.key, items))
    }

    fn encode_list(&self, key: &str, items: &[String]) -> String {
        let block = property_shapes(&self.text.to_string())
            .get(&key.to_lowercase())
            .is_some_and(|shape| shape.block_list);
        if block && let Some(encoded) = encode_block_list(items) {
            return encoded;
        }
        encode_list_items(items)
    }

    fn add_list_items(&mut self, root: &mut RenderRoot, key: &str, raw: &str) {
        let incoming = split_list_value(raw);
        if incoming.is_empty() {
            return;
        }
        let Some((actual, mut items)) = self.current_items(key) else { return };
        for item in incoming {
            if !items.iter().any(|existing| existing.eq_ignore_ascii_case(&item)) {
                items.push(item);
            }
        }
        let encoded = self.encode_list(&actual, &items);
        let result = self.set_property(root, &actual, Some(encoded));
        self.apply_property_write(result, false);
        self.refresh_properties(root);
    }

    fn remove_list_item(&mut self, root: &mut RenderRoot, key: &str, index: usize) {
        let Some((actual, mut items)) = self.current_items(key) else { return };
        if index >= items.len() {
            return;
        }
        items.remove(index);
        let encoded = self.encode_list(&actual, &items);
        let result = self.set_property(root, &actual, Some(encoded));
        self.apply_property_write(result, false);
        self.refresh_properties(root);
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
            self.refresh_properties(root);
            return;
        }
        let encoded = encode_new_value(key, value);
        let result = self.set_property(root, key, Some(encoded));
        if self.apply_property_write(result, true) {
            self.properties.close_add();
        }
        self.refresh_properties(root);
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

    fn update_placeholder(&self, root: &mut RenderRoot, field_id: WidgetId) {
        let Some(&(_, placeholder)) = self.properties.bindings.placeholders.iter().find(|(field, _)| *field == field_id) else { return };
        let empty = field_text(root, Some(field_id)).is_none_or(|text| text.is_empty());
        if root.has_widget(placeholder) {
            root.edit_widget(placeholder, |mut widget| Placeholder::set_empty(&mut widget.downcast(), empty));
        }
    }

    fn open_property_keys(&mut self, root: &mut RenderRoot, trigger_id: WidgetId) {
        let existing: Vec<String> = note_fields(&self.text.to_string()).into_iter().map(|field| field.key).collect();
        let available: Vec<(&'static str, crate::ui::icons::Icon)> = backlinks::PROPERTY_PRESETS
            .iter()
            .copied()
            .filter(|(key, _)| {
                !existing
                    .iter()
                    .any(|found| found.eq_ignore_ascii_case(key) || frontmatter::is_key(found, key) || frontmatter::is_key(key, found))
            })
            .collect();
        if available.is_empty() {
            return;
        }
        let entries: Vec<crate::ui::menu::Entry<'_>> = available
            .iter()
            .map(|&(key, icon)| crate::ui::menu::Entry::new(key).icon(icon))
            .collect();
        let commands: Vec<MenuCommand> = available.iter().map(|&(key, _)| MenuCommand::PropertyKey(key)).collect();
        let trigger = root
            .get_widget(trigger_id)
            .map(|widget| widget.ctx().bounding_box())
            .unwrap_or(masonry::kurbo::Rect::ZERO);
        let menu = crate::ui::menu::Menu::entries(&crate::i18n::t("properties.chooseKey"), &entries);
        self.show_menu(root, menu, trigger, |layer| Popup::Menu { layer, commands });
    }

    pub(in crate::app) fn choose_property_key(&mut self, root: &mut RenderRoot, key: &'static str) {
        self.properties.new_key = key.to_owned();
        self.properties.error = None;
        self.refresh_properties(root);
        if let Some(field) = self.properties.bindings.new_value.filter(|&id| root.has_widget(id)) {
            root.focus_on(Some(field));
        }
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
                    self.update_placeholder(root, id);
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
        if let Some(key) = self.properties.bindings.list_inputs.iter().find(|(widget, _)| *widget == id).map(|(_, key)| key.clone()) {
            match action.downcast_ref::<TextAction>() {
                Some(TextAction::Entered(text)) => {
                    self.add_list_items(root, &key, &text);
                    return true;
                }
                Some(TextAction::Changed(_) | TextAction::Edited(_)) => {
                    self.update_placeholder(root, id);
                    return true;
                }
                Some(TextAction::Cancelled) => return true,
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
            if self.properties.bindings.key_menu == Some(id) {
                self.open_property_keys(root, id);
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
            if let Some((key, index)) = self
                .properties
                .bindings
                .removes
                .iter()
                .find(|(widget, _, _)| *widget == id)
                .map(|(_, key, index)| (key.clone(), *index))
            {
                self.remove_list_item(root, &key, index);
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
            if let Some((field, key)) = commit_binding(&self.properties.bindings.commits, id) {
                if let Some(value) = field_text(root, Some(field)) {
                    self.commit_property(root, &key, value);
                }
                return true;
            }
            if let Some((field, key)) = commit_binding(&self.properties.bindings.list_commits, id) {
                if let Some(value) = field_text(root, Some(field)).filter(|text| !text.trim().is_empty()) {
                    self.add_list_items(root, &key, &value);
                }
                return true;
            }
        }
        false
    }
}
