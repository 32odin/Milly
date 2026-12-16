use std::path::{Path, PathBuf};

use aquilum_health::source::app_root;
use aquilum_health::verdict;

fn skip_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | ".artifacts"
            | "target"
            | "node_modules"
            | "vendor"
            | "dist"
            | "releases"
            | ".idea"
            | ".vscode"
    )
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !skip_dir(&name) {
                walk(&path, files);
            }
        } else {
            files.push(path);
        }
    }
}

fn forbidden_name(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        extension.as_str(),
        "key" | "pem" | "p12" | "pfx" | "jks" | "keystore"
    ) || name == ".env"
        || (name.starts_with(".env.") && name != ".env.example")
}

#[test]
fn no_private_keys_or_secret_files_are_committed() {
    let app = app_root();
    let root = app.parent().expect("repository root");
    let mut files = Vec::new();
    walk(root, &mut files);

    let markers = [
        ["-----BEGIN ", "PRIVATE KEY-----"].concat(),
        ["-----BEGIN RSA ", "PRIVATE KEY-----"].concat(),
        ["-----BEGIN EC ", "PRIVATE KEY-----"].concat(),
        ["-----BEGIN OPENSSH ", "PRIVATE KEY-----"].concat(),
        ["-----BEGIN ENCRYPTED ", "PRIVATE KEY-----"].concat(),
        ["untrusted comment: minisign encrypted ", "secret key"].concat(),
        ["untrusted comment: rsign encrypted ", "secret key"].concat(),
    ];
    let mut findings = Vec::new();
    for path in files {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if forbidden_name(&path) {
            findings.push(format!(
                "{relative}: secret/signing file must not be in the repository"
            ));
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if bytes.len() > 4 * 1024 * 1024 || bytes.contains(&0) {
            continue;
        }
        for marker in &markers {
            if bytes
                .windows(marker.len())
                .any(|window| window == marker.as_bytes())
            {
                findings.push(format!("{relative}: contains a private key marker"));
            }
        }
    }

    let ignore = std::fs::read_to_string(root.join(".gitignore")).expect(".gitignore");
    for pattern in [
        "/.artifacts/",
        "*.key",
        "*.p12",
        "*.pfx",
        "*.pem",
        "*.jks",
        "*.keystore",
        ".env",
    ] {
        if !ignore.lines().any(|line| line.trim() == pattern) {
            findings.push(format!(".gitignore: missing secret exclusion `{pattern}`"));
        }
    }
    findings.sort();
    findings.dedup();
    verdict("secret hygiene", findings);
}
