use aquilum_core::text::matcher::{IGNORE_CASE, Matcher};
use masonry::core::{NewWidget, Widget, WidgetId};
use masonry::kurbo::{Rect, Size};
use masonry::peniko::Color;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;

use super::item::{Kind, MenuItem};
use super::layer::Search;
use super::slider::MenuSlider;
use super::sub::{Sub, Submenu, panel, searched};
use super::{Entry, Menu, SliderEntry, icons};
use crate::ui::handle::Handle;
use crate::ui::scroll::ScrollArea;
use crate::ui::tokens::size;
use crate::ui::widgets::Rule;

const DIVIDER: f64 = size::BORDER_1 + 2.0 * size::SPACE_4;

/// Top edge of row `at` inside the menu list, including panel padding and the
/// dividers declared before that row.
fn row_top(rows: &[Row], at: usize) -> f64 {
    let mut y = size::PADDING_2XS;
    for (index, row) in rows.iter().enumerate() {
        if index > 0 && row.divided {
            y += DIVIDER + size::GAP_XS;
        }
        if index == at {
            return y;
        }
        y += MenuItem::height() + size::GAP_XS;
    }
    y
}

pub(super) struct Row {
    pub(super) label: String,
    icon: Option<icons::Icon>,
    disabled: bool,
    divided: bool,
    shortcut: Option<String>,
    checked: Option<bool>,
    swatch: Option<Color>,
    submenu: bool,
    slider: Option<SliderEntry>,
}

impl Row {
    /// Keyboard-selectable rows skip disabled entries and sliders.
    pub(super) fn selectable(&self) -> bool {
        !self.disabled && self.slider.is_none()
    }
}

pub(super) fn lay<'a>(rows: &'a [Row], order: &'a [usize], query: &str, checked: Option<usize>, current: Option<usize>, kind: impl Fn(usize) -> Kind + 'a) -> impl Iterator<Item = (bool, NewWidget<dyn Widget>)> + 'a {
    let matcher = Matcher::new(query.trim(), IGNORE_CASE);
    let checkable = checked.is_some() || rows.iter().any(|row| row.checked.is_some());
    order.iter().enumerate().map(move |(at, &index)| {
        let row = &rows[index];
        let item = match row.slider {
            Some(slider) => MenuSlider::new(index, &row.label, slider.value, slider.min, slider.max, slider.step, row.disabled).erased(),
            None => {
                let selected = row.checked.unwrap_or(checked == Some(index));
                let mut item = MenuItem::new(index, &row.label, row.icon, row.disabled, selected, checkable, kind(index), row.shortcut.as_deref(), row.swatch);
                item.set_initial_current(current == Some(at));
                item.found = (!matcher.is_empty()).then(|| matcher.first(&row.label)).flatten();
                NewWidget::new(item).erased()
            }
        };
        (matcher.is_empty() && at > 0 && row.divided, item)
    })
}

impl Menu {
    pub fn new(label: &str, items: &[&str]) -> NewWidget<Self> {
        Self::build(label, &plain_entries(items), None, None, &[], None, "")
    }

    pub fn entries(label: &str, entries: &[Entry<'_>]) -> NewWidget<Self> {
        Self::build(label, entries, None, None, &[], None, "")
    }

    pub fn searchable(label: &str, entries: &[Entry<'_>], hint: &str) -> NewWidget<Self> {
        Self::build(label, entries, None, None, &[], Some(hint), "")
    }

    pub fn with_submenus(label: &str, entries: &[Entry<'_>], subs: &[Submenu<'_>]) -> NewWidget<Self> {
        Self::build(label, entries, None, None, subs, None, "")
    }

    pub fn list(label: &str, items: &[&str], checked: usize, trigger: Rect) -> NewWidget<Self> {
        let mut menu = Self::build(label, &plain_entries(items), Some(checked), Some(trigger.width()), &[], None, "");
        menu.widget.max_height = size::MENU_LIST_MAX_HEIGHT;
        menu.widget.cap = size::MENU_LIST_MAX_HEIGHT;
        menu.widget.exclude = Some(trigger);
        menu
    }

    pub fn holding(mut menu: NewWidget<Self>, focused: WidgetId) -> NewWidget<Self> {
        menu.widget.holds = Some(focused);
        menu
    }

    /// Keeps focus on `focused` while clicking menu rows, but still dismisses
    /// the menu when the pointer goes down outside it.
    pub fn holding_dismissible(mut menu: NewWidget<Self>, focused: WidgetId) -> NewWidget<Self> {
        menu.widget.holds = Some(focused);
        menu.widget.dismissible = true;
        menu
    }

    pub fn offered(label: &str, items: &[&str], query: &str, focused: WidgetId) -> NewWidget<Self> {
        let entries = plain_entries(items);
        Self::offered_entries(label, &entries, query, focused)
    }

    pub fn offered_entries(label: &str, entries: &[Entry<'_>], query: &str, focused: WidgetId) -> NewWidget<Self> {
        let mut menu = Self::holding(Self::build(label, entries, None, None, &[], None, query), focused);
        let height = if entries.iter().any(|entry| entry.swatch.is_some()) { size::HIGHLIGHT_MENU_MAX_HEIGHT } else { size::SUGGEST_MAX_HEIGHT };
        menu.widget.max_width = size::SUGGEST_MAX_WIDTH;
        menu.widget.max_height = height;
        menu.widget.cap = height;
        menu
    }

    pub fn dropdown(label: &str, items: &[&str], checked: usize, trigger: Rect, window: Size, width: f64) -> NewWidget<Self> {
        let mut menu = Self::list(label, items, checked, trigger);
        menu.widget.width = Some(width);
        menu.widget.max_width = width;
        menu.widget.max_height = (window.height - Self::dropdown_origin(trigger, window, width).y - size::SPACE_8).max(MenuItem::height());
        menu
    }

    fn build(label: &str, items: &[Entry<'_>], checked: Option<usize>, width: Option<f64>, subs: &[Submenu<'_>], hint: Option<&str>, query: &str) -> NewWidget<Self> {
        let rows: Vec<Row> = items
            .iter()
            .map(|item| Row {
                label: item.label.to_owned(),
                icon: item.icon,
                disabled: item.disabled,
                divided: item.divided,
                shortcut: item.shortcut.map(str::to_owned),
                checked: item.checked,
                swatch: item.swatch,
                submenu: item.submenu,
                slider: item.slider,
            })
            .collect();
        let enabled: Vec<usize> = rows.iter().enumerate().filter(|(_, row)| !row.disabled && row.slider.is_none()).map(|(index, _)| index).collect();
        let order: Vec<usize> = (0..rows.len()).collect();
        let kind = |index: usize| {
            if rows[index].submenu {
                Kind::Disclosure
            } else if subs.iter().any(|sub| sub.at == index) {
                Kind::Parent
            } else if subs.is_empty() {
                Kind::Plain
            } else {
                Kind::Watched
            }
        };
        let selectable: Vec<usize> = order.iter().enumerate().filter(|&(_, &index)| rows[index].selectable()).map(|(position, _)| position).collect();
        let initial = hint.map(|_| selectable.first().copied().unwrap_or(0));
        let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
        for (divided, item) in lay(&rows, &order, query, checked, initial, kind) {
            if divided {
                column = column.with_fixed(Rule::separator());
            }
            column = column.with_fixed(item);
        }
        let sub_tops: Vec<f64> = subs.iter().map(|sub| row_top(&rows, sub.at)).collect();
        let scroll = NewWidget::new(ScrollArea::new(panel(column)));
        let list = Handle::of(&scroll);
        let (child, search) = match hint {
            Some(hint) => {
                let (child, placeholder, field) = searched(hint, scroll);
                (child.erased(), Some(Search { placeholder, field, rows, shown: order, selectable, current: 0 }))
            }
            None => (scroll.erased(), None),
        };
        NewWidget::new(Menu {
            child: child.to_pod(),
            list,
            label: label.to_owned(),
            width,
            max_width: f64::INFINITY,
            max_height: f64::INFINITY,
            exclude: None,
            room: Rect::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY),
            trigger: None,
            natural: 0.0,
            cap: f64::INFINITY,
            subs: subs.iter().zip(sub_tops).map(|(sub, top)| Sub::new(sub, top)).collect(),
            main: Size::ZERO,
            holds: None,
            dismissible: false,
            search,
            enabled,
            current: None,
        })
    }
}

fn plain_entries<'a>(items: &[&'a str]) -> Vec<Entry<'a>> {
    items.iter().map(|&label| Entry::new(label)).collect()
}
