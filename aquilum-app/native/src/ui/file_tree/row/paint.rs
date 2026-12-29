use masonry::core::{PaintCtx, render_text};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Point, Rect, RoundedRect};

use crate::ui::file_tree::model::Row;
use crate::ui::tokens::{number, size};
use crate::ui::{icons, palette, text, theme};

#[derive(Default)]
pub struct Texts {
    name: text::Line,
    count: text::Line,
}

impl Texts {
    pub fn clear(&mut self) {
        self.name.clear();
        self.count.clear();
    }
}

#[derive(Clone, Copy, Default)]
pub struct Look {
    pub hovered: bool,
    pub drop_over: bool,
    pub focused: bool,
}

pub fn icon_x(depth: usize) -> f64 {
    size::SIDEBAR_ITEM_PADDING + depth as f64 * size::SIDEBAR_TREE_INDENT
}

fn slot() -> f64 {
    size::SIDEBAR_ICON_SIZE + size::SIDEBAR_ITEM_GAP
}

pub fn text_x(row: &Row) -> f64 {
    icon_x(row.depth) + slot() * if row.folder || row.icon.is_some() { 2.0 } else { 1.0 }
}

fn row_icon(row: &Row) -> Option<icons::Icon> {
    row.icon
        .and_then(icons::Icon::find)
        .or_else(|| row.folder.then(|| if row.expanded { icons::FOLDER_OPEN } else { icons::FOLDER }))
}

fn glyph(painter: &mut Painter<'_>, icon: icons::Icon, x: f64, top: f64, color: masonry::peniko::Color) {
    let glyph = size::ICON_S_SIZE;
    let inset = (size::SIDEBAR_ICON_SIZE - glyph) / 2.0;
    icon.draw(painter, Point::new(x + inset, top + inset), glyph, number::ICON_S_STROKE, color);
}

pub fn paint(ctx: &mut PaintCtx<'_>, painter: &mut Painter<'_>, bounds: Rect, row: &Row, look: Look, texts: &mut Texts) {
    let t = theme::current();
    let Look { hovered, drop_over, focused } = look;

    let background = if row.selected || row.active {
        Some(crate::ui::widgets::row_fill(false, true))
    } else if hovered || drop_over {
        Some(crate::ui::widgets::row_fill(true, false))
    } else {
        None
    };
    if let Some(color) = background {
        painter.fill(RoundedRect::from_rect(bounds, size::SIDEBAR_ITEM_RADIUS), color).draw();
    }
    if drop_over {
        let ring = crate::ui::style::inside_border(bounds, size::SIDEBAR_ITEM_RADIUS);
        painter.stroke(&ring, &masonry::kurbo::Stroke::new(size::BORDER_1), t.border_accent).draw();
    }
    if focused {
        crate::ui::widgets::focus_ring(painter, bounds, size::SIDEBAR_ITEM_RADIUS);
    }

    for &guide in &row.guides {
        let x = bounds.x0 + size::SIDEBAR_ITEM_PADDING + guide as f64 * size::SIDEBAR_TREE_INDENT + size::SIDEBAR_ICON_SIZE / 2.0;
        painter.fill(Rect::new(x, bounds.y0, x + 1.0, bounds.y1), t.sidebar_tree_guide).draw();
    }

    let tint = row.color.and_then(|name| palette::color(name, &t));
    let icon_color = if row.selected {
        t.icon_primary
    } else if hovered || row.active {
        t.sidebar_icon_hover
    } else {
        t.sidebar_icon
    };
    let style = text::Style::ui(size::SIDEBAR_ICON_SIZE);
    let top = bounds.y0 + ((bounds.height() - style.line_height) / 2.0).max(0.0);
    let icon_top = bounds.y0 + ((bounds.height() - size::SIDEBAR_ICON_SIZE) / 2.0).max(0.0);
    let x = bounds.x0 + icon_x(row.depth);
    if row.folder {
        glyph(painter, if row.expanded { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT }, x, icon_top, icon_color);
    }
    if let Some(icon) = row_icon(row) {
        glyph(painter, icon, x + slot(), icon_top, tint.unwrap_or(icon_color));
    }

    let mut available = (bounds.width() - text_x(row) - size::SIDEBAR_ITEM_PADDING).max(0.0);
    let mut right = bounds.x1 - size::SIDEBAR_ITEM_PADDING;
    if row.conflict {
        let glyph = size::ICON_XS_SIZE;
        icons::TRIANGLE_ALERT.draw(painter, Point::new(right - glyph, bounds.center().y - glyph / 2.0), glyph, number::ICON_XS_STROKE, t.icon_warning);
        right -= glyph + size::SPACE_4;
        available = (available - glyph - size::SPACE_4).max(0.0);
    }
    if row.open {
        crate::ui::widgets::open_dot::paint(painter, Point::new(right - crate::ui::widgets::open_dot::HALO_RADIUS, bounds.center().y));
        right -= crate::ui::widgets::open_dot::RESERVE;
        available = (available - crate::ui::widgets::open_dot::RESERVE).max(0.0);
    }
    if let Some(items) = row.items {
        let layout = texts.count.layout(ctx, &items.to_string(), available, style);
        let width = f64::from(layout.width());
        let origin = Affine::translate((right - width, top));
        render_text(painter, origin, layout, &[t.text_tertiary.into()], true);
        available = (available - width - size::SPACE_6).max(0.0);
    }
    let text_color = tint.unwrap_or(if row.selected { t.text_primary } else { t.sidebar_text });
    let layout = texts.name.layout(ctx, &row.name, available, style);
    let origin = Point::new(bounds.x0 + text_x(row), top);
    text::paint_marks(painter, layout, &row.marks, origin);
    render_text(painter, Affine::translate(origin.to_vec2()), layout, &[text_color.into()], true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(folder: bool, expanded: bool, icon: Option<&'static str>) -> Row {
        Row {
            path: Default::default(),
            name: "name".into(),
            folder,
            depth: 1,
            expanded,
            color: None,
            icon,
            items: None,
            guides: Vec::new(),
            marks: Vec::new(),
            active: false,
            selected: false,
            open: false,
            conflict: false,
        }
    }

    #[test]
    fn folders_keep_a_folder_icon_slot_by_default() {
        let one = icon_x(1) + slot();
        let two = icon_x(1) + slot() * 2.0;
        assert_eq!(text_x(&row(false, false, None)), one);
        assert_eq!(text_x(&row(true, false, None)), two, "folders always reserve an icon slot");
        assert_eq!(text_x(&row(true, true, Some("star"))), two);
        assert_eq!(text_x(&row(false, false, Some("star"))), two);
        assert!(row_icon(&row(true, false, None)).is_some());
        assert!(row_icon(&row(true, true, Some("star"))).is_some());
        assert!(row_icon(&row(false, false, None)).is_none());
    }
}
