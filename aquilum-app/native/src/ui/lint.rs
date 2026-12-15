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
    "ui/book/page_cover/",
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
