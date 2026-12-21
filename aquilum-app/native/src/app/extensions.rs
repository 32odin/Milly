use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;

use super::{App, Outcome, Popup};
use crate::i18n::t;
use crate::ui::dialog::{close, DialogAnswer, Modal};
use crate::ui::settings::schema::{Action, CatalogStatus, Section};
use crate::ui::settings::{extensions_build, extensions_dialog, Binding, ExtensionsIds};
use crate::ui::widgets::Pressed;

impl App {
    pub(in crate::app) fn open_extensions(&mut self, root: &mut RenderRoot) {
        if !matches!(&self.catalog.status, CatalogStatus::Loading) {
            let _ = self.refresh_catalog();
        }
        let ctx = self.settings_context(Section::Plugins, None, 0);
        let (layer, ids) = extensions_dialog(&ctx);
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::Extensions(ids));
    }

    pub(in crate::app) fn refresh_extensions(&mut self, root: &mut RenderRoot) {
        let Some(Popup::Extensions(ids)) = &self.popup else {
            return;
        };
        let layer = ids.layer;
        let ctx = self.settings_context(Section::Plugins, None, 0);
        let (card, bindings, close, done) = extensions_build(&ctx);
        if let Some(Popup::Extensions(ids)) = &mut self.popup {
            ids.set_bindings(close, done, bindings);
        }
        root.edit_widget(layer, |mut widget| {
            Modal::set_card(&mut widget.downcast(), card, &t("extensions.title"));
        });
    }

    fn activate_installed_theme(&mut self, root: &mut RenderRoot, id: &str) -> bool {
        let Some(scope) = self.workspace.root.folder().map(std::path::Path::to_path_buf) else {
            return false;
        };
        let path = crate::vault_theme::VaultTheme::path(&scope, id);
        if !path.is_file() {
            return false;
        }
        let (theme, error) = crate::vault_theme::load(Some(&scope), Some(id));
        if theme.is_none() {
            self.catalog.status = CatalogStatus::Idle;
            self.catalog.error = error.or_else(|| Some(format!("theme not found: {id}")));
            return true;
        }
        let mut profile = self.vault_profile.clone();
        profile.appearance.theme = Some(id.to_owned());
        if let Err(error) = profile.save(&scope) {
            self.catalog.status = CatalogStatus::Idle;
            self.catalog.error = Some(error);
            return true;
        }
        self.catalog.status = CatalogStatus::Installed(id.to_owned());
        self.catalog.error = None;
        self.reload_vault_profile(root);
        true
    }

    pub(in crate::app) fn on_extensions(
        &mut self,
        root: &mut RenderRoot,
        mut dialog: ExtensionsIds,
        id: WidgetId,
        action: &ErasedAction,
    ) -> Outcome {
        match super::confirm::poll_confirm(&mut dialog.confirm, id, action) {
            super::confirm::ConfirmPoll::Pending => {
                self.popup = Some(Popup::Extensions(dialog));
                return Outcome::default();
            }
            super::confirm::ConfirmPoll::Answered(answered) => {
                close(root, answered.layer);
                root.focus_on(Some(dialog.layer));
                if let crate::ui::settings::schema::ConfirmKind::CatalogInstallConfirm { id } = &answered.kind {
                    if answered.answer == DialogAnswer::Confirm {
                        let _ = self.confirm_catalog_install(id);
                    } else {
                        self.cancel_catalog_install(id);
                    }
                }
                self.popup = Some(Popup::Extensions(dialog));
                self.refresh_extensions(root);
                return Outcome::default();
            }
            super::confirm::ConfirmPoll::Idle => {}
        }
        if let Some(answer) = dialog.answer(id, action) {
            if answer == DialogAnswer::Cancel || answer == DialogAnswer::Confirm {
                close(root, dialog.layer);
                return Outcome::default();
            }
            self.popup = Some(Popup::Extensions(dialog));
            return Outcome::default();
        }
        let clicked = action.downcast_ref::<Pressed>().is_some();
        let bound_action = if clicked {
            match dialog.bindings.get(&id) {
                Some(Binding::Button(action)) => Some(action.clone()),
                _ => None,
            }
        } else {
            None
        };
        self.popup = Some(Popup::Extensions(dialog));
        match bound_action {
            Some(Action::CatalogRefresh) => {
                let _ = self.refresh_catalog();
                self.refresh_extensions(root);
            }
            Some(Action::CatalogInstall(plugin_id)) => {
                let _ = self.install_catalog(&plugin_id);
                self.refresh_extensions(root);
            }
            Some(Action::ThemeInstall(theme_id)) => {
                if !self.activate_installed_theme(root, &theme_id) {
                    let _ = self.install_theme(&theme_id);
                }
                self.refresh_catalog_views(root);
            }
            Some(Action::PresetInstall(preset_id)) => {
                let _ = self.install_preset(&preset_id);
                self.refresh_extensions(root);
            }
            _ => {}
        }
        Outcome::default()
    }
}
