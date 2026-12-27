use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::{Point, Rect};

use super::super::{App, MenuCommand, Popup};
use milly_content::highlight::HighlightColor;

use crate::frontmatter;
use crate::i18n::t;
use crate::ui::editor::{CommandUi, ContextMenu, Mark, TableCommand, TextAction, TextEditor, highlight_label, slash};
use crate::ui::icons;
use crate::ui::menu::{Entry, Menu, MenuChoice, Submenu, Swatch};
use crate::ui::theme;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditorCommand {
    Cut,
    Copy,
    Paste,
    SelectAll,
    UploadImage,
    InsertTable,
    InsertFrontmatter,
    Caption,
    RemoveCaption,
}

const SELECTED: &[EditorCommand] = &[EditorCommand::Cut, EditorCommand::Copy, EditorCommand::Paste, EditorCommand::SelectAll];
const CARET: &[EditorCommand] = &[
    EditorCommand::Paste,
    EditorCommand::SelectAll,
    EditorCommand::UploadImage,
    EditorCommand::InsertTable,
    EditorCommand::InsertFrontmatter,
];
const MEDIA: &[EditorCommand] = &[EditorCommand::Paste, EditorCommand::SelectAll, EditorCommand::UploadImage];
const PLAIN: &[EditorCommand] = &[EditorCommand::Paste, EditorCommand::SelectAll];
const IMAGE: &[EditorCommand] = &[
    EditorCommand::Cut,
    EditorCommand::Copy,
    EditorCommand::Paste,
    EditorCommand::SelectAll,
    EditorCommand::Caption,
];
const IMAGE_CAPTION: &[EditorCommand] = &[
    EditorCommand::Cut,
    EditorCommand::Copy,
    EditorCommand::Paste,
    EditorCommand::SelectAll,
    EditorCommand::Caption,
    EditorCommand::RemoveCaption,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatCommand {
    Bold,
    Italic,
    Strike,
    Code,
    Highlight(HighlightColor),
}

impl EditorCommand {
    pub(in crate::app) fn entry(self) -> (String, icons::Icon) {
        match self {
            EditorCommand::Cut => (t("common.cut"), icons::SCISSORS),
            EditorCommand::Copy => (t("common.copy"), icons::COPY),
            EditorCommand::Paste => (t("common.paste"), icons::CLIPBOARD),
            EditorCommand::SelectAll => (t("common.selectAll"), icons::TEXT_SELECT),
            EditorCommand::UploadImage => (t("editor.uploadImage"), icons::UPLOAD),
            EditorCommand::InsertTable => (t("editor.insertTable"), icons::TABLE),
            EditorCommand::InsertFrontmatter => (t("editor.insertFrontmatter"), icons::TAG),
            EditorCommand::Caption => (t("editor.addCaption"), icons::TYPE),
            EditorCommand::RemoveCaption => (t("editor.removeCaption"), icons::X),
        }
    }

    pub(in crate::app) fn shortcut(self) -> Option<String> {
        use crate::ui::keymap::{self, Command, Scope};
        let command = match self {
            EditorCommand::Cut => Command::Cut,
            EditorCommand::Copy => Command::Copy,
            EditorCommand::Paste => Command::Paste,
            EditorCommand::SelectAll => Command::SelectAll,
            _ => return None,
        };
        Some(keymap::label(Scope::Text, command)).filter(|label| !label.is_empty())
    }
}

impl App {
    pub(in crate::app) fn open_table_menu(&mut self, root: &mut RenderRoot, at: Point, commands: Vec<(TableCommand, bool)>) {
        let labels: Vec<String> = commands.iter().map(|(c, _)| t(c.label_key())).collect();
        let entries: Vec<Entry<'_>> = commands
            .iter()
            .zip(&labels)
            .map(|((command, enabled), label)| Entry::new(label).icon(command.icon()).disabled(!enabled))
            .collect();
        let menu = Menu::entries(&t("editor.table.menuAria"), &entries);
        let commands = commands.into_iter().map(|(c, _)| MenuCommand::Table(c)).collect();
        self.show_menu(root, menu, Rect::from_points(at, at), |layer| Popup::Menu { layer, commands });
    }

    pub(in crate::app) fn open_commands(&mut self, root: &mut RenderRoot, editor: WidgetId, caret: Rect, slash: usize) {
        let Some(widget) = root.get_widget(editor).and_then(|w| w.downcast::<TextEditor>()).filter(|w| w.inner().slash_waits(slash)) else { return };
        let transform = widget.ctx().window_transform();
        let offered: Vec<usize> = (0..slash::ALL.len()).filter(|&index| widget.inner().offers(&slash::ALL[index])).collect();
        let labels: Vec<String> = offered.iter().map(|&index| slash::ALL[index].name()).collect();
        let entries: Vec<Entry<'_>> = labels.iter().map(|label| Entry::new(label)).collect();
        let menu = Menu::searchable(&t("editor.commands"), &entries, &t("editor.findCommand"));
        let field = menu.widget.search_field();
        let commands = offered.into_iter().map(|index| MenuCommand::Slash { editor, slash, index }).collect();
        self.show_menu(root, menu, transform.transform_rect_bbox(caret), |layer| Popup::Menu { layer, commands });
        root.focus_on(field);
    }

    pub(in crate::app) fn slash_command(&mut self, root: &mut RenderRoot, editor: WidgetId, slash: usize, index: usize) {
        if root.has_widget(editor) {
            root.focus_on(Some(editor));
            root.edit_widget(editor, |mut w| TextEditor::run_command(&mut w.downcast(), slash, &slash::ALL[index]));
        }
    }

    pub(in crate::app) fn leave_commands(&mut self, root: &mut RenderRoot, layer: WidgetId, commands: &[MenuCommand], query: &str) {
        root.remove_layer(layer);
        if let Some(&MenuCommand::Slash { editor, .. }) = commands.first()
            && root.has_widget(editor)
        {
            root.focus_on(Some(editor));
            root.edit_widget(editor, |mut w| TextEditor::insert_text(&mut w.downcast(), query));
        }
    }

    pub fn menu_key(&mut self, root: &mut RenderRoot, key: &masonry::core::keyboard::Key, modifiers: masonry::core::keyboard::Modifiers) -> Option<super::super::Outcome> {
        use crate::ui::keymap::{self, Command, Scope};
        use masonry::core::keyboard::{Key, NamedKey};
        let Some(Popup::Menu { layer, commands }) = &self.popup else { return None };
        let (layer, slash) = (*layer, matches!(commands.first(), Some(MenuCommand::Slash { .. })));
        if matches!(key, Key::Named(NamedKey::ArrowRight)) && !slash && Menu::chosen_sub(root, layer).is_none() {
            let item = Menu::chosen(root, layer)?;
            let has_sub = root.get_widget(layer).and_then(|menu| menu.downcast::<Menu>()).is_some_and(|menu| menu.inner().has_sub(item));
            if has_sub && Menu::enter_sub(root, layer, item) {
                return Some(super::super::Outcome::default());
            }
            return None;
        }
        if matches!(key, Key::Named(NamedKey::ArrowLeft)) && !slash && Menu::leave_sub(root, layer) {
            return Some(super::super::Outcome::default());
        }
        match keymap::command(&[Scope::List, Scope::Dialog], key, modifiers)? {
            command @ (Command::ListNext | Command::ListPrevious) => Menu::step(root, layer, command == Command::ListNext),
            Command::ListOpen => return Some(self.open_menu_choice(root, layer)),
            Command::Close if slash => {
                let query = Menu::query(root, layer).unwrap_or_default();
                let Some(Popup::Menu { commands, .. }) = self.popup.take() else { return None };
                self.leave_commands(root, layer, &commands, &query);
            }
            Command::Close => {
                if Menu::leave_sub(root, layer) {
                    return Some(super::super::Outcome::default());
                }
                if matches!(commands.first(), Some(MenuCommand::Format { .. })) {
                    root.remove_layer(layer);
                    self.popup = None;
                    return Some(super::super::Outcome::default());
                }
                return None;
            }
            _ => return None,
        }
        Some(super::super::Outcome::default())
    }

    pub(in crate::app) fn table_command(&mut self, root: &mut RenderRoot, command: TableCommand) {
        if let Some(ids) = &self.note_ids {
            let body = ids.body.id();
            root.focus_on(Some(body));
            ids.body.edit(root, |mut editor| TextEditor::table_command(&mut editor, command));
        }
    }

    pub(in crate::app) fn close_editor_menu(&mut self, root: &mut RenderRoot) {
        if let Some(editor) = self.remove_editor_menu(root)
            && root.get_widget(editor).is_some()
        {
            root.edit_widget(editor, |mut w| TextEditor::menu_closed(&mut w.downcast()));
        }
    }

    fn remove_editor_menu(&mut self, root: &mut RenderRoot) -> Option<WidgetId> {
        let (layer, editor, _, _) = self.editor_menu.take()?;
        self.editor_menu_spell = None;
        if root.get_widget(layer).is_some() {
            root.remove_layer(layer);
        }
        Some(editor)
    }

    fn show_editor_menu(&mut self, root: &mut RenderRoot, editor: WidgetId, menu: Option<ContextMenu>) {
        let Some(menu) = menu else {
            self.remove_editor_menu(root);
            return;
        };
        let has_caption = menu.image == Some(true);
        let commands: &'static [EditorCommand] = match menu.image {
            Some(true) => IMAGE_CAPTION,
            Some(false) => IMAGE,
            None => match (menu.selected, menu.inserts, menu.media) {
                (true, ..) => SELECTED,
                (false, true, _) => CARET,
                (false, false, true) => MEDIA,
                (false, false, false) => PLAIN,
            },
        };
        let shortcuts_visible = self.shortcut_hints_visible();
        let spell_suggestions = menu.spell.map_or_else(Vec::new, |range| {
            root.get_widget(editor)
                .and_then(|w| w.downcast::<TextEditor>())
                .map(|w| w.inner().spell_suggestions(range))
                .unwrap_or_default()
        });
        let spell_info = (!spell_suggestions.is_empty()).then(|| {
            (editor, menu.spell.expect("spell range"), spell_suggestions.clone())
        });
        let same_spell = self.editor_menu_spell == spell_info;
        let keep_at = match self.editor_menu {
            Some((layer, shown, current, shortcuts)) if shown == editor && current == commands && shortcuts == shortcuts_visible && same_spell => {
                return self.place_layer(root, layer, menu.around);
            }
            Some((layer, shown, _, _)) if shown == editor => root.get_widget(layer).map(|w| w.ctx().bounding_box().origin()),
            _ => None,
        };
        self.remove_editor_menu(root);
        let has_frontmatter = self.has_frontmatter();
        let labels: Vec<(String, icons::Icon)> = commands
            .iter()
            .map(|&command| match command {
                EditorCommand::Caption => (
                    t(if has_caption { "editor.editCaption" } else { "editor.addCaption" }),
                    icons::TYPE,
                ),
                EditorCommand::RemoveCaption => (t("editor.removeCaption"), icons::X),
                _ => command.entry(),
            })
            .collect();
        let shortcuts: Vec<Option<String>> = if shortcuts_visible {
            commands.iter().map(|command| command.shortcut()).collect()
        } else {
            vec![None; commands.len()]
        };
        let mut entries: Vec<Entry<'_>> = spell_suggestions
            .iter()
            .map(|suggestion| Entry::new(suggestion))
            .collect();
        let spell_count = entries.len();
        for (index, ((&command, (label, icon)), shortcut)) in commands
            .iter()
            .zip(&labels)
            .zip(&shortcuts)
            .enumerate()
        {
            let entry = Entry::new(label)
                .icon(*icon)
                .divided((spell_count > 0 && index == 0) || (command == EditorCommand::Caption && index > 0))
                .disabled(command == EditorCommand::InsertFrontmatter && has_frontmatter);
            let entry = match shortcut.as_deref() {
                Some(shortcut) => entry.shortcut(shortcut),
                None => entry,
            };
            entries.push(entry);
        }
        let formatting_label = t("editor.formatting");
        if menu.formatting {
            entries.push(Entry::new(&formatting_label).icon(icons::TYPE).divided(true).submenu());
        }
        let widget = Menu::holding_dismissible(Menu::entries(&t("editor.actions"), &entries), editor);
        let layer = widget.id();
        root.add_layer(widget, keep_at.unwrap_or(Point::ZERO));
        self.editor_menu = Some((layer, editor, commands, shortcuts_visible));
        self.editor_menu_spell = spell_info;
        if keep_at.is_none() {
            self.place_layer(root, layer, menu.around);
        }
    }

    pub(in crate::app) fn on_editor_menu(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> bool {
        if let Some(TextAction::Menu(menu)) = action.downcast_ref::<TextAction>() {
            self.show_editor_menu(root, id, *menu);
            return true;
        }
        let Some((layer, editor, commands, _)) = self.editor_menu else { return false };
        if id == layer && matches!(action.downcast_ref::<MenuChoice>(), Some(MenuChoice::Dismissed)) {
            self.close_editor_menu(root);
            return true;
        }
        if !root.get_widget(layer).is_some_and(|menu| menu.find_widget_by_id(id).is_some()) {
            return false;
        }
        let spell = self.editor_menu_spell.as_ref().filter(|(shown, ..)| *shown == editor).cloned();
        let spell_count = spell.as_ref().map_or(0, |(_, _, suggestions)| suggestions.len());
        if let Some(MenuChoice::Item(index)) = action.downcast_ref::<MenuChoice>() {
            let index = *index;
            if let Some((_, range, suggestions)) = &spell
                && index < suggestions.len()
            {
                let replacement = suggestions[index].clone();
                let range = range.0..range.1;
                self.close_editor_menu(root);
                root.focus_on(Some(editor));
                root.edit_widget(editor, |mut w| {
                    TextEditor::replace_range(&mut w.downcast(), range, &replacement)
                });
                return true;
            }
            let index = index.saturating_sub(spell_count);
            if index == commands.len() {
                let anchor = root
                    .get_widget(layer)
                    .map(|menu| menu.ctx().bounding_box())
                    .unwrap_or_else(|| Rect::from_points(Point::ZERO, Point::ZERO));
                let can_format = root.get_widget(editor).and_then(|w| w.downcast::<TextEditor>()).is_some_and(|w| w.inner().can_format());
                if can_format {
                    self.open_format_menu(root, editor, anchor);
                }
                return true;
            }
            let command = commands.get(index).copied();
            if command != Some(EditorCommand::SelectAll) {
                self.close_editor_menu(root);
            }
            if let Some(command) = command {
                self.editor_command(root, editor, command);
            }
        }
        true
    }

    pub(in crate::app) fn open_format_menu(&mut self, root: &mut RenderRoot, editor: WidgetId, anchor: Rect) {
        let colors: Vec<HighlightColor> = std::iter::once(HighlightColor::Default).chain(HighlightColor::NAMED).collect();
        let current = root.get_widget(editor).and_then(|w| w.downcast::<TextEditor>()).and_then(|w| w.inner().highlight_at_selection());
        let swatch_labels: Vec<String> = colors.iter().map(|color| highlight_label(*color)).collect();
        let mut swatches: Vec<Swatch<'_>> = swatch_labels
            .iter()
            .zip(&colors)
            .map(|(label, color)| Swatch { label, color: Some(theme::highlight(*color)), icon: None })
            .collect();
        let custom_label = highlight_label(HighlightColor::Custom([0, 0, 0]));
        let custom_color = match current {
            Some(color @ HighlightColor::Custom(_)) => Some(theme::highlight(color)),
            _ => None,
        };
        swatches.push(Swatch { label: &custom_label, color: custom_color, icon: None });
        let checked = current
            .and_then(|current| colors.iter().position(|color| *color == current))
            .or_else(|| matches!(current, Some(HighlightColor::Custom(_))).then_some(colors.len()))
            .unwrap_or(usize::MAX);
        let labels = [
            t("settings.shortcuts.bold"),
            t("settings.shortcuts.italic"),
            t("settings.shortcuts.strikethrough"),
            t("settings.shortcuts.inlineCode"),
            t("highlight.title"),
        ];
        let sub = Submenu { at: 4, items: &swatches, checked, columns: 1, search: None };
        let entries: Vec<Entry<'_>> = labels.iter().map(|label| Entry::new(label)).collect();
        let menu = Menu::holding_dismissible(Menu::with_submenus(&t("editor.formatting"), &entries, std::slice::from_ref(&sub)), editor);
        let commands = vec![
            MenuCommand::Format { editor, command: FormatCommand::Bold },
            MenuCommand::Format { editor, command: FormatCommand::Italic },
            MenuCommand::Format { editor, command: FormatCommand::Strike },
            MenuCommand::Format { editor, command: FormatCommand::Code },
            MenuCommand::Format { editor, command: FormatCommand::Highlight(HighlightColor::Default) },
        ];
        // Keep focus in the editor/context menu so the context menu stays open
        // beside the flyout; keyboard navigation runs through `menu_key`.
        let layer = menu.id();
        root.add_layer(menu, Point::ZERO);
        self.popup = Some(Popup::Menu { layer, commands });
        self.place_side_layer(root, layer, anchor);
    }

    pub(in crate::app) fn open_highlight_picker(&mut self, root: &mut RenderRoot, editor: WidgetId, anchor: Rect) {
        if root.get_widget(editor).is_none() {
            return;
        }
        let current = root.get_widget(editor).and_then(|w| w.downcast::<TextEditor>()).and_then(|w| w.inner().highlight_at_selection());
        let base = theme::highlight(current.unwrap_or(HighlightColor::Default));
        let [r, g, b, _] = base.to_rgba8().to_u8_array();
        let hex = format!("#{r:02x}{g:02x}{b:02x}");
        let picker = crate::ui::settings::controls::ColorPicker::new(&hex, anchor);
        let layer = picker.id();
        root.add_layer(picker, Point::ZERO);
        self.place_layer(root, layer, anchor);
        root.focus_on(Some(layer));
        self.popup = Some(Popup::HighlightPicker { layer, editor });
    }

    pub(in crate::app) fn format_command(&mut self, root: &mut RenderRoot, editor: WidgetId, command: FormatCommand) {
        if root.get_widget(editor).is_none() {
            return;
        }
        self.close_editor_menu(root);
        root.focus_on(Some(editor));
        match command {
            FormatCommand::Bold => root.edit_widget(editor, |mut w| TextEditor::format_mark(&mut w.downcast(), Mark::Bold)),
            FormatCommand::Italic => root.edit_widget(editor, |mut w| TextEditor::format_mark(&mut w.downcast(), Mark::Italic)),
            FormatCommand::Strike => root.edit_widget(editor, |mut w| TextEditor::format_mark(&mut w.downcast(), Mark::Strike)),
            FormatCommand::Code => root.edit_widget(editor, |mut w| TextEditor::format_mark(&mut w.downcast(), Mark::Code)),
            FormatCommand::Highlight(color) => {
                root.edit_widget(editor, |mut w| TextEditor::format_highlight(&mut w.downcast(), color));
            }
        }
    }

    #[cfg(any(target_os = "android", test))]
    pub fn text_command(&mut self, root: &mut RenderRoot, editor: WidgetId, command: crate::ui::keymap::Command) {
        use crate::ui::keymap::Command;
        let command = match command {
            Command::Cut => EditorCommand::Cut,
            Command::Copy => EditorCommand::Copy,
            Command::SelectAll => EditorCommand::SelectAll,
            Command::Paste | Command::PastePlain => {
                self.paste(root, command == Command::PastePlain);
                return;
            }
            _ => return,
        };
        self.editor_command(root, editor, command);
    }

    pub(in crate::app) fn editor_command(&mut self, root: &mut RenderRoot, editor: WidgetId, command: EditorCommand) {
        let edit = |root: &mut RenderRoot, change: &dyn Fn(&mut masonry::core::WidgetMut<'_, TextEditor>)| root.edit_widget(editor, |mut w| change(&mut w.downcast()));
        match command {
            EditorCommand::Cut | EditorCommand::Copy => edit(root, &|e| TextEditor::to_clipboard(e, command == EditorCommand::Cut)),
            EditorCommand::Paste => {
                self.paste(root, false);
            }
            EditorCommand::SelectAll => edit(root, &TextEditor::select_everything),
            EditorCommand::UploadImage => self.pick_image(super::super::book::Picked::NoteImage),
            EditorCommand::InsertTable => edit(root, &TextEditor::insert_table),
            EditorCommand::InsertFrontmatter => {
                if !self.has_frontmatter() {
                    let mut text = self.text.clone();
                    text.insert(0, frontmatter::template(&[(frontmatter::TAGS, "[]")]));
                    self.commit_text(root, text);
                }
            }
            EditorCommand::Caption => {
                let info = root
                    .get_widget(editor)
                    .and_then(|widget| widget.downcast::<TextEditor>())
                    .and_then(|editor| editor.inner().selected_image_caption());
                if let Some((start, caption)) = info {
                    self.open_caption_dialog(root, editor, start, &caption);
                }
            }
            EditorCommand::RemoveCaption => {
                let start = root
                    .get_widget(editor)
                    .and_then(|widget| widget.downcast::<TextEditor>())
                    .and_then(|editor| editor.inner().selected_image_caption())
                    .map(|(start, _)| start);
                if let Some(start) = start {
                    root.focus_on(Some(editor));
                    root.edit_widget(editor, |mut widget| {
                        if let Some(mut editor) = widget.try_downcast::<TextEditor>() {
                            TextEditor::set_media_caption(&mut editor, start, "");
                        }
                    });
                }
            }
        }
    }
}
