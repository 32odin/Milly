use std::collections::HashSet;
use std::path::{Path, PathBuf};

use aquilum_health::source::app_root;
use aquilum_health::{tokens, verdict};
use quote::ToTokens;

fn crates(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("Cargo.toml")).expect("workspace Cargo.toml");
    let manifest: toml::Table = text.parse().expect("workspace Cargo.toml");
    let members = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
        .expect("workspace members");
    members
        .iter()
        .filter_map(toml::Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn dependency_tables<'a>(manifest: &'a toml::Table, section: &str) -> Vec<&'a toml::Table> {
    let mut tables: Vec<&toml::Table> = manifest
        .get(section)
        .and_then(toml::Value::as_table)
        .into_iter()
        .collect();
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        for target in targets.values().filter_map(toml::Value::as_table) {
            if let Some(table) = target.get(section).and_then(toml::Value::as_table) {
                tables.push(table);
            }
        }
    }
    tables
}

fn names(manifest: &toml::Table, sections: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = sections
        .iter()
        .flat_map(|section| dependency_tables(manifest, section))
        .flat_map(|table| table.keys().map(|name| name.replace('-', "_")))
        .collect();
    found.sort();
    found.dedup();
    found
}

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// Dev-dependencies are used inside `#[cfg(test)]` modules and `tests/`, which
/// the production source index intentionally strips; scan raw crate sources for
/// them instead of treating them as unused.
fn test_words(root: &Path, krate: &str) -> HashSet<String> {
    let mut files = Vec::new();
    rust_files(&root.join(krate).join("src"), &mut files);
    let build = root.join(krate).join("build.rs");
    if build.is_file() {
        files.push(build);
    }
    let tests = root.join(krate).join("tests");
    if tests.is_dir() {
        rust_files(&tests, &mut files);
    }
    let mut used = HashSet::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(file) = syn::parse_file(&text) else {
            continue;
        };
        tokens::words(file.to_token_stream(), |word| {
            used.insert(word);
        });
    }
    used
}

#[test]
fn every_dependency_is_used_by_its_crate() {
    let root = app_root();
    let mut findings = Vec::new();
    for krate in crates(&root) {
        let text = std::fs::read_to_string(root.join(&krate).join("Cargo.toml")).expect("Cargo.toml");
        let manifest: toml::Table = text.parse().expect("Cargo.toml");
        let used = test_words(&root, &krate);
        for name in names(
            &manifest,
            &["dependencies", "build-dependencies", "dev-dependencies"],
        ) {
            if !used.contains(&name) {
                findings.push(format!("{krate}/Cargo.toml: `{name}` is not used"));
            }
        }
    }
    verdict("unused dependencies", findings);
}
