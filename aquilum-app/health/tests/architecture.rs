use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use aquilum_health::source::{self, app_root};
use aquilum_health::{tokens, verdict};
use quote::ToTokens;

fn workspace_members(root: &Path) -> BTreeMap<String, String> {
    let text = std::fs::read_to_string(root.join("Cargo.toml")).expect("workspace Cargo.toml");
    let manifest: toml::Table = text.parse().expect("workspace Cargo.toml");
    let members = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
        .expect("workspace members");
    let mut packages = BTreeMap::new();
    for member in members.iter().filter_map(toml::Value::as_str) {
        let path = root.join(member).join("Cargo.toml");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let manifest: toml::Table = text.parse().expect("member Cargo.toml");
        let name = manifest
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml::Value::as_str)
            .expect("member package name");
        packages.insert(name.to_owned(), member.replace('\\', "/"));
    }
    packages
}

fn internal_dependencies(root: &Path, member: &str, workspace: &BTreeSet<String>) -> BTreeSet<String> {
    let path = root.join(member).join("Cargo.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let manifest: toml::Table = text.parse().expect("member Cargo.toml");
    let root_manifest: toml::Table = std::fs::read_to_string(root.join("Cargo.toml"))
        .expect("workspace Cargo.toml")
        .parse()
        .expect("workspace Cargo.toml");
    let workspace_deps = root_manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(toml::Value::as_table);
    let package_name = |key: &str, value: &toml::Value| -> String {
        if let Some(table) = value.as_table() {
            if let Some(package) = table.get("package").and_then(toml::Value::as_str) {
                return package.to_owned();
            }
            if table
                .get("workspace")
                .and_then(toml::Value::as_bool)
                .unwrap_or(false)
                && let Some(workspace_table) = workspace_deps
                && let Some(workspace_value) = workspace_table.get(key)
                && let Some(package) = workspace_value
                    .as_table()
                    .and_then(|table| table.get("package"))
                    .and_then(toml::Value::as_str)
            {
                return package.to_owned();
            }
        }
        key.to_owned()
    };
    let mut tables: Vec<&toml::Table> = ["dependencies", "build-dependencies", "dev-dependencies"]
        .iter()
        .filter_map(|key| manifest.get(*key)?.as_table())
        .collect();
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        for target in targets.values().filter_map(toml::Value::as_table) {
            tables.extend(
                ["dependencies", "build-dependencies", "dev-dependencies"]
                    .iter()
                    .filter_map(|key| target.get(*key)?.as_table()),
            );
        }
    }
    tables
        .iter()
        .flat_map(|table| table.iter().map(|(key, value)| package_name(key, value)))
        .filter(|name| workspace.contains(name))
        .collect()
}

fn allowed(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "milly-api" | "aquilum-health" | "milly-content" | "milly-mermaid" | "milly-speech" | "milly-formats" | "milly-graph" | "milly-fling" | "milly-ime" | "milly-time" | "milly-keymap" | "milly-secrets" | "milly-reader" | "milly-cover" | "milly-theme" | "milly-motion" | "milly-replay" => Some(&[]),
        "milly-i18n" => Some(&["milly-time"]),
        "aquilum-core" => Some(&["milly-content", "milly-sync", "milly-secrets", "milly-speech", "milly-time", "milly-formats"]),
        "milly-cli" => Some(&["aquilum-core", "milly-export", "milly-i18n"]),
        "milly-export" => Some(&["milly-content", "milly-mermaid"]),
        "milly-sync" => Some(&["milly-content", "milly-secrets"]),
        "milly-kernel" => Some(&["milly-api", "aquilum-core"]),
        "milly-editor" => Some(&["milly-content"]),
        "milly-editor-ui" => Some(&["milly-editor", "milly-content"]),
        "milly-plugin-system" => Some(&["milly-api", "milly-kernel", "aquilum-core"]),
        "milly-builtins" => Some(&[
            "milly-api",
            "milly-kernel",
            "milly-i18n",
            "milly-plugin-system",
            "aquilum-core",
            "milly-plugin-math",
            "milly-plugin-bases",
            "milly-plugin-dataview",
            "milly-plugin-speech",
            "milly-plugin-books",
            "milly-plugin-canvas",
            "milly-plugin-git",
        ]),
        "aquilum-android" => Some(&["aquilum-native"]),
        "aquilum-native" => Some(&[
            "milly-api",
            "milly-kernel",
            "milly-plugin-system",
            "milly-builtins",
            "milly-editor",
            "milly-editor-ui",
            "milly-graph",
            "milly-fling",
            "milly-ime",
            "milly-time",
            "milly-keymap",
            "milly-secrets",
            "milly-reader",
            "milly-cover",
            "milly-theme",
            "milly-motion",
            "milly-replay",
            "milly-i18n",
            "milly-content",
            "milly-mermaid",
            "milly-export",
            "aquilum-core",
            "milly-plugin-hello",
            "milly-plugin-math",
            "milly-plugin-bases",
            "milly-plugin-dataview",
            "milly-plugin-speech",
            "milly-plugin-books",
            "milly-plugin-canvas",
            "milly-plugin-git",
        ]),
        _ if name.starts_with("milly-plugin-") => Some(&["milly-api", "milly-formats"]),
        _ => None,
    }
}

#[test]
fn workspace_dependencies_follow_the_architecture_layers() {
    let root = app_root();
    let packages = workspace_members(&root);
    let workspace: BTreeSet<String> = packages.keys().cloned().collect();
    let mut findings = Vec::new();
    for (name, member) in &packages {
        let deps = internal_dependencies(&root, member, &workspace);
        let Some(allowed) = allowed(name) else {
            findings.push(format!("{member}/Cargo.toml: crate `{name}` is not classified in the architecture boundary table"));
            continue;
        };
        for dep in deps {
            if !allowed.contains(&dep.as_str()) {
                findings.push(format!("{member}/Cargo.toml: `{name}` must not depend on `{dep}`"));
            }
        }
    }
    verdict("архитектурные слои", findings);
}

#[test]
fn workspace_dependencies_are_acyclic() {
    fn visit(
        name: &str,
        graph: &BTreeMap<String, BTreeSet<String>>,
        visiting: &mut BTreeSet<String>,
        visited: &mut BTreeSet<String>,
        stack: &mut Vec<String>,
        cycles: &mut BTreeSet<String>,
    ) {
        if visited.contains(name) {
            return;
        }
        if !visiting.insert(name.to_owned()) {
            if let Some(start) = stack.iter().position(|item| item == name) {
                let mut cycle = stack[start..].to_vec();
                cycle.push(name.to_owned());
                cycles.insert(cycle.join(" -> "));
            }
            return;
        }
        stack.push(name.to_owned());
        if let Some(deps) = graph.get(name) {
            for dep in deps {
                visit(dep, graph, visiting, visited, stack, cycles);
            }
        }
        stack.pop();
        visiting.remove(name);
        visited.insert(name.to_owned());
    }

    let root = app_root();
    let packages = workspace_members(&root);
    let workspace: BTreeSet<String> = packages.keys().cloned().collect();
    let graph: BTreeMap<String, BTreeSet<String>> = packages
        .iter()
        .map(|(name, member)| (name.clone(), internal_dependencies(&root, member, &workspace)))
        .collect();
    let (mut visiting, mut visited, mut stack, mut cycles) =
        (BTreeSet::new(), BTreeSet::new(), Vec::new(), BTreeSet::new());
    for name in graph.keys() {
        visit(name, &graph, &mut visiting, &mut visited, &mut stack, &mut cycles);
    }
    verdict("циклы зависимостей", cycles.into_iter().collect());
}

#[test]
fn pure_layers_do_not_reference_ui_or_host_crates() {
    let forbidden: &[(&str, &[&str])] = &[
        ("api/", &["aquilum_core", "milly_kernel", "milly_content", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("content/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("mermaid/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("sync/", &["aquilum_core", "milly_kernel", "milly_editor", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("speech/", &["aquilum_core", "milly_kernel", "milly_editor", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("export/", &["aquilum_core", "milly_kernel", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("kernel/", &["aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("editor/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("editor-ui/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "milly_plugin"]),
        ("graph/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("fling/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("ime/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("time/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("keymap/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "winit", "vello_cpu", "milly_plugin"]),
        ("secrets/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("reader/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("cover/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("theme/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("motion/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("replay/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("i18n/", &["aquilum_core", "milly_kernel", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("plugin-system/", &["milly_content", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu", "milly_plugin"]),
        ("builtins/", &["milly_content", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu"]),
        ("plugins/", &["aquilum_core", "milly_kernel", "milly_content", "milly_export", "aquilum_native", "masonry", "winit", "vello_cpu"]),
    ];
    let sources = source::load();
    let mut findings = Vec::new();
    for source in source::production(&sources) {
        for (prefix, banned) in forbidden {
            if !source.path.starts_with(prefix) {
                continue;
            }
            let mut words = Vec::new();
            tokens::words(source.file.to_token_stream(), |word| words.push(word));
            for word in words {
                for name in *banned {
                    if word == *name || word.starts_with(&format!("{name}_")) {
                        findings.push(format!("{}: `{}` must stay behind the {prefix} boundary", source.path, name));
                    }
                }
            }
        }
    }
    findings.sort();
    findings.dedup();
    verdict("границы модулей", findings);
}
