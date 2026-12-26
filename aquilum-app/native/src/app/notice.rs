use std::collections::VecDeque;

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, NewWidget, WidgetId};

use super::App;
use crate::i18n::{t, t_with};
use crate::ui::handle::Handle;
use crate::ui::update::update_bar;
use crate::ui::widgets::{ControlSize, Pressed, Slot, TextButton, Variant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoticeKey {
    Update(String),
    Dictation(String),
    Flash(String),
    Info(String),
}

#[derive(Clone, Copy, Default)]
pub(super) struct NoticeIds {
    pub(super) close: Option<WidgetId>,
    pub(super) install: Option<WidgetId>,
}

#[derive(Default)]
pub(super) struct Notices {
    queue: VecDeque<NoticeKey>,
    rendered: Option<NoticeKey>,
    ids: NoticeIds,
}

impl Notices {
    pub(super) fn set_update(&mut self, version: Option<String>) {
        let current = self.queue.iter().find_map(|key| match key {
            NoticeKey::Update(shown) => Some(shown.clone()),
            _ => None,
        });
        if current == version {
            return;
        }
        self.queue.retain(|key| !matches!(key, NoticeKey::Update(_)));
        if let Some(version) = version {
            self.queue.push_back(NoticeKey::Update(version));
        }
    }

    pub(super) fn set_dictation(&mut self, error: Option<String>) {
        let current = self.queue.iter().find_map(|key| match key {
            NoticeKey::Dictation(shown) => Some(shown.clone()),
            _ => None,
        });
        if current == error {
            return;
        }
        self.queue.retain(|key| !matches!(key, NoticeKey::Dictation(_)));
        if let Some(error) = error {
            self.queue.push_front(NoticeKey::Dictation(error));
        }
    }

    pub(super) fn push_error(&mut self, text: String) {
        let key = NoticeKey::Flash(text);
        if self.queue.contains(&key) {
            return;
        }
        self.queue.push_front(key);
    }

    pub(super) fn push_info(&mut self, text: String) {
        let key = NoticeKey::Info(text);
        if self.queue.contains(&key) {
            return;
        }
        self.queue.push_front(key);
    }

    pub(super) fn head(&self) -> Option<&NoticeKey> {
        self.queue.front()
    }

    #[cfg(test)]
    pub(super) fn test_ids(&self) -> NoticeIds {
        self.ids
    }

    pub(super) fn dismiss(&mut self) -> Option<NoticeKey> {
        self.queue.pop_front()
    }

    pub(super) fn dismiss_info(&mut self, text: &str) {
        self.queue.retain(|key| !matches!(key, NoticeKey::Info(shown) if shown == text));
    }

    pub(super) fn invalidate(&mut self) {
        self.rendered = None;
        self.ids = NoticeIds::default();
    }

    pub(super) fn ids(&self) -> NoticeIds {
        self.ids
    }
}

impl App {
    fn show_notice(&mut self, root: &mut RenderRoot, slot: Handle<Slot>, ids: &mut NoticeIds, text: &str, error: bool) {
        let close = NewWidget::new(TextButton::new(t("common.close"), Variant::Secondary).size(ControlSize::S));
        ids.close = Some(close.id());
        let card = if error {
            crate::ui::notice::error(text, |row| row.with_fixed(close))
        } else {
            crate::ui::notice::notice(text, |row| row.with_fixed(close))
        };
        slot.edit(root, |mut slot| Slot::set_child(&mut slot, card.erased()));
        self.update.bar = None;
    }

    pub(super) fn sync_notices(&mut self, root: &mut RenderRoot) {
        let Some(slot) = self.chrome.as_ref().map(|chrome| chrome.notice) else { return };
        let head = self.notices.head().cloned();
        if self.notices.rendered == head {
            return;
        }
        let mut ids = NoticeIds::default();
        match head.as_ref() {
            None => {
                slot.edit(root, |mut slot| Slot::clear(&mut slot));
                self.update.bar = None;
            }
            Some(NoticeKey::Update(version)) => {
                let (bar, bar_ids) = update_bar(version);
                ids = NoticeIds { close: Some(bar_ids.close), install: Some(bar_ids.install) };
                slot.edit(root, |mut slot| Slot::set_child(&mut slot, bar.erased()));
                self.update.bar = Some((version.clone(), bar_ids));
            }
            Some(NoticeKey::Dictation(text)) | Some(NoticeKey::Flash(text)) => {
                self.show_notice(root, slot, &mut ids, text, true);
            }
            Some(NoticeKey::Info(text)) => {
                self.show_notice(root, slot, &mut ids, text, false);
            }
        }
        self.notices.rendered = head;
        self.notices.ids = ids;
    }

    pub(super) fn notify_error(&mut self, root: &mut RenderRoot, text: impl Into<String>) {
        self.notices.push_error(text.into());
        self.sync_notices(root);
    }

    pub(super) fn queue_error(&mut self, text: impl Into<String>) {
        self.notices.push_error(text.into());
    }

    pub(super) fn notify_info(&mut self, root: &mut RenderRoot, text: impl Into<String>) {
        self.notices.push_info(text.into());
        self.sync_notices(root);
    }

    pub(in crate::app) fn fail(&mut self, root: &mut RenderRoot, reason: impl std::fmt::Display) {
        self.notify_error(root, action_failed(&reason.to_string()));
    }

    pub(in crate::app) fn queue_fail(&mut self, reason: impl std::fmt::Display) {
        self.queue_error(action_failed(&reason.to_string()));
    }

    pub(super) fn show_dictation_error(&mut self, root: &mut RenderRoot) {
        self.notices.set_dictation(self.spoken.error.clone());
        self.sync_notices(root);
    }

    pub(super) fn on_notice_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> bool {
        if action.downcast_ref::<Pressed>().is_none() {
            return false;
        }
        let ids = self.notices.ids();
        if ids.install == Some(id) {
            self.updater.install();
            return true;
        }
        if ids.close != Some(id) {
            return false;
        }
        let Some(key) = self.notices.dismiss() else { return false };
        match key {
            NoticeKey::Update(version) => self.interface.dismiss_update(&version),
            NoticeKey::Dictation(text) => {
                self.spoken.error.take_if(|shown| *shown == text);
            }
            NoticeKey::Flash(_) => {}
            NoticeKey::Info(_) => {}
        }
        self.sync_notices(root);
        true
    }
}

fn action_failed(reason: &str) -> String {
    t_with("error.actionFailed", &[("reason", reason)])
}

#[cfg(test)]
impl App {
    pub(super) fn set_dictation_error_for_test(&mut self, root: &mut RenderRoot, message: Option<&str>) {
        self.spoken.error = message.map(str::to_owned);
        self.show_dictation_error(root);
    }
}
