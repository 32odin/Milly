//! Native handlers for the Inbox triage block hits (API v12).

use std::path::{Path, PathBuf};

use masonry::app::RenderRoot;

use super::super::file_ops;
use super::App;
use aquilum_core::files::gate;
use aquilum_core::history::Source;
use aquilum_core::text::content::read_string;

impl App {
    fn inbox_folder(&self, folder: &str) -> Option<PathBuf> {
        let root = self.tree.root()?;
        let folder = aquilum_core::inbox::normalize_folder(folder)?;
        Some(root.join(folder))
    }

    fn inbox_target(&self, target: &str) -> Option<PathBuf> {
        let path = self.resolve_plugin_path(target, None)?;
        aquilum_core::search::paths::is_markdown(&path).then_some(path)
    }

    fn numbered(path: &Path, index: usize) -> PathBuf {
        if index == 0 {
            return path.to_path_buf();
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (stem, extension) = match name.rfind('.') {
            Some(dot) => name.split_at(dot),
            None => (name.as_str(), ""),
        };
        path.with_file_name(format!("{stem} ({index}){extension}"))
    }

    pub(in crate::app) fn inbox_move(&mut self, root: &mut RenderRoot, target: &str, folder: &str) {
        let Some(source) = self.inbox_target(target) else {
            self.notify_error(root, format!("Note not found: {target}"));
            return;
        };
        let Some(destination) = self.inbox_folder(folder) else {
            self.notify_error(root, format!("Invalid destination folder: {folder}"));
            return;
        };
        if let Some(parent) = destination.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                self.fail(root, format!("{}: {error}", parent.display()));
                return;
            }
        }
        let created_folder = !destination.is_dir();
        if let Err(error) = std::fs::create_dir_all(&destination) {
            self.fail(root, format!("{}: {error}", destination.display()));
            return;
        }
        if created_folder {
            self.tree
                .paths_changed(root, std::slice::from_ref(&destination));
        }
        if source.parent() == Some(destination.as_path()) {
            return;
        }
        let file_name = source.file_name().map(PathBuf::from).unwrap_or_default();
        let desired = destination.join(file_name);
        let moved = file_ops::first_free(
            |index| Self::numbered(&desired, index),
            |candidate| gate::rename(&self.workspace.core, &source, candidate).map(|_| ()),
        );
        match moved {
            Ok(to) => {
                self.files_undo
                    .record(vec![file_ops::Step::Moved(source, to)]);
                if let Some(embeds) = &self.embeds {
                    embeds.forget_queries();
                }
            }
            Err(error) => self.fail(root, file_ops::error_text(&error)),
        }
    }

    pub(in crate::app) fn inbox_tag(&mut self, root: &mut RenderRoot, target: &str, tag: &str) {
        let Some(tag) = aquilum_core::inbox::normalize_tag(tag) else {
            self.notify_error(root, format!("Invalid tag: {tag}"));
            return;
        };
        let Some(path) = self.inbox_target(target) else {
            self.notify_error(root, format!("Note not found: {target}"));
            return;
        };
        let before = if self.shows(&path) {
            self.text.to_string()
        } else {
            match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(error) => {
                    self.fail(root, format!("{}: {error}", path.display()));
                    return;
                }
            }
        };
        let changed = self.change_note(root, &path, Source::Me, |content| {
            let len = content.byte_len();
            let text = read_string(content, 0..len).ok()?;
            aquilum_core::inbox::tag_note(&text, &tag)
        });
        if changed {
            self.files_undo
                .record(vec![file_ops::Step::Replaced(path, before)]);
            if let Some(embeds) = &self.embeds {
                embeds.forget_queries();
            }
        }
    }

    pub(in crate::app) fn inbox_new(&mut self, root: &mut RenderRoot, folder: &str) {
        let Some(folder) = self.inbox_folder(folder) else {
            self.notify_error(root, format!("Invalid destination folder: {folder}"));
            return;
        };
        if let Err(error) = std::fs::create_dir_all(&folder) {
            self.fail(root, format!("{}: {error}", folder.display()));
            return;
        }
        if !self.create_note_in(root, &folder) {
            self.fail(
                root,
                format!("Could not create a note in {}", folder.display()),
            );
        }
    }

    pub(in crate::app) fn inbox_undo(&mut self, root: &mut RenderRoot) {
        if !self.undo_files() {
            self.notify_info(root, "Nothing to undo.");
        } else if let Some(embeds) = &self.embeds {
            embeds.forget_queries();
        }
    }
}
