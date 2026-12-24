//! Pure reveal/fold placement rules for multi-line editor runs.

use std::ops::Range;

use milly_editor::document::Fold;
use milly_editor::markdown::Reveal;

/// Whether a reveal-run is open (showing source) for this selection/caret.
pub fn run_open(
    reveal: Reveal,
    selection: Option<&Range<usize>>,
    span: &Range<usize>,
    source: Option<usize>,
) -> bool {
    reveal.opened(selection, span) || reveal == Reveal::Above && source == Some(span.start)
}

/// Where a built run places its extra fold height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunFold {
    BesideStart(Fold),
    BesideEnd(Fold),
    Folded,
}

/// Decide whether a run folds inside itself or keeps its preview height beside
/// the first/last line while its source is open.
pub fn fold_run(reveal: Reveal, open: bool) -> RunFold {
    match reveal {
        Reveal::Above if open => RunFold::BesideStart(Fold::Above),
        Reveal::Below if open => RunFold::BesideEnd(Fold::Below),
        _ => RunFold::Folded,
    }
}

/// Reuse a known folded height instead of summing text heights again.
pub fn known_height(fold: Fold, height: f64, text: f64) -> Option<f64> {
    match fold {
        Fold::Head => Some(height),
        Fold::Above => Some(height - text),
        _ => None,
    }
}

/// True when a run is outside the kept vertical window and can keep its guess.
pub fn run_far(held: bool, top: f64, guess: f64, keep: (f64, f64)) -> bool {
    !held && (top + guess < keep.0 || top > keep.1)
}

/// Open block-level reveals skip building their preview until closed again.
pub fn can_build(reveal: Reveal, open: bool) -> bool {
    !(open && reveal == Reveal::Block)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlankLine {
    pub markdown: bool,
    pub plain: bool,
    pub double_break: bool,
    pub text_block: bool,
    pub blank: bool,
}

/// Empty Markdown source lines collapse to zero height unless the caret or a
/// selection endpoint touches the line span.
pub fn collapses_blank(
    line: BlankLine,
    span: &Range<usize>,
    selection: Option<&Range<usize>>,
    pins: &[usize],
) -> bool {
    if !(line.markdown && !line.plain && !line.double_break && line.text_block && line.blank) {
        return false;
    }
    let holds = |at: usize| span.start <= at && at <= span.end;
    let at_selection =
        selection.is_some_and(|selection| holds(selection.start) || holds(selection.end));
    let at_caret = pins.iter().any(|&pin| holds(pin));
    !(at_selection || at_caret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_open_uses_selection_span_and_source_caret() {
        let span = 10..20;
        assert!(run_open(Reveal::Touch, Some(&(15..15)), &span, None));
        assert!(!run_open(Reveal::Touch, Some(&(30..30)), &span, None));
        assert!(run_open(Reveal::Above, None, &span, Some(10)));
        assert!(!run_open(Reveal::Above, None, &span, Some(11)));
        assert!(!run_open(Reveal::Never, Some(&(10..20)), &span, Some(10)));
    }

    #[test]
    fn fold_run_places_open_previews_beside_the_matching_edge() {
        assert_eq!(
            fold_run(Reveal::Above, true),
            RunFold::BesideStart(Fold::Above)
        );
        assert_eq!(
            fold_run(Reveal::Below, true),
            RunFold::BesideEnd(Fold::Below)
        );
        assert_eq!(fold_run(Reveal::Above, false), RunFold::Folded);
        assert_eq!(fold_run(Reveal::Below, false), RunFold::Folded);
        assert_eq!(fold_run(Reveal::Block, true), RunFold::Folded);
    }

    #[test]
    fn known_height_reuses_folded_measurements_only() {
        assert_eq!(known_height(Fold::Head, 120.0, 20.0), Some(120.0));
        assert_eq!(known_height(Fold::Above, 120.0, 20.0), Some(100.0));
        assert_eq!(known_height(Fold::Member, 120.0, 20.0), None);
        assert_eq!(known_height(Fold::None, 120.0, 20.0), None);
    }

    #[test]
    fn blank_lines_collapse_only_in_markdown_and_away_from_the_caret() {
        let line = |markdown, plain, double_break, text_block, blank| BlankLine {
            markdown,
            plain,
            double_break,
            text_block,
            blank,
        };
        let span = 10..11;
        assert!(collapses_blank(
            line(true, false, false, true, true),
            &span,
            None,
            &[]
        ));
        assert!(!collapses_blank(
            line(false, false, false, true, true),
            &span,
            None,
            &[]
        ));
        assert!(!collapses_blank(
            line(true, true, false, true, true),
            &span,
            None,
            &[]
        ));
        assert!(!collapses_blank(
            line(true, false, true, true, true),
            &span,
            None,
            &[]
        ));
        assert!(!collapses_blank(
            line(true, false, false, false, true),
            &span,
            None,
            &[]
        ));
        assert!(!collapses_blank(
            line(true, false, false, true, false),
            &span,
            None,
            &[]
        ));
        assert!(!collapses_blank(
            line(true, false, false, true, true),
            &span,
            Some(&(10..10)),
            &[]
        ));
        assert!(!collapses_blank(
            line(true, false, false, true, true),
            &span,
            None,
            &[11]
        ));
        assert!(collapses_blank(
            line(true, false, false, true, true),
            &span,
            Some(&(20..20)),
            &[21]
        ));
    }

    #[test]
    fn far_runs_skip_embedding_unless_held_or_inside_keep_window() {
        let keep = (100.0, 500.0);
        assert!(run_far(false, 0.0, 50.0, keep));
        assert!(run_far(false, 520.0, 1.0, keep));
        assert!(!run_far(true, 0.0, 50.0, keep));
        assert!(!run_far(false, 100.0, 50.0, keep));
        assert!(!run_far(false, 450.0, 50.0, keep));
        assert!(!can_build(Reveal::Block, true));
        assert!(can_build(Reveal::Block, false));
        assert!(can_build(Reveal::Above, true));
    }
}
