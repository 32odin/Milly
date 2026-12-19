use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, TimeZone};
use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{CornerRadius, Gap, Padding};
use masonry::widgets::Flex;

use super::{App, Outcome};
use crate::i18n::t;
use crate::ui::icons;
use crate::ui::note::EditorColumn;
use crate::ui::scroll::ScrollArea;
use crate::ui::search::empty_state_with;
use crate::ui::style;
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{DocumentItem, ItemAction, Label, Pressed, Scale, TextButton, Variant};

#[derive(Debug, Clone, PartialEq)]
struct FeedNote {
    path: PathBuf,
    label: String,
}

#[derive(Debug, Clone, PartialEq)]
struct FeedGroup {
    date: NaiveDate,
    notes: Vec<FeedNote>,
}

fn parse_date_stem(stem: &str) -> Option<NaiveDate> {
    let date = stem.get(..10)?;
    if stem.len() > 10 && !matches!(stem.as_bytes()[10], b'-' | b'_' | b' ' | b'.') {
        return None;
    }
    NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()
}

fn note_preview(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let line = crate::app::first_body_line(&text, true)?;
    let clean = line.trim_start_matches(['>', ' ', '\t']).trim();
    if clean.is_empty() {
        return None;
    }
    let mut shown: String = clean.chars().take(120).collect();
    if clean.chars().count() > 120 {
        shown.push('…');
    }
    Some(shown)
}

fn daily_groups(root: &Path, folder: &str) -> Vec<FeedGroup> {
    let mut groups: BTreeMap<NaiveDate, Vec<FeedNote>> = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(root.join(folder)) else {
        return Vec::new();
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("md")) {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let Some(date) = parse_date_stem(stem) else {
            continue;
        };
        let label = note_preview(&path).unwrap_or_else(|| {
            if stem.len() > 10 {
                stem[11..].trim().to_owned()
            } else {
                String::new()
            }
        });
        let label = if label.is_empty() { t("feed.emptyNote") } else { label };
        groups.entry(date).or_default().push(FeedNote { path, label });
    }
    groups
        .into_iter()
        .rev()
        .map(|(date, mut notes)| {
            notes.sort_by(|left, right| left.path.file_name().cmp(&right.path.file_name()));
            FeedGroup { date, notes }
        })
        .collect()
}

fn side_padding(top: f64, bottom: f64) -> Padding {
    Padding {
        left: Length::px(size::EDITOR_PADDING_X),
        right: Length::px(size::EDITOR_PADDING_X),
        top: Length::px(top),
        bottom: Length::px(bottom),
    }
}

fn date_heading(date: NaiveDate) -> String {
    let stamp = date
        .and_hms_opt(12, 0, 0)
        .and_then(|time| Local.from_local_datetime(&time).single())
        .map_or(0, |time| time.timestamp_millis().max(0) as u64);
    let long = crate::dates::day(stamp, true);
    if date == Local::now().date_naive() {
        format!("{} · {long}", t("feed.todayLabel"))
    } else {
        long
    }
}

impl App {
    pub(in crate::app) fn feed_active(&self) -> bool {
        self.tabs.active().is_feed()
    }

    pub(in crate::app) fn open_feed(&mut self, root: &mut RenderRoot) {
        if !self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) {
            return;
        }
        if !self.feed_active() {
            self.feed_back = Some(self.tabs.active_id());
        }
        self.tabs.open_feed();
        self.show_active(root);
    }

    /// The rail button toggles the feed: it opens/focuses one feed tab, or
    /// closes the active feed tab and returns to the previously active tab.
    pub(in crate::app) fn toggle_feed(&mut self, root: &mut RenderRoot) {
        if !self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) {
            return;
        }
        if self.feed_active() {
            let back = self.feed_back.take();
            self.tabs.close(self.tabs.active_id());
            if let Some(back) = back {
                self.tabs.select(back);
            }
            self.show_active(root);
            return;
        }
        self.open_feed(root);
    }

    pub(in crate::app) fn sync_feed_button(&self, root: &mut RenderRoot) {
        if let Some(button) = self.chrome.as_ref().and_then(|chrome| chrome.feed_button)
            && root.get_widget(button).is_some()
        {
            let active = self.feed_active();
            root.edit_widget(button, |mut widget| {
                crate::ui::widgets::IconButton::set_pressed(&mut widget.downcast(), active)
            });
        }
    }

    pub(in crate::app) fn show_feed(&mut self, root: &mut RenderRoot) {
        let Some(widget) = self.feed_widget() else { return };
        if let Some(chrome) = &self.chrome {
            chrome.feed_page.edit(root, |mut slot| crate::ui::widgets::Slot::set_child(&mut slot, widget));
        }
    }

    pub(in crate::app) fn release_feed(&mut self, root: &mut RenderRoot) {
        if self.feed_active() {
            return;
        }
        self.feed_rows.clear();
        self.feed_today.clear();
        if let Some(chrome) = &self.chrome {
            chrome.feed_page.edit(root, |mut slot| crate::ui::widgets::Slot::clear(&mut slot));
        }
    }

    pub(super) fn feed_widget(&mut self) -> Option<NewWidget<dyn Widget>> {
        self.feed_rows.clear();
        self.feed_today.clear();
        if !self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) || !self.feed_active() {
            return None;
        }
        let root = self.tree.root()?.to_path_buf();
        let groups = daily_groups(&root, &self.daily_notes_folder());
        let today = NewWidget::new(TextButton::new(t("feed.today"), Variant::Secondary).icon_before(icons::CALENDAR));
        self.feed_today.push(today.id());
        let head = Flex::row()
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with(
                NewWidget::new(
                    Flex::column()
                        .cross_axis_alignment(CrossAxisAlignment::Stretch)
                        .with_fixed(NewWidget::new(crate::ui::text::heading(&t("feed.title")).selectable()))
                        .with_fixed(NewWidget::new(Label::new(&t("feed.description"), |theme| theme.text_muted).scale(Scale::Small))),
                ),
                1.0,
            )
            .with_fixed(today);
        let head = NewWidget::new(head).with_props(
            PropertySet::new()
                .with(side_padding(size::SPACE_24, size::SPACE_12))
                .with(Gap::new(Length::px(size::SPACE_12))),
        );
        let body: NewWidget<dyn Widget> = if groups.is_empty() {
            let action = NewWidget::new(TextButton::new(t("feed.today"), Variant::Primary).icon_before(icons::CALENDAR));
            self.feed_today.push(action.id());
            let empty = empty_state_with(icons::CALENDAR, &t("feed.emptyTitle"), Some(&t("feed.emptyHint")), Some(action.erased()));
            NewWidget::new(ScrollArea::new(empty).fill(true)).erased()
        } else {
            let mut list = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
            for group in groups {
                let heading = NewWidget::new(
                    Label::new(&date_heading(group.date), |theme| theme.text_secondary)
                        .weight(number::FONT_WEIGHT_UI_STRONG as f32)
                        .scale(Scale::Small),
                );
                let heading = NewWidget::new(Flex::row().with(heading, 1.0)).with_props(PropertySet::new().with(Padding {
                    left: Length::px(size::SPACE_4),
                    right: Length::px(size::SPACE_4),
                    top: Length::px(size::SPACE_2),
                    bottom: Length::px(size::SPACE_2),
                }));
                let mut card = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(heading);
                for note in group.notes {
                    let item = DocumentItem::new(&note.label, None);
                    self.feed_rows.push((item.id(), note.path));
                    card = card.with_fixed(item);
                }
                let card = NewWidget::new(card).with_class(style::CARD).with_props(
                    PropertySet::new()
                        .with(CornerRadius { radius: Length::px(size::RADIUS_XL) })
                        .with(Padding::all(Length::px(size::SPACE_8)))
                        .with(Gap::new(Length::px(size::SPACE_2))),
                );
                list = list.with_fixed(card);
            }
            let list = NewWidget::new(list).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_12))));
            let content = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(list);
            let column = EditorColumn::new(NewWidget::new(content), 0.0, false, false);
            let wrapper = NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with(column, 1.0))
                .with_props(PropertySet::new().with(side_padding(size::SPACE_4, size::EDITOR_PADDING_Y)));
            NewWidget::new(ScrollArea::new(wrapper).fill(true).announcing()).erased()
        };
        let page = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(head).with(body, 1.0);
        Some(NewWidget::new(page).with_class(style::EDITOR).erased())
    }

    pub(super) fn on_feed_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Option<Outcome> {
        if self.feed_today.contains(&id) && action.downcast_ref::<Pressed>().is_some() {
            let _ = self.run_plugin_command_id(root, crate::plugins::DAILY_OPEN_COMMAND);
            return Some(Outcome::default());
        }
        if let Some(ItemAction::Open { .. }) = action.downcast_ref::<ItemAction>()
            && let Some((_, path)) = self.feed_rows.iter().find(|(row, _)| *row == id).cloned()
        {
            let opened = self.open_at(root, path, true, None);
            return Some(Outcome { title: opened, ..Outcome::default() });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_groups_filter_by_date_and_order_newest_first() {
        let dir = crate::test_dir::tempdir();
        let folder = dir.path().join("Daily notes");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("2026-12-17.md"), "# 2026-12-17\n\nВчерашняя запись").unwrap();
        std::fs::write(folder.join("2026-12-18.md"), "---\ntags: [daily]\n---\n# 2026-12-18\n\nСегодняшняя запись").unwrap();
        std::fs::write(folder.join("2026-12-18-work.md"), "Рабочая запись").unwrap();
        std::fs::write(folder.join("2026-12-18x.md"), "Не дата").unwrap();
        std::fs::write(folder.join("обычная.md"), "Не ежедневная").unwrap();
        let groups = daily_groups(dir.path(), "Daily notes");
        let dates: Vec<String> = groups.iter().map(|group| group.date.to_string()).collect();
        assert_eq!(dates, ["2026-12-18", "2026-12-17"]);
        let names: Vec<String> = groups[0]
            .notes
            .iter()
            .map(|note| note.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["2026-12-18-work.md", "2026-12-18.md"]);
        assert_eq!(groups[0].notes[1].label, "Сегодняшняя запись");
        assert_eq!(groups[0].notes[0].label, "Рабочая запись");
        assert_eq!(groups[1].notes[0].label, "Вчерашняя запись");
    }

    #[test]
    fn daily_groups_read_only_the_configured_folder() {
        let dir = crate::test_dir::tempdir();
        std::fs::write(dir.path().join("2026-12-16.md"), "в корне").unwrap();
        let folder = dir.path().join("Journal").join("2026");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("2026-12-18.md"), "во вложенной папке").unwrap();
        assert!(daily_groups(dir.path(), "Daily notes").is_empty());
        let groups = daily_groups(dir.path(), "Journal/2026");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].date.to_string(), "2026-12-18");
        assert_eq!(groups[0].notes[0].label, "во вложенной папке");
    }

    #[test]
    fn an_empty_daily_note_still_gets_a_label() {
        let dir = crate::test_dir::tempdir();
        let folder = dir.path().join("Daily notes");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("2026-12-18.md"), "# 2026-12-18\n").unwrap();
        let groups = daily_groups(dir.path(), "Daily notes");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].notes[0].label, t("feed.emptyNote"));
    }
}
