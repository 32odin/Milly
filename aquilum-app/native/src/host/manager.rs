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
            if let Some(window) = &host.window {
                focus(&**window);
            }
            return;
        }
        let window_id = format!("window-{}", self.next_window);
        self.next_window += 1;
        let workspace = Workspace::attach(
            Arc::clone(&self.core),
            Arc::clone(&self.hub),
            &self.data_dir,
            Root::Vault(folder),
            Arc::clone(&self.wake),
            false,
        );
        let app = App::new_secondary(workspace, String::new(), window_id.clone());
        let window_state = WindowState::load_keyed(&self.data_dir, self.args.size.is_none(), &window_id);
        let metrics = Metrics::new(self.args.threads, None);
        let mut args = self.args.clone();
        args.open = None;
        args.text = String::new();
        args.focus = false;
        let mut host = WindowHost::new(app, args, Arc::clone(&self.wake), self.started, metrics, window_state, self.args.threads);
        let id = host.create_window(event_loop);
        self.windows.insert(id, host);
    }

    /// Requests from later launches (`milly --vault X`, `--open note`): a vault
    /// already on screen is focused, any other vault gets its own window.
    pub(super) fn handle_requests(&mut self, event_loop: &dyn ActiveEventLoop) {
        for request in crate::instance::take_requests() {
            if self.finished {
                return;
            }
            let crate::instance::Request { vault, open } = request;
            let had_vault = vault.is_some();
            if let Some(vault) = vault {
                self.open_window(event_loop, &vault);
            }
            if let Some(note) = open {
                let note = canonical_path(&note);
                if let Some(host) = self.windows.values_mut().find(|host| host.app.contains_path(&note)) {
                    if let Some(window) = &host.window {
                        focus(&**window);
                    }
                    host.scoped(|host| host.open_note(note));
                }
            } else if !had_vault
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
        let spawns: Vec<std::path::PathBuf> = self.windows.values_mut().filter_map(|host| host.spawn.take()).collect();
        for folder in spawns {
            self.open_window(event_loop, &folder);
        }
        let closing: Vec<WindowId> = self.windows.iter().filter(|(_, host)| host.closing).map(|(id, _)| *id).collect();
        for id in closing {
            self.windows.remove(&id);
        }
        if self.windows.is_empty() && self.pending.is_none() {
            self.finish(event_loop);
        }
    }

    /// Process shutdown: the last window is gone or Exit was chosen.
    fn finish(&mut self, event_loop: &dyn ActiveEventLoop) {
        if self.finished || event_loop.exiting() {
            return;
        }
        self.finished = true;
        for host in self.windows.values_mut() {
            if !host.closing {
                host.close(event_loop);
            }
        }
        #[cfg(not(feature = "installed"))]
        if let Some(out) = &self.args.trace_frames {
            let _ = aq_trace::write(out);
        }
        crate::video::close_all();
        crate::clipboard::release();
        self.core.shutdown();
        self.hub.unsubscribe_all();
        event_loop.exit();
    }
}
