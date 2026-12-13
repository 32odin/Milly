//! Running plugin commands from the UI.

use masonry::app::RenderRoot;

use super::{App, Outcome};

impl App {
    /// Run a command from the note actions menu by its index in
    /// [`App::plugin_menu`] and honour the note the plugin asks to open.
    pub(in crate::app) fn run_plugin_command(
        &mut self,
        root: &mut RenderRoot,
        index: usize,
    ) -> Outcome {
        let Some(id) = self.plugin_menu.get(index).cloned() else {
            return Outcome::default();
        };
        let Some(result) = self.plugin_host.run(&id) else {
            return Outcome::default();
        };
        match result {
            Ok(done) => {
                if let Some(message) = done.message {
                    report!("{message}");
                }
                if let Some(relative) = done.open
                    && let Some(scope) = self.plugin_host.vault_root()
                {
                    let title = self.open_at(root, scope.join(relative), false, None);
                    return Outcome {
                        title,
                        ..Outcome::default()
                    };
                }
                if let Some(scene) = done.scene {
                    self.open_plugin_scene(root, scene);
                }
            }
            Err(error) => report!("команда {id} не выполнена: {error}"),
        }
        Outcome::default()
    }

    /// Show a scene a plugin command returned. Plugins never touch Masonry:
    /// the neutral display list is painted by [`crate::ui::plugin_view`].
    pub(in crate::app) fn open_plugin_scene(
        &mut self,
        root: &mut RenderRoot,
        scene: milly_api::Scene,
    ) {
        let view = crate::ui::plugin_view::PluginView::new(scene);
        self.show_layer(root, view, masonry::kurbo::Point::ORIGIN, |layer| {
            super::Popup::PluginView { layer }
        });
    }
}
