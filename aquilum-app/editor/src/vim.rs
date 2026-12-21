//! Pure modal (Vim) editing primitives for the optional Vim mode (E5).
//!
//! The engine owns modes, counts, registers, macros, the last-change repeat and
//! a small `.milly/vimrc` subset. It never touches widgets or files: callers
//! implement [`Buffer`] over the real editor.

use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VimKey {
    Char(char),
    Esc,
    Enter,
    Backspace,
    Delete,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Ctrl(char),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VimMode {
    Normal,
    Insert,
    Visual,
    VisualLine,
    Command,
    Search,
}

/// Minimal editor surface used by the modal engine. Offsets are UTF-8 byte
/// positions; implementations should clamp them to valid boundaries.
pub trait Buffer {
    fn text(&self) -> String;
    fn cursor(&self) -> usize;
    fn selection(&self) -> Range<usize>;
    fn set_cursor(&mut self, offset: usize);
    fn set_anchor_focus(&mut self, anchor: usize, focus: usize);
    fn replace(&mut self, range: Range<usize>, text: &str);
    fn undo(&mut self, redo: bool) -> bool;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VimConfig {
    pub tabstop: usize,
    pub shiftwidth: usize,
    pub expandtab: bool,
    pub ignorecase: bool,
    pub normal_map: BTreeMap<String, String>,
    pub insert_map: BTreeMap<String, String>,
}

impl Default for VimConfig {
    fn default() -> Self {
        VimConfig {
            tabstop: 4,
            shiftwidth: 4,
            expandtab: false,
            ignorecase: true,
            normal_map: BTreeMap::new(),
            insert_map: BTreeMap::new(),
        }
    }
}

impl VimConfig {
    /// Parse a small, safe `vimrc` subset: `set tabstop/shiftwidth/expandtab/
    /// ignorecase`, `noremap`/`nnoremap`/`inoremap` mappings and comments.
    /// Unknown options and commands are ignored.
    pub fn parse(text: &str) -> VimConfig {
        let mut config = VimConfig::default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('"') || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            match parts.next() {
                Some("set" | "se") => {
                    for option in parts {
                        let (name, value) = option.split_once('=').unwrap_or((option, ""));
                        match name {
                            "tabstop" | "ts" => {
                                if let Ok(value) = value.parse::<usize>() {
                                    config.tabstop = value.clamp(1, 16);
                                }
                            }
                            "shiftwidth" | "sw" => {
                                if let Ok(value) = value.parse::<usize>() {
                                    config.shiftwidth = value.clamp(1, 16);
                                }
                            }
                            "expandtab" | "et" => config.expandtab = true,
                            "noexpandtab" | "noet" => config.expandtab = false,
                            "ignorecase" | "ic" => config.ignorecase = true,
                            "noignorecase" | "noic" => config.ignorecase = false,
                            _ => {}
                        }
                    }
                }
                Some(command @ ("noremap" | "nnoremap" | "inoremap")) => {
                    let (Some(lhs), Some(rhs)) = (parts.next(), parts.next()) else {
                        continue;
                    };
                    if lhs.is_empty() || rhs.is_empty() {
                        continue;
                    }
                    let table = if command == "inoremap" {
                        &mut config.insert_map
                    } else {
                        &mut config.normal_map
                    };
                    table.insert(lhs.to_owned(), rhs.to_owned());
                }
                _ => {}
            }
        }
        config
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    Delete,
    Change,
    Yank,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Find {
    Forward,
    Backward,
    TillForward,
    TillBackward,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Motion {
    Left,
    Right,
    Down,
    Up,
    WordForward,
    WordBackward,
    WordEnd,
    BigWordForward,
    BigWordBackward,
    BigWordEnd,
    LineStart,
    LineFirst,
    LineEnd,
    DocEnd,
    ParagraphPrev,
    ParagraphNext,
    Find(Find, char),
    Bracket,
}

#[derive(Default)]
struct Pending {
    count: Option<usize>,
    operator: Option<Operator>,
    register: Option<char>,
    find: Option<Find>,
    text: Option<(Operator, bool)>,
    g: bool,
    replace: bool,
    macro_name: Option<bool>,
    register_wait: bool,
    marker: Option<char>,
}

impl Pending {
    fn clear(&mut self) {
        *self = Pending::default();
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VimOutcome {
    pub handled: bool,
    pub edited: bool,
    pub command: Option<String>,
}

pub struct Vim {
    mode: VimMode,
    config: VimConfig,
    pending: Pending,
    registers: BTreeMap<char, (String, bool)>,
    last_search: Option<(String, bool)>,
    last_find: Option<(Find, char)>,
    command: String,
    search: String,
    search_forward: bool,
    visual_anchor: usize,
    recording: Option<(char, Vec<VimKey>)>,
    macros: BTreeMap<char, Vec<VimKey>>,
    last_macro: Option<char>,
    replaying: usize,
    replay_budget: usize,
    last_change: Option<Vec<VimKey>>,
    change_keys: Vec<VimKey>,
    capturing_change: bool,
    insert_edited: bool,
    pending_map: String,
    status: String,
    edited: bool,
}

impl Vim {
    pub fn new(config: VimConfig) -> Vim {
        Vim {
            mode: VimMode::Normal,
            config,
            pending: Pending::default(),
            registers: BTreeMap::new(),
            last_search: None,
            last_find: None,
            command: String::new(),
            search: String::new(),
            search_forward: true,
            visual_anchor: 0,
            recording: None,
            macros: BTreeMap::new(),
            last_macro: None,
            replaying: 0,
            replay_budget: 0,
            last_change: None,
            change_keys: Vec::new(),
            capturing_change: false,
            insert_edited: false,
            pending_map: String::new(),
            status: String::new(),
            edited: false,
        }
    }

    pub fn mode(&self) -> VimMode {
        self.mode
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn pending(&self) -> bool {
        self.pending.count.is_some()
            || self.pending.operator.is_some()
            || self.pending.register.is_some()
            || self.pending.find.is_some()
            || self.pending.text.is_some()
            || self.pending.g
            || self.pending.replace
            || self.pending.macro_name.is_some()
            || self.pending.register_wait
            || self.pending.marker.is_some()
            || !self.pending_map.is_empty()
    }

    pub fn config(&self) -> &VimConfig {
        &self.config
    }

    /// Feed one key into the modal engine. Returns whether the key was consumed
    /// and whether the buffer text changed.
    pub fn feed(&mut self, key: VimKey, buffer: &mut dyn Buffer) -> VimOutcome {
        let mut outcome = VimOutcome::default();
        self.edited = false;
        if let VimKey::Esc = key {
            self.pending_map.clear();
        } else if matches!(key, VimKey::Char(_))
            && matches!(self.mode, VimMode::Normal | VimMode::Insert)
            && self.expand_mapping(key, buffer, &mut outcome)
        {
            return outcome;
        }
        self.dispatch(key, buffer, &mut outcome);
        outcome.handled = true;
        outcome.edited = self.edited;
        self.edited = false;
        outcome
    }

    fn expand_mapping(
        &mut self,
        key: VimKey,
        buffer: &mut dyn Buffer,
        outcome: &mut VimOutcome,
    ) -> bool {
        let VimKey::Char(ch) = key else { return false };
        let table = if self.mode == VimMode::Insert {
            &self.config.insert_map
        } else {
            &self.config.normal_map
        };
        if table.is_empty() {
            self.pending_map.clear();
            return false;
        }
        let candidate = format!("{}{}", self.pending_map, ch);
        let prefix = table.keys().any(|lhs| lhs.starts_with(&candidate));
        if prefix {
            self.pending_map = candidate;
            if let Some(rhs) = table.get(&self.pending_map).cloned() {
                self.pending_map.clear();
                let keys = parse_notation(&rhs);
                for key in keys {
                    self.dispatch(key, buffer, outcome);
                }
            }
            return true;
        }
        if !self.pending_map.is_empty() {
            let pending = std::mem::take(&mut self.pending_map);
            for ch in pending.chars() {
                self.dispatch(VimKey::Char(ch), buffer, outcome);
            }
            if self.expand_mapping(key, buffer, outcome) {
                return true;
            }
        }
        false
    }

    fn dispatch(&mut self, key: VimKey, buffer: &mut dyn Buffer, outcome: &mut VimOutcome) {
        if self.mode == VimMode::Normal && self.pending.macro_name == Some(true) {
            if let VimKey::Char(name) = key {
                self.recording = Some((name, Vec::new()));
            }
            self.pending.macro_name = None;
            return;
        }
        let stop = self.replaying == 0
            && self.recording.is_some()
            && self.mode == VimMode::Normal
            && key == VimKey::Char('q')
            && self.pending.count.is_none()
            && self.pending.operator.is_none()
            && !self.pending.g
            && self.pending.text.is_none();
        if stop {
            if let Some((name, keys)) = self.recording.take() {
                self.macros.insert(name, keys);
            }
            return;
        }
        if self.replaying == 0 {
            if let Some((_, keys)) = &mut self.recording {
                keys.push(key);
            }
        }

        let capture = self.capturing_change || self.starts_change(key);
        if capture && self.replaying == 0 {
            self.change_keys.push(key);
            self.capturing_change = true;
        }

        match self.mode {
            VimMode::Insert => self.insert_key(key, buffer, outcome),
            VimMode::Visual | VimMode::VisualLine => self.visual_key(key, buffer, outcome),
            VimMode::Command => self.command_key(key, outcome),
            VimMode::Search => self.search_key(key, buffer, outcome),
            VimMode::Normal => self.normal_key(key, buffer, outcome),
        }
    }

    fn starts_change(&self, key: VimKey) -> bool {
        self.pending.operator.is_some()
            || matches!(
                key,
                VimKey::Char(
                    'x' | 'X'
                        | 's'
                        | 'S'
                        | 'D'
                        | 'C'
                        | 'c'
                        | 'd'
                        | 'i'
                        | 'a'
                        | 'I'
                        | 'A'
                        | 'o'
                        | 'O'
                        | 'p'
                        | 'P'
                        | 'J'
                        | 'r'
                        | '~'
                )
            )
    }

    fn finish_change(&mut self, edited: bool) {
        if self.replaying == 0 {
            if edited && !self.change_keys.is_empty() {
                self.last_change = Some(std::mem::take(&mut self.change_keys));
            } else if !self.capturing_change {
                self.change_keys.clear();
            } else if matches!(self.mode, VimMode::Normal) {
                self.change_keys.clear();
            }
        }
        self.capturing_change = self.mode == VimMode::Insert;
    }

    fn normal_key(&mut self, key: VimKey, buffer: &mut dyn Buffer, outcome: &mut VimOutcome) {
        if self.pending.macro_name == Some(true) {
            return;
        }
        if let Some(marker) = self.pending.marker.take() {
            if marker == '@' {
                if let VimKey::Char(name) = key {
                    let name = if name == '@' {
                        self.last_macro
                    } else {
                        Some(name)
                    };
                    if let Some(name) = name {
                        if let Some(keys) = self.macros.get(&name).cloned() {
                            self.last_macro = Some(name);
                            self.replay(&keys, buffer, outcome);
                            self.finish_change(false);
                            return;
                        }
                    }
                }
            }
            self.pending.clear();
            self.finish_change(false);
            return;
        }
        if self.pending.register_wait {
            if let VimKey::Char(name) = key {
                self.pending.register = Some(name);
            } else {
                self.pending.clear();
            }
            self.pending.register_wait = false;
            return;
        }
        if self.pending.replace {
            if let VimKey::Char(ch) = key {
                let count = self.count();
                let text = buffer.text();
                let (start, end) = replace_range(&text, buffer.cursor(), count);
                if start < end {
                    buffer.replace(start..end, &ch.to_string());
                    buffer.set_cursor(start);
                    self.edited = true;
                    self.finish_change(true);
                } else {
                    self.finish_change(false);
                }
                self.pending.replace = false;
                self.pending.count = None;
            } else {
                self.pending.replace = false;
                self.pending.clear();
                self.finish_change(false);
            }
            return;
        }
        if let Some((op, around)) = self.pending.text.take() {
            if let VimKey::Char(object) = key {
                let text = buffer.text();
                let range =
                    text_object(&text, buffer.cursor(), around, object, self.count().max(1));
                if let Some(range) = range {
                    let linewise = matches!(object, 'p');
                    self.apply_text_object(op, range, linewise, buffer);
                }
            }
            self.pending.count = None;
            self.pending.operator = None;
            self.pending.clear();
            self.finish_change(false);
            return;
        }
        if let Some(find) = self.pending.find.take() {
            if let VimKey::Char(target) = key {
                self.last_find = Some((find, target));
                let operator = self.pending.operator.take();
                self.handle_motion(Motion::Find(find, target), operator, buffer, outcome);
            }
            return;
        }
        if self.pending.g {
            self.pending.g = false;
            if key == VimKey::Char('g') {
                let count = self.pending.count.take();
                let text = buffer.text();
                let target = if let Some(line) = count {
                    line_start(&text, line.max(1) - 1)
                } else {
                    0
                };
                let operator = self.pending.operator.take();
                if let Some(op) = operator {
                    self.handle_motion_to(
                        op,
                        buffer.cursor(),
                        target,
                        true,
                        target < buffer.cursor(),
                        buffer,
                    );
                } else {
                    buffer.set_cursor(target);
                    self.pending.clear();
                }
            } else {
                self.pending.clear();
                self.finish_change(false);
            }
            return;
        }
        let operator = self.pending.operator;
        if let VimKey::Char(ch) = key {
            if ch.is_ascii_digit() && (ch != '0' || self.pending.count.is_some()) {
                let digit = ch.to_digit(10).unwrap_or(0) as usize;
                self.pending.count = Some(
                    self.pending
                        .count
                        .unwrap_or(0)
                        .saturating_mul(10)
                        .saturating_add(digit),
                );
                return;
            }
        }
        if let VimKey::Char('"') = key {
            self.pending.register_wait = true;
            return;
        }
        if let Some(op) = operator {
            if key
                == VimKey::Char(match op {
                    Operator::Delete => 'd',
                    Operator::Change => 'c',
                    Operator::Yank => 'y',
                })
            {
                let count = self.count();
                let text = buffer.text();
                let range = line_range(&text, buffer.cursor(), count, true);
                self.apply_operator(op, range, true, buffer);
                self.pending.operator = None;
                self.pending.count = None;
                self.finish_change(false);
                return;
            }
            if let VimKey::Char('i' | 'a') = key {
                let around = matches!(key, VimKey::Char('a'));
                self.pending.operator = None;
                self.pending.text = Some((op, around));
                return;
            }
            if let VimKey::Char('g') = key {
                self.pending.g = true;
                return;
            }
            if self.pending.find.is_some() {
                return;
            }
            if let Some(motion) = key_to_motion(key, &mut self.pending) {
                self.pending.operator = None;
                self.handle_motion(motion, Some(op), buffer, outcome);
                return;
            }
            self.pending.count = None;
            self.pending.operator = None;
            self.pending.clear();
            self.finish_change(false);
            return;
        }
        match key {
            VimKey::Char(
                'h' | 'j' | 'k' | 'l' | ' ' | 'w' | 'b' | 'e' | 'W' | 'B' | 'E' | '0' | '^' | '$',
            )
            | VimKey::Left
            | VimKey::Right
            | VimKey::Up
            | VimKey::Down
            | VimKey::Home
            | VimKey::End => {
                if let Some(motion) = key_to_motion(key, &mut self.pending) {
                    self.handle_motion(motion, None, buffer, outcome);
                }
            }
            VimKey::Char(':') => {
                self.mode = VimMode::Command;
                self.command.clear();
                self.pending.clear();
            }
            VimKey::Char('/') => {
                self.mode = VimMode::Search;
                self.search.clear();
                self.search_forward = true;
                self.pending.clear();
            }
            VimKey::Char('?') => {
                self.mode = VimMode::Search;
                self.search.clear();
                self.search_forward = false;
                self.pending.clear();
            }
            VimKey::Char('n' | 'N') => {
                let reverse = key == VimKey::Char('N');
                self.repeat_search(reverse, buffer);
            }
            VimKey::Char('q') => {
                if self.recording.is_some() {
                    if let Some((name, keys)) = self.recording.take() {
                        self.macros.insert(name, keys);
                    }
                } else {
                    self.pending.macro_name = Some(true);
                }
            }
            VimKey::Char('@') => {
                self.pending.marker = Some('@');
            }
            VimKey::Char('v') => {
                self.visual_anchor = buffer.cursor();
                self.mode = VimMode::Visual;
                self.pending.clear();
            }
            VimKey::Char('V') => {
                self.visual_anchor = buffer.cursor();
                self.mode = VimMode::VisualLine;
                self.pending.clear();
            }
            VimKey::Char('i') => self.enter_insert(buffer, InsertAt::Before),
            VimKey::Char('a') => self.enter_insert(buffer, InsertAt::After),
            VimKey::Char('I') => self.enter_insert(buffer, InsertAt::LineStart),
            VimKey::Char('A') => self.enter_insert(buffer, InsertAt::LineEnd),
            VimKey::Char('o') => self.enter_insert(buffer, InsertAt::Below),
            VimKey::Char('O') => self.enter_insert(buffer, InsertAt::Above),
            VimKey::Char('x' | 'X' | 's') => {
                let count = self.count();
                let text = buffer.text();
                let range = if key == VimKey::Char('X') {
                    let (start, end) = char_backward_range(&text, buffer.cursor(), count);
                    start..end
                } else {
                    let (start, end) = char_forward_range(&text, buffer.cursor(), count);
                    start..end
                };
                self.delete_range(range, false, key == VimKey::Char('s'), buffer);
            }
            VimKey::Char('D' | 'C') => {
                let count = self.count();
                let text = buffer.text();
                let range = delete_to_line_end(&text, buffer.cursor(), count);
                self.delete_range(range, false, key == VimKey::Char('C'), buffer);
            }
            VimKey::Char('S') => {
                let text = buffer.text();
                let range = line_range(&text, buffer.cursor(), self.count(), true);
                self.delete_range(range, true, true, buffer);
            }
            VimKey::Char('d' | 'c' | 'y') => {
                let op = match key {
                    VimKey::Char('d') => Operator::Delete,
                    VimKey::Char('c') => Operator::Change,
                    _ => Operator::Yank,
                };
                self.pending.operator = Some(op);
            }
            VimKey::Char('p' | 'P') => self.paste(key == VimKey::Char('p'), buffer),
            VimKey::Char('J') => {
                let count = self.count().max(2);
                self.join_lines(count, buffer);
            }
            VimKey::Char('~') => {
                let count = self.count();
                let text = buffer.text();
                let (start, end) = char_forward_range(&text, buffer.cursor(), count);
                if start < end {
                    let swapped: String = text[start..end]
                        .chars()
                        .map(|ch| {
                            if ch.is_lowercase() {
                                ch.to_uppercase().next().unwrap_or(ch)
                            } else if ch.is_uppercase() {
                                ch.to_lowercase().next().unwrap_or(ch)
                            } else {
                                ch
                            }
                        })
                        .collect();
                    buffer.replace(start..end, &swapped);
                    buffer.set_cursor(end);
                    self.edited = true;
                    self.finish_change(true);
                } else {
                    self.finish_change(false);
                }
            }
            VimKey::Char('r') => self.pending.replace = true,
            VimKey::Char('u') => {
                if buffer.undo(false) {
                    self.edited = true;
                }
                self.finish_change(false);
            }
            VimKey::Ctrl('r') => {
                if buffer.undo(true) {
                    self.edited = true;
                }
                self.finish_change(false);
            }
            VimKey::Char('.') => {
                if let Some(keys) = self.last_change.clone() {
                    self.replay(&keys, buffer, outcome);
                }
            }
            VimKey::Char('f') => {
                self.pending.find = Some(Find::Forward);
            }
            VimKey::Char('F') => {
                self.pending.find = Some(Find::Backward);
            }
            VimKey::Char('t') => {
                self.pending.find = Some(Find::TillForward);
            }
            VimKey::Char('T') => {
                self.pending.find = Some(Find::TillBackward);
            }
            VimKey::Char('g') => self.pending.g = true,
            VimKey::Char('G') => {
                let text = buffer.text();
                let target = if let Some(line) = self.pending.count.take() {
                    line_start(&text, line.max(1) - 1)
                } else {
                    line_start(&text, line_count(&text).saturating_sub(1))
                };
                if let Some(op) = self.pending.operator.take() {
                    self.handle_motion_to(
                        op,
                        buffer.cursor(),
                        target,
                        true,
                        target < buffer.cursor(),
                        buffer,
                    );
                } else {
                    buffer.set_cursor(target);
                    self.pending.clear();
                }
            }
            VimKey::Char(';' | ',') => {
                if let Some((find, ch)) = self.last_find {
                    let reverse = key == VimKey::Char(',');
                    let find = if reverse { reverse_find(find) } else { find };
                    self.handle_motion(Motion::Find(find, ch), None, buffer, outcome);
                }
            }
            VimKey::Esc => {
                self.pending.clear();
                self.finish_change(false);
            }
            VimKey::Char('%') => {
                let text = buffer.text();
                if let Some(target) = matching_bracket(&text, buffer.cursor()) {
                    if let Some(op) = self.pending.operator.take() {
                        let range = if target < buffer.cursor() {
                            target..buffer.cursor() + 1
                        } else {
                            buffer.cursor()..target + 1
                        };
                        self.apply_operator(op, range, false, buffer);
                    } else {
                        buffer.set_cursor(target);
                    }
                }
                self.pending.clear();
            }
            VimKey::Char('{' | '}') => {
                let text = buffer.text();
                let target = paragraph_bound(&text, buffer.cursor(), key == VimKey::Char('}'));
                self.jump_or_operator(target, false, target < buffer.cursor(), buffer);
            }
            VimKey::Char('+' | '\r' | '-') => {
                let text = buffer.text();
                let count = self.count().max(1);
                let backward = key == VimKey::Char('-');
                let target = if backward {
                    prev_line_start(&text, buffer.cursor(), count)
                } else {
                    next_line_start(&text, buffer.cursor(), count)
                };
                self.jump_or_operator(target, true, backward, buffer);
            }
            _ => {
                if let VimKey::Char(ch) = key {
                    if !ch.is_ascii_digit() && !self.pending() {
                        self.pending.clear();
                        self.finish_change(false);
                    }
                }
            }
        }
        if self.pending.operator.is_none()
            && matches!(key, VimKey::Char('"' | 'f' | 'F' | 't' | 'T' | 'r' | 'g'))
        {
            return;
        }
        if self.pending.operator.is_none()
            && !self.pending()
            && self.mode == VimMode::Normal
            && self.status.is_empty()
        {
            self.finish_change(false);
        }
    }

    fn insert_key(&mut self, key: VimKey, buffer: &mut dyn Buffer, _outcome: &mut VimOutcome) {
        let text = buffer.text();
        let cursor = clamp(&text, buffer.cursor());
        match key {
            VimKey::Esc => {
                self.mode = VimMode::Normal;
                if cursor > 0 {
                    let prev = prev_char(&text, cursor);
                    if prev < cursor && !text[prev..cursor].contains('\n') {
                        buffer.set_cursor(prev);
                    }
                }
                self.pending.clear();
                let edited = self.insert_edited;
                if self.capturing_change {
                    self.finish_change(edited);
                }
                self.insert_edited = false;
            }
            VimKey::Char(ch) => {
                buffer.replace(cursor..cursor, &ch.to_string());
                buffer.set_cursor(cursor + ch.len_utf8());
                self.edited = true;
                self.insert_edited = true;
            }
            VimKey::Enter => {
                buffer.replace(cursor..cursor, "\n");
                buffer.set_cursor(cursor + 1);
                self.edited = true;
                self.insert_edited = true;
            }
            VimKey::Tab => {
                let inserted = if self.config.expandtab {
                    " ".repeat(self.config.tabstop)
                } else {
                    "\t".to_owned()
                };
                buffer.replace(cursor..cursor, &inserted);
                buffer.set_cursor(cursor + inserted.len());
                self.edited = true;
                self.insert_edited = true;
            }
            VimKey::Backspace => {
                if cursor > 0 {
                    let prev = prev_char(&text, cursor);
                    buffer.replace(prev..cursor, "");
                    buffer.set_cursor(prev);
                    self.edited = true;
                    self.insert_edited = true;
                }
            }
            VimKey::Delete => {
                if cursor < text.len() {
                    let next = next_char(&text, cursor);
                    buffer.replace(cursor..next, "");
                    self.edited = true;
                    self.insert_edited = true;
                }
            }
            VimKey::Left => {
                if cursor > 0 {
                    buffer.set_cursor(prev_char(&text, cursor));
                }
            }
            VimKey::Right => {
                if cursor < text.len() {
                    buffer.set_cursor(next_char(&text, cursor));
                }
            }
            VimKey::Up => {
                let target = vertical_target(&text, cursor, false, 1);
                buffer.set_cursor(target);
            }
            VimKey::Down => {
                let target = vertical_target(&text, cursor, true, 1);
                buffer.set_cursor(target);
            }
            VimKey::Home => {
                let (start, _) = line_bounds(&text, cursor);
                buffer.set_cursor(start);
            }
            VimKey::End => {
                let (_, end) = line_bounds(&text, cursor);
                buffer.set_cursor(end);
            }
            _ => {}
        }
    }

    fn visual_key(&mut self, key: VimKey, buffer: &mut dyn Buffer, outcome: &mut VimOutcome) {
        let text = buffer.text();
        let cursor = clamp(&text, buffer.cursor());
        let linewise = self.mode == VimMode::VisualLine;
        let select = |vim: &mut Vim, buf: &mut dyn Buffer, target: usize| {
            let anchor = vim.visual_anchor;
            let range = visual_range(&text, anchor, target, linewise);
            buf.set_anchor_focus(
                if anchor <= target {
                    range.start
                } else {
                    range.end
                },
                if anchor <= target {
                    range.end
                } else {
                    range.start
                },
            );
        };
        match key {
            VimKey::Esc => {
                self.mode = VimMode::Normal;
                buffer.set_cursor(cursor);
                self.pending.clear();
            }
            VimKey::Char('v') if self.mode == VimMode::Visual => {
                self.mode = VimMode::Normal;
                buffer.set_cursor(cursor);
                self.pending.clear();
            }
            VimKey::Char('V') if self.mode == VimMode::VisualLine => {
                self.mode = VimMode::Normal;
                buffer.set_cursor(cursor);
                self.pending.clear();
            }
            VimKey::Char('o') => {
                self.visual_anchor = cursor;
                let range = buffer.selection();
                buffer.set_cursor(if range.start == cursor {
                    range.end
                } else {
                    range.start
                });
            }
            VimKey::Char('d' | 'x' | 'c' | 's' | 'y') => {
                let op = match key {
                    VimKey::Char('y') => Operator::Yank,
                    VimKey::Char('c' | 's') => Operator::Change,
                    _ => Operator::Delete,
                };
                let range = if buffer.selection().is_empty() {
                    let (start, end) = char_forward_range(&text, cursor, 1);
                    start..end
                } else {
                    buffer.selection()
                };
                let range = if linewise {
                    expand_linewise(&text, range)
                } else {
                    range
                };
                self.mode = VimMode::Normal;
                self.apply_operator(op, range, linewise, buffer);
                self.pending.clear();
                self.finish_change(op != Operator::Yank);
            }
            VimKey::Char('p' | 'P') => {
                let range = buffer.selection();
                if !range.is_empty() && key == VimKey::Char('p') {
                    self.yank_range(&text, range.clone(), linewise, buffer, true);
                    buffer.replace(range.clone(), "");
                    buffer.set_cursor(range.start);
                    self.edited = true;
                }
                self.mode = VimMode::Normal;
                self.paste(true, buffer);
                self.finish_change(true);
            }
            VimKey::Char('>') | VimKey::Char('<') => {
                let range = buffer.selection();
                let linewise = true;
                let range = expand_linewise(&text, range);
                let indent = " ".repeat(self.config.shiftwidth);
                let replacement: String = text[range.clone()]
                    .split_inclusive('\n')
                    .map(|line| {
                        if key == VimKey::Char('>') {
                            if self.config.expandtab {
                                format!("{indent}{line}")
                            } else {
                                format!("\t{line}")
                            }
                        } else {
                            line.strip_prefix('\t')
                                .or_else(|| line.strip_prefix(&indent))
                                .unwrap_or(line)
                                .to_owned()
                        }
                    })
                    .collect();
                if replacement != text[range.clone()] {
                    buffer.replace(range, &replacement);
                    self.edited = true;
                }
                self.mode = VimMode::Normal;
                self.finish_change(true);
                let _ = linewise;
            }
            _ => {
                let mut count = self.pending.count.unwrap_or(1).max(1);
                if let VimKey::Char(ch) = key {
                    if ch.is_ascii_digit() {
                        count = count * 10 + ch.to_digit(10).unwrap_or(0) as usize;
                        self.pending.count = Some(count);
                        return;
                    }
                }
                self.pending.count = None;
                if let Some(motion) = key_to_motion(key, &mut self.pending) {
                    let count = count.max(1);
                    if let Some((target, _, _)) = motion_target(&text, cursor, motion, count) {
                        select(self, buffer, target);
                    } else if let Some((target, _)) = find_char_motion(
                        &text,
                        cursor,
                        motion_find(motion),
                        find_char_for(motion),
                        count,
                    ) {
                        select(self, buffer, target);
                    }
                } else if let VimKey::Char('g') = key {
                    self.pending.g = true;
                } else if self.pending.g {
                    self.pending.g = false;
                    if key == VimKey::Char('g') {
                        select(self, buffer, line_start(&text, count.max(1) - 1));
                    }
                } else if let VimKey::Char('G') = key {
                    select(
                        self,
                        buffer,
                        line_start(&text, line_count(&text).saturating_sub(1)),
                    );
                } else if let VimKey::Char('f' | 'F' | 't' | 'T') = key {
                    let _ = outcome;
                }
            }
        }
    }

    fn command_key(&mut self, key: VimKey, outcome: &mut VimOutcome) {
        match key {
            VimKey::Esc => {
                self.mode = VimMode::Normal;
                self.command.clear();
                self.status.clear();
            }
            VimKey::Enter => {
                let command = self.command.trim().to_owned();
                self.command.clear();
                self.mode = VimMode::Normal;
                if command.is_empty() {
                    return;
                }
                if let Some(rest) = command
                    .strip_prefix("set ")
                    .or_else(|| command.strip_prefix("se "))
                {
                    self.config = merge_config(&self.config, &format!("set {rest}"));
                    self.status = format!(":{command}");
                    return;
                }
                if matches!(command.as_str(), "w" | "q" | "wq" | "q!") {
                    outcome.command = Some(command);
                } else {
                    self.status = format!("E492: Not an editor command: {command}");
                }
            }
            VimKey::Backspace => {
                self.command.pop();
            }
            VimKey::Char(ch) => self.command.push(ch),
            _ => {}
        }
    }

    fn search_key(&mut self, key: VimKey, buffer: &mut dyn Buffer, _outcome: &mut VimOutcome) {
        match key {
            VimKey::Esc => {
                self.search.clear();
                self.mode = VimMode::Normal;
            }
            VimKey::Backspace => {
                self.search.pop();
            }
            VimKey::Char(ch) => self.search.push(ch),
            VimKey::Enter => {
                let query = self.search.trim().to_owned();
                self.search.clear();
                self.mode = VimMode::Normal;
                if !query.is_empty() {
                    self.last_search = Some((query, self.search_forward));
                    self.search_from(buffer.cursor(), self.search_forward, buffer);
                }
            }
            _ => {}
        }
    }

    fn enter_insert(&mut self, buffer: &mut dyn Buffer, at: InsertAt) {
        let text = buffer.text();
        let cursor = clamp(&text, buffer.cursor());
        match at {
            InsertAt::Before => {}
            InsertAt::After => {
                if cursor < text.len() && !text[cursor..].starts_with('\n') {
                    buffer.set_cursor(next_char(&text, cursor));
                } else if cursor < text.len() {
                    buffer.set_cursor(next_char(&text, cursor));
                }
            }
            InsertAt::LineStart => {
                let (start, end) = line_bounds(&text, cursor);
                let first = text[start..end]
                    .find(|ch: char| !ch.is_whitespace())
                    .map_or(start, |i| start + i);
                buffer.set_cursor(first);
            }
            InsertAt::LineEnd => {
                let (_, end) = line_bounds(&text, cursor);
                buffer.set_cursor(end);
            }
            InsertAt::Below => {
                let (_, end) = line_bounds(&text, cursor);
                buffer.replace(end..end, "\n");
                buffer.set_cursor(end + 1);
                self.edited = true;
            }
            InsertAt::Above => {
                let (start, _) = line_bounds(&text, cursor);
                buffer.replace(start..start, "\n");
                self.edited = true;
                buffer.set_cursor(start);
            }
        }
        self.mode = VimMode::Insert;
        self.insert_edited = false;
        self.capturing_change = true;
    }

    fn jump_or_operator(
        &mut self,
        target: usize,
        linewise: bool,
        backward: bool,
        buffer: &mut dyn Buffer,
    ) {
        if let Some(op) = self.pending.operator.take() {
            self.handle_motion_to(op, buffer.cursor(), target, linewise, backward, buffer);
        } else {
            buffer.set_cursor(target);
        }
        self.pending.clear();
    }

    fn delete_range(
        &mut self,
        range: Range<usize>,
        linewise: bool,
        insert: bool,
        buffer: &mut dyn Buffer,
    ) {
        let text = buffer.text();
        let range = clamp_range(&text, range);
        if range.is_empty() {
            self.finish_change(false);
            if insert {
                self.enter_insert(buffer, InsertAt::Before);
            }
            return;
        }
        self.yank_range(&text, range.clone(), linewise, buffer, false);
        buffer.replace(range.clone(), "");
        let cursor = if linewise {
            line_bounds(&text, range.start.min(text.len()))
                .0
                .min(buffer.text().len())
        } else {
            range.start
        };
        buffer.set_cursor(cursor);
        self.edited = true;
        if insert {
            self.enter_insert(buffer, InsertAt::Before);
        } else {
            self.finish_change(true);
        }
    }

    fn apply_operator(
        &mut self,
        op: Operator,
        range: Range<usize>,
        linewise: bool,
        buffer: &mut dyn Buffer,
    ) {
        let text = buffer.text();
        let range = clamp_range(&text, range);
        if op == Operator::Yank {
            self.yank_range(&text, range.clone(), linewise, buffer, true);
            self.finish_change(false);
            return;
        }
        if range.is_empty() {
            if op == Operator::Change {
                self.enter_insert(buffer, InsertAt::Before);
            } else {
                self.finish_change(false);
            }
            return;
        }
        self.yank_range(&text, range.clone(), linewise, buffer, false);
        buffer.replace(range.clone(), "");
        if linewise {
            let (start, _) = line_bounds(&text, range.start.min(text.len()));
            buffer.set_cursor(start.min(buffer.text().len()));
        } else {
            buffer.set_cursor(range.start);
        }
        self.edited = true;
        if op == Operator::Change {
            self.enter_insert(buffer, InsertAt::Before);
        } else {
            self.finish_change(true);
        }
    }

    fn apply_text_object(
        &mut self,
        op: Operator,
        range: Range<usize>,
        linewise: bool,
        buffer: &mut dyn Buffer,
    ) {
        match op {
            Operator::Delete => self.apply_operator(op, range, linewise, buffer),
            Operator::Yank => {
                let text = buffer.text();
                self.yank_range(&text, range, linewise, buffer, true);
                self.finish_change(false);
            }
            Operator::Change => {
                let text = buffer.text();
                let range = clamp_range(&text, range);
                if range.is_empty() {
                    self.enter_insert(buffer, InsertAt::Before);
                    return;
                }
                self.yank_range(&text, range.clone(), linewise, buffer, false);
                buffer.replace(range.clone(), "");
                buffer.set_cursor(range.start);
                self.edited = true;
                self.enter_insert(buffer, InsertAt::Before);
            }
        }
    }

    fn yank_range(
        &mut self,
        text: &str,
        range: Range<usize>,
        linewise: bool,
        _buffer: &mut dyn Buffer,
        _keep_cursor: bool,
    ) {
        let range = clamp_range(text, range);
        let value = text[range].to_owned();
        let name = self.pending.register.take().unwrap_or('"');
        if name.is_ascii_uppercase() {
            let lower = name.to_ascii_lowercase();
            self.registers.entry(lower).or_default().0.push_str(&value);
            self.registers.entry(lower).or_default().1 = linewise;
        } else {
            self.registers.insert(name, (value, linewise));
        }
        if name != '"' {
            self.registers
                .insert('"', self.registers.get(&name).cloned().unwrap_or_default());
        }
    }

    fn paste(&mut self, after: bool, buffer: &mut dyn Buffer) {
        let name = self.pending.register.take().unwrap_or('"');
        let Some((value, linewise)) = self
            .registers
            .get(&name)
            .cloned()
            .or_else(|| self.registers.get(&'"').cloned())
        else {
            self.pending.clear();
            return;
        };
        let count = self.count().max(1);
        let text = buffer.text();
        let cursor = clamp(&text, buffer.cursor());
        let inserted: String = value.repeat(count);
        if linewise {
            let (start, end) = line_bounds(&text, cursor);
            if after {
                let at = if end < text.len() {
                    end + 1
                } else {
                    text.len()
                };
                let prefix = if end < text.len() { "" } else { "\n" };
                buffer.replace(
                    at..at,
                    &format!("{prefix}{}", inserted.trim_end_matches('\n')),
                );
                buffer.set_cursor(at + prefix.len());
            } else {
                buffer.replace(start..start, &format!("{inserted}"));
                buffer.set_cursor(start);
            }
        } else if after {
            let at = if cursor < text.len() {
                next_char(&text, cursor)
            } else {
                cursor
            };
            buffer.replace(at..at, &inserted);
            buffer.set_cursor(at + inserted.len().saturating_sub(1));
        } else {
            buffer.replace(cursor..cursor, &inserted);
            buffer.set_cursor(cursor + inserted.len().saturating_sub(1));
        }
        self.edited = true;
        self.pending.clear();
        self.finish_change(true);
    }

    fn join_lines(&mut self, count: usize, buffer: &mut dyn Buffer) {
        let text = buffer.text();
        let mut cursor = buffer.cursor();
        let mut changed = false;
        for _ in 0..count.saturating_sub(1) {
            let (start, end) = line_bounds(&text, cursor);
            let _ = start;
            if end >= text.len() {
                break;
            }
            let before = text[..end].chars().next_back();
            let after = text[end + 1..].chars().next();
            let replace = match (before, after) {
                (Some(a), Some(b)) if a.is_whitespace() || b.is_whitespace() => String::new(),
                _ => " ".to_owned(),
            };
            let trim_start = text[end + 1..]
                .chars()
                .take_while(|ch| ch.is_whitespace())
                .map(char::len_utf8)
                .sum::<usize>();
            let range = if replace.is_empty() {
                let trim_end = text[..end]
                    .chars()
                    .rev()
                    .take_while(|ch| ch.is_whitespace())
                    .map(char::len_utf8)
                    .sum::<usize>();
                end - trim_end..end + 1 + trim_start
            } else {
                end..end + 1 + trim_start
            };
            buffer.replace(range, &replace);
            changed = true;
            cursor = end;
        }
        if changed {
            self.edited = true;
            self.finish_change(true);
        } else {
            self.finish_change(false);
        }
    }

    fn handle_motion(
        &mut self,
        motion: Motion,
        operator: Option<Operator>,
        buffer: &mut dyn Buffer,
        _outcome: &mut VimOutcome,
    ) {
        let text = buffer.text();
        let cursor = clamp(&text, buffer.cursor());
        let count = self.count().max(1);
        let (target, range, linewise) =
            if let Some((target, range, linewise)) = motion_target(&text, cursor, motion, count) {
                (target, range, linewise)
            } else if let Motion::Find(kind, ch) = motion {
                let Some((target, range)) = find_char_motion(&text, cursor, kind, ch, count) else {
                    self.pending.clear();
                    self.finish_change(false);
                    return;
                };
                (target, range, false)
            } else {
                (cursor, cursor..cursor, false)
            };
        if let Some(op) = operator {
            let range = if op == Operator::Change && matches!(motion, Motion::WordForward) {
                // `cw` changes inside the word, not the trailing whitespace.
                word_end_range(&text, cursor, count).unwrap_or(range)
            } else {
                range
            };
            self.pending.count = None;
            self.pending.clear();
            self.apply_operator(op, range, linewise, buffer);
        } else {
            buffer.set_cursor(target);
            self.pending.clear();
            self.finish_change(false);
        }
    }

    fn handle_motion_to(
        &mut self,
        op: Operator,
        from: usize,
        target: usize,
        linewise: bool,
        backward: bool,
        buffer: &mut dyn Buffer,
    ) {
        let range = if linewise {
            if backward {
                let text = buffer.text();
                let line_start = line_bounds(&text, target).0;
                let (_, end) = line_bounds(&text, from);
                let end = if end < text.len() { end + 1 } else { end };
                line_start..end
            } else {
                let text = buffer.text();
                let start = line_bounds(&text, from).0;
                let end = line_bounds(&text, target).1;
                start..if end < text.len() { end + 1 } else { end }
            }
        } else if target < from {
            target..from
        } else {
            from..target
        };
        self.apply_operator(op, range, linewise, buffer);
        self.pending.clear();
    }

    fn repeat_search(&mut self, reverse: bool, buffer: &mut dyn Buffer) {
        let Some((_query, forward)) = self.last_search.clone() else {
            return;
        };
        let forward = if reverse { !forward } else { forward };
        self.search_from(buffer.cursor(), forward, buffer);
    }

    fn search_from(&mut self, from: usize, forward: bool, buffer: &mut dyn Buffer) {
        let Some((query, _)) = self.last_search.clone() else {
            return;
        };
        let text = buffer.text();
        let haystack = if self.config.ignorecase {
            text.to_lowercase()
        } else {
            text.clone()
        };
        let needle = if self.config.ignorecase {
            query.to_lowercase()
        } else {
            query
        };
        if needle.is_empty() {
            return;
        }
        let found = if forward {
            haystack[from.min(haystack.len())..]
                .find(&needle)
                .map(|i| from.min(haystack.len()) + i)
                .or_else(|| haystack[..from.min(haystack.len())].find(&needle))
        } else {
            haystack[..from.min(haystack.len())]
                .rfind(&needle)
                .or_else(|| {
                    haystack[from.min(haystack.len())..]
                        .rfind(&needle)
                        .map(|i| from.min(haystack.len()) + i)
                })
        };
        if let Some(offset) = found {
            buffer.set_cursor(offset);
        }
    }

    fn replay(&mut self, keys: &[VimKey], buffer: &mut dyn Buffer, outcome: &mut VimOutcome) {
        if self.replaying > 16 {
            return;
        }
        self.replaying += 1;
        self.replay_budget = 10_000;
        for &key in keys {
            if self.replay_budget == 0 {
                break;
            }
            self.replay_budget -= 1;
            if self.mode == VimMode::Normal {
                self.dispatch(key, buffer, outcome);
            } else if self.mode == VimMode::Insert {
                self.dispatch(key, buffer, outcome);
            } else {
                self.dispatch(key, buffer, outcome);
            }
            if self.edited {
                outcome.edited = true;
            }
        }
        self.replaying -= 1;
        self.capturing_change = self.mode == VimMode::Insert;
    }

    fn count(&self) -> usize {
        self.pending.count.unwrap_or(1).max(1)
    }
}

#[derive(Clone, Copy)]
enum InsertAt {
    Before,
    After,
    LineStart,
    LineEnd,
    Below,
    Above,
}

fn parse_notation(value: &str) -> Vec<VimKey> {
    let mut keys = Vec::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut token = String::new();
            while let Some(&next) = chars.peek() {
                chars.next();
                if next == '>' {
                    break;
                }
                token.push(next);
            }
            let key = match token.to_ascii_lowercase().as_str() {
                "esc" => VimKey::Esc,
                "cr" | "enter" | "return" => VimKey::Enter,
                "tab" => VimKey::Tab,
                "bs" | "backspace" => VimKey::Backspace,
                "space" => VimKey::Char(' '),
                "c-r" | "ctrl-r" => VimKey::Ctrl('r'),
                _ => VimKey::Esc,
            };
            keys.push(key);
        } else {
            keys.push(VimKey::Char(ch));
        }
    }
    keys
}

fn merge_config(config: &VimConfig, line: &str) -> VimConfig {
    let parsed = VimConfig::parse(line);
    VimConfig {
        tabstop: parsed.tabstop,
        shiftwidth: parsed.shiftwidth,
        expandtab: parsed.expandtab,
        ignorecase: parsed.ignorecase,
        normal_map: if parsed.normal_map.is_empty() {
            config.normal_map.clone()
        } else {
            parsed.normal_map
        },
        insert_map: if parsed.insert_map.is_empty() {
            config.insert_map.clone()
        } else {
            parsed.insert_map
        },
    }
}

fn reverse_find(find: Find) -> Find {
    match find {
        Find::Forward => Find::Backward,
        Find::Backward => Find::Forward,
        Find::TillForward => Find::TillBackward,
        Find::TillBackward => Find::TillForward,
    }
}

fn key_to_motion(key: VimKey, pending: &mut Pending) -> Option<Motion> {
    Some(match key {
        VimKey::Char('h') | VimKey::Left => Motion::Left,
        VimKey::Char('l') | VimKey::Right | VimKey::Char(' ') => Motion::Right,
        VimKey::Char('j') | VimKey::Down => Motion::Down,
        VimKey::Char('k') | VimKey::Up => Motion::Up,
        VimKey::Char('w') => Motion::WordForward,
        VimKey::Char('b') => Motion::WordBackward,
        VimKey::Char('e') => Motion::WordEnd,
        VimKey::Char('W') => Motion::BigWordForward,
        VimKey::Char('B') => Motion::BigWordBackward,
        VimKey::Char('E') => Motion::BigWordEnd,
        VimKey::Char('0') | VimKey::Home => Motion::LineStart,
        VimKey::Char('^') => Motion::LineFirst,
        VimKey::Char('$') | VimKey::End => Motion::LineEnd,
        VimKey::Char('{') => Motion::ParagraphPrev,
        VimKey::Char('}') => Motion::ParagraphNext,
        VimKey::Char('%') => Motion::Bracket,
        VimKey::Char('g') => {
            pending.g = true;
            return None;
        }
        VimKey::Char('G') => Motion::DocEnd,
        VimKey::Char('f') => {
            pending.find = Some(Find::Forward);
            return None;
        }
        VimKey::Char('F') => {
            pending.find = Some(Find::Backward);
            return None;
        }
        VimKey::Char('t') => {
            pending.find = Some(Find::TillForward);
            return None;
        }
        VimKey::Char('T') => {
            pending.find = Some(Find::TillBackward);
            return None;
        }
        _ => return None,
    })
}

fn motion_find(motion: Motion) -> Find {
    match motion {
        Motion::Find(kind, _) => kind,
        _ => Find::Forward,
    }
}

fn find_char_for(_motion: Motion) -> char {
    '\0'
}

fn motion_target(
    text: &str,
    cursor: usize,
    motion: Motion,
    count: usize,
) -> Option<(usize, Range<usize>, bool)> {
    let cursor = clamp(text, cursor);
    match motion {
        Motion::Left => {
            let mut target = cursor;
            for _ in 0..count {
                if target > line_bounds(text, target).0 {
                    target = prev_char(text, target);
                }
            }
            Some((target, target..cursor, false))
        }
        Motion::Right => {
            let (_, end) = line_bounds(text, cursor);
            let mut target = cursor;
            for _ in 0..count {
                if target < end {
                    target = next_char(text, target).min(end);
                }
            }
            Some((target, cursor..target, false))
        }
        Motion::Down => {
            let target = vertical_target(text, cursor, true, count);
            Some((target, cursor..target, true))
        }
        Motion::Up => {
            let target = vertical_target(text, cursor, false, count);
            Some((target, cursor..target, true))
        }
        Motion::WordForward => {
            let target = word_forward(text, cursor, count, false);
            Some((target, cursor..target.max(cursor), false))
        }
        Motion::WordBackward => {
            let target = word_backward(text, cursor, count, false);
            Some((target, target..cursor, false))
        }
        Motion::WordEnd => {
            let target = word_end(text, cursor, count, false);
            Some((target, cursor..next_char(text, target), false))
        }
        Motion::BigWordForward => {
            let target = word_forward(text, cursor, count, true);
            Some((target, cursor..target.max(cursor), false))
        }
        Motion::BigWordBackward => {
            let target = word_backward(text, cursor, count, true);
            Some((target, target..cursor, false))
        }
        Motion::BigWordEnd => {
            let target = word_end(text, cursor, count, true);
            Some((target, cursor..next_char(text, target), false))
        }
        Motion::LineStart => {
            let target = line_bounds(text, cursor).0;
            Some((target, target..cursor, false))
        }
        Motion::LineFirst => {
            let (start, end) = line_bounds(text, cursor);
            let target = text[start..end]
                .find(|ch: char| !ch.is_whitespace())
                .map_or(start, |i| start + i);
            Some((target, target..cursor, false))
        }
        Motion::LineEnd => {
            let (_, end) = line_bounds(text, cursor);
            let target = if end > cursor {
                prev_char(text, end)
            } else {
                cursor
            };
            Some((target.min(end), cursor..end, false))
        }
        Motion::DocEnd => {
            let start = line_start(text, line_count(text).saturating_sub(1));
            Some((start, cursor..text.len(), true))
        }
        Motion::ParagraphPrev => {
            let target = paragraph_bound(text, cursor, false);
            Some((target, target..cursor, true))
        }
        Motion::ParagraphNext => {
            let target = paragraph_bound(text, cursor, true);
            Some((target, cursor..target.max(cursor), true))
        }
        Motion::Find(kind, ch) => find_char_motion(text, cursor, kind, ch, count)
            .map(|(target, range)| (target, range, false)),
        Motion::Bracket => {
            let target = matching_bracket(text, cursor)?;
            let range = if target < cursor {
                target..cursor + 1
            } else {
                cursor..target + 1
            };
            Some((target, range, false))
        }
    }
}

fn find_char_motion(
    text: &str,
    cursor: usize,
    find: Find,
    target: char,
    count: usize,
) -> Option<(usize, Range<usize>)> {
    let cursor = clamp(text, cursor);
    let (start, end) = line_bounds(text, cursor);
    let mut positions = Vec::new();
    let slice = &text[start..end];
    for (i, ch) in slice.char_indices() {
        if ch == target {
            positions.push(start + i);
        }
    }
    match find {
        Find::Forward | Find::TillForward => {
            let hit = positions
                .into_iter()
                .filter(|pos| *pos > cursor)
                .nth(count.saturating_sub(1))?;
            let pos = if find == Find::TillForward {
                prev_char(text, hit).max(cursor)
            } else {
                hit
            };
            Some((pos, cursor..next_char(text, hit)))
        }
        Find::Backward | Find::TillBackward => {
            let hit = positions
                .into_iter()
                .rev()
                .filter(|pos| *pos < cursor)
                .nth(count.saturating_sub(1))?;
            let pos = if find == Find::TillBackward {
                next_char(text, hit).min(end)
            } else {
                hit
            };
            Some((pos, hit..next_char(text, cursor)))
        }
    }
}

fn matching_bracket(text: &str, cursor: usize) -> Option<usize> {
    let cursor = clamp(text, cursor);
    let ch = text[cursor..].chars().next()?;
    let (open, close) = match ch {
        '(' => ('(', ')'),
        ')' => (')', '('),
        '[' => ('[', ']'),
        ']' => (']', '['),
        '{' => ('{', '}'),
        '}' => ('}', '{'),
        _ => return None,
    };
    if open != ch {
        return matching_bracket(text, cursor + ch.len_utf8());
    }
    let mut depth = 0usize;
    for (i, current) in text[cursor..].char_indices() {
        if current == open {
            depth += 1;
        } else if current == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(cursor + i);
            }
        }
    }
    None
}

fn visual_range(text: &str, anchor: usize, cursor: usize, linewise: bool) -> Range<usize> {
    let anchor = clamp(text, anchor);
    let cursor = clamp(text, cursor);
    let range = if anchor <= cursor {
        anchor..next_char(text, cursor)
    } else {
        cursor..next_char(text, anchor)
    };
    if linewise {
        expand_linewise(text, range)
    } else {
        range
    }
}

fn expand_linewise(text: &str, range: Range<usize>) -> Range<usize> {
    let range = clamp_range(text, range);
    let start = line_bounds(text, range.start).0;
    let end = line_bounds(text, range.end.saturating_sub(1).min(text.len())).1;
    let end = if end < text.len() { end + 1 } else { end };
    start..end
}

fn line_range(text: &str, cursor: usize, count: usize, include_self: bool) -> Range<usize> {
    let cursor = clamp(text, cursor);
    let (start, _) = line_bounds(text, cursor);
    let _ = include_self;
    let last_line = line_number(text, cursor).saturating_add(count.saturating_sub(1));
    let last_start = line_start(text, last_line);
    let last_end = line_bounds(text, last_start).1;
    let end = if last_end < text.len() {
        last_end + 1
    } else {
        last_end
    };
    if last_start >= start {
        start..end
    } else {
        start..(if end < text.len() { end + 1 } else { end })
    }
}

fn replace_range(text: &str, cursor: usize, count: usize) -> (usize, usize) {
    let cursor = clamp(text, cursor);
    let mut end = cursor;
    for _ in 0..count.max(1) {
        if end >= text.len() || text[end..].starts_with('\n') {
            break;
        }
        end = next_char(text, end);
    }
    (cursor, end)
}

fn word_end_range(text: &str, cursor: usize, count: usize) -> Option<Range<usize>> {
    let end = word_end(text, cursor, count, false);
    let end = next_char(text, end).min(line_bounds(text, cursor).1);
    Some(cursor.min(end)..end)
}

fn delete_to_line_end(text: &str, cursor: usize, count: usize) -> Range<usize> {
    let cursor = clamp(text, cursor);
    let (_, line_end) = line_bounds(text, cursor);
    let end = if count <= 1 {
        line_end
    } else {
        let last_line = line_number(text, cursor).saturating_add(count.saturating_sub(1));
        let last_start = line_start(text, last_line);
        let end = line_bounds(text, last_start).1;
        if end < text.len() {
            end + 1
        } else {
            end
        }
    };
    cursor.min(end)..end
}

fn char_forward_range(text: &str, cursor: usize, count: usize) -> (usize, usize) {
    let cursor = clamp(text, cursor);
    let (_, end) = line_bounds(text, cursor);
    let mut target = cursor;
    for _ in 0..count.max(1) {
        if target >= end {
            break;
        }
        target = next_char(text, target).min(end);
    }
    (cursor, target)
}

fn char_backward_range(text: &str, cursor: usize, count: usize) -> (usize, usize) {
    let cursor = clamp(text, cursor);
    let (start, _) = line_bounds(text, cursor);
    let mut target = cursor;
    for _ in 0..count.max(1) {
        if target <= start {
            break;
        }
        target = prev_char(text, target);
    }
    (target, cursor)
}

fn text_object(
    text: &str,
    cursor: usize,
    around: bool,
    object: char,
    count: usize,
) -> Option<Range<usize>> {
    let cursor = clamp(text, cursor);
    match object {
        'w' | 'W' => {
            let big = object == 'W';
            let (start, end) = word_object_bounds(text, cursor, big)?;
            let start = start;
            let mut end = end;
            for _ in 1..count.max(1) {
                if let Some((next_start, next_end)) = word_object_bounds(text, end, big) {
                    end = next_end;
                    let _ = next_start;
                }
            }
            if around {
                let after = text[end..]
                    .chars()
                    .take_while(|ch| ch.is_whitespace() && *ch != '\n')
                    .count();
                end += text[end..]
                    .char_indices()
                    .take(after)
                    .map(|(i, _)| i)
                    .last()
                    .map_or(0, |_| {
                        text[end..]
                            .chars()
                            .take_while(|ch| ch.is_whitespace() && *ch != '\n')
                            .map(char::len_utf8)
                            .sum()
                    });
            }
            Some(start..end)
        }
        'p' => Some(paragraph_object(text, cursor, around)),
        '"' | '\'' | '`' => quote_object(text, cursor, object, around),
        '(' | ')' | 'b' => bracket_object(text, cursor, '(', ')', around),
        '[' | ']' => bracket_object(text, cursor, '[', ']', around),
        '{' | '}' | 'B' => bracket_object(text, cursor, '{', '}', around),
        '<' | '>' => bracket_object(text, cursor, '<', '>', around),
        _ => None,
    }
}

fn word_object_bounds(text: &str, cursor: usize, big: bool) -> Option<(usize, usize)> {
    let cursor = clamp(text, cursor);
    if cursor >= text.len() {
        return None;
    }
    let mut start = cursor;
    while start > 0 {
        let prev = prev_char(text, start);
        if word_class(text[prev..].chars().next()?, big)
            != word_class(text[start..].chars().next()?, big)
            || is_space(text[start..].chars().next()?)
        {
            break;
        }
        start = prev;
    }
    if is_space(text[start..].chars().next()?) {
        return None;
    }
    let mut end = cursor;
    while end < text.len() {
        let ch = text[end..].chars().next()?;
        if is_space(ch) || word_class(ch, big) != word_class(text[start..].chars().next()?, big) {
            break;
        }
        end = next_char(text, end);
    }
    Some((start, end))
}

fn paragraph_object(text: &str, cursor: usize, around: bool) -> Range<usize> {
    let (mut start, mut end) = line_bounds(text, cursor);
    while start > 0 {
        let prev_end = start.saturating_sub(1);
        let (prev_start, _) = line_bounds(text, prev_end);
        if text[prev_start..prev_end].trim().is_empty() {
            break;
        }
        start = prev_start;
    }
    while end < text.len() {
        let next_start = end + 1;
        let (_, next_end) = line_bounds(text, next_start);
        if text[next_start..next_end].trim().is_empty() {
            break;
        }
        end = next_end;
    }
    if around {
        if end < text.len() {
            end += 1;
        }
        while end < text.len() {
            let next_start = end;
            let (_, next_end) = line_bounds(text, next_start);
            if !text[next_start..next_end].trim().is_empty() {
                break;
            }
            end = if next_end < text.len() {
                next_end + 1
            } else {
                next_end
            };
        }
    }
    start..end
}

fn quote_object(text: &str, cursor: usize, quote: char, around: bool) -> Option<Range<usize>> {
    let cursor = clamp(text, cursor);
    let before = text[..cursor]
        .char_indices()
        .filter(|(_, ch)| *ch == quote)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    let after = text[cursor..]
        .char_indices()
        .filter(|(_, ch)| *ch == quote)
        .map(|(i, _)| cursor + i)
        .collect::<Vec<_>>();
    let start = before.last().copied()?;
    let end = after.first().copied()?;
    if around {
        Some(start..next_char(text, end))
    } else {
        Some(next_char(text, start)..end)
    }
}

fn bracket_object(
    text: &str,
    cursor: usize,
    open: char,
    close: char,
    around: bool,
) -> Option<Range<usize>> {
    let cursor = clamp(text, cursor);
    let mut depth = 0usize;
    let mut start = None;
    for (i, ch) in text[..cursor].char_indices().rev() {
        if ch == close {
            depth += 1;
        } else if ch == open {
            if depth == 0 {
                start = Some(i);
                break;
            }
            depth -= 1;
        }
    }
    let start = start?;
    let mut depth = 0usize;
    let mut end = None;
    for (i, ch) in text[start..].char_indices() {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                end = Some(start + i);
                break;
            }
        }
    }
    let end = end?;
    if around {
        Some(start..next_char(text, end))
    } else {
        Some(next_char(text, start)..end)
    }
}

fn paragraph_bound(text: &str, cursor: usize, forward: bool) -> usize {
    let cursor = clamp(text, cursor);
    if forward {
        let mut pos = line_bounds(text, cursor).1;
        while pos < text.len() {
            let next_start = pos + 1;
            let (_, next_end) = line_bounds(text, next_start);
            if text[next_start..next_end].trim().is_empty() {
                let mut at = next_start;
                while at < text.len() {
                    let (_, end) = line_bounds(text, at);
                    if !text[at..end].trim().is_empty() {
                        return at;
                    }
                    at = if end < text.len() {
                        end + 1
                    } else {
                        text.len()
                    };
                }
                return text.len();
            }
            pos = next_end;
        }
        text.len()
    } else {
        let (start, _) = line_bounds(text, cursor);
        let mut pos = start;
        while pos > 0 {
            let prev_end = pos - 1;
            let (prev_start, _) = line_bounds(text, prev_end);
            if text[prev_start..prev_end].trim().is_empty() {
                return prev_start;
            }
            pos = prev_start;
        }
        0
    }
}

fn clamp_range(text: &str, range: Range<usize>) -> Range<usize> {
    let start = clamp(text, range.start);
    let end = clamp(text, range.end.max(start));
    start..end
}

fn clamp(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

fn next_char(text: &str, offset: usize) -> usize {
    let mut offset = clamp(text, offset);
    if offset >= text.len() {
        return offset;
    }
    if let Some(ch) = text[offset..].chars().next() {
        offset += ch.len_utf8();
    }
    offset.min(text.len())
}

fn prev_char(text: &str, offset: usize) -> usize {
    let mut offset = clamp(text, offset);
    if offset == 0 {
        return 0;
    }
    if let Some(ch) = text[..offset].chars().next_back() {
        offset -= ch.len_utf8();
    }
    offset
}

fn line_bounds(text: &str, offset: usize) -> (usize, usize) {
    let offset = clamp(text, offset);
    let start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let end = text[start..].find('\n').map_or(text.len(), |i| start + i);
    (start, end)
}

fn line_number(text: &str, offset: usize) -> usize {
    let offset = clamp(text, offset);
    text[..offset].bytes().filter(|b| *b == b'\n').count()
}

fn line_count(text: &str) -> usize {
    text.bytes().filter(|b| *b == b'\n').count() + 1
}

fn line_start(text: &str, line: usize) -> usize {
    if line == 0 {
        return 0;
    }
    let mut count = 0;
    for (i, ch) in text.char_indices() {
        if ch == '\n' {
            count += 1;
            if count == line {
                return i + 1;
            }
        }
    }
    text.len()
}

fn next_line_start(text: &str, cursor: usize, count: usize) -> usize {
    let current = line_number(text, cursor);
    line_start(
        text,
        (current + count).min(line_count(text).saturating_sub(1)),
    )
}

fn prev_line_start(text: &str, cursor: usize, count: usize) -> usize {
    let current = line_number(text, cursor);
    line_start(text, current.saturating_sub(count))
}

fn vertical_target(text: &str, cursor: usize, down: bool, count: usize) -> usize {
    let cursor = clamp(text, cursor);
    let current = line_number(text, cursor);
    let target_line = if down {
        (current + count).min(line_count(text).saturating_sub(1))
    } else {
        current.saturating_sub(count)
    };
    let (_, current_end) = line_bounds(text, cursor);
    let col = text[text[..cursor].rfind('\n').map_or(0, |i| i + 1)..cursor.min(current_end)]
        .chars()
        .count();
    let start = line_start(text, target_line);
    let end = line_bounds(text, start).1;
    let mut target = start;
    for _ in 0..col {
        if target >= end {
            break;
        }
        target = next_char(text, target).min(end);
    }
    target
}

fn is_space(ch: char) -> bool {
    ch.is_whitespace()
}

fn word_class(ch: char, big: bool) -> u8 {
    if ch.is_whitespace() {
        0
    } else if big {
        1
    } else if ch.is_alphanumeric() || ch == '_' {
        1
    } else {
        2
    }
}

fn word_forward(text: &str, cursor: usize, count: usize, big: bool) -> usize {
    let mut pos = clamp(text, cursor);
    for _ in 0..count.max(1) {
        let mut class = text[pos..]
            .chars()
            .next()
            .map(|ch| word_class(ch, big))
            .unwrap_or(0);
        if class != 0 {
            while pos < text.len() {
                let ch = text[pos..].chars().next().unwrap_or('\0');
                if word_class(ch, big) != class {
                    break;
                }
                pos = next_char(text, pos);
            }
        }
        while pos < text.len() {
            let ch = text[pos..].chars().next().unwrap_or('\0');
            if !ch.is_whitespace() {
                break;
            }
            pos = next_char(text, pos);
        }
        class = 0;
        let _ = class;
    }
    pos
}

fn word_backward(text: &str, cursor: usize, count: usize, big: bool) -> usize {
    let mut pos = clamp(text, cursor);
    for _ in 0..count.max(1) {
        pos = prev_char(text, pos);
        while pos > 0
            && text[pos..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_whitespace())
        {
            pos = prev_char(text, pos);
        }
        if pos == 0 {
            continue;
        }
        let class = text[pos..]
            .chars()
            .next()
            .map(|ch| word_class(ch, big))
            .unwrap_or(0);
        while pos > 0 {
            let prev = prev_char(text, pos);
            let ch = text[prev..].chars().next().unwrap_or('\0');
            if word_class(ch, big) != class {
                break;
            }
            pos = prev;
        }
    }
    pos
}

fn word_end(text: &str, cursor: usize, count: usize, big: bool) -> usize {
    let mut pos = clamp(text, cursor);
    for _ in 0..count.max(1) {
        if pos >= text.len() {
            return text.len().saturating_sub(1);
        }
        let class = text[pos..]
            .chars()
            .next()
            .map(|ch| word_class(ch, big))
            .unwrap_or(0);
        if class == 0 {
            while pos < text.len()
                && text[pos..]
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_whitespace())
            {
                pos = next_char(text, pos);
            }
            continue;
        }
        while pos < text.len() {
            let ch = text[pos..].chars().next().unwrap_or('\0');
            if word_class(ch, big) != class {
                break;
            }
            let next = next_char(text, pos);
            if next >= text.len()
                || text[next..]
                    .chars()
                    .next()
                    .is_some_and(|next_ch| word_class(next_ch, big) != class)
            {
                break;
            }
            pos = next;
        }
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestBuffer {
        text: String,
        anchor: usize,
        focus: usize,
        undo: Vec<(String, usize)>,
        redo: Vec<(String, usize)>,
    }

    impl TestBuffer {
        fn new(text: &str) -> TestBuffer {
            TestBuffer {
                text: text.to_owned(),
                anchor: 0,
                focus: 0,
                undo: Vec::new(),
                redo: Vec::new(),
            }
        }
    }

    impl Buffer for TestBuffer {
        fn text(&self) -> String {
            self.text.clone()
        }
        fn cursor(&self) -> usize {
            self.focus
        }
        fn selection(&self) -> Range<usize> {
            self.anchor.min(self.focus)..self.anchor.max(self.focus)
        }
        fn set_cursor(&mut self, offset: usize) {
            let offset = clamp(&self.text, offset);
            self.anchor = offset;
            self.focus = offset;
        }
        fn set_anchor_focus(&mut self, anchor: usize, focus: usize) {
            self.anchor = clamp(&self.text, anchor);
            self.focus = clamp(&self.text, focus);
        }
        fn replace(&mut self, range: Range<usize>, text: &str) {
            let range = clamp_range(&self.text, range);
            self.undo.push((self.text.clone(), self.focus));
            self.redo.clear();
            self.text.replace_range(range.clone(), text);
            let _ = range;
        }
        fn undo(&mut self, redo: bool) -> bool {
            if redo {
                let Some((text, cursor)) = self.redo.pop() else {
                    return false;
                };
                self.undo.push((self.text.clone(), self.focus));
                self.text = text;
                self.set_cursor(cursor);
            } else {
                let Some((text, cursor)) = self.undo.pop() else {
                    return false;
                };
                self.redo.push((self.text.clone(), self.focus));
                self.text = text;
                self.set_cursor(cursor);
            }
            true
        }
    }

    fn keys(engine: &mut Vim, buffer: &mut TestBuffer, input: &str) {
        for ch in input.chars() {
            engine.feed(VimKey::Char(ch), buffer);
        }
    }

    #[test]
    fn vimrc_parses_set_options_and_maps() {
        let config = VimConfig::parse(
            "\" comment\nset ts=2 sw=2 et ignorecase\nnnoremap jk <Esc>\ninoremap jk <Esc>\nunknown x\n",
        );
        assert_eq!(config.tabstop, 2);
        assert_eq!(config.shiftwidth, 2);
        assert!(config.expandtab);
        assert!(config.ignorecase);
        assert_eq!(
            config.normal_map.get("jk").map(String::as_str),
            Some("<Esc>")
        );
        assert_eq!(
            config.insert_map.get("jk").map(String::as_str),
            Some("<Esc>")
        );
    }

    #[test]
    fn hjkl_motions_and_insert_mode_edit_text() {
        let mut buffer = TestBuffer::new("one two\nthree\n");
        let mut vim = Vim::new(VimConfig::default());
        keys(&mut vim, &mut buffer, "w");
        assert_eq!(buffer.cursor(), 4);
        keys(&mut vim, &mut buffer, "iX");
        assert_eq!(vim.mode(), VimMode::Insert);
        let _ = vim.feed(VimKey::Esc, &mut buffer);
        assert_eq!(vim.mode(), VimMode::Normal);
        assert_eq!(buffer.text, "one Xtwo\nthree\n");
        keys(&mut vim, &mut buffer, "$a!");
        let _ = vim.feed(VimKey::Esc, &mut buffer);
        assert_eq!(buffer.text, "one Xtwo!\nthree\n");
        keys(&mut vim, &mut buffer, "j0i> ");
        let _ = vim.feed(VimKey::Esc, &mut buffer);
        assert!(buffer.text.contains("\n> three"));
    }

    #[test]
    fn operators_text_objects_registers_and_dot_repeat() {
        let mut buffer = TestBuffer::new("alpha beta gamma\n");
        let mut vim = Vim::new(VimConfig::default());
        keys(&mut vim, &mut buffer, "daw");
        assert_eq!(buffer.text, "beta gamma\n");
        keys(&mut vim, &mut buffer, "wciw");
        keys(&mut vim, &mut buffer, "delta");
        let _ = vim.feed(VimKey::Esc, &mut buffer);
        assert_eq!(buffer.text, "beta delta\n");
        keys(&mut vim, &mut buffer, "0\"ayiw");
        assert_eq!(vim.registers.get(&'a').map(|v| v.0.as_str()), Some("beta"));
        keys(&mut vim, &mut buffer, "0\"aP");
        assert_eq!(buffer.text, "betabeta delta\n");
        keys(&mut vim, &mut buffer, "0x");
        assert_eq!(buffer.text, "etabeta delta\n");
        keys(&mut vim, &mut buffer, ".");
        assert_eq!(buffer.text, "tabeta delta\n");
        keys(&mut vim, &mut buffer, "u");
        assert_eq!(buffer.text, "etabeta delta\n");
    }

    #[test]
    fn visual_selection_macros_search_and_commands_work() {
        let mut buffer = TestBuffer::new("one\nbeta\ntwo\n");
        let mut vim = Vim::new(VimConfig::default());
        keys(&mut vim, &mut buffer, "jv$d");
        assert_eq!(buffer.text, "one\n\ntwo\n");

        let mut buffer = TestBuffer::new("one\nbeta\ntwo\n");
        let mut vim = Vim::new(VimConfig::default());
        keys(&mut vim, &mut buffer, "qqxq");
        assert_eq!(vim.mode(), VimMode::Normal);
        keys(&mut vim, &mut buffer, "@q");
        assert_eq!(buffer.text, "e\nbeta\ntwo\n");
        keys(&mut vim, &mut buffer, "/beta");
        let _ = vim.feed(VimKey::Enter, &mut buffer);
        assert_eq!(buffer.cursor(), 2);
        keys(&mut vim, &mut buffer, ":w");
        let outcome = vim.feed(VimKey::Enter, &mut buffer);
        assert_eq!(outcome.command.as_deref(), Some("w"));
    }
}
