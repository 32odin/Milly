//! Portable `.millypack` archives and atomic vault installation (ADR-0032).
//!
//! A package is either a ZIP archive containing `manifest.toml`, `main.lua`,
//! optional `assets/**` and metadata files, or the legacy JSON object with
//! `manifest` and `main_lua`. Parsing validates the whole archive before
//! anything is written; installation stages the pack next to the active one and
//! swaps the directories, so a failed update keeps the previous pack intact.

use std::collections::HashSet;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use serde::Deserialize;

const MAX_ENTRIES: usize = 4096;
const MAX_UNCOMPRESSED: u64 = 64 * 1024 * 1024;
const METADATA_FILES: [&str; 2] = ["signature.minisig", "checksums.toml"];

#[derive(Clone, Copy)]
struct Limits {
    entries: usize,
    bytes: u64,
}

#[derive(Debug)]
pub struct Package {
    manifest: String,
    main_lua: String,
    files: Vec<PackFile>,
}

#[derive(Debug)]
pub struct PackFile {
    path: PathBuf,
    bytes: Vec<u8>,
}

#[derive(Deserialize)]
struct LegacyPackage {
    manifest: String,
    main_lua: String,
}

enum EntryKind {
    Manifest,
    Main,
    Extra,
}

impl Package {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.starts_with(b"PK") {
            Self::parse_zip(
                bytes,
                Limits {
                    entries: MAX_ENTRIES,
                    bytes: MAX_UNCOMPRESSED,
                },
            )
        } else {
            parse_legacy(bytes)
        }
    }

    pub fn manifest(&self) -> &str {
        &self.manifest
    }

    fn parse_zip(bytes: &[u8], limits: Limits) -> Result<Self, String> {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|error| format!("package: {error}"))?;
        if archive.len() > limits.entries {
            return Err(format!("package has too many entries ({})", archive.len()));
        }
        let mut seen = HashSet::new();
        let mut total = 0_u64;
        let mut manifest = None;
        let mut main_lua = None;
        let mut files = Vec::new();
        for index in 0..archive.len() {
            let mut entry = archive
                .by_index(index)
                .map_err(|error| format!("package entry {index}: {error}"))?;
            let name = entry
                .name()
                .map_err(|error| format!("package entry {index}: {error}"))?
                .into_owned();
            if entry.encrypted() {
                return Err(format!(
                    "package entry {name}: encrypted entries are not supported"
                ));
            }
            if entry.is_dir() {
                let directory = name.strip_suffix('/').unwrap_or(&name);
                validate_path(directory)
                    .map_err(|error| format!("package entry {name}: {error}"))?;
                if directory != "assets" && !directory.starts_with("assets/") {
                    return Err(format!("package entry {name}: unexpected directory"));
                }
                continue;
            }
            if entry.is_symlink() {
                return Err(format!("package entry {name}: symlinks are not supported"));
            }
            if !entry.is_file() {
                return Err(format!("package entry {name}: not a regular file"));
            }
            validate_path(&name).map_err(|error| format!("package entry {name}: {error}"))?;
            if !seen.insert(name.to_lowercase()) {
                return Err(format!("package entry {name}: duplicate name"));
            }
            let kind =
                classify(&name).ok_or_else(|| format!("package entry {name}: unexpected file"))?;
            let remaining = limits.bytes.saturating_sub(total);
            let mut data = Vec::new();
            entry
                .by_ref()
                .take(remaining + 1)
                .read_to_end(&mut data)
                .map_err(|error| format!("package entry {name}: {error}"))?;
            if data.len() as u64 > remaining {
                return Err(format!(
                    "package is larger than {} MiB",
                    limits.bytes / (1024 * 1024)
                ));
            }
            total += data.len() as u64;
            match kind {
                EntryKind::Manifest => {
                    let text = String::from_utf8(data)
                        .map_err(|_| format!("package entry {name}: not UTF-8"))?;
                    manifest = Some(text);
                }
                EntryKind::Main => {
                    let text = String::from_utf8(data)
                        .map_err(|_| format!("package entry {name}: not UTF-8"))?;
                    main_lua = Some(text);
                }
                EntryKind::Extra => files.push(PackFile {
                    path: PathBuf::from(&name),
                    bytes: data,
                }),
            }
        }
        let manifest = manifest.ok_or_else(|| "package: manifest.toml is missing".to_owned())?;
        let main_lua = main_lua.ok_or_else(|| "package: main.lua is missing".to_owned())?;
        Ok(Package {
            manifest,
            main_lua,
            files,
        })
    }
}

fn parse_legacy(bytes: &[u8]) -> Result<Package, String> {
    let package: LegacyPackage =
        serde_json::from_slice(bytes).map_err(|error| format!("package: {error}"))?;
    Ok(Package {
        manifest: package.manifest,
        main_lua: package.main_lua,
        files: Vec::new(),
    })
}

fn classify(name: &str) -> Option<EntryKind> {
    match name {
        "manifest.toml" => Some(EntryKind::Manifest),
        "main.lua" => Some(EntryKind::Main),
        _ if name.starts_with("assets/") && name.len() > "assets/".len() => Some(EntryKind::Extra),
        _ if METADATA_FILES.contains(&name) => Some(EntryKind::Extra),
        _ => None,
    }
}

/// Validate a ZIP-relative path before it can be joined to a filesystem path.
fn validate_path(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("empty path".into());
    }
    if name.starts_with('/') {
        return Err("absolute path".into());
    }
    if name.contains('\\') {
        return Err("backslashes are not allowed".into());
    }
    if name.contains('\0') {
        return Err("NUL byte in path".into());
    }
    for part in name.split('/') {
        if part.is_empty() {
            return Err("empty path component".into());
        }
        if part == "." || part == ".." {
            return Err(format!("unsafe path component: {part}"));
        }
        if part.contains(':') {
            return Err(format!("unsafe character in path component: {part}"));
        }
        if part.ends_with('.') || part.ends_with(' ') {
            return Err(format!(
                "unsafe trailing character in path component: {part}"
            ));
        }
        let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit()
                && stem.as_bytes()[3] != b'0');
        if reserved {
            return Err(format!("reserved file name: {part}"));
        }
    }
    Ok(())
}

pub(crate) fn safe_id(id: &str) -> bool {
    !id.is_empty() && id != "." && id != ".." && !id.contains(['/', '\\']) && !id.starts_with('.')
}

/// Write a parsed package as the active vault pack, replacing it atomically.
pub fn install(scope: &Path, id: &str, package: &Package) -> Result<(), String> {
    if !safe_id(id) {
        return Err(format!("unsafe plugin id: {id}"));
    }
    let metadata = scope.join(crate::vault_profile::FOLDER);
    let plugins = metadata.join("plugins");
    fs::create_dir_all(&plugins).map_err(|error| format!("{}: {error}", plugins.display()))?;
    let target = plugins.join(id);
    let nonce = uuid::Uuid::new_v4().simple().to_string();
    let staging = metadata.join(format!(".plugin-install-{id}-{nonce}"));
    let backup = metadata.join(format!(".plugin-old-{id}-{nonce}"));
    let result = (|| {
        write_pack(&staging, package)?;
        swap(&staging, &target, &backup)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

fn write_pack(folder: &Path, package: &Package) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    write_file(&folder.join("manifest.toml"), package.manifest.as_bytes())?;
    write_file(&folder.join("main.lua"), package.main_lua.as_bytes())?;
    for file in &package.files {
        write_file(&folder.join(&file.path), &file.bytes)?;
    }
    Ok(())
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn swap(staging: &Path, target: &Path, backup: &Path) -> Result<(), String> {
    let had_old = target.exists();
    if had_old {
        fs::rename(target, backup).map_err(|error| format!("{}: {error}", target.display()))?;
    }
    if let Err(error) = fs::rename(staging, target) {
        if had_old {
            if let Err(restore) = fs::rename(backup, target) {
                return Err(format!(
                    "{}: {error}; restoring the previous pack failed: {restore}; \
                     the old pack remains at {}",
                    target.display(),
                    backup.display()
                ));
            }
        }
        return Err(format!("{}: {error}", target.display()));
    }
    if had_old {
        if let Err(error) = remove_any(backup) {
            report!(
                "plugin install: could not remove old pack {}: {error}",
                backup.display()
            );
        }
    }
    Ok(())
}

fn remove_any(path: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
pub(crate) fn test_archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;

    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        writer
            .start_file(
                *name,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated),
            )
            .unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn valid_entries<'a>(extra: &[(&'a str, &'a [u8])]) -> Vec<(&'a str, &'a [u8])> {
        let mut entries: Vec<(&str, &[u8])> = vec![
            ("manifest.toml", b"id = \"demo.pack\"\n"),
            ("main.lua", b"milly.log('hi')\n"),
        ];
        entries.extend_from_slice(extra);
        entries
    }

    #[test]
    fn a_zip_package_reads_assets_and_metadata() {
        let bytes = test_archive(&valid_entries(&[
            ("assets/logo.png", b"png"),
            ("assets/fonts/ui.ttf", b"font"),
            ("signature.minisig", b"signature"),
            ("checksums.toml", b"checksum"),
        ]));
        let package = Package::parse(&bytes).unwrap();
        assert_eq!(package.manifest(), "id = \"demo.pack\"\n");
        assert_eq!(
            package
                .files
                .iter()
                .map(|file| file.path.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            vec![
                "assets/logo.png",
                "assets/fonts/ui.ttf",
                "signature.minisig",
                "checksums.toml",
            ]
        );
    }

    #[test]
    fn legacy_json_packages_still_parse() {
        let bytes = serde_json::json!({
            "manifest": "id = \"demo.pack\"\n",
            "main_lua": "milly.log('old')\n",
        })
        .to_string();
        let package = Package::parse(bytes.as_bytes()).unwrap();
        assert_eq!(package.manifest(), "id = \"demo.pack\"\n");
        assert_eq!(package.main_lua, "milly.log('old')\n");
        assert!(package.files.is_empty());
    }

    #[test]
    fn unsafe_archive_paths_are_rejected() {
        for name in [
            "/absolute.txt",
            "../escape.txt",
            "assets/../escape.txt",
            "assets/./escape.txt",
            "assets\\escape.txt",
            "C:/escape.txt",
            "assets/foo:bar.txt",
            "assets/CON.txt",
        ] {
            let bytes = test_archive(&valid_entries(&[(name, b"data")]));
            let error = Package::parse(&bytes).unwrap_err();
            assert!(
                error.contains("package entry") || error.contains("package:"),
                "{name}: {error}"
            );
        }
    }

    #[test]
    fn unknown_duplicate_and_symlink_entries_are_rejected() {
        let unknown = test_archive(&valid_entries(&[("other.txt", b"data")]));
        assert!(
            Package::parse(&unknown)
                .unwrap_err()
                .contains("unexpected file")
        );

        let duplicate = test_archive(&valid_entries(&[
            ("assets/Logo.png", b"one"),
            ("assets/logo.png", b"two"),
        ]));
        assert!(
            Package::parse(&duplicate)
                .unwrap_err()
                .contains("duplicate")
        );

        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in valid_entries(&[]) {
            writer
                .start_file(
                    name,
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )
                .unwrap();
            writer.write_all(data).unwrap();
        }
        writer
            .start_file(
                "assets/link",
                zip::write::SimpleFileOptions::default()
                    .system(zip::System::Unix)
                    .external_attributes(0o120_777 << 16),
            )
            .unwrap();
        writer.write_all(b"target").unwrap();
        let symlink = writer.finish().unwrap().into_inner();
        assert!(Package::parse(&symlink).unwrap_err().contains("symlinks"));
    }

    #[test]
    fn limits_reject_an_archive_that_is_too_large() {
        let bytes = test_archive(&valid_entries(&[]));
        let error = Package::parse_zip(
            &bytes,
            Limits {
                entries: 1,
                bytes: 1024,
            },
        )
        .unwrap_err();
        assert!(error.contains("too many entries"));
        let error = Package::parse_zip(
            &bytes,
            Limits {
                entries: 10,
                bytes: 8,
            },
        )
        .unwrap_err();
        assert!(error.contains("larger than"));
    }

    #[test]
    fn installing_replaces_the_whole_pack_and_removes_stale_assets() {
        let vault = tempfile::tempdir().unwrap();
        let first = Package::parse(&test_archive(&valid_entries(&[
            ("assets/old.bin", b"old"),
            ("signature.minisig", b"signature"),
        ])))
        .unwrap();
        install(vault.path(), "demo.pack", &first).unwrap();
        let folder = vault.path().join(".milly/plugins/demo.pack");
        assert!(folder.join("assets/old.bin").is_file());
        assert!(folder.join("signature.minisig").is_file());

        let second =
            Package::parse(&test_archive(&valid_entries(&[("assets/new.bin", b"new")]))).unwrap();
        install(vault.path(), "demo.pack", &second).unwrap();
        assert!(!folder.join("assets/old.bin").exists());
        assert!(!folder.join("signature.minisig").exists());
        assert!(folder.join("assets/new.bin").is_file());

        let leftovers = fs::read_dir(vault.path().join(".milly"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().starts_with(".plugin-"))
            .count();
        assert_eq!(leftovers, 0);
    }
}
