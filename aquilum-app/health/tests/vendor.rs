use std::collections::BTreeSet;
use std::path::Path;

use aquilum_health::source::app_root;
use aquilum_health::verdict;

/// Vendored forks explicitly permitted under `native/vendor/`.
const ALLOWLIST: &[&str] = &[
    "aq_trace",
    "glifo",
    "hayro",
    "krilla",
    "masonry",
    "masonry_core",
    "mermaid-rs-renderer",
    "ratex-parser",
    "subsetter",
    "vello_cpu",
    "winit-android",
];

fn vendor_dirs(root: &Path) -> BTreeSet<String> {
    let vendor = root.join("native/vendor");
    let mut found = BTreeSet::new();
    let Ok(entries) = std::fs::read_dir(&vendor) else {
        return found;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            found.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found
}

fn referenced_vendors(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for quoted in text.split('"').skip(1).step_by(2) {
        let Some(at) = quoted.find("vendor/") else {
            continue;
        };
        let after = &quoted[at + "vendor/".len()..];
        let name: String = after
            .chars()
            .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
            .collect();
        if !name.is_empty() {
            found.insert(name);
        }
    }
    found
}

#[test]
fn vendored_crates_are_allowlisted_and_documented() {
    let root = app_root();
    let allowed: BTreeSet<String> = ALLOWLIST.iter().map(|name| (*name).to_owned()).collect();
    let dirs = vendor_dirs(&root);
    let docs = std::fs::read_to_string(root.join("../docs/VENDOR.md"))
        .expect("docs/VENDOR.md must describe every vendored fork");

    let mut findings = Vec::new();
    for name in &dirs {
        if !allowed.contains(name) {
            findings.push(format!(
                "native/vendor/{name}: not in the VENDOR allowlist (health/tests/vendor.rs)"
            ));
        }
        if !docs.contains(&format!("| `{name}` |")) {
            findings.push(format!(
                "docs/VENDOR.md: missing allowlist table row for `{name}`"
            ));
        }
    }
    for name in &allowed {
        if !dirs.contains(name) {
            findings.push(format!(
                "docs/VENDOR.md: allowlisted `{name}` has no native/vendor/{name} directory"
            ));
        }
    }

    for manifest in ["Cargo.toml", "native/Cargo.toml"] {
        let path = root.join(manifest);
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        for name in referenced_vendors(&text) {
            if !allowed.contains(&name) {
                findings.push(format!(
                    "{manifest}: references vendor/{name}, which is not allowlisted"
                ));
            }
            if !dirs.contains(&name) {
                findings.push(format!(
                    "{manifest}: references vendor/{name}, but native/vendor/{name} is missing"
                ));
            }
        }
    }

    verdict("vendored crates", findings);
}
