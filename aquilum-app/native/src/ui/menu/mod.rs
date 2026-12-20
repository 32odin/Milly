mod build;
mod grid;
mod item;
mod layer;
mod place;
mod shadow;
mod slider;
mod sub;
#[cfg(test)]
mod tests;

use masonry::peniko::Color;

use super::icons;

pub use layer::Menu;
pub use shadow::{box_shadow, shadow_reach};
pub use sub::{Submenu, Swatch};

#[derive(Debug)]
pub enum MenuChoice {
    Item(usize),
    Slide(usize, f64),
    Hover(usize),
    Sub(usize, usize),
    Dismissed,
    CloseSub,
    Next,
    Previous,
    Open,
}

/// Build menu entries from translated labels with their leading icons.
pub fn entries<'a>(labels: &'a [(String, icons::Icon)]) -> Vec<Entry<'a>> {
    labels.iter().map(|(label, icon)| Entry::new(label).icon(*icon)).collect()
}

#[derive(Clone, Copy)]
pub struct SliderEntry {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub label: &'a str,
    pub icon: Option<icons::Icon>,
    pub disabled: bool,
    pub divided: bool,
    pub shortcut: Option<&'a str>,
    pub checked: Option<bool>,
    pub swatch: Option<Color>,
    pub submenu: bool,
    pub slider: Option<SliderEntry>,
}

impl<'a> Entry<'a> {
    pub const fn new(label: &'a str) -> Self {
        Entry { label, icon: None, disabled: false, divided: false, shortcut: None, checked: None, swatch: None, submenu: false, slider: None }
    }

    pub fn icon(mut self, icon: impl Into<Option<icons::Icon>>) -> Self {
        self.icon = icon.into();
        self
    }

    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub const fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    pub const fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub const fn swatch(mut self, color: Color) -> Self {
        self.swatch = Some(color);
        self
    }

    /// Marks the row as a submenu entry (chevron and hover intent) whose
    /// target menu is opened by the host.
    pub const fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }

    /// Turns the row into an inline slider. Values are normalized to `0..=1`
    /// and shown as a percentage; dragging emits `MenuChoice::Slide`.
    pub const fn slider(mut self, value: f64, min: f64, max: f64, step: f64) -> Self {
        self.slider = Some(SliderEntry { value, min, max, step });
        self
    }
}
