use std::path::{Path, PathBuf};
use std::sync::Arc;

use aquilum_core::bases::Elsewhere;
use aquilum_core::files::document::read_text;
use aquilum_core::files::gate;
use aquilum_core::history::Source;
use aquilum_core::search::paths::is_markdown;
use aquilum_core::search::wiki::target::split;
use masonry::app::RenderRoot;

use crate::app::App;
use crate::app::tabs::open::Reveal;
use crate::links::{self, MentionEdit, Target};
use crate::system;

impl App {
    /// Open the source note at an unlinked mention and convert it into a wiki
    /// link as an undoable editor edit once the note is active.
    pub(in crate::app) fn convert_mention(&mut self, root: &mut RenderRoot, edit: MentionEdit) {
        let reveal = Reveal::At(edit.offset);
        let path = edit.path.clone();
        self.pending_mention = Some(edit);
        self.open_at(root, path, false, Some(reveal));
    }

    pub(in crate::app) fn finish_pending_mention(&mut self, root: &mut RenderRoot) {
        let Some(edit) = self.pending_mention.clone() else { return };
        if !self.shows(&edit.path) {
            return;
        }
        self.pending_mention = None;
        let current = self.text.to_string();
        if current.get(edit.range.clone()) != Some(edit.matched.as_str()) {
            return;
        }
        let change = (edit.range.clone(), edit.replacement.clone());
        if self.change_note(root, &edit.path, Source::Me, |_| Some(change.clone())) {
            self.request_panel(root);
        }
    }

    pub(in crate::app) fn open_target(&mut self, root: &mut RenderRoot, target: Target, new_tab: bool) -> bool {
        match target {
            Target::Note(path, offset) => self.open_at(root, path, new_tab, offset.map(Reveal::At)),
            Target::Url(url) if crate::links::reader::is_reader(&url) => {
                self.open_reader_link(root, &url);
                false
            }
            Target::Url(url) => {
                system::open_url(&url);
                false
            }
            Target::Wiki(raw) => self.open_wiki(root, &raw, new_tab),
            Target::Spot(spot) => {
                self.set_drawer(root, None);
                if self.panel_mode() == links::Mode::Outline {
                    self.jump_to_heading(root, spot, true);
                } else {
                    self.jump_to(root, spot, true);
                }
                false
            }
            Target::Tag(_) => false,
        }
    }

    /// Open a menu of notes carrying `tag`. The panel passes the clicked row's
    /// rectangle so the menu sits next to it.
    pub(in crate::app) fn open_tag_notes(
        &mut self,
        root: &mut RenderRoot,
        tag: &str,
        trigger: masonry::kurbo::Rect,
    ) {
        let Some(scope) = self
            .note_scope()
            .or_else(|| self.tree.root().map(Path::to_path_buf))
        else {
            report!("нет папки для поиска тега");
            return;
        };
        let mut notes: Vec<_> = milly_kernel::scan_notes(&scope)
            .into_iter()
            .filter(|note| {
                let body = read_text(&scope.join(&note.path)).unwrap_or_default();
                links::tag_matches(note, &body, tag)
            })
            .collect();
        notes.sort_by(|left, right| left.title.to_lowercase().cmp(&right.title.to_lowercase()));
        if notes.is_empty() {
            report!("нет заметок с тегом #{tag}");
            return;
        }
        self.tag_notes = notes
            .iter()
            .map(|note| scope.join(&note.path))
            .collect();
        let labels: Vec<String> = notes.into_iter().map(|note| note.title).collect();
        let entries: Vec<crate::ui::menu::Entry<'_>> = labels
            .iter()
            .enumerate()
            .map(|(index, label)| crate::ui::menu::Entry::new(label).icon(crate::ui::icons::FILE_TEXT).divided(index == 0))
            .collect();
        let menu = crate::ui::menu::Menu::entries(&format!("#{tag}"), &entries);
        let commands: Vec<crate::app::MenuCommand> = (0..labels.len())
            .map(crate::app::MenuCommand::TagNote)
            .collect();
        self.show_menu(root, menu, trigger, |layer| crate::app::Popup::Menu {
            layer,
            commands,
        });
    }

    pub(in crate::app) fn attachment_at(&self, base: &Path, name: &str) -> Option<PathBuf> {
        let name = crate::paths::percent_decode(name.trim());
        let direct = crate::vault_files::resolve(Some(base), &name).filter(|file| file.is_file() && !is_markdown(file));
        if direct.is_some() {
            return direct;
        }
        let near = self
            .note
            .as_ref()
            .and_then(|note| note.path.parent())
            .filter(|dir| dir.starts_with(base))
            .unwrap_or(base);
        aquilum_core::files::attachments::resolve_attachments_impl(base, near, vec![name])
            .into_iter()
            .next()
            .flatten()
            .map(|path| base.join(path))
            .filter(|file| file.is_file() && !is_markdown(file))
    }

    fn open_attached(&mut self, root: &mut RenderRoot, file: &Path, new_tab: bool) -> bool {
        if self.open_at(root, file.to_path_buf(), new_tab, None) {
            return true;
        }
        system::open(&file.to_string_lossy());
        false
    }

    /// Resolve a relative Markdown link against the note folder and vault
    /// attachments before treating it as an external URL.
    pub(in crate::app) fn open_relative_link(&mut self, root: &mut RenderRoot, target: &str, new_tab: bool) -> bool {
        let target = target.trim();
        if target.is_empty() || target.starts_with('#') || system::external_url(target).is_some() || crate::links::reader::is_reader(target) {
            return false;
        }
        let Some(base) = self.tree.root().map(Path::to_path_buf) else { return false };
        let decoded = crate::paths::percent_decode(target);
        let direct = self
            .note
            .as_ref()
            .and_then(|note| note.path.parent())
            .map(|dir| crate::paths::join(dir, &decoded))
            .filter(|file| file.is_file())
            .or_else(|| crate::vault_files::resolve(Some(&base), &decoded).filter(|file| file.is_file()));
        let Some(file) = direct.or_else(|| self.attachment_at(&base, &decoded)) else { return false };
        self.open_attached(root, &file, new_tab)
    }

    fn open_wiki(&mut self, root: &mut RenderRoot, raw: &str, new_tab: bool) -> bool {
        let target = split(raw);
        if target.note.is_empty()
            && let Some(anchor) = target.anchor
            && let Some(offset) = self.figure_offset(anchor)
        {
            self.jump_to(root, offset..offset, true);
            return false;
        }
        let Some(home) = self.tree.root().map(Path::to_path_buf) else { return false };
        let place = match self.workspace.core.elsewhere(raw) {
            None => Some((home.clone(), raw)),
            Some(Elsewhere::Base(base, inner)) => Some((base, inner)),
            Some(Elsewhere::Twins(_) | Elsewhere::Unknown(_)) => None,
        };
        if let Some((base, inner)) = &place {
            if let Some(file) = self.attachment_at(base, split(inner).note) {
                return self.open_attached(root, &file, new_tab);
            }
            if split(inner).note.is_empty() && *base != home {
                return self.switch_workspace(root, base.clone()).title;
            }
        }
        let Some(path) = self.wiki_note(root, &home, raw, place) else { return false };
        let offset = split(raw).anchor.and_then(|anchor| self.anchor_offset(&path, anchor));
        self.open_at(root, path, new_tab, offset.map(Reveal::At))
    }

    /// Byte offset of a labeled figure in the current note, for `[[#fig:name]]`.
    fn figure_offset(&self, label: &str) -> Option<usize> {
        let body = self.body().to_string();
        milly_content::FigureIndex::scan(&body)
            .entries()
            .iter()
            .find(|entry| entry.label.as_deref() == Some(label))
            .map(|entry| entry.offset)
    }

    fn wiki_note(&mut self, root: &mut RenderRoot, home: &Path, raw: &str, place: Option<(PathBuf, &str)>) -> Option<PathBuf> {
        let current = self.note.as_ref().map(|n| n.path.clone());
        if place.as_ref().is_some_and(|(_, inner)| split(inner).note.is_empty()) {
            return current;
        }
        let core = Arc::clone(&self.workspace.core);
        let source = current.unwrap_or_else(|| home.to_path_buf());
        if let Some(path) = core.resolve_wiki_link(home, &source, raw) {
            return Some(path);
        }
        let Some((base, inner)) = place else {
            self.show_workspaces(root, links::base_warning(&core, raw));
            return None;
        };
        let folder = if split(inner).note.contains(['/', '\\']) { base } else { crate::vault_files::notes_dir(&core, &base) };
        let path = links::linked_file_path(&folder, inner)?;
        self.create_linked_note(root, &path).then_some(path)
    }

    fn create_linked_note(&mut self, root: &mut RenderRoot, path: &Path) -> bool {
        if path.exists() {
            return true;
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(error) = gate::create(&self.workspace.core, path, &"", Source::Me, None) {
            report!("{} не создана: {error:?}", path.display());
            return false;
        }
        self.tree.paths_changed(root, std::slice::from_ref(&path.to_path_buf()));
        true
    }
}
