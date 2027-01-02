use std::io::Read;
use std::path::Path;

use base64::Engine;

/// Milly's own update feed; never point this at the Aquilum upstream.
pub(super) const ENDPOINT: &str = "https://github.com/32odin/Milly/releases/latest/download/latest.json";
pub(super) const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEFFMzNBQ0E4M0ZENzFGODcKUldTSEg5Yy9xS3d6cmdORmVqWENZckUwd0VxTDc5OXI0SktteGdTdjljdmJmSi9SNTltZWtGRUUK";

/// The feed is a short JSON document.
const MANIFEST_LIMIT: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub(super) url: String,
    pub(super) signature: String,
}

fn target() -> Option<String> {
    let os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "android"
    };
    let arch = if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        return None;
    };
    Some(format!("{os}-{arch}"))
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Version<'a> {
    core: [u64; 3],
    prerelease: Vec<&'a str>,
}

fn parse_version(text: &str) -> Option<Version<'_>> {
    let text = text.trim().trim_start_matches('v');
    let without_build = text.split_once('+').map_or(text, |(left, _)| left);
    let (core, prerelease) = without_build
        .split_once('-')
        .map_or((without_build, None), |(core, pre)| (core, Some(pre)));
    let mut parts = core.split('.');
    let core = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    if parts.next().is_some() {
        return None;
    }
    let prerelease = match prerelease {
        Some(pre) if pre.is_empty() => return None,
        Some(pre) => {
            let parts: Vec<&str> = pre.split('.').collect();
            if parts.iter().any(|part| {
                part.is_empty()
                    || !part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            }) {
                return None;
            }
            parts
        }
        None => Vec::new(),
    };
    Some(Version { core, prerelease })
}

fn compare_prerelease(left: &[&str], right: &[&str]) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (left.is_empty(), right.is_empty()) {
        (true, true) => return Ordering::Equal,
        (true, false) => return Ordering::Greater,
        (false, true) => return Ordering::Less,
        _ => {}
    }
    for (a, b) in left.iter().zip(right) {
        let ordering = match (a.parse::<u64>(), b.parse::<u64>()) {
            (Ok(a), Ok(b)) => a.cmp(&b),
            (Ok(_), Err(_)) => Ordering::Less,
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => a.cmp(b),
        };
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.len().cmp(&right.len())
}

pub(super) fn newer(candidate: &str, current: &str) -> bool {
    let (Some(candidate), Some(current)) = (parse_version(candidate), parse_version(current))
    else {
        return false;
    };
    match candidate.core.cmp(&current.core) {
        std::cmp::Ordering::Equal => {
            compare_prerelease(&candidate.prerelease, &current.prerelease)
                == std::cmp::Ordering::Greater
        }
        ordering => ordering == std::cmp::Ordering::Greater,
    }
}

pub(super) fn find() -> Result<Option<Release>, String> {
    let agent = aquilum_core::web_agent::web_agent_for("updates", ENDPOINT);
    let manifest: serde_json::Value = serde_json::from_reader(agent.get(ENDPOINT).call().map_err(|e| e.to_string())?.into_reader().take(MANIFEST_LIMIT)).map_err(|e| e.to_string())?;
    let version = manifest["version"]
        .as_str()
        .ok_or_else(|| crate::i18n::t("update.errors.missingVersion"))?
        .to_owned();
    if !newer(&version, env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    let target = target().ok_or_else(|| crate::i18n::t("update.errors.unsupportedPlatform"))?;
    let platform = &manifest["platforms"][&target];
    let url = platform["url"]
        .as_str()
        .ok_or_else(|| crate::i18n::t_with("update.errors.missingBuild", &[("target", &target)]))?
        .to_owned();
    let signature = platform["signature"]
        .as_str()
        .ok_or_else(|| crate::i18n::t("update.errors.missingSignature"))?
        .to_owned();
    Ok(Some(Release { version, url, signature }))
}

fn decoded(text: &str) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(text.trim()).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
pub(super) fn verify(data: &[u8], signature: &str, key: &str) -> Result<(), String> {
    let key = minisign_verify::PublicKey::decode(&decoded(key)?).map_err(|e| e.to_string())?;
    let signature = minisign_verify::Signature::decode(&decoded(signature)?).map_err(|e| e.to_string())?;
    key.verify(data, &signature, true).map_err(|e| e.to_string())
}

/// The feed itself is not signed, but minisign signs the file name together with
/// the payload. Compare that name with the offered release, so an old signed
/// build cannot be passed off as a new version or another platform's package.
pub(super) fn verify_name(release: &Release) -> Result<(), String> {
    let signature = minisign_verify::Signature::decode(&decoded(&release.signature)?).map_err(|e| e.to_string())?;
    let signed = signature
        .trusted_comment()
        .split('\t')
        .find_map(|field| field.trim().strip_prefix("file:"))
        .ok_or_else(|| "the signature does not name its file".to_owned())?;
    let offered = release.url.rsplit('/').next().unwrap_or_default();
    if signed != offered {
        return Err(format!("the signature belongs to {signed}, not to {offered}"));
    }
    // macOS archives are published without a version in the name, so only the
    // name itself can be compared for them.
    let unversioned = matches!(signed, "Milly_aarch64.app.tar.gz" | "Milly_x64.app.tar.gz");
    if unversioned || names_version(signed, &release.version) {
        Ok(())
    } else {
        Err(format!("{signed} is not version {}", release.version))
    }
}

/// Whether `version` stands in `name` as a whole, not as a part of `10.7.3`.
fn names_version(name: &str, version: &str) -> bool {
    let version = version.trim_start_matches('v');
    !version.is_empty()
        && name.match_indices(version).any(|(at, _)| {
            let edge = |char: Option<char>| char.is_none_or(|char| matches!(char, '_' | '-'));
            edge(name[..at].chars().next_back()) && edge(name[at + version.len()..].chars().next())
        })
}

/// Verify a downloaded payload from disk without loading large pre-hashed
/// updates into memory; legacy non-prehashed signatures fall back to a
/// bounded in-memory check.
pub(super) fn verify_file(path: &Path, signature: &str, key: &str) -> Result<(), String> {
    let key = minisign_verify::PublicKey::decode(&decoded(key)?).map_err(|e| e.to_string())?;
    let signature = minisign_verify::Signature::decode(&decoded(signature)?).map_err(|e| e.to_string())?;
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    if let Ok(mut stream) = key.verify_stream(&signature) {
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let read = file.read(&mut buffer).map_err(|e| e.to_string())?;
            if read == 0 {
                break;
            }
            stream.update(&buffer[..read]);
        }
        return stream.finalize().map_err(|e| e.to_string());
    }
    drop(file);
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    key.verify(&data, &signature, true).map_err(|e| e.to_string())
}
