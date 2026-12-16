use super::{Outcome, Session};
use crate::ui::editor::table::model::Range2;
use crate::ui::editor::table::view::TableView;
use milly_editor::table::{Move, down, next};

impl Session {
    pub fn select_all(&mut self, view: &TableView) {
        self.select(view, Range2 { top: 0, left: 0, bottom: view.model.rows() - 1, right: view.model.cols() - 1 });
    }

    pub fn next(&mut self, view: &TableView, back: bool) -> Outcome {
        self.apply_move(view, next(&view.model, self.active, back))
    }

    pub fn down(&mut self, view: &TableView) -> Outcome {
        self.apply_move(view, down(&view.model, self.active))
    }

    fn apply_move(&mut self, view: &TableView, step: Move) -> Outcome {
        match step {
            Move::Target(r, c) => {
                self.activate(view, r, c, None);
                Outcome::Repaint
            }
            Move::Append(col) => self.append_row(view, col),
            Move::None => Outcome::None,
        }
    }
}
