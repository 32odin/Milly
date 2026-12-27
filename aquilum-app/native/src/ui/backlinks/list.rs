use masonry::core::{NewWidget, Widget, WidgetId};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;

use super::{heading_label, heading_row, notice};
use crate::i18n::t;
use crate::links::{Listing, MentionEdit, Method, Mode, Target};
use crate::ui::icons;
use crate::ui::scroll::{HScroll, ScrollArea};
use crate::ui::style;
use crate::ui::tokens::size;
use crate::ui::widgets::{Caption, Chip, DocumentItem, IconButton, spaced};

pub struct Body {
    pub items: Vec<(WidgetId, Target, Vec<String>)>,
    pub chips: Vec<(WidgetId, Method)>,
    pub converts: Vec<(WidgetId, MentionEdit)>,
}

pub fn body(mode: Mode, methods: &[Method], method: Method, listing: Option<&Listing>, loading: bool) -> (NewWidget<dyn Widget>, Body) {
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let mut chips = Vec::new();
    if mode == Mode::Analysis {
        let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
        for &m in methods {
            let chip = Chip::new(&m.label(), m == method);
            chips.push((chip.id(), m));
            row = row.with_fixed(chip);
        }
        let row = spaced(row, size::SPACE_6, size::SPACE_8).with_class(style::SIDEBAR);
        column = column.with_fixed(HScroll::new(row.erased()));
    }
    let mut items = Vec::new();
    let mut converts = Vec::new();
    let graph = mode == Mode::Analysis && method != Method::Wikixiv;
    let heading = match (mode, method) {
        (Mode::Analysis, Method::Wikixiv) => t("wikixiv.heading"),
        (Mode::Analysis, _) => t("analysis.noteColumn"),
        (Mode::Backlinks, _) => t("backlinks.mentionsTitle"),
        (Mode::Outgoing, _) => t("backlinks.outgoingTitle"),
        (Mode::History, _) => t("history.title"),
        (Mode::Path, _) => t("backlinks.pathTitle"),
        (Mode::Bookmarks, _) => t("backlinks.bookmarksTitle"),
        (Mode::Tags, _) => t("backlinks.tagsTitle"),
        (Mode::Figures, _) => t("backlinks.figuresTitle"),
        (Mode::Outline, _) => t("backlinks.outlineTab"),
        (Mode::Footnotes, _) => t("backlinks.footnotesTitle"),
        (Mode::Properties, _) => t("properties.title"),
        (Mode::Git, _) => t("git.title"),
    };
    let head = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    let head = if graph {
        head.with_fixed(heading_label(&heading)).with(NewWidget::new(Caption::trailing(&t("analysis.scoreColumn"), |t| t.text_tertiary)), 1.0)
    } else {
        head.with(heading_label(&heading), 1.0)
    };
    if let Some(listing) = listing {
        let mut list = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(heading_row(head));
        if mode == Mode::Backlinks {
            if listing.items.is_empty() && listing.mentions.is_empty() {
                if let Some(text) = &listing.notice {
                    list = list.with_fixed(notice(text));
                }
            } else {
                for item in &listing.items {
                    let widget = DocumentItem::new(&item.title, item.counter.clone());
                    items.push((widget.id(), item.target.clone(), item.reasons.clone()));
                    list = list.with_fixed(widget);
                }
                if !listing.mentions.is_empty() {
                    let unlinked = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(heading_label(&t("backlinks.unlinkedTitle")), 1.0);
                    list = list.with_fixed(heading_row(unlinked));
                    for mention in &listing.mentions {
                        let document = DocumentItem::new(&mention.title, None);
                        let row_id = document.id();
                        let convert = NewWidget::new(IconButton::new(icons::LINK, t("backlinks.convertMention")));
                        converts.push((convert.id(), mention.edit.clone()));
                        items.push((row_id, mention.target.clone(), Vec::new()));
                        let row = NewWidget::new(
                            Flex::row()
                                .cross_axis_alignment(CrossAxisAlignment::Center)
                                .with(document, 1.0)
                                .with_fixed(convert),
                        );
                        list = list.with_fixed(row);
                    }
                }
            }
        } else {
            if let Some(text) = &listing.notice {
                list = list.with_fixed(notice(text));
            }
            for item in &listing.items {
                let widget = match mode {
                    Mode::Outline => DocumentItem::heading(&item.title, item.depth, item.level.unwrap_or(1)),
                    _ => DocumentItem::new(&item.title, item.counter.clone()),
                };
                items.push((widget.id(), item.target.clone(), item.reasons.clone()));
                list = list.with_fixed(widget);
            }
        }
        let gap = if mode == Mode::Outline { 0.0 } else { size::SPACE_2 };
        let list = spaced(list, gap, size::SPACE_8);
        column = column.with(NewWidget::new(ScrollArea::new(list)), 1.0);
    } else if loading {
        let list = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(heading_row(head))
            .with_fixed(notice(&t("backlinks.loading")));
        column = column.with(NewWidget::new(ScrollArea::new(NewWidget::new(list))), 1.0);
    }
    (NewWidget::new(column).erased(), Body { items, chips, converts })
}
