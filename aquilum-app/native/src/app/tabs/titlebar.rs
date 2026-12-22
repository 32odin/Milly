use masonry::app::RenderRoot;
use masonry::kurbo::{Point, Rect};
use uuid::Uuid;

use super::super::{App, MenuCommand, Outcome, Popup, WindowCommand};
use crate::i18n::t;
use crate::ui::icons;
use crate::ui::menu::Menu;
use crate::ui::titlebar::{TitlebarAction, WindowButton};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::app) enum TabCommand {
    Close,
    CloseSelected,
    CloseOthers,
    Reopen,
}

impl TabCommand {
    pub(in crate::app) fn label(self) -> (String, icons::Icon) {
        match self {
            Self::Close => (t("tabs.close"), icons::X),
            Self::CloseSelected => (t("tabs.closeSelected"), icons::X),
            Self::CloseOthers => (t("tabs.closeOthers"), icons::X),
            Self::Reopen => (t("tabs.reopenClosed"), icons::HISTORY),
        }
    }
}

impl App {
    pub(in crate::app) fn on_titlebar(&mut self, root: &mut RenderRoot, action: &TitlebarAction) -> Outcome {
        if self.renaming_tab.is_some() {
            self.finish_tab_rename(root, None);
        }
        let window = |command| Outcome { window: Some(command), ..Outcome::default() };
        match action {
            TitlebarAction::Menu(id, at) => {
                let path = self.tabs.tabs().iter().find(|t| t.id == *id).and_then(|t| t.path().map(ToOwned::to_owned));
                if !self.tabs.tabs().iter().any(|t| t.id == *id) {
                    return Outcome::default();
                }
                if self.tabs.ensure_selected(*id) {
                    self.refresh_tabs(root);
                }
                if let Some(path) = path {
                    self.open_file_menu(root, vec![path.clone()], path, false, *at, Some(*id));
                } else {
                    self.open_tab_menu(root, *id, *at);
                }
                Outcome::default()
            }
            TitlebarAction::Reorder(from, to) => {
                if self.tabs.reorder(*from, *to) {
                    self.refresh_tabs(root);
                }
                Outcome::default()
            }
            TitlebarAction::Select(id) => {
                let previous = self.tabs.active_id();
                let changed = self.tabs.plain_click(*id);
                if previous != self.tabs.active_id() {
                    self.show_active(root);
                } else if changed {
                    self.refresh_tabs(root);
                }
                Outcome { title: true, ..Outcome::default() }
            }
            TitlebarAction::Toggle(id) => {
                if self.tabs.toggle_selected(*id) {
                    self.refresh_tabs(root);
                }
                Outcome { title: true, ..Outcome::default() }
            }
            TitlebarAction::Extend(id) => {
                if self.tabs.extend_selection(*id) {
                    self.refresh_tabs(root);
                }
                Outcome { title: true, ..Outcome::default() }
            }
            TitlebarAction::Close(id) => {
                self.tabs.close(*id);
                self.show_active(root);
                Outcome { title: true, ..Outcome::default() }
            }
            TitlebarAction::Drag => window(WindowCommand::Drag),
            TitlebarAction::ToggleMaximize => window(WindowCommand::ToggleMaximize),
            TitlebarAction::Minimize => window(WindowCommand::Minimize),
            TitlebarAction::CloseWindow => window(WindowCommand::Close),
        }
    }

    fn open_tab_menu(&mut self, root: &mut RenderRoot, id: Uuid, at: Point) {
        let commands = [TabCommand::Close, TabCommand::CloseSelected, TabCommand::CloseOthers, TabCommand::Reopen];
        let labels: Vec<(String, icons::Icon)> = commands.iter().map(|command| command.label()).collect();
        let shortcut = crate::ui::keymap::label(
            crate::ui::keymap::Scope::Global,
            crate::ui::keymap::Command::ReopenTab,
        );
        let can_reopen = self.can_reopen_last_closed_tab();
        let disabled: Vec<bool> = (0..commands.len())
            .map(|index| index == 3 && !can_reopen)
            .collect();
        let divided: Vec<bool> = (0..commands.len()).map(|index| index == 3).collect();
        let items = super::super::file_menu::command_menu_entries(
            &labels,
            &disabled,
            &divided,
            Some((3, shortcut.as_str())),
        );
        let menu = Menu::with_submenus(&t("tabs.context"), &items, &[]);
        self.show_menu(root, menu, Rect::from_points(at, at), |layer| Popup::Menu {
            layer,
            commands: commands.into_iter().map(|command| MenuCommand::Tab(id, command)).collect(),
        });
    }

    pub(in crate::app) fn tab_command(&mut self, root: &mut RenderRoot, tab: Uuid, command: TabCommand) -> Outcome {
        match command {
            TabCommand::Close => {
                self.tabs.close(tab);
                self.show_active(root);
                Outcome { title: true, ..Outcome::default() }
            }
            TabCommand::CloseSelected => self.close_selected_tabs(root, tab),
            TabCommand::CloseOthers => self.close_other_tabs(root, tab),
            TabCommand::Reopen => self.reopen_last_closed_tab(root),
        }
    }

    pub(in crate::app) fn close_selected_tabs(&mut self, root: &mut RenderRoot, fallback: Uuid) -> Outcome {
        let mut ids = self.tabs.selected().to_vec();
        if ids.is_empty() {
            ids.push(fallback);
        }
        self.close_tabs(root, ids)
    }

    pub(in crate::app) fn close_other_tabs(&mut self, root: &mut RenderRoot, keep: Uuid) -> Outcome {
        let selected = self.tabs.selected().to_vec();
        let ids: Vec<Uuid> = self
            .tabs
            .tabs()
            .iter()
            .filter(|tab| tab.id != keep && !selected.contains(&tab.id))
            .map(|tab| tab.id)
            .collect();
        self.close_tabs(root, ids)
    }

    fn close_tabs(&mut self, root: &mut RenderRoot, ids: Vec<Uuid>) -> Outcome {
        if ids.is_empty() {
            return Outcome::default();
        }
        for id in ids {
            self.tabs.close(id);
        }
        self.tabs.clear_selection();
        self.show_active(root);
        Outcome { title: true, ..Outcome::default() }
    }

    pub fn set_maximized(&mut self, root: &mut RenderRoot, maximized: bool) {
        if self.maximized == maximized {
            return;
        }
        self.maximized = maximized;
        if let Some((_, button)) = self.controls {
            button.edit(root, |mut button| WindowButton::set_maximized(&mut button, maximized));
        }
    }
}
