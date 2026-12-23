use masonry::core::BrushIndex;
use masonry::kurbo::Point;
use masonry::parley::Layout;

use super::super::markdown::{ACCENT, MUTED};
use super::super::resolve::Page;
use super::panel::PAD;
use super::{Drawing, Font, Item, Spec, link_hits};
use crate::ui::tokens::size;

/// Embedded page card for `![[note]]`: a clickable title and a short excerpt
/// rendered as a framed drawing. Clicking the title opens the linked note.
pub fn page(target: &str, page: &Page, available: f64, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Drawing {
    let inner = (available - PAD * 2.0).max(1.0);
    let title = make(&Spec { bold: true, wrap: Some(inner), ..Spec::plain(&page.title, Font::Editor, ACCENT) });
    let mut items = Vec::new();
    let mut hits = Vec::new();
    let title_h = f64::from(title.height());
    let title_text_h = title.lines().map(|line| line.text_range().end).max().unwrap_or(0).min(page.title.len());
    hits.extend(link_hits(&title, Point::new(PAD, PAD), &[(0..title_text_h, target.to_owned())]));
    items.push(Item::Text(Point::new(PAD, PAD), title, page.title.clone()));
    let height = if page.excerpt.is_empty() {
        PAD * 2.0 + title_h
    } else {
        let layout = make(&Spec { wrap: Some(inner), ..Spec::plain(&page.excerpt, Font::Editor, MUTED) });
        let h = f64::from(layout.height());
        items.push(Item::Text(Point::new(PAD, PAD + title_h + size::SPACE_4), layout, page.excerpt.clone()));
        PAD * 2.0 + title_h + size::SPACE_4 + h
    };
    Drawing { hits, ..Drawing::card(available, height, items) }
}
