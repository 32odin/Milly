use std::sync::mpsc::{Receiver, channel};

use aquilum_core::text::cancel::Generation;
use aquilum_core::text::matcher::Matcher;
use regex::Regex;

use super::matching::{FIND, find_in, find_regex_in};
use super::*;
use crate::ui::editor::change::{self, Change};

#[derive(Clone, Copy, Debug, Default)]
pub struct Status {
    pub current: usize,
    pub total: usize,
    pub more: bool,
    pub invalid: bool,
}

#[derive(Default)]
pub(super) struct Find {
    query: String,
    regex: bool,
    regex_value: Option<Regex>,
    invalid: bool,
    matches: Vec<Range<usize>>,
    active: usize,
    only_active: bool,
    generation: Generation,
    pending: Option<Receiver<Vec<Range<usize>>>>,
}

impl TextEditor {
    fn find_status(&self) -> Status {
        let total = self.find.matches.len();
        Status {
            current: if total == 0 { 0 } else { self.find.active + 1 },
            total,
            more: total == FIND.limit,
            invalid: self.find.invalid,
        }
    }

    pub fn find_status_public(&self) -> Status {
        self.find_status()
    }

    fn search(&mut self) {
        let cancel = self.find.generation.next();
        self.find.pending = None;
        let query = self.find.query.clone();
        if query.is_empty() {
            self.find.regex_value = None;
            self.find.invalid = false;
            self.find.matches.clear();
            self.find.active = 0;
            return;
        }
        if self.find.regex {
            match crate::patterns::compile(&query) {
                Ok(regex) => {
                    self.find.invalid = false;
                    self.find.regex_value = Some(regex.clone());
                    let (base, end) = self.doc.loaded_range();
                    if base == 0 && end == self.doc.len() {
                        let text = self.doc.whole();
                        self.find.matches = find_regex_in(&text, &regex, &cancel);
                    } else {
                        let (tx, rx) = channel();
                        let (rope, wake) = (self.doc.rope(), self.wake.clone());
                        if aquilum_core::threads::background("поиск по заметке", move || {
                            let _zone = aq_trace::zone("фон: поиск по заметке");
                            let text = rope.to_string();
                            if tx.send(find_regex_in(&text, &regex, &cancel)).is_ok()
                                && let Some(wake) = wake
                            {
                                wake();
                            }
                        })
                        .is_ok()
                        {
                            self.find.pending = Some(rx);
                        }
                    }
                }
                Err(_) => {
                    self.find.invalid = true;
                    self.find.regex_value = None;
                    self.find.matches.clear();
                }
            }
        } else {
            self.find.invalid = false;
            self.find.regex_value = None;
            let matcher = Matcher::new(&query, FIND);
            let (base, end) = self.doc.loaded_range();
            if matcher.is_empty() || base == 0 && end == self.doc.len() {
                self.find.matches = self.doc.search(|text| matcher.find_all(text));
            } else {
                let (tx, rx) = channel();
                let (rope, wake) = (self.doc.rope(), self.wake.clone());
                if aquilum_core::threads::background("поиск по заметке", move || {
                    let _zone = aq_trace::zone("фон: поиск по заметке");
                    if tx.send(find_in(&rope, &matcher, &cancel)).is_ok()
                        && let Some(wake) = wake
                    {
                        wake();
                    }
                })
                .is_ok()
                {
                    self.find.pending = Some(rx);
                }
            }
        }
        self.find.active = self.find.active.min(self.find.matches.len().saturating_sub(1));
    }

    pub(super) fn refind(&mut self, changes: &[Change]) {
        if self.find.query.is_empty() {
            return;
        }
        for found in &mut self.find.matches {
            *found = change::map_range(found.clone(), changes);
        }
        self.search();
    }

    pub(super) fn block_search(&self, block: Range<usize>) -> Option<Search> {
        if self.find.query.is_empty() || (self.find.regex && self.find.regex_value.is_none()) {
            return None;
        }
        let query = self.find.query.clone();
        let regex = self.find.regex_value.clone();
        if !self.find.only_active {
            return Some(Search { query, regex, only: None });
        }
        let active = self.find.matches.get(self.find.active)?;
        let before = self.find.matches.partition_point(|m| m.start < block.start);
        (block.start <= active.start && active.end <= block.end)
            .then(|| Search { query, regex, only: Some(self.find.active - before) })
    }

    pub(super) fn find_marks(&self, shown: &std::ops::RangeInclusive<usize>) -> &[Range<usize>] {
        let matches = &self.find.matches;
        match matches.get(self.find.active) {
            Some(active) if self.find.only_active => std::slice::from_ref(active),
            _ => {
                let visible = self.shown_bytes(shown);
                &matches[matches.partition_point(|m| m.end < visible.start)..matches.partition_point(|m| m.start <= visible.end)]
            }
        }
    }

    pub fn find(this: &mut WidgetMut<'_, Self>, query: &str) -> Status {
        Self::find_with_mode(this, query, false)
    }

    pub fn find_with_mode(this: &mut WidgetMut<'_, Self>, query: &str, regex: bool) -> Status {
        let find = &mut this.widget.find;
        (find.query, find.active, find.only_active, find.regex) = (query.to_owned(), 0, false, regex);
        find.matches.clear();
        this.widget.search();
        this.ctx.request_render();
        this.widget.find_status()
    }

    pub fn poll_find(this: &mut WidgetMut<'_, Self>) -> Option<Status> {
        let found = this.widget.find.pending.as_ref()?.try_recv().ok()?;
        let find = &mut this.widget.find;
        find.pending = None;
        find.active = find.active.min(found.len().saturating_sub(1));
        find.matches = found;
        this.ctx.request_render();
        Some(this.widget.find_status())
    }

    pub fn find_step(this: &mut WidgetMut<'_, Self>, delta: isize) -> (Status, Option<usize>) {
        let total = this.widget.find.matches.len();
        if total > 0 {
            let find = &mut this.widget.find;
            find.active = crate::ui::keymap::cycle(find.active, total, delta > 0);
            find.only_active = true;
            this.ctx.request_render();
        }
        let start = this.widget.find.matches.get(this.widget.find.active).map(|m| m.start);
        (this.widget.find_status(), start)
    }

    pub fn find_show_all(this: &mut WidgetMut<'_, Self>) {
        this.widget.find.only_active = false;
        this.ctx.request_render();
    }

    /// Replace the active match and keep searching for the next one.
    pub fn find_replace_active(this: &mut WidgetMut<'_, Self>, replacement: &str) -> bool {
        let Some(range) = this.widget.find.matches.get(this.widget.find.active).cloned() else { return false };
        if this.widget.find.regex {
            let Some(regex) = this.widget.find.regex_value.clone() else { return false };
            let text = this.widget.doc.whole();
            let Some((range, replaced)) = crate::patterns::edits(&text, &regex, replacement)
                .into_iter()
                .find(|(found, _)| found == &range)
            else { return false };
            let end = range.start + replaced.len();
            this.widget.dispatch(vec![(range, replaced)], Some((end, end)), Kind::Typing);
            Self::edited(this);
            return true;
        }
        let end = range.start + replacement.len();
        this.widget.dispatch(vec![(range, replacement.to_owned())], Some((end, end)), Kind::Typing);
        Self::edited(this);
        true
    }

    /// Replace every match at once; the edit is one undo step.
    pub fn find_replace_all(this: &mut WidgetMut<'_, Self>, replacement: &str) -> usize {
        if this.widget.find.regex {
            let Some(regex) = this.widget.find.regex_value.clone() else { return 0 };
            let text = this.widget.doc.whole();
            let edits = crate::patterns::edits(&text, &regex, replacement);
            let count = edits.len();
            if count > 0 {
                this.widget.dispatch(edits, None, Kind::Typing);
                Self::edited(this);
            }
            return count;
        }
        let matches = this.widget.find.matches.clone();
        let edits: Vec<(Range<usize>, String)> = matches.into_iter().map(|range| (range, replacement.to_owned())).collect();
        let count = edits.len();
        if count > 0 {
            this.widget.dispatch(edits, None, Kind::Typing);
            Self::edited(this);
        }
        count
    }

    /// Replace the given ranges as one undo step.
    pub fn replace_ranges(this: &mut WidgetMut<'_, Self>, edits: Vec<(Range<usize>, String)>) -> usize {
        let count = edits.len();
        if count > 0 {
            this.widget.dispatch(edits, None, Kind::Typing);
            Self::edited(this);
        }
        count
    }
}
