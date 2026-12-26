use super::*;

impl WindowHost {
    pub(super) fn window(&self) -> &dyn Window {
        self.window.as_deref().expect("окно создано")
    }

    pub(super) fn scale(&self) -> f64 {
        self.window().scale_factor() * self.app.scale()
    }

    pub(super) fn rescale(&mut self) {
        let scale = self.scale();
        if let Some(root) = &mut self.root {
            ui::rescale(root, scale);
        }
        self.fit_window();
        self.request_redraw();
    }

    pub(super) fn logical_size(&self) -> masonry::kurbo::Size {
        let w = self.window();
        let size = w.surface_size().to_logical::<f64>(w.scale_factor() * self.app.scale());
        masonry::kurbo::Size::new(size.width, size.height)
    }

    fn safe_area(&self) -> masonry::kurbo::Insets {
        let window = self.window();
        #[cfg(target_os = "android")]
        let area = crate::android::safe_area();
        #[cfg(not(target_os = "android"))]
        let area = window.safe_area();
        let area = area.to_logical::<f64>(window.scale_factor() * self.app.scale());
        masonry::kurbo::Insets::new(area.left, area.top, area.right, area.bottom)
    }

    pub(super) fn fit_window(&mut self) {
        let (window, insets) = (self.logical_size(), self.safe_area());
        if let Some(root) = &mut self.root {
            self.app.fit_window(root, window, insets);
        }
    }

    pub(super) fn restore_maximized(&self, window: &dyn Window) {
        if self.window_state.maximized() {
            window.set_maximized(true);
        }
    }

    pub(super) fn reveal(&mut self) {
        if !std::mem::replace(&mut self.shown, true) {
            cloak(self.window(), false);
            self.restore_maximized(self.window());
            self.full_next = true;
            self.request_redraw();
        }
    }

    pub(super) fn request_redraw(&mut self) {
        self.redraw_pending = true;
        if !self.occluded {
            self.vsync.request();
        }
    }

    pub(super) fn show_title(&self) {
        let Some(window) = self.window.as_deref() else { return };
        let title = match self.metrics.summary() {
            Some(summary) => format!("{} · {summary}", self.app.title()),
            None => self.app.title(),
        };
        window.set_title(&title);
    }

    pub(super) fn touchpad_scroll(&mut self, event_loop: &dyn ActiveEventLoop, vblank: Instant) {
        let Some(touchpad) = &self.touchpad else { return };
        let (dx, dy, pinch) = touchpad.update(vblank, self.scale());
        if pinch != 1.0 {
            self.pinch(f64::from(pinch) - 1.0);
        }
        if (dx, dy) == (0.0, 0.0) {
            self.handle_signals(event_loop);
            return;
        }
        aq_trace::counter("тачпад: пиксели", f64::from(dy));
        self.pan(dx, dy);
        self.handle_signals(event_loop);
    }

    pub(super) fn trim(&mut self) {
        if let Some(root) = self.root.as_mut() {
            self.app.forget(crate::app::Moment::Hide, root);
        }
        self.trim_renderer();
        if let Some(output) = &mut self.output {
            output.trim();
        }
        self.layers = None;
    }

    pub(super) fn trim_renderer(&mut self) {
        if crate::render::take_trim() {
            self.renderer.trim();
            self.full_next = true;
        }
    }

    /// Returns false when an unsaved buffer could not be confirmed on disk, so
    /// the window stays open and reports the error instead of closing.
    pub(super) fn close(&mut self, _event_loop: &dyn ActiveEventLoop) -> bool {
        if self.closing || self.quit {
            return true;
        }
        if let Some(root) = &mut self.root {
            self.app.finish_dictation(root);
            self.app.save_reader(root);
            if !self.app.persist() {
                self.app.report_unsaved(root);
                self.request_redraw();
                return false;
            }
        } else if !self.app.persist() {
            return false;
        }
        self.app.release_index();
        self.app.shutdown();
        self.closing = true;
        true
    }

    /// Menu/`RenderRootSignal::Exit`: quit the whole process, not just this window.
    pub(super) fn quit(&mut self) {
        self.quit = true;
    }

    /// Ask the host to open `folder` in a separate window after this event batch.
    pub(super) fn open_in_new_window(&mut self, folder: std::path::PathBuf) {
        self.spawn = Some(folder);
    }

    /// Open a note requested by a second launch, if this window owns it.
    pub(super) fn open_note(&mut self, note: std::path::PathBuf) {
        let Some(root) = &mut self.root else { return };
        self.app.open(root, note);
        self.request_redraw();
    }
}

impl Drop for WindowHost {
    fn drop(&mut self) {
        if let Some(window) = &self.window {
            self.window_state.persist(&**window);
        }
        self.metrics.write();
    }
}
