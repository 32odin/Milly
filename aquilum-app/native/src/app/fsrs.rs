//! Native handler for FSRS card review hits (API v13).

use masonry::app::RenderRoot;

use super::App;
use aquilum_core::fsrs::{Rating, review_document};

impl App {
    pub(in crate::app) fn card_review(
        &mut self,
        root: &mut RenderRoot,
        target: &str,
        rating: &str,
    ) {
        let Some(rating) = Rating::parse(rating) else {
            self.notify_error(root, format!("Invalid review rating: {rating}"));
            return;
        };
        let Some(path) = self.resolve_plugin_path(target, None) else {
            self.notify_error(root, format!("Card not found: {target}"));
            return;
        };
        if !aquilum_core::search::paths::is_markdown(&path) {
            self.notify_error(root, format!("Card is not a Markdown note: {target}"));
            return;
        }
        let today = aquilum_core::capture::date(aquilum_core::search::note_date::now());
        self.rewrite_note(root, &path, |text| {
            match review_document(text, rating, &today) {
                Ok(next) if next != text => Ok(Some((0..text.len(), next))),
                Ok(_) => Ok(None),
                Err(error) => Err(error),
            }
        });
    }
}
