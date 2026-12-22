//! Guards design-token usage in the UI.
//!
//! Fails when non-test sources add raw numeric lengths, strokes or alpha
//! multipliers or literal colours outside the documented painting whitelist
//! (diagram engines, brand art, colour-picker math, media overlays and a few
//! custom-painted editor/table details that have no token yet).

use std::fs;
use std::path::{Path, PathBuf};

/// Paths (relative to `native/src`) allowed to compute raw paint values.
const ALLOWED: &[&str] = &[
    "ui/editor/embed/mermaid/",
    "ui/editor/embed/math/",
    "ui/editor/embed/media/paint.rs",
    "ui/editor/embed/shade.rs",
    "ui/editor/embed/panel.rs",
    "ui/editor/embed/drawing.rs",
    "ui/editor/table/view/paint.rs",
    "ui/editor/markdown/brushes.rs",
    "ui/editor/markdown/paint.rs",
    "ui/editor/widget/selection_highlight.rs",
    "ui/book/draw.rs",
    "ui/book/thumb.rs",
    "ui/book/star.rs",
    "ui/settings/controls/picker/paint.rs",
    "ui/icons/logos.rs",
    "ui/scene_paint.rs",
    "ui/plugin_view.rs",
    "ui/player/paint.rs",
    "ui/file_tree/ghost.rs",
    "ui/titlebar/window.rs",
    "ui/widgets/buttons/style.rs",
];

const CALLS: &[&str] = &[
    "Length::px(",
    "Stroke::new(",
    "multiply_alpha(",
    "with_alpha(",
    "Color::from_rgb8(",
    "Color::from_rgba8(",
];

fn src_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn allowed(rel: &str) -> bool {
    ALLOWED.iter().any(|prefix| rel.starts_with(prefix))
}

fn collect(dir: &Path, root: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if name == "tests" || name == "testdata" {
                continue;
            }
            collect(&path, root, out);
        } else if name.ends_with(".rs") && !name.ends_with("tests.rs") && name != "tests.rs" {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, path));
        }
    }
}

/// Whether `call` (including its opening parenthesis) is followed by a
/// numeric literal somewhere on this line.
fn numeric_argument(line: &str, call: &str) -> bool {
    let mut rest = line;
    while let Some(at) = rest.find(call) {
        let after = &rest[at + call.len()..];
        if after.starts_with(|c: char| c.is_ascii_digit() || c == '.' || c == '-') {
            return true;
        }
        rest = after;
    }
    false
}

#[test]
fn non_test_ui_sources_use_design_tokens() {
    let root = src_root();
    let mut files = Vec::new();
    collect(&root.join("ui"), &root, &mut files);
    collect(&root.join("app"), &root, &mut files);
    let mut violations = Vec::new();
    for (rel, path) in files {
        if allowed(&rel) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        // Inline test modules live at the end of a file; only the code before
        // the first `#[cfg(test)]` is production UI code.
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        for (index, line) in code.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with("*") {
                continue;
            }
            for call in CALLS {
                if numeric_argument(line, call) {
                    violations.push(format!("{}:{}: {} in {}", rel, index + 1, call, trimmed));
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "raw visual values outside design tokens:\n{}",
        violations.join("\n")
    );
}

/// Paths where literal colours are part of generated art, diagram rendering,
/// media overlays or snapshot fixtures rather than UI chrome. Everything else
/// must read colours and alphas from `ui::tokens`.
const COLOR_ALLOWED: &[&str] = &[
    "ui/editor/embed/",
    "ui/editor/table/view/paint.rs",
    "ui/editor/markdown/brushes.rs",
    "ui/editor/markdown/paint.rs",
    "ui/editor/widget/selection_highlight.rs",
    "ui/book/",
    "ui/icons/logos.rs",
    "ui/snapshot/",
];

const COLOR_CALLS: &[&str] = &[
    "Color::from_rgb8(",
    "Color::from_rgba8(",
    "Color::from_rgb(",
    "Color::from_rgba(",
    "multiply_alpha(",
    "with_alpha(",
];

fn colour_allowed(rel: &str) -> bool {
    COLOR_ALLOWED.iter().any(|prefix| rel.starts_with(prefix))
}

/// Quoted `#rrggbb` or `#rrggbbaa` literals on a line.
fn hex_colour_literal(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut at = 0;
    while at + 1 < bytes.len() {
        if bytes[at] == b'"' && bytes[at + 1] == b'#' {
            let mut end = at + 2;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            let digits = end - (at + 2);
            if matches!(digits, 6 | 8) && bytes.get(end) == Some(&b'"') {
                return Some(&line[at..=end]);
            }
        }
        at += 1;
    }
    None
}

#[test]
fn colours_and_alphas_come_from_tokens() {
    let root = src_root();
    let mut files = Vec::new();
    collect(&root.join("ui"), &root, &mut files);
    collect(&root.join("app"), &root, &mut files);
    let mut violations = Vec::new();
    for (rel, path) in files {
        if colour_allowed(&rel) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        for (index, line) in code.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with('*') {
                continue;
            }
            for literal in ["Color::WHITE", "Color::BLACK"] {
                if line.contains(literal) {
                    violations.push(format!("{}:{}: raw {literal} in {}", rel, index + 1, trimmed));
                }
            }
            for call in COLOR_CALLS {
                if numeric_argument(line, call) {
                    violations.push(format!("{}:{}: {call} with a literal in {}", rel, index + 1, trimmed));
                }
            }
            if let Some(hex) = hex_colour_literal(line) {
                violations.push(format!("{}:{}: raw colour {hex} in {}", rel, index + 1, trimmed));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "raw colours or alpha literals outside design tokens:\n{}",
        violations.join("\n")
    );
}

#[test]
fn token_aliases_are_not_used_in_new_code() {
    let root = src_root();
    let mut files = Vec::new();
    collect(&root.join("ui"), &root, &mut files);
    collect(&root.join("app"), &root, &mut files);
    let mut violations = Vec::new();
    for (rel, path) in files {
        let text = fs::read_to_string(&path).unwrap_or_default();
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        if code.contains("size::ROUNDED_") {
            violations.push(rel);
        }
    }
    assert!(
        violations.is_empty(),
        "use size::RADIUS_* instead of the legacy ROUNDED_* aliases: {violations:?}"
    );
}

#[test]
fn icon_sizes_and_strokes_come_from_tokens() {
    let root = src_root();
    let mut files = Vec::new();
    collect(&root.join("ui"), &root, &mut files);
    collect(&root.join("app"), &root, &mut files);
    let mut violations = Vec::new();
    for (rel, path) in files {
        let text = fs::read_to_string(&path).unwrap_or_default();
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        for needle in ["IconView::new(", ".draw("] {
            let mut from = 0;
            while let Some(found) = code[from..].find(needle) {
                let at = from + found;
                from = at + needle.len();
                let open = at + needle.len() - 1;
                let Some(args) = call_args(code, open) else { continue };
                if needle == ".draw(" {
                    let receiver = code[..at]
                        .trim_end()
                        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                        .next()
                        .unwrap_or("");
                    if receiver == "self" || args.first().map(|arg| arg.trim()) != Some("painter") {
                        continue;
                    }
                }
                for index in [2usize, 3usize] {
                    let Some(arg) = args.get(index) else { continue };
                    if has_number_literal(arg) {
                        let line = code[..at].matches('\n').count() + 1;
                        violations.push(format!("{rel}:{line}: icon metric uses literal `{}`", arg.trim()));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "icon sizes/strokes must come from ui::tokens (ICON_* / FIELD_ICON_STROKE / EMPTY_STATE_ICON_STROKE):\n{}",
        violations.join("\n")
    );
}

/// Files where a `Duration` literal is a timer, gesture threshold or feedback
/// lifetime rather than an interface transition.
const TIMED_EFFECTS: &[&str] = &[
    "ui/keymap/gesture.rs",
    "ui/dictation/",
    "ui/editor/widget/code.rs",
    "ui/editor/widget/selection_highlight.rs",
    "ui/editor/widget/widget_events.rs",
    "ui/reader/mod.rs",
    "ui/snapshot/",
    "app/embeds/",
    "app/mod.rs",
    "app/note_page/edit.rs",
    "app/note_page/export.rs",
    "app/note_page/view.rs",
    "app/plugins.rs",
    "app/search/worker.rs",
];

const DURATION_CALLS: &[&str] = &[
    "Duration::from_millis(",
    "Duration::from_micros(",
    "Duration::from_secs(",
    "Duration::from_secs_f64(",
];

/// Transition calls whose duration or travel arguments must come from motion
/// tokens (`ui::motion::*`, `ui::tokens::size::*`).
const MOTION_CALLS: &[(&str, &[usize])] = &[
    ("Intro::new(", &[0]),
    ("Tween::new(", &[1]),
    ("Reveal::new(", &[1, 2]),
    ("Slot::appear(", &[1]),
    ("motion::travel(", &[0]),
    ("motion::progress(", &[1]),
    ("motion::running(", &[1]),
    ("motion::step(", &[1]),
];

fn timed_effect(rel: &str) -> bool {
    TIMED_EFFECTS.iter().any(|prefix| rel.starts_with(prefix) || rel == *prefix)
}

fn starts_with_number(arg: &str) -> bool {
    let arg = arg.trim_start();
    let bytes = arg.as_bytes();
    bytes.first().is_some_and(u8::is_ascii_digit)
        || (bytes.first() == Some(&b'.') && bytes.get(1).is_some_and(u8::is_ascii_digit))
        || (bytes.first() == Some(&b'-')
            && (bytes.get(1).is_some_and(u8::is_ascii_digit)
                || (bytes.get(1) == Some(&b'.') && bytes.get(2).is_some_and(u8::is_ascii_digit))))
}

fn line_of(code: &str, at: usize) -> usize {
    code[..at].matches('\n').count() + 1
}

fn in_comment(code: &str, at: usize) -> bool {
    let start = code[..at].rfind('\n').map_or(0, |index| index + 1);
    let trimmed = code[start..at].trim_start();
    trimmed.starts_with("//") || trimmed.starts_with('*')
}

#[test]
fn animations_use_motion_tokens() {
    let root = src_root();
    let mut files = Vec::new();
    collect(&root.join("ui"), &root, &mut files);
    collect(&root.join("app"), &root, &mut files);
    let mut violations = Vec::new();
    for (rel, path) in files {
        let text = fs::read_to_string(&path).unwrap_or_default();
        let code = text.split("#[cfg(test)]").next().unwrap_or(&text);
        if !timed_effect(&rel) {
            for call in DURATION_CALLS {
                let mut from = 0;
                while let Some(found) = code[from..].find(call) {
                    let at = from + found;
                    from = at + call.len();
                    if in_comment(code, at) {
                        continue;
                    }
                    let open = at + call.len() - 1;
                    if call_args(code, open).and_then(|args| args.first().copied()).is_some_and(starts_with_number) {
                        violations.push(format!("{}:{}: raw duration in {}", rel, line_of(code, at), call.trim_end_matches('(')));
                    }
                }
            }
        }
        for (call, checked) in MOTION_CALLS {
            let mut from = 0;
            while let Some(found) = code[from..].find(call) {
                let at = from + found;
                from = at + call.len();
                if in_comment(code, at) {
                    continue;
                }
                let open = at + call.len() - 1;
                let Some(args) = call_args(code, open) else { continue };
                for &index in *checked {
                    if args.get(index).is_some_and(|arg| starts_with_number(arg)) {
                        violations.push(format!("{}:{}: raw animation value in {}", rel, line_of(code, at), call.trim_end_matches('(')));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "animations must use ui::motion / size tokens instead of raw durations or distances:\n{}",
        violations.join("\n")
    );
}

fn call_args(code: &str, open: usize) -> Option<Vec<&str>> {
    let bytes = code.as_bytes();
    let (mut depth, mut start, mut quote) = (0usize, open + 1, None::<u8>);
    let mut args = Vec::new();
    let mut i = open;
    while i < bytes.len() {
        let c = bytes[i];
        if let Some(q) = quote {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                quote = None;
            }
        } else {
            match c {
                b'"' | b'\'' => quote = Some(c),
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        let arg = &code[start..i];
                        if !arg.trim().is_empty() {
                            args.push(arg);
                        }
                        return Some(args);
                    }
                }
                b',' if depth == 1 => {
                    args.push(&code[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn has_number_literal(arg: &str) -> bool {
    let bytes = arg.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte.is_ascii_digit() {
            let previous = i.checked_sub(1).map(|at| bytes[at]);
            if previous.is_none_or(|p| !(p.is_ascii_alphanumeric() || p == b'_')) {
                return true;
            }
        }
    }
    false
}
