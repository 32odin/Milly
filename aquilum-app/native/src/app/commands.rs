use masonry::app::RenderRoot;

use super::{App, Outcome};
use crate::ui::keymap::Command;

impl App {
    pub fn command(&mut self, root: &mut RenderRoot, command: Command) -> Option<Outcome> {
        let zoom = matches!(command, Command::ZoomIn | Command::ZoomOut | Command::ZoomReset);
        if zoom && self.reader_zoom(root, command) { return Some(Outcome::default()); }
        let settings_command = matches!(command, Command::OpenSettings | Command::FindSetting);
        if self.popup.is_some()
            && !zoom
            && command != Command::Back
            && !(settings_command && matches!(self.popup, Some(super::Popup::Settings { .. })))
        {
            return None;
        }
        let done = Outcome::default();
        Some(match command {
            Command::NewNote => Outcome { title: self.new_note(root), ..done },
            Command::NewTab => self.new_tab(root),
            Command::NewWindow => {
                self.show_workspaces(root, None);
                done
            }
            Command::CloseTab => self.close_active_tab(root),
            Command::ReopenTab => self.reopen_last_closed_tab(root),
            Command::CloseWindow => Outcome { window: Some(super::WindowCommand::Close), ..done },
            Command::NextWindow => self.cycle_window(1),
            Command::PreviousWindow => self.cycle_window(-1),
            Command::NextTab => self.cycle_tab(root, true),
            Command::PreviousTab => self.cycle_tab(root, false),
            Command::Back => self.back(root),
            Command::Forward => self.navigate(root, 1),
            Command::CommandPalette => {
                self.open_palette(root);
                done
            }
            Command::ShowShortcuts => {
                self.open_shortcuts(root);
                done
            }
            Command::QuickOpen => {
                self.open_search(root);
                done
            }
            Command::OpenFile => {
                self.open_file_dialog();
                done
            }
            Command::GotoAnything => {
                self.open_files(root);
                done
            }
            Command::ReplaceInFolder => {
                self.open_replace(root);
                done
            }
            Command::RecentFiles => {
                self.open_recent(root);
                done
            }
            Command::Templates => {
                self.open_templates(root);
                done
            }
            Command::FindInNote => {
                self.open_find(root);
                done
            }
            Command::OpenSettings | Command::FindSetting => {
                self.open_settings_search(root);
                done
            }
            Command::FocusMode => {
                self.toggle_focus_mode(root);
                done
            }
            Command::Dictate => {
                self.toggle_dictation(root, "клавиша");
                done
            }
            Command::DeleteFiles => {
                let targets = self.tree.selection();
                if targets.is_empty() {
                    return None;
                }
                self.confirm_delete(root, targets);
                done
            }
            Command::UndoFiles if self.undo_files(root) => done,
            Command::WideMode => {
                self.toggle_wide_mode(root);
                done
            }
            Command::ToggleSource => {
                self.toggle_source_mode(root);
                done
            }
            Command::ToggleReading => {
                self.toggle_reading_mode(root);
                done
            }
            Command::ZoomIn => Outcome { rescale: self.zoom(true), ..done },
            Command::ZoomOut => Outcome { rescale: self.zoom(false), ..done },
            Command::ZoomReset => Outcome { rescale: self.interface.set_scale(1.0), ..done },
            _ => return None,
        })
    }

    fn cycle_tab(&mut self, root: &mut RenderRoot, forward: bool) -> Outcome {
        let ids: Vec<_> = self.tabs.tabs().iter().map(|tab| tab.id).collect();
        if ids.is_empty() {
            return Outcome::default();
        }
        let current = ids.iter().position(|&id| id == self.tabs.active_id()).unwrap_or(0);
        let next = ids[crate::ui::keymap::cycle(current, ids.len(), forward)];
        if self.tabs.select(next) {
            self.show_active(root);
        }
        Outcome { title: true, ..Outcome::default() }
    }
}
