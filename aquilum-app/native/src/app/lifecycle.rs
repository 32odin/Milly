use super::*;

impl App {
    /// Whether this window shows exactly this vault (not just its folder via a loose file).
    pub fn shows_vault(&self, folder: &Path) -> bool {
        !self.settings_only
            && matches!(&self.workspace.root, crate::workspace::Root::Vault(path) if aquilum_core::search::paths::same_path(path, folder))
    }

    /// Whether `path` belongs to this window's vault (or single-file folder).
    pub fn contains_path(&self, path: &Path) -> bool {
        !self.settings_only
            && self.workspace
            .root
            .folder()
            .map(aquilum_core::search::paths::canonical_path)
            .is_some_and(|root| path.starts_with(root))
    }

    /// Paths of notes that currently have an open tab in this window.
    pub(in crate::app) fn open_note_paths(&self) -> Vec<PathBuf> {
        self.tabs
            .tabs()
            .iter()
            .filter_map(|tab| tab.path().map(Path::to_path_buf))
            .collect()
    }

    pub(in crate::app) fn sync_tree_open(&mut self, root: &mut RenderRoot) {
        let paths = self.open_note_paths();
        self.tree.set_open(root, &paths);
    }

    /// Whether `folder` is already a vault known to this data directory.
    pub fn is_known_vault(&self, folder: &Path) -> bool {
        self.workspace.core.ui_state.workspace(folder).is_some()
    }

    /// Заголовок окна; пока идёт диктовка — с отметкой: её видно на панели задач, даже когда открыта не заметка.
    pub fn title(&self) -> String {
        if self.settings_only {
            return crate::i18n::t("settings.title");
        }
        let title = match &self.note {
            Some(note) => format!("{} — Milly", note.path.file_stem().unwrap_or_default().to_string_lossy()),
            None => "Milly".to_owned(),
        };
        let title = super::windows::with_profile_suffix(title, self.profile.as_deref());
        if self.spoken.active() { crate::i18n::t_with("dictation.title", &[("title", &title)]) } else { title }
    }

    pub fn deadline(&self) -> Option<Instant> {
        [self.note.as_ref().and_then(Note::deadline), self.view_due, self.live_due, self.plugin_reload_due, self.hold, self.reader_due(), self.away_deadline(), self.held_deadline(), self.embeds.as_ref().and_then(embeds::Embeds::due)].into_iter().flatten().min()
    }

    pub fn tick(&mut self, root: &mut RenderRoot, now: Instant) {
        let failures = crate::state_file::take_failures();
        if !failures.is_empty() {
            for (what, error) in failures {
                let text = crate::i18n::t_with(
                    "error.saveStateFailed",
                    &[("what", what.as_str()), ("error", error.as_str())],
                );
                self.queue_error(text);
            }
            self.sync_notices(root);
        }
        if self.view_due.is_some_and(|t| t <= now) {
            self.flush_view();
        }
        if self.plugin_reload_due.is_some_and(|t| t <= now) {
            self.plugin_reload_due = None;
            self.reload_plugins_live(root);
        }
        if self.live_due.is_some_and(|t| t <= now) {
            self.live_due = None;
            self.refresh_words(root);
            self.refresh_outline();
        }
        self.settle_reader(root, now);
        self.tick_away(root, now);
        self.tick_held(root, now);
        if let Some(embeds) = &self.embeds {
            embeds.tick(now);
        }
        let was_saving = self
            .note
            .as_ref()
            .is_some_and(|note| note.pending_save() && note.save_error.is_none());
        let mut save_changed = false;
        if let Some(note) = self.note.as_mut() {
            save_changed = note.tick(&self.workspace.core, &self.text, now);
        }
        let saving = self
            .note
            .as_ref()
            .is_some_and(|note| note.pending_save() && note.save_error.is_none());
        if save_changed {
            self.refresh_save_error(root);
        } else if saving != was_saving {
            self.refresh_save_status(root);
        }
        if self.note.as_mut().is_some_and(Note::take_saved) {
            // A plugin that edits the note while handling `note_saved` causes
            // the next save itself; do not feed that save back to plugins.
            if !std::mem::take(&mut self.quiet_save_event) {
                let path = self.note.as_ref().map(|note| note.path.display().to_string());
                self.emit_plugin_event(root, milly_api::EventKind::NoteSaved, path);
            }
        }
        if let Some(text) = self.note.as_mut().and_then(crate::note::Note::take_replaced) {
            self.set_text(root, text);
            self.refresh_save_error(root);
        }
        self.flush_plugin_event_actions(root, None);
        self.refresh_event_views(root);
    }

    pub fn scale(&self) -> f64 {
        self.interface.scale() * self.density.factor()
    }

    pub fn zoom(&mut self, up: bool) -> bool {
        let step = if up { SCALE_STEP } else { -SCALE_STEP };
        self.interface.set_scale(self.interface.scale() + step)
    }

    pub fn window_unfocused(&mut self) {
        self.commit_note();
    }

    pub fn persist(&mut self) -> bool {
        self.tree.keep_offset();
        self.flush_view();
        let away = self.flush_away();
        let held = self.flush_held();
        let note = match &mut self.note {
            Some(note) => {
                note.flush(&self.workspace.core, &self.text);
                !note.pending_save()
            }
            None => {
                crate::disk::wait();
                true
            }
        };
        away && held && note
    }

    pub fn leave(&mut self) {
        let _ = self.persist();
        self.workspace.core.sync.request(std::time::Duration::ZERO);
    }

    pub fn shutdown(&mut self) {
        let _ = self.persist();
        for chore in self.chores.drain(..) {
            let _ = chore.join();
        }
        #[cfg(target_os = "android")]
        crate::external_api::unregister(&self.workspace.core);
        // With several windows one shared core serves them all; the host closes it
        // when the last window goes away. A standalone workspace still owns its core.
        if self.workspace.owns_core {
            self.workspace.core.shutdown();
        }
    }

    pub(in crate::app) fn own(&mut self, chore: Option<std::thread::JoinHandle<()>>) {
        self.chores.retain(|chore| !chore.is_finished());
        self.chores.extend(chore);
    }

    pub fn hold_due(&mut self, now: Instant) -> bool {
        self.hold.is_some_and(|until| until <= now) && self.hold.take().is_some()
    }

    pub fn holding(&mut self) -> bool {
        let loading = self.opening.is_some() || self.embeds.as_ref().is_some_and(embeds::Embeds::busy);
        if !loading || self.hold.is_some_and(|until| until <= Instant::now()) {
            self.hold = None;
        }
        self.hold.is_some()
    }

    pub fn editor_id(&self) -> Option<WidgetId> {
        self.note_ids.as_ref().map(|ids| ids.body.id())
    }

    #[cfg(target_os = "android")]
    pub fn viewing(&self) -> bool {
        matches!(self.popup, Some(Popup::Viewer { .. }))
    }

    #[cfg(any(target_os = "android", test))]
    pub fn take_keyboard(&mut self) -> bool {
        std::mem::take(&mut self.keyboard)
    }

    pub fn hide_keyboard(&mut self) {
        self.keyboard = false;
        self.keyboard_hide = true;
    }

    #[cfg(any(target_os = "android", test))]
    pub fn take_keyboard_hide(&mut self) -> bool {
        std::mem::take(&mut self.keyboard_hide)
    }

    pub fn restore(&mut self, root: &mut RenderRoot) {
        self.show_active(root);
    }

    pub fn forget_session(&mut self) {
        self.session = None;
        self.tabs = Tabs::default();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.shutdown();
    }
}
