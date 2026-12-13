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
            }
            Err(error) => report!("команда {id} не выполнена: {error}"),
        }
        Outcome::default()
    }
}
