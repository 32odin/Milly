//! Optional Vim mode wiring (E5): `.milly/vimrc` loading and `:w/:q` commands.

use masonry::app::RenderRoot;

use super::{App, Outcome};
use milly_editor::vim::VimConfig;

impl App {
    pub(in crate::app) fn vim_config(&self) -> Option<VimConfig> {
        if !self.plugin_enabled("milly.vim") {
            return None;
        }
        let text = self
            .tree
            .root()
            .and_then(|root| std::fs::read_to_string(root.join(".milly").join("vimrc")).ok())
            .unwrap_or_default();
        Some(VimConfig::parse(&text))
    }

    pub(in crate::app) fn vim_command(&mut self, root: &mut RenderRoot, command: &str) -> Outcome {
        match command.trim() {
            "w" => {
                self.commit_note();
                Outcome::default()
            }
            "q" | "q!" => self.close_active_tab(root),
            "wq" => {
                self.commit_note();
                self.close_active_tab(root)
            }
            other => {
                self.notify_info(root, format!("Unsupported Vim command: {other}"));
                Outcome::default()
            }
        }
    }
}
