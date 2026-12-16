use super::model::Range2;
use super::session::{Outcome, Session};
use super::view::TableView;
use milly_editor::table as ops;

pub use milly_editor::table::Command;

pub trait CommandUi {
    fn icon(self) -> crate::ui::icons::Icon;
    fn label_key(self) -> &'static str;
}

impl CommandUi for Command {
    fn icon(self) -> crate::ui::icons::Icon {
        use crate::ui::icons;
        match self {
            Command::Copy => icons::COPY,
            Command::Merge => icons::TABLE_MERGE,
            Command::Unmerge => icons::TABLE_SPLIT,
            Command::AlignLeft => icons::ALIGN_LEFT,
            Command::AlignCenter => icons::ALIGN_CENTER,
            Command::AlignRight => icons::ALIGN_RIGHT,
            Command::DeleteRow => icons::ROWS,
            Command::DeleteColumn => icons::COLUMNS,
            Command::DeleteTable => icons::TRASH,
        }
    }

    fn label_key(self) -> &'static str {
        match self {
            Command::Copy => "editor.table.copy",
            Command::Merge => "editor.table.merge",
            Command::Unmerge => "editor.table.unmerge",
            Command::AlignLeft => "editor.table.alignLeft",
            Command::AlignCenter => "editor.table.alignCenter",
            Command::AlignRight => "editor.table.alignRight",
            Command::DeleteRow => "editor.table.deleteRow",
            Command::DeleteColumn => "editor.table.deleteColumn",
            Command::DeleteTable => "editor.table.deleteTable",
        }
    }
}

impl Session {
    pub fn context(&mut self, view: &TableView, r: usize, c: usize) -> Vec<(Command, bool)> {
        if !self.range.is_some_and(|g| g.contains(r, c)) {
            let (r, c) = view.model.anchor(r, c);
            self.active = None;
            self.range = Some(view.model.region(r, c));
        }
        self.menu_cell = Some((r, c));
        let range = self.range.unwrap_or(Range2::cell(r, c));
        ops::command_context(&view.model, range, (r, c))
    }

    pub fn run(&mut self, view: &TableView, command: Command) -> Outcome {
        let Some((r, c)) = self.menu_cell.take() else { return Outcome::None };
        match ops::apply_command(&view.model, self.range, (r, c), command) {
            ops::Applied::None => Outcome::None,
            ops::Applied::Copy(text) => Outcome::Copy(text),
            ops::Applied::Remove => Outcome::Remove,
            ops::Applied::Written { model, cell, caret } => {
                self.enter(cell, (caret, caret));
                Outcome::Write(model)
            }
        }
    }
}
