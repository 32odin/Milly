mod context;
mod highlight;
pub(in crate::ui::editor::widget) use highlight::HighlightStyle;

use super::*;
use crate::ui::editor::resolve::{Request, Suggestions};
use milly_content::highlight::HighlightColor;
use crate::ui::editor::slash::Slash;
use crate::ui::keymap::{self, Command, Scope};
use masonry::core::WidgetId;
use masonry::core::keyboard::Modifiers;

const OPEN: &str = "[[";
const CLOSE: &str = "]]";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    Link { wrap: bool, close: bool },
    Key,
    Value,
    Highlight { style: HighlightStyle },
}

impl Source {
    fn lead(self) -> usize {
        match self {
            Source::Link { wrap: false, .. } => OPEN.len(),
            _ => 0,
        }
    }

    fn local(self) -> bool {
        !matches!(self, Source::Link { .. })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Suggest {
    from: usize,
    pub(in crate::ui::editor::widget) to: usize,
    query: String,
    items: Vec<String>,
    selected: usize,
    source: Source,
    choices: Vec<HighlightColor>,
}

impl TextEditor {
    fn keep_selected(&self, query: &str, items: &[String]) -> usize {
        self.suggest.as_ref().filter(|s| s.query == query).map_or(0, |s| s.selected.min(items.len().saturating_sub(1)))
    }

    pub(super) fn update_suggest(&mut self, id: WidgetId, inserted: bool) {
        if let Some(next) = self.property_suggest() {
            let selected = self.keep_selected(&next.query, &next.items);
            self.suggest = Some(Suggest { selected, ..next });
            return self.publish_suggest(id);
        }
        if let Some(next) = self.highlight_suggest(inserted) {
            self.suggest = Some(next);
            return self.publish_suggest(id);
        }
        if matches!(self.suggest.as_ref().map(|suggest| suggest.source), Some(Source::Highlight { .. })) {
            self.close_suggest();
            return;
        }
        if self.highlight_session.as_ref().is_some_and(|session| session.opened) {
            self.highlight_session = None;
        }
        let Some(resolver) = self.doc.resolver.clone() else { return };
        self.slash = self.slash_typed().filter(|_| inserted);
        if self.slash.is_some() {
            self.close_suggest();
            return self.publish_commands(id);
        }
        let min = resolver.suggest_min();
        let Some((from, to, query, source)) = self.suggest_context().filter(|c| min.is_some_and(|min| c.2.chars().count() >= min)) else {
            return self.close_suggest();
        };
        let items = resolver.suggest(&query).or_else(|| self.suggest.as_ref().map(|s| s.items.clone())).unwrap_or_default();
        let selected = self.keep_selected(&query, &items);
        self.suggest = Some(Suggest { from, to, query, items, selected, source, choices: Vec::new() });
        self.publish_suggest(id);
    }

    pub(super) fn poll_suggest(&mut self, id: WidgetId) {
        let Some(current) = self.suggest.as_ref().filter(|s| !s.source.local()) else { return };
        let Some(items) = self.doc.resolver.as_ref().and_then(|r| r.suggest(&current.query)) else { return };
        if items != current.items {
            if let Some(s) = &mut self.suggest {
                s.items = items;
                s.selected = 0;
            }
            self.publish_suggest(id);
        }
    }

    pub(super) fn publish_suggest(&mut self, id: WidgetId) {
        let Some(resolver) = self.doc.resolver.clone() else { return };
        let view = self.suggest.as_ref().filter(|s| !s.items.is_empty() && self.laid_out()).map(|s| Suggestions {
            editor: id,
            caret: self.caret_at((s.from - s.source.lead()).min(self.focus), 0, Affinity::Downstream),
            query: s.query.clone(),
            items: s.items.clone(),
            colors: if matches!(s.source, Source::Highlight { .. }) {
                s.choices.iter().copied().map(Some).collect()
            } else {
                Vec::new()
            },
            selected: s.selected,
        });
        if view != self.suggest_shown {
            self.suggest_shown = view.clone();
            resolver.request(Request::Suggest(view));
        }
    }

    pub(super) fn publish_commands(&mut self, id: WidgetId) {
        let Some(resolver) = self.doc.resolver.clone().filter(|_| self.laid_out()) else { return };
        if let Some(slash) = self.slash.take() {
            resolver.request(Request::Commands { editor: id, caret: self.caret_at(slash, 0, Affinity::Downstream), slash });
        }
    }

    pub(super) fn close_suggest(&mut self) {
        self.highlight_request = None;
        if self.highlight_session.as_ref().is_some_and(|session| session.opened) {
            self.highlight_session = None;
        }
        self.suggest = None;
        self.hide_suggest();
    }

    pub(super) fn hide_suggest(&mut self) {
        if self.suggest_shown.take().is_some()
            && let Some(resolver) = &self.doc.resolver
        {
            resolver.request(Request::Suggest(None));
        }
    }

    pub fn accept_suggestion(this: &mut WidgetMut<'_, Self>, index: usize) {
        if this.widget.accept_suggest(index) {
            Self::edited(this);
        }
    }

    pub(super) fn suggest_open(&self) -> bool {
        self.suggest_shown.is_some()
    }

    pub(super) fn suggest_key(&mut self, id: WidgetId, key: &Key, modifiers: Modifiers) -> Option<bool> {
        let count = self.suggest.as_ref().map_or(0, |s| s.items.len());
        if !self.suggest_open() || count == 0 {
            return None;
        }
        let page = 8;
        let current = self.suggest.as_ref().map_or(0, |s| s.selected);
        if keymap::closes(key, modifiers) {
            if matches!(self.suggest.as_ref().map(|suggest| suggest.source), Some(Source::Highlight { .. })) {
                self.finish_highlight_session(0);
            }
            self.close_suggest();
            return Some(false);
        }
        let selected = match keymap::command(&[Scope::List, Scope::Navigation], key, modifiers)? {
            command @ (Command::ListNext | Command::ListPrevious) => keymap::cycle(current, count, command == Command::ListNext),
            Command::PageDown => (current + page).min(count - 1),
            Command::PageUp => current.saturating_sub(page),
            Command::ListOpen | Command::ListCreate => return Some(self.accept_suggest(current)),
            _ => return None,
        };
        if let Some(s) = &mut self.suggest {
            s.selected = selected;
        }
        self.publish_suggest(id);
        Some(false)
    }

    pub(super) fn accept_suggest(&mut self, index: usize) -> bool {
        let Some(suggest) = self.suggest.as_ref() else { return false };
        let Some(title) = suggest.items.get(index).cloned() else { return false };
        let (source, from, to, color) = (suggest.source, suggest.from, suggest.to, suggest.choices.get(index).copied());
        if let Source::Highlight { style } = source {
            let Some(color) = color else { return false };
            let (insert, marker_len) = match style {
                HighlightStyle::Emoji => match color.marker(false) {
                    Some(marker) => {
                        let len = marker.len();
                        (marker, len)
                    }
                    None => {
                        self.finish_highlight_session(0);
                        self.close_suggest();
                        return false;
                    }
                },
                HighlightStyle::Brace => {
                    let body = if let HighlightColor::Custom([r, g, b]) = color {
                        format!("#{r:02x}{g:02x}{b:02x}")
                    } else {
                        let Some(alias) = color.alias() else {
                            self.close_suggest();
                            return false;
                        };
                        alias.to_owned()
                    };
                    let insert = format!("{body}}}");
                    let marker_len = insert.len() + 1;
                    (insert, marker_len)
                }
            };
            let selection = self.selection();
            let after = if matches!(style, HighlightStyle::Emoji) && !selection.is_empty() {
                (selection.start + insert.len(), selection.end + insert.len())
            } else {
                let caret = from + insert.len();
                (caret, caret)
            };
            self.take_compose();
            self.dispatch(vec![(from..to, insert)], Some(after), Kind::Other);
            self.finish_highlight_session(marker_len);
            self.close_suggest();
            return true;
        }
        let insert = match source {
            Source::Link { wrap, close } => format!("{}{title}{}", if wrap { OPEN } else { "" }, if close { CLOSE } else { "" }),
            Source::Key => format!("{title}: "),
            Source::Value => title,
            Source::Highlight { .. } => unreachable!(),
        };
        self.take_compose();
        let skip = matches!(source, Source::Link { close: false, .. }) && self.doc.after(to).starts_with(CLOSE);
        let caret = from + insert.len() + if skip { CLOSE.len() } else { 0 };
        self.dispatch(vec![(from..to, insert)], Some((caret, caret)), Kind::Other);
        self.close_suggest();
        true
    }

    pub fn run_command(this: &mut WidgetMut<'_, Self>, slash: usize, command: &Slash) {
        let widget = &mut *this.widget;
        if slash >= widget.doc.len() || widget.doc.slice(slash..slash + 1) != "/" {
            return;
        }
        let (mut text, mut caret) = command.text();
        let mut range = slash..slash + 1;
        if !command.inline {
            let line = widget.doc.line_at(slash);
            let before = widget.doc.slice(line.start..slash).trim_end().len();
            if before > 0 {
                range.start = line.start + before;
                text.insert(0, '\n');
                caret += 1;
            }
            if !widget.doc.slice(range.end..line.end).trim().is_empty() {
                text.push('\n');
            }
        }
        let caret = range.start + caret;
        widget.take_compose();
        widget.follow_caret = true;
        widget.dispatch(vec![(range, text)], Some((caret, caret)), Kind::Other);
        Self::edited(this);
    }
}
