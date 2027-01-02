use super::*;

use aquilum_core::search::paths::canonical_path;

use crate::workspace::{Root, Workspace};

impl Host {
    /// Opens `folder` as another window, or focuses the window that already shows it.
    ///
    /// One window = one vault (ADR-0026). Every window shares one core and event
    /// hub; only the workspace root, tree, tabs, plugin host and appearance differ.
    pub(super) fn open_window(&mut self, event_loop: &dyn ActiveEventLoop, folder: &std::path::Path) {
        if self.finished {
            return;
        }
        let folder = canonical_path(folder);
        if let Some(host) = self.windows.values().find(|host| host.app.shows_vault(&folder)) {
            let target = host.app.window_id().to_owned();
            self.focus_window(&target);
            return;
        }
        self.add_window(event_loop, Root::Vault(folder), Vec::new());
    }

    /// Opens loose Markdown files in a fresh single-file window.
    fn open_file_window(&mut self, event_loop: &dyn ActiveEventLoop, files: &[std::path::PathBuf]) {
        let Some(first) = files.first() else { return };
        self.add_window(event_loop, Root::SingleFile(first.clone()), files.to_vec());
    }

    fn add_window(&mut self, event_loop: &dyn ActiveEventLoop, root: Root, open: Vec<std::path::PathBuf>) {
        if self.finished {
            return;
        }
        let window_id = format!("window-{}", self.next_window);
        self.next_window += 1;
        let workspace = self.attach_workspace(root);
        let mut app = App::new_secondary(workspace, String::new(), window_id.clone());
        app.set_settings_delegate(true);
        app.attach_window_directory(Arc::clone(&self.directory));
        app.set_profile(self.args.profile.clone());
        let window_state = WindowState::load_keyed(&self.data_dir, self.args.size.is_none(), &window_id);
        let metrics = Metrics::new(self.args.threads, None);
        let args = self.window_args(open);
        let host = WindowHost::new(app, args, Arc::clone(&self.wake), self.started, metrics, window_state, self.args.threads);
        self.open_host(event_loop, host, false);
    }

    /// Opens or focuses the standalone desktop Settings window for a request
    /// from one of the regular windows.
    pub(super) fn open_settings_window(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        request: crate::app::SettingsWindowRequest,
        root: crate::workspace::Root,
    ) {
        if self.finished {
            return;
        }
        if let Some(id) = self.settings_window
            && let Some(host) = self.windows.get_mut(&id)
            && !host.closing
        {
            if let Some(window) = &host.window {
                focus(&**window);
            }
            host.scoped(|host| {
                if let Some(root) = &mut host.root {
                    host.app.settings_window_request(root, request);
                }
            });
            return;
        }
        self.settings_window = None;
        let window_id = "settings".to_owned();
        let workspace = self.attach_workspace(root);
        let mut app = App::new_settings(workspace, request, window_id.clone());
        app.set_settings_delegate(false);
        app.attach_window_directory(Arc::clone(&self.directory));
        app.set_profile(self.args.profile.clone());
        let window_state = WindowState::load_keyed(&self.data_dir, true, &window_id);
        let metrics = Metrics::new(self.args.threads, None);
        let mut args = self.window_args(Vec::new());
        args.size = None;
        args.keep_position = true;
        args.restore = false;
        let host = WindowHost::new(app, args, Arc::clone(&self.wake), self.started, metrics, window_state, self.args.threads);
        self.open_host(event_loop, host, true);
    }

    fn open_host(&mut self, event_loop: &dyn ActiveEventLoop, mut host: WindowHost, settings: bool) {
        let id = host.create_window(event_loop);
        self.windows.insert(id, host);
        if settings {
            self.settings_window = Some(id);
        }
        self.publish_windows();
    }

    fn attach_workspace(&self, root: crate::workspace::Root) -> Workspace {
        Workspace::attach(
            Arc::clone(&self.core),
            Arc::clone(&self.hub),
            &self.data_dir,
            root,
            Arc::clone(&self.wake),
            false,
        )
    }

    fn window_args(&self, open: Vec<std::path::PathBuf>) -> Args {
        let mut args = self.args.clone();
        args.vault = None;
        args.open = open;
        args.text = String::new();
        args.focus = false;
        args
    }

    /// Feed the shared window list to every app after a window opens or closes.
    pub(super) fn publish_windows(&self) {
        let mut entries: Vec<crate::window_directory::WindowEntry> = self
            .windows
            .values()
            .filter(|host| host.window.is_some() && !host.app.is_settings_window())
            .map(|host| crate::window_directory::WindowEntry {
                id: host.app.window_id().to_owned(),
                label: host.app.workspace_label(),
                path: host.app.workspace_root_path(),
            })
            .collect();
        entries.sort_by_key(|entry| crate::window_directory::order(&entry.id));
        self.directory.set(entries);
    }

    /// Focus a window by its session id; the window switched to is restored if
    /// it was minimized.
    fn focus_window(&self, target: &str) {
        if let Some(host) = self.windows.values().find(|host| host.app.window_id() == target)
            && let Some(window) = &host.window
        {
            window.set_minimized(false);
            focus(&**window);
        }
    }

    /// Requests from later launches (`milly --vault X`, `--open note`, or a
    /// loose `.md` opened from the OS): a vault already on screen is focused,
    /// any other vault gets its own window, and loose files open in a matching
    /// window or a fresh single-file window.
    pub(super) fn handle_requests(&mut self, event_loop: &dyn ActiveEventLoop) {
        for request in crate::instance::take_requests() {
            if self.finished {
                return;
            }
            let crate::instance::Request { vault, open, capture } = request;
            let had_vault = vault.is_some();
            let had_open = !open.is_empty();
            let target_vault = vault.as_ref().map(|path| canonical_path(path));
            if let Some(vault) = vault {
                self.open_window(event_loop, &vault);
            }
            if let Some(capture) = capture {
                let target = self.windows.values_mut().find(|host| match &target_vault {
                    Some(vault) => host.app.shows_vault(vault),
                    None => true,
                });
                if let Some(host) = target {
                    if let Some(window) = &host.window {
                        focus(&**window);
                    }
                    host.scoped(|host| {
                        if let Some(root) = &mut host.root {
                            host.app.receive_capture(root, &capture);
                        }
                    });
                }
            }
            let mut unmatched = Vec::new();
            for note in open {
                let note = canonical_path(&note);
                if let Some(host) = self.windows.values_mut().find(|host| host.app.contains_path(&note)) {
                    if let Some(window) = &host.window {
                        focus(&**window);
                    }
                    host.scoped(|host| host.open_note(note));
                } else {
                    unmatched.push(note);
                }
            }
            if !unmatched.is_empty() {
                self.open_file_window(event_loop, &unmatched);
            } else if !had_vault
                && !had_open
                && let Some(host) = self.windows.values().next()
                && let Some(window) = &host.window
            {
                focus(&**window);
            }
        }
    }

    /// Applies what window handlers asked for (close/spawn/quit) after an event batch.
    pub(super) fn settle(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.finished {
            return;
        }
        if self.windows.values().any(|host| host.quit) {
            self.finish(event_loop);
            return;
        }
        if self.install_pending_update(event_loop) {
            return;
        }
        let settings_requests: Vec<(crate::app::SettingsWindowRequest, crate::workspace::Root)> = self
            .windows
            .values_mut()
            .filter_map(|host| {
                host.app
                    .take_settings_window_request()
                    .map(|request| (request, host.app.workspace_root()))
            })
            .collect();
        for (request, root) in settings_requests {
            self.open_settings_window(event_loop, request, root);
        }
        let spawns: Vec<std::path::PathBuf> = self.windows.values_mut().filter_map(|host| host.spawn.take()).collect();
        for folder in spawns {
            self.open_window(event_loop, &folder);
        }
        let has_main = self
            .windows
            .values()
            .any(|host| !host.app.is_settings_window() && !host.closing);
        if !has_main {
            for host in self
                .windows
                .values_mut()
                .filter(|host| host.app.is_settings_window())
            {
                host.closing = true;
            }
        }
        let closing: Vec<WindowId> = self.windows.iter().filter(|(_, host)| host.closing).map(|(id, _)| *id).collect();
        for id in closing {
            if self.settings_window == Some(id) {
                self.settings_window = None;
            }
            self.windows.remove(&id);
        }
        let targets: Vec<String> = self
            .windows
            .values_mut()
            .filter_map(|host| host.focus_target.take())
            .collect();
        for target in targets {
            self.focus_window(&target);
        }
        self.publish_windows();
        if self.windows.is_empty() && self.pending.is_none() {
            self.finish(event_loop);
        }
    }

    /// Save every open window before handing a ready update to the installer.
    /// Returns true when processing should stop for this batch.
    fn install_pending_update(&mut self, _event_loop: &dyn ActiveEventLoop) -> bool {
        let Some((origin, update)) = self.windows.iter_mut().find_map(|(id, host)| {
            host.app
                .take_pending_update()
                .map(|update| (*id, update))
        }) else {
            return false;
        };
        let mut saved = true;
        for host in self.windows.values_mut() {
            saved &= save_host(host);
        }
        if !saved {
            let error = "Не удалось сохранить все заметки перед обновлением".to_owned();
            self.fail_update_window(origin, error);
            return true;
        }
        let log = self.data_dir.join("update-handoff.log");
        match crate::updater::apply(&update.payload, || {}, Some(&log), &self.data_dir) {
            Ok(()) => {
                if let Some(host) = self.windows.get_mut(&origin) {
                    host.app.update_handed_off();
                }
            }
            Err(error) => self.fail_update_window(origin, error),
        }
        true
    }

    fn fail_update_window(&mut self, origin: WindowId, error: String) {
        if let Some(host) = self.windows.get_mut(&origin) {
            host.scoped(|host| {
                if let Some(root) = &mut host.root {
                    host.app.fail_update(root, error);
                }
            });
        }
    }

    /// Process shutdown: the last window is gone or Exit was chosen.
    fn finish(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.finished || event_loop.exiting() {
            return;
        }
        let mut blocked = false;
        for host in self.windows.values_mut() {
            if host.closing {
                continue;
            }
            blocked |= !save_host(host);
        }
        if blocked {
            for host in self.windows.values_mut() {
                host.quit = false;
            }
            return;
        }
        self.finished = true;
        for host in self.windows.values_mut() {
            if !host.closing {
                let _ = host.close(event_loop);
            }
        }
        #[cfg(not(feature = "installed"))]
        if let Some(out) = &self.args.trace_frames {
            let _ = aq_trace::write(out);
        }
        crate::video::close_all();
        crate::clipboard::release();
        crate::spellcheck::release_backend();
        self.core.shutdown();
        self.hub.unsubscribe_all();
        event_loop.exit();
    }
}

fn save_host(host: &mut WindowHost) -> bool {
    host.scoped(|host| {
        if let Some(root) = &mut host.root {
            host.app.finish_dictation(root);
            host.app.save_reader(root);
            if host.app.persist() {
                true
            } else {
                host.app.report_unsaved(root);
                host.request_redraw();
                false
            }
        } else {
            host.app.persist()
        }
    })
}
