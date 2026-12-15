use std::sync::{Arc, Mutex};

use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::support::{TAG, command_key, editor_id, focused, named, press, selected, text, typing};
use crate::ui::editor::TextEditor;
use crate::ui::editor::resolve::{Book, Fetch, Grid, Media, Request, Resolver, Suggestions};
use milly_content::highlight::HighlightColor as C;

struct Probe(Mutex<Vec<Option<Suggestions>>>);

impl Resolver for Probe {
    fn dataview(&self, _query: &str) -> (Fetch<Grid>, u64) {
        (Fetch::Pending, 0)
    }
    fn media(&self, _source: &str, _wiki: bool) -> (Fetch<Media>, u64) {
        (Fetch::Pending, 0)
    }
    fn book(&self, _target: &str) -> (Fetch<Book>, u64) {
        (Fetch::Pending, 0)
    }
    fn request(&self, request: Request) {
        if let Request::Suggest(view) = request {
            self.0.lock().unwrap().push(view);
        }
    }
}

impl Probe {
    fn latest(&self) -> Option<Suggestions> {
        self.0.lock().unwrap().last().cloned().flatten()
    }
}

fn editor(source: &str) -> (masonry::app::RenderRoot, Arc<Probe>) {
    let probe = Arc::new(Probe(Mutex::new(Vec::new())));
    let resolver: Arc<dyn Resolver> = probe.clone();
    (
        focused(
            TextEditor::new(source)
                .markdown()
                .with_resolver(Some(resolver)),
            600,
            400,
        ),
        probe,
    )
}

fn select(root: &mut masonry::app::RenderRoot, start: usize, end: usize) {
    let id = editor_id(root);
    root.edit_widget(id, |mut w| {
        TextEditor::select_byte_range(&mut w.downcast(), start, end)
    });
    let _ = root.redraw();
}

fn caret(root: &masonry::app::RenderRoot) -> usize {
    root.get_widget_with_tag(TAG)
        .expect("editor")
        .inner()
        .caret_offset()
}

#[test]
fn an_empty_pair_opens_the_variant_menu_and_enter_inserts_the_theme_marker() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "==");
    assert_eq!(text(&root), "====");
    assert_eq!(caret(&root), 2, "the caret lands inside the empty pair");
    let view = probe.latest().expect("variant menu");
    assert_eq!(
        view.items,
        [
            "Default", "Red", "Orange", "Yellow", "Blue", "Green", "Purple"
        ]
    );
    assert_eq!(
        view.colors,
        vec![
            Some(C::Default),
            Some(C::Red),
            Some(C::Orange),
            Some(C::Yellow),
            Some(C::Blue),
            Some(C::Green),
            Some(C::Purple)
        ]
    );
    named(&mut root, NamedKey::ArrowDown);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "==🔴==");
    assert_eq!(caret(&root), 6);
    assert!(
        probe.latest().is_none(),
        "choosing a variant closes the menu"
    );
    typing(&mut root, "text");
    assert_eq!(text(&root), "==🔴text==");
}

#[test]
fn escape_leaves_the_default_pair_and_selection_alone() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "==");
    named(&mut root, NamedKey::Escape);
    assert_eq!(text(&root), "====");
    assert_eq!(caret(&root), 2);
    assert!(probe.latest().is_none());

    let (mut root, probe) = editor("text");
    select(&mut root, 0, 4);
    typing(&mut root, "==");
    assert_eq!(text(&root), "==text==");
    assert_eq!(selected(&root), "text");
    assert!(probe.latest().is_some());
    named(&mut root, NamedKey::Escape);
    assert_eq!(text(&root), "==text==");
    assert_eq!(selected(&root), "text");
    assert!(probe.latest().is_none());
}

#[test]
fn typing_double_equals_over_a_selection_wraps_it_and_keeps_the_selection() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("text");
    select(&mut root, 0, 4);
    typing(&mut root, "==");
    assert_eq!(text(&root), "==text==");
    assert_eq!(selected(&root), "text");
    let view = probe.latest().expect("variant menu");
    assert_eq!(view.colors.len(), 7);
    named(&mut root, NamedKey::ArrowDown);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "==🔴text==");
    assert_eq!(
        selected(&root),
        "text",
        "choosing a color must not replace the selected text"
    );
    assert!(probe.latest().is_none());
}

#[test]
fn brace_completion_filters_color_aliases_and_closes_the_brace() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "==");
    typing(&mut root, "{");
    assert_eq!(text(&root), "=={==");
    assert_eq!(caret(&root), 3);
    let view = probe.latest().expect("brace menu");
    assert_eq!(view.colors.len(), 7);
    typing(&mut root, "re");
    assert_eq!(text(&root), "=={re==");
    let view = probe.latest().expect("filtered brace menu");
    assert_eq!(view.items, ["Red"]);
    assert_eq!(view.colors, vec![Some(C::Red)]);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={red}==");
    assert_eq!(caret(&root), 7);
    assert!(probe.latest().is_none());
    typing(&mut root, "text");
    assert_eq!(text(&root), "=={red}text==");
}

#[test]
fn brace_completion_accepts_russian_aliases_and_default() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "=={кр");
    let view = probe.latest().expect("russian brace menu");
    assert_eq!(view.colors, vec![Some(C::Red)]);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={red}==");

    let (mut root, probe) = editor("");
    typing(&mut root, "=={");
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={default}==");
    assert!(probe.latest().is_none());
}

#[test]
fn brace_completion_offers_and_accepts_custom_hex_colors() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "=={#12ab");
    assert!(probe.latest().is_none(), "partial hex is not offered");
    typing(&mut root, "3g");
    assert!(probe.latest().is_none(), "non-hex digit is not offered");

    let (mut root, probe) = editor("");
    typing(&mut root, "=={#12ab34");
    assert_eq!(text(&root), "=={#12ab34==");
    let view = probe.latest().expect("custom hex suggestion");
    assert_eq!(view.colors, vec![Some(C::Custom([0x12, 0xab, 0x34]))]);
    assert!(view.items.len() == 1 && view.items[0].starts_with("Custom color") && view.items[0].ends_with("#12ab34"), "{:?}", view.items);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={#12ab34}==");
    assert_eq!(caret(&root), 11);
    assert!(probe.latest().is_none());
    typing(&mut root, "text");
    assert_eq!(text(&root), "=={#12ab34}text==");

    let (mut root, probe) = editor("");
    typing(&mut root, "=={#A1B2C3");
    let view = probe.latest().expect("uppercase hex suggestion");
    assert_eq!(view.colors, vec![Some(C::Custom([0xa1, 0xb2, 0xc3]))]);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={#a1b2c3}==");

    let (mut root, probe) = editor("");
    typing(&mut root, "=={#12ab34");
    named(&mut root, NamedKey::Escape);
    assert_eq!(text(&root), "=={#12ab34==");
    assert!(probe.latest().is_none());

    let (mut root, _) = editor("");
    typing(&mut root, "=={#12ab34");
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={#12ab34}==");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "", "the brace marker and pair undo together");
}

#[test]
fn backspace_on_an_empty_pair_removes_both_pairs() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "==");
    assert_eq!(text(&root), "====");
    named(&mut root, NamedKey::Backspace);
    assert_eq!(text(&root), "");
    assert!(probe.latest().is_none());
}

#[test]
fn typing_space_after_a_prose_equals_pair_collapses_the_auto_pair() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("");
    typing(&mut root, "a == b");
    assert_eq!(text(&root), "a == b");
    assert!(probe.latest().is_none(), "a comparison is not a highlight");

    let (mut root, probe) = editor("a  b");
    select(&mut root, 2, 2);
    typing(&mut root, "==");
    assert_eq!(text(&root), "a == b");
    assert!(
        probe.latest().is_none(),
        "a space after == keeps prose intact"
    );
}

#[test]
fn guards_skip_code_math_frontmatter_links_and_code_selections() {
    let _lang = crate::i18n::locked("en");
    let guarded = |source: &str, at: usize, expected: &str| {
        let (mut root, probe) = editor(source);
        select(&mut root, at, at);
        typing(&mut root, "==");
        assert_eq!(text(&root), expected, "{source:?} at {at}");
        assert!(
            probe.latest().is_none(),
            "{source:?} must not suggest a highlight"
        );
    };
    guarded("`x`", 1, "`==x`");
    guarded("$x$", 1, "$==x$");
    guarded("```\n\n```", 4, "```\n==\n```");
    guarded("---\n\n---\nbody", 4, "---\n==\n---\nbody");
    guarded("[text](url)", 2, "[t==ext](url)");

    let (mut root, probe) = editor("`text`");
    select(&mut root, 1, 5);
    typing(&mut root, "==");
    assert_eq!(text(&root), "`==`");
    assert!(probe.latest().is_none());
}

#[test]
fn formatting_applies_changes_and_toggles_highlight_colors() {
    let _lang = crate::i18n::locked("en");
    let (mut root, _) = editor("hello world");
    select(&mut root, 0, 5);
    let format = |root: &mut masonry::app::RenderRoot, color| {
        let id = editor_id(root);
        root.edit_widget(id, |mut w| TextEditor::format_highlight(&mut w.downcast(), color));
        let _ = root.redraw();
    };
    format(&mut root, C::Red);
    assert_eq!(text(&root), "==🔴hello== world");
    assert_eq!(selected(&root), "hello");
    format(&mut root, C::Blue);
    assert_eq!(text(&root), "==🔵hello== world");
    assert_eq!(selected(&root), "hello");
    format(&mut root, C::Blue);
    assert_eq!(text(&root), "hello world");
    assert_eq!(selected(&root), "hello");

    let (mut root, _) = editor("hello");
    select(&mut root, 2, 2);
    format(&mut root, C::Default);
    assert_eq!(text(&root), "==hello==");
    assert_eq!(caret(&root), 4);

    let (mut root, _) = editor("=={red}hello==");
    select(&mut root, 7, 12);
    format(&mut root, C::Purple);
    assert_eq!(text(&root), "=={purple}hello==");
    format(&mut root, C::Default);
    assert_eq!(text(&root), "==hello==");

    let (mut root, _) = editor("`hello`");
    select(&mut root, 1, 6);
    format(&mut root, C::Red);
    assert_eq!(text(&root), "`hello`", "formatting stays literal inside inline code");
}

#[test]
fn ctrl_shift_h_toggles_default_highlight_and_clears_colored_highlight() {
    let _lang = crate::i18n::locked("en");
    let toggle = |root: &mut masonry::app::RenderRoot| {
        press(root, Key::Character("h".into()), crate::test_dir::command() | Modifiers::SHIFT);
    };
    let (mut root, _) = editor("hello world");
    select(&mut root, 0, 5);
    toggle(&mut root);
    assert_eq!(text(&root), "==hello== world");
    assert_eq!(selected(&root), "hello");
    toggle(&mut root);
    assert_eq!(text(&root), "hello world");
    assert_eq!(selected(&root), "hello");

    let (mut root, _) = editor("hello world");
    select(&mut root, 2, 2);
    toggle(&mut root);
    assert_eq!(text(&root), "==hello== world", "the word under the caret is wrapped");

    let (mut root, _) = editor("==🔴hello==");
    select(&mut root, 6, 11);
    toggle(&mut root);
    assert_eq!(text(&root), "hello", "the shortcut removes any active highlight");
}

#[test]
fn live_highlight_preview_coalesces_undo_and_cancel_restores_the_original() {
    let _lang = crate::i18n::locked("en");
    let preview = |root: &mut masonry::app::RenderRoot, color| {
        let id = editor_id(root);
        root.edit_widget(id, |mut w| TextEditor::preview_highlight(&mut w.downcast(), color));
        let _ = root.redraw();
    };
    let finish = |root: &mut masonry::app::RenderRoot| {
        let id = editor_id(root);
        root.edit_widget(id, |mut w| TextEditor::finish_highlight_preview(&mut w.downcast()));
    };
    let cancel = |root: &mut masonry::app::RenderRoot| {
        let id = editor_id(root);
        root.edit_widget(id, |mut w| TextEditor::cancel_highlight_preview(&mut w.downcast()));
        let _ = root.redraw();
    };

    let (mut root, _) = editor("hello world");
    select(&mut root, 0, 5);
    preview(&mut root, C::Red);
    assert_eq!(text(&root), "==🔴hello== world");
    preview(&mut root, C::Blue);
    assert_eq!(text(&root), "==🔵hello== world");
    preview(&mut root, C::Red);
    assert_eq!(text(&root), "==🔴hello== world");
    finish(&mut root);
    command_key(&mut root, "z");
    assert_eq!(text(&root), "hello world");
    assert_eq!(selected(&root), "hello");
    command_key(&mut root, "y");
    assert_eq!(text(&root), "==🔴hello== world");

    let (mut root, _) = editor("hello world");
    select(&mut root, 0, 5);
    preview(&mut root, C::Purple);
    assert_eq!(text(&root), "==🟣hello== world");
    cancel(&mut root);
    assert_eq!(text(&root), "hello world");
    assert_eq!(selected(&root), "hello");
    command_key(&mut root, "y");
    assert_eq!(text(&root), "hello world", "cancel is not redoable");

    let (mut root, _) = editor("=={red}hello==");
    select(&mut root, 7, 12);
    preview(&mut root, C::Blue);
    assert_eq!(text(&root), "=={blue}hello==");
    preview(&mut root, C::Red);
    assert_eq!(text(&root), "=={red}hello==", "returning to the original color removes the preview step");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "=={red}hello==");
}

#[test]
fn undo_removes_the_pair_and_the_chosen_color_in_one_step() {
    let _lang = crate::i18n::locked("en");
    let (mut root, _) = editor("");
    typing(&mut root, "==");
    named(&mut root, NamedKey::ArrowDown);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "==🔴==");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "");
    command_key(&mut root, "y");
    assert_eq!(text(&root), "==🔴==");

    let (mut root, _) = editor("text");
    select(&mut root, 0, 4);
    typing(&mut root, "==");
    named(&mut root, NamedKey::ArrowDown);
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "==🔴text==");
    assert_eq!(selected(&root), "text");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "text");
    assert_eq!(selected(&root), "text");
    command_key(&mut root, "y");
    assert_eq!(text(&root), "==🔴text==");
    assert_eq!(selected(&root), "text");

    let (mut root, _) = editor("");
    typing(&mut root, "=={re");
    named(&mut root, NamedKey::Enter);
    assert_eq!(text(&root), "=={red}==");
    command_key(&mut root, "z");
    assert_eq!(text(&root), "");
}

#[test]
fn typing_double_equals_at_line_start_works_after_list_markers() {
    let _lang = crate::i18n::locked("en");
    let (mut root, probe) = editor("- ");
    select(&mut root, 2, 2);
    typing(&mut root, "==");
    assert_eq!(text(&root), "- ====");
    assert_eq!(caret(&root), 4);
    assert!(probe.latest().is_some());
}
