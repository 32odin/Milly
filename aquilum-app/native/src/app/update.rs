use std::path::PathBuf;

use masonry::app::RenderRoot;
use masonry::core::WidgetId;
use masonry::kurbo::Point;

use super::App;
use super::confirm::Confirmed;
use crate::i18n::{t, t_with};
use crate::ui::update::{Splash, UpdateBar};
use crate::updater::Status;

/// Downloaded update waiting for the host to save every window before handoff.
pub(crate) struct PendingUpdate {
    pub(crate) payload: PathBuf,
}

#[derive(Default)]
pub(super) struct UpdateView {
    shown: Option<(Status, bool)>,
    pub(super) splash: Option<WidgetId>,
    pub(super) bar: Option<(String, UpdateBar)>,
    pub(super) exporting: Option<WidgetId>,
    #[cfg(any(target_os = "android", test))]
    pub(super) sharing: Option<WidgetId>,
}

impl App {
    pub(super) fn on_update(&mut self, root: &mut RenderRoot) {
        let status = self.updater.status();
        // Во время диктовки обновление качается молча и ставится после «Стопа»: заставка закрыла бы окно.
        let waiting = self.spoken.active();
        if self.update.shown.as_ref() != Some(&(status.clone(), waiting)) {
            self.update.shown = Some((status.clone(), waiting));
            let shown = match &status {
                _ if waiting => None,
                Status::Downloading { done, total, .. } => {
                    let percent = total.filter(|t| *t > 0).map(|t| *done as f64 * 100.0 / t as f64);
                    Some((t("update.downloading"), percent.map_or_else(|| t("update.preparing"), |p| format!("{}%", p.round())), percent))
                }
                Status::Ready(_) | Status::Installing => Some((t("update.installing"), t("update.willOpen"), Some(100.0))),
                _ => None,
            };
            splash(root, &mut self.update.splash, shown);
            if let Status::ManualRequired { version, url } = &status {
                self.show_manual_update_dialog(root, version, url);
            }
            self.show_update_bar(root);
            self.refresh_section(root, crate::ui::settings::schema::Section::System);
        }
        if !waiting
            && self.pending_update.is_none()
            && let Some((version, url, payload)) = self.updater.take_ready()
        {
            self.updater.record_attempt(&version, &url);
            self.pending_update = Some(PendingUpdate { payload });
        }
    }

    pub(crate) fn take_pending_update(&mut self) -> Option<PendingUpdate> {
        self.pending_update.take()
    }

    pub(crate) fn update_handed_off(&mut self) {
        self.updater.handed_off();
    }

    pub(crate) fn fail_update(&mut self, root: &mut RenderRoot, error: String) {
        let log = self.workspace.data_dir.join("update-handoff.log");
        crate::updater::append_log(&log, &format!("apply failed: {error}"));
        report!("обновление не установлено: {error}");
        self.updater.fail(error);
        self.on_update(root);
    }

    pub(super) fn show_update_bar(&mut self, root: &mut RenderRoot) {
        let offer = match self.updater.status() {
            Status::Available(release) if !self.interface.update_dismissed(&release.version) => Some(release.version),
            _ => None,
        };
        self.notices.set_update(offer);
        self.sync_notices(root);
    }

    pub(in crate::app) fn show_manual_update_dialog(&mut self, root: &mut RenderRoot, version: &str, url: &str) {
        let description = t_with("update.manualDesc", &[("version", version)]);
        self.inform(root, Confirmed::ManualUpdate(url.to_owned()), &t("update.manualTitle"), &description, &t("update.download"), false);
    }
}

/// Заставка ожидания в своём слое: показать, обновить или убрать (`None`). Её показывают загрузка обновления и «Поделиться».
pub(super) fn splash(root: &mut RenderRoot, layer: &mut Option<WidgetId>, shown: Option<(String, String, Option<f64>)>) {
    match (shown, *layer) {
        (Some((title, detail, progress)), Some(id)) => {
            root.edit_widget(id, |mut w| Splash::set(&mut w.downcast(), title, detail, progress));
        }
        (Some((title, detail, progress)), None) => {
            let widget = Splash::new(title, detail, progress);
            *layer = Some(widget.id());
            root.add_layer(widget, Point::ORIGIN);
        }
        (None, Some(id)) => {
            root.remove_layer(id);
            *layer = None;
        }
        (None, None) => {}
    }
}
