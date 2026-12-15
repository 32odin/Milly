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
