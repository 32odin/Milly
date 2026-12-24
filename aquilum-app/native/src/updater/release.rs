use base64::Engine;

/// Milly's own update feed; never point this at the Aquilum upstream.
pub(super) const ENDPOINT: &str = "https://github.com/32odin/Milly/releases/latest/download/latest.json";
pub(super) const PUBLIC_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEFFMzNBQ0E4M0ZENzFGODcKUldTSEg5Yy9xS3d6cmdORmVqWENZckUwd0VxTDc5OXI0SktteGdTdjljdmJmSi9SNTltZWtGRUUK";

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

fn version(text: &str) -> Vec<u64> {
    text.trim().trim_start_matches('v').split(['.', '-', '+']).map_while(|part| part.parse().ok()).collect()
}

pub(super) fn newer(candidate: &str, current: &str) -> bool {
    version(candidate) > version(current)
}

pub(super) fn find() -> Result<Option<Release>, String> {
    let agent = aquilum_core::web_agent::web_agent_for("updates", ENDPOINT);
    let manifest: serde_json::Value = serde_json::from_reader(agent.get(ENDPOINT).call().map_err(|e| e.to_string())?.into_reader()).map_err(|e| e.to_string())?;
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

pub(super) fn verify(data: &[u8], signature: &str, key: &str) -> Result<(), String> {
    let key = minisign_verify::PublicKey::decode(&decoded(key)?).map_err(|e| e.to_string())?;
    let signature = minisign_verify::Signature::decode(&decoded(signature)?).map_err(|e| e.to_string())?;
    key.verify(data, &signature, true).map_err(|e| e.to_string())
}
