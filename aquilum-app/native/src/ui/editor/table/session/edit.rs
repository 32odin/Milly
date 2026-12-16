use super::{Outcome, Session};
use crate::ui::editor::table::view::TableView;

impl Session {
    pub fn clear_range(&mut self, view: &TableView) -> Outcome {
        match self.range {
            Some(range) => {
                let mut model = view.model.clone();
                model.clear(range);
                Outcome::Write(model)
            }
            None => Outcome::None,
        }
    }

    pub fn range_text(&self, view: &TableView) -> Option<String> {
        let range = self.range?;
        Some(milly_editor::table::range_text(&view.model, range))
    }
}
