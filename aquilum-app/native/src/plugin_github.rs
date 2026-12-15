//! GitHub release source for plugin packs (ADR-0033).
//!
//! GitHub is a distribution source, not a trust authority: the selected
//! release asset is still checked against its SHA-256 and, when present, its
//! detached minisign signature. The vault pack and `plugins.lock` remain the
//! source of truth, so installed packs work offline.

use std::fs;
use std::io::Read;
use std::path::Path;

use milly_api::{API_VERSION, Manifest};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::plugin_cache::{PackageCache, sha256};
use crate::plugin_catalog::{CatalogTrust, InstallRequest, install_verified, verify_signature};
use crate::plugin_lock::{PluginLockEntry, PluginSource};
use crate::plugin_package::Package;

pub const TOKEN_SECRET: &str = "milly.github.token";
const CACHE_FOLDER: &str = "plugin-github-cache";

const API_ROOT: &str = "https://api.github.com";
const PAGE_SIZE: usize = 100;
const MAX_PAGES: usize = 10;
const MAX_JSON_BYTES: u64 = 8 * 1024 * 1024;
const MAX_ASSET_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepoRef {
    pub owner: String,
    pub name: String,
}

impl RepoRef {
    pub fn slug(&self) -> String {
        format!("{}/{}", self.owner, self.name)
    }

    pub fn url(&self) -> String {
        format!("https://github.com/{}/{}", self.owner, self.name)
    }
}

/// Parse `owner/repo` and common `github.com` URL forms.
pub fn parse_repo(input: &str) -> Result<RepoRef, String> {
    let mut text = input.trim();
    if text.is_empty() {
        return Err("enter a GitHub repository like owner/repo".into());
    }
    for prefix in [
        "https://github.com/",
        "http://github.com/",
        "https://www.github.com/",
        "http://www.github.com/",
        "github.com/",
        "www.github.com/",
    ] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest;
            break;
        }
    }
    if text.contains("://") {
        return Err("only github.com repository URLs are supported".into());
    }
    let text = text.trim_end_matches('/');
    let text = text.strip_suffix(".git").unwrap_or(text);
    let mut parts = text.split('/');
    let owner = parts.next().unwrap_or_default();
    let name = parts.next().unwrap_or_default();
    if parts.next().is_some() || !valid_repo_part(owner) || !valid_repo_part(name) {
        return Err("enter a GitHub repository like owner/repo".into());
    }
    Ok(RepoRef {
        owner: owner.to_owned(),
        name: name.to_owned(),
    })
}

fn valid_repo_part(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub id: u64,
    pub name: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub name: Option<String>,
    pub prerelease: bool,
    pub draft: bool,
    pub commitish: String,
    pub assets: Vec<Asset>,
    /// Release notes (the GitHub release `body`).
    pub body: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignatureStatus {
    Unsigned,
    /// A signature asset exists, but no trusted public key is configured.
    Unverified,
    Verified,
    Invalid(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssetView {
    pub asset: Asset,
    pub sha256: String,
    pub manifest: Manifest,
    pub signature_asset: Option<Asset>,
    pub signature: SignatureStatus,
    /// `None` when the asset can be installed; otherwise the reason it cannot.
    pub compatible: Option<String>,
}

impl AssetView {
    pub fn can_install(&self) -> bool {
        self.compatible.is_none() && !matches!(self.signature, SignatureStatus::Invalid(_))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseView {
    pub repo: RepoRef,
    pub tag: String,
    pub name: Option<String>,
    pub commit: String,
    /// Release notes (the GitHub release `body`).
    pub body: Option<String>,
    /// Newest release skipped because no asset in it was compatible.
    pub skipped: Option<String>,
    pub assets: Vec<AssetView>,
}

pub(crate) trait Source {
    fn releases(&self, repo: &RepoRef, token: Option<&str>) -> Result<Vec<Release>, String>;
    fn asset(&self, repo: &RepoRef, asset: &Asset, token: Option<&str>) -> Result<Vec<u8>, String>;
    fn commit(
        &self,
        repo: &RepoRef,
        release: &Release,
        token: Option<&str>,
    ) -> Result<String, String>;
}

#[derive(Clone, Debug, Default)]
pub struct Github {
    cache: Option<std::path::PathBuf>,
}

impl Github {
    pub fn with_cache(data_dir: &Path) -> Self {
        Github {
            cache: Some(data_dir.join(CACHE_FOLDER)),
        }
    }
}

pub fn clear_cache(data_dir: &Path) -> Result<(), String> {
    let root = data_dir.join(CACHE_FOLDER);
    match fs::remove_dir_all(&root) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", root.display())),
    }
}

impl Source for Github {
    fn releases(&self, repo: &RepoRef, token: Option<&str>) -> Result<Vec<Release>, String> {
        let mut releases = Vec::new();
        for page in 1..=MAX_PAGES {
            let url = format!(
                "{API_ROOT}/repos/{}/{}/releases?per_page={PAGE_SIZE}&page={page}",
                repo.owner, repo.name
            );
            let page: Vec<ApiRelease> =
                get_json(&url, token, self.cache.as_deref(), "listing releases")?;
            let count = page.len();
            releases.extend(page.into_iter().map(Into::into));
            if count < PAGE_SIZE {
                break;
            }
        }
        Ok(releases)
    }

    fn asset(&self, repo: &RepoRef, asset: &Asset, token: Option<&str>) -> Result<Vec<u8>, String> {
        if asset.size > MAX_ASSET_BYTES {
            return Err(format!(
                "{} is larger than {} MiB",
                asset.name,
                MAX_ASSET_BYTES / (1024 * 1024)
            ));
        }
        let url = format!(
            "{API_ROOT}/repos/{}/{}/releases/assets/{}",
            repo.owner, repo.name, asset.id
        );
        let response = github_get(
            &url,
            token,
            "application/octet-stream",
            "downloading a release asset",
            None,
        )?;
        read_limited(response, MAX_ASSET_BYTES, "downloading a release asset")
    }

    fn commit(
        &self,
        repo: &RepoRef,
        release: &Release,
        token: Option<&str>,
    ) -> Result<String, String> {
        let hint = release.commitish.trim();
        if is_sha(hint) {
            return Ok(hint.to_ascii_lowercase());
        }
        let url = format!(
            "{API_ROOT}/repos/{}/{}/commits/{}",
            repo.owner,
            repo.name,
            encode_segment(&release.tag)
        );
        #[derive(Deserialize)]
        struct Commit {
            sha: String,
        }
        let commit: Commit = get_json(
            &url,
            token,
            self.cache.as_deref(),
            "resolving the release tag",
        )?;
        if !is_sha(&commit.sha) {
            return Err(format!(
                "GitHub did not return a commit for {}",
                release.tag
            ));
        }
        Ok(commit.sha.to_ascii_lowercase())
    }
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    target_commitish: String,
    #[serde(default)]
    assets: Vec<ApiAsset>,
    #[serde(default)]
    body: Option<String>,
}

#[derive(Deserialize)]
struct ApiAsset {
    id: u64,
    name: String,
    #[serde(default)]
    size: u64,
}

impl From<ApiRelease> for Release {
    fn from(release: ApiRelease) -> Self {
        Release {
            tag: release.tag_name,
            name: release.name,
            prerelease: release.prerelease,
            draft: release.draft,
            commitish: release.target_commitish,
            assets: release
                .assets
                .into_iter()
                .map(|asset| Asset {
                    id: asset.id,
                    name: asset.name,
                    size: asset.size,
                })
                .collect(),
            body: release.body,
        }
    }
}

/// Find the newest stable release with an API-compatible `.millypack` asset.
///
/// `expected_id` is used when checking updates for one installed plugin; in
/// that mode assets for other plugin ids are ignored while scanning releases.
pub fn resolve_latest(
    source: &dyn Source,
    repo: &RepoRef,
    token: Option<&str>,
    expected_id: Option<&str>,
    trust_key: Option<&str>,
) -> Result<ReleaseView, String> {
    let mut skipped = None;
    for release in source
        .releases(repo, token)?
        .into_iter()
        .filter(|release| !release.draft && !release.prerelease)
    {
        let mut assets = Vec::new();
        let mut relevant = false;
        for asset in release
            .assets
            .iter()
            .filter(|asset| is_millypack(&asset.name))
        {
            let bytes = source.asset(repo, asset, token)?;
            let package = match Package::parse(&bytes) {
                Ok(package) => package,
                Err(_) => continue,
            };
            let manifest = match Manifest::parse(package.manifest()) {
                Ok(manifest) => manifest,
                Err(_) => continue,
            };
            if let Some(expected) = expected_id
                && manifest.id != expected
            {
                continue;
            }
            relevant = true;
            let mut compatible = None;
            if let Err(error) = manifest.check(API_VERSION) {
                compatible = Some(error.to_string());
            }
            if !crate::plugin_package::safe_id(&manifest.id) {
                compatible = Some(format!("unsafe plugin id: {}", manifest.id));
            }
            if crate::plugins::is_builtin_id(&manifest.id) {
                compatible = Some(format!(
                    "plugin id is reserved by a built-in: {}",
                    manifest.id
                ));
            }
            let signature_asset = release
                .assets
                .iter()
                .find(|candidate| {
                    candidate
                        .name
                        .eq_ignore_ascii_case(&format!("{}.minisig", asset.name))
                })
                .cloned();
            let signature = match &signature_asset {
                Some(signature_asset) => {
                    let signature_bytes = source.asset(repo, signature_asset, token)?;
                    let signature = String::from_utf8(signature_bytes)
                        .map_err(|_| format!("{}: signature is not UTF-8", signature_asset.name))?;
                    signature_status(&bytes, Some(&signature), trust_key)
                }
                None => SignatureStatus::Unsigned,
            };
            assets.push(AssetView {
                asset: asset.clone(),
                sha256: sha256(&bytes),
                manifest,
                signature_asset,
                signature,
                compatible,
            });
        }
        if assets.iter().any(|asset| asset.compatible.is_none()) {
            let commit = source.commit(repo, &release, token)?;
            return Ok(ReleaseView {
                repo: repo.clone(),
                tag: release.tag,
                name: release.name,
                commit,
                body: release.body,
                skipped,
                assets,
            });
        }
        if relevant && skipped.is_none() {
            skipped = Some(release.tag.clone());
        }
    }
    Err(match skipped {
        Some(tag) => {
            format!("no compatible release found; {tag} is not compatible with this Milly version")
        }
        None => match expected_id {
            Some(id) => format!("no compatible release found for {id}"),
            None => "no release with .millypack assets found".into(),
        },
    })
}

fn is_millypack(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".millypack")
}

/// Pick a default asset only when the choice is unambiguous.
pub fn default_asset(release: &ReleaseView) -> Option<usize> {
    let compatible: Vec<usize> = release
        .assets
        .iter()
        .enumerate()
        .filter(|(_, asset)| asset.compatible.is_none())
        .map(|(index, _)| index)
        .collect();
    if compatible.len() == 1 {
        compatible.first().copied()
    } else if release.assets.len() == 1 {
        Some(0)
    } else {
        None
    }
}

fn signature_status(
    data: &[u8],
    signature: Option<&str>,
    trust_key: Option<&str>,
) -> SignatureStatus {
    let Some(signature) = signature else {
        return SignatureStatus::Unsigned;
    };
    match trust_key {
        Some(key) => match verify_signature(data, signature.trim(), key) {
            Ok(()) => SignatureStatus::Verified,
            Err(error) => SignatureStatus::Invalid(error),
        },
        None => SignatureStatus::Unverified,
    }
}

/// Download the selected asset again, verify it against the previewed digest
/// and install the complete pack with GitHub source metadata.
pub struct GithubInstall<'a> {
    pub source: &'a dyn Source,
    pub scope: &'a Path,
    pub cache: &'a PackageCache,
    pub repo: &'a RepoRef,
    pub token: Option<&'a str>,
    pub trust_key: Option<&'a str>,
    pub release: &'a ReleaseView,
    pub asset: &'a AssetView,
}

pub fn install(request: GithubInstall<'_>) -> Result<PluginLockEntry, String> {
    let GithubInstall {
        source,
        scope,
        cache,
        repo,
        token,
        trust_key,
        release,
        asset,
    } = request;
    if !asset.can_install() {
        return Err(format!(
            "{} cannot be installed: {}",
            asset.asset.name,
            asset
                .compatible
                .as_deref()
                .or(match &asset.signature {
                    SignatureStatus::Invalid(error) => Some(error.as_str()),
                    _ => None,
                })
                .unwrap_or("the asset is not installable")
        ));
    }
    let bytes = source.asset(repo, &asset.asset, token)?;
    if !sha256(&bytes).eq_ignore_ascii_case(&asset.sha256) {
        return Err(format!(
            "{}: release asset changed; check the repository again",
            asset.asset.name
        ));
    }
    let signature = match &asset.signature_asset {
        Some(signature_asset) => {
            let bytes = source.asset(repo, signature_asset, token)?;
            Some(
                String::from_utf8(bytes)
                    .map_err(|_| format!("{}: signature is not UTF-8", signature_asset.name))?,
            )
        }
        None => None,
    };
    let trust = CatalogTrust {
        public_key: trust_key.map(str::to_owned),
        require_signature: false,
    };
    let slug = repo.slug();
    let locked = install_verified(
        scope,
        InstallRequest {
            bytes: &bytes,
            sha256: &asset.sha256,
            id: &asset.manifest.id,
            version: Some(&asset.manifest.version),
            signature: signature.as_deref(),
            trust: &trust,
            allow_unverified_signature: !matches!(
                asset.signature,
                SignatureStatus::Verified | SignatureStatus::Invalid(_)
            ),
            source: PluginSource::GitHub,
            repo: Some(&slug),
            tag: Some(&release.tag),
            commit: Some(&release.commit),
        },
    )?;
    if let Err(error) = cache.store(&locked, &bytes, signature.as_deref()) {
        report!("plugin cache: {error}");
    }
    Ok(locked)
}

fn github_get(
    url: &str,
    token: Option<&str>,
    accept: &str,
    what: &str,
    etag: Option<&str>,
) -> Result<ureq::Response, String> {
    let agent =
        aquilum_core::web_agent::agent("plugin github", aquilum_core::web_agent::TRANSFER_TIMEOUT);
    let mut request = agent
        .get(url)
        .set("Accept", accept)
        .set("X-GitHub-Api-Version", "2022-11-28");
    if let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    if let Some(etag) = etag {
        request = request.set("If-None-Match", etag);
    }
    request.call().map_err(|error| github_error(error, what))
}

fn get_json<T: DeserializeOwned>(
    url: &str,
    token: Option<&str>,
    cache: Option<&Path>,
    what: &str,
) -> Result<T, String> {
    let (cached, etag) = read_cache(cache, url);
    let response = github_get(
        url,
        token,
        "application/vnd.github+json",
        what,
        etag.as_deref(),
    )?;
    let status = response.status();
    let new_etag = response.header("etag").map(str::to_owned);
    let bytes = if status == 304 {
        cached.ok_or_else(|| format!("GitHub returned 304 without a cached response for {url}"))?
    } else {
        let body = read_limited(response, MAX_JSON_BYTES, what)?;
        store_cache(cache, url, &body, new_etag.as_deref());
        body
    };
    serde_json::from_slice(&bytes)
        .map_err(|error| format!("GitHub: invalid response while {what}: {error}"))
}

fn cache_file(root: &Path, url: &str) -> std::path::PathBuf {
    root.join(format!("{}.json", sha256(url.as_bytes())))
}

fn read_cache(cache: Option<&Path>, url: &str) -> (Option<Vec<u8>>, Option<String>) {
    let Some(root) = cache else {
        return (None, None);
    };
    let path = cache_file(root, url);
    let body = fs::read(&path).ok();
    let etag = fs::read_to_string(path.with_extension("etag"))
        .ok()
        .map(|etag| etag.trim().to_owned())
        .filter(|etag| !etag.is_empty());
    if body.is_some() && etag.is_some() {
        (body, etag)
    } else {
        (None, None)
    }
}

fn store_cache(cache: Option<&Path>, url: &str, body: &[u8], etag: Option<&str>) {
    let (Some(root), Some(etag)) = (cache, etag) else {
        return;
    };
    let path = cache_file(root, url);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&path, body);
    let _ = fs::write(path.with_extension("etag"), etag);
}

fn read_limited(response: ureq::Response, limit: u64, what: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("GitHub: {what}: {error}"))?;
    if bytes.len() as u64 > limit {
        return Err(format!(
            "GitHub: {what} is larger than {} MiB",
            limit / (1024 * 1024)
        ));
    }
    Ok(bytes)
}

fn github_error(error: ureq::Error, what: &str) -> String {
    match error {
        ureq::Error::Status(401, _) => format!("GitHub: token rejected while {what}"),
        ureq::Error::Status(403, response) => {
            if response.header("x-ratelimit-remaining") == Some("0") {
                format!("GitHub rate limit reached while {what}; add a token or try later")
            } else {
                format!("GitHub denied access while {what}")
            }
        }
        ureq::Error::Status(429, _) => {
            format!("GitHub rate limit reached while {what}; add a token or try later")
        }
        ureq::Error::Status(404, _) => format!(
            "GitHub: repository or release not found while {what}; for a private repository check the token"
        ),
        ureq::Error::Status(status, _) => format!("GitHub returned HTTP {status} while {what}"),
        ureq::Error::Transport(error) => format!("GitHub network error while {what}: {error}"),
    }
}

fn is_sha(value: &str) -> bool {
    value.len() == 40 && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn encode_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(*byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    use crate::plugin_cache::PackageCache;
    use crate::plugin_lock::PluginLock;

    struct Fake {
        releases: Vec<Release>,
        assets: HashMap<u64, Vec<u8>>,
        commits: HashMap<String, String>,
    }

    impl Fake {
        fn new(
            releases: Vec<Release>,
            assets: &[(u64, Vec<u8>)],
            commits: &[(&str, &str)],
        ) -> Self {
            Fake {
                releases,
                assets: assets.iter().cloned().collect(),
                commits: commits
                    .iter()
                    .map(|(tag, commit)| ((*tag).to_owned(), (*commit).to_owned()))
                    .collect(),
            }
        }
    }

    impl Source for Fake {
        fn releases(&self, _repo: &RepoRef, _token: Option<&str>) -> Result<Vec<Release>, String> {
            Ok(self.releases.clone())
        }

        fn asset(
            &self,
            _repo: &RepoRef,
            asset: &Asset,
            _token: Option<&str>,
        ) -> Result<Vec<u8>, String> {
            self.assets
                .get(&asset.id)
                .cloned()
                .ok_or_else(|| format!("missing fake asset {}", asset.id))
        }

        fn commit(
            &self,
            _repo: &RepoRef,
            release: &Release,
            _token: Option<&str>,
        ) -> Result<String, String> {
            Ok(self
                .commits
                .get(&release.tag)
                .cloned()
                .unwrap_or_else(|| format!("commit-{}", release.tag)))
        }
    }

    fn repo() -> RepoRef {
        RepoRef {
            owner: "owner".into(),
            name: "repo".into(),
        }
    }

    fn asset(id: u64, name: &str) -> Asset {
        Asset {
            id,
            name: name.into(),
            size: 1,
        }
    }

    fn release(tag: &str, assets: Vec<Asset>) -> Release {
        Release {
            tag: tag.into(),
            name: Some(format!("Release {tag}")),
            prerelease: false,
            draft: false,
            commitish: String::new(),
            assets,
            body: None,
        }
    }

    #[test]
    fn api_release_body_is_kept() {
        let json = r#"{"tag_name":"v1.0.0","name":"Demo","prerelease":false,"draft":false,"target_commitish":"main","assets":[],"body":"Release notes"}"#;
        let api: ApiRelease = serde_json::from_str(json).unwrap();
        let release = Release::from(api);
        assert_eq!(release.body.as_deref(), Some("Release notes"));
    }

    fn pack(id: &str, version: &str, api_version: u32, assets: &[(&str, &[u8])]) -> Vec<u8> {
        let manifest = format!(
            "id = \"{id}\"\nname = \"Demo\"\nversion = \"{version}\"\napi_version = {api_version}\nentry = \"main.lua\"\n"
        );
        let lua = "milly.log('github')";
        let mut entries: Vec<(&str, &[u8])> = vec![
            ("manifest.toml", manifest.as_bytes()),
            ("main.lua", lua.as_bytes()),
        ];
        entries.extend_from_slice(assets);
        crate::plugin_package::test_archive(&entries)
    }

    #[test]
    fn repository_forms_are_parsed_and_other_hosts_are_rejected() {
        let expected = RepoRef {
            owner: "owner".into(),
            name: "repo".into(),
        };
        for input in [
            "owner/repo",
            "https://github.com/owner/repo",
            "https://github.com/owner/repo.git",
            "github.com/owner/repo/",
            "www.github.com/owner/repo",
        ] {
            assert_eq!(parse_repo(input).unwrap(), expected, "{input}");
        }
        for input in [
            "",
            "owner",
            "../repo",
            "owner/repo/extra",
            "https://gitlab.com/owner/repo",
            "owner/repo?tab=readme",
        ] {
            assert!(parse_repo(input).is_err(), "{input}");
        }
    }

    #[test]
    fn the_newest_incompatible_release_falls_back_to_an_older_one() {
        let newer = pack("demo.lua", "2.0.0", API_VERSION + 1, &[]);
        let older = pack("demo.lua", "1.0.0", API_VERSION, &[]);
        let fake = Fake::new(
            vec![
                release("v2.0.0", vec![asset(2, "demo-2.millypack")]),
                release("v1.0.0", vec![asset(1, "demo-1.millypack")]),
            ],
            &[(2, newer), (1, older)],
            &[("v1.0.0", "commit-1")],
        );
        let view = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        assert_eq!(view.tag, "v1.0.0");
        assert_eq!(view.commit, "commit-1");
        assert_eq!(view.skipped.as_deref(), Some("v2.0.0"));
        assert_eq!(view.assets.len(), 1);
        assert_eq!(view.assets[0].manifest.version, "1.0.0");
    }

    #[test]
    fn drafts_and_prereleases_are_not_offered() {
        let stable = pack("demo.lua", "1.0.0", API_VERSION, &[]);
        let mut draft = release("v3", vec![asset(3, "demo-3.millypack")]);
        draft.draft = true;
        let mut prerelease = release("v2", vec![asset(2, "demo-2.millypack")]);
        prerelease.prerelease = true;
        let fake = Fake::new(
            vec![
                draft,
                prerelease,
                release("v1", vec![asset(1, "demo.millypack")]),
            ],
            &[
                (3, pack("demo.lua", "3.0.0", API_VERSION, &[])),
                (2, pack("demo.lua", "2.0.0", API_VERSION, &[])),
                (1, stable),
            ],
            &[("v1", "commit")],
        );
        let view = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        assert_eq!(view.tag, "v1");
        assert_eq!(view.skipped, None);
    }

    #[test]
    fn several_assets_are_listed_and_only_an_unambiguous_default_is_selected() {
        let first = pack("demo.lua", "1.0.0", API_VERSION, &[]);
        let second = pack("demo.lua", "1.0.1", API_VERSION, &[]);
        let fake = Fake::new(
            vec![release(
                "v1",
                vec![asset(1, "demo-a.millypack"), asset(2, "demo-b.millypack")],
            )],
            &[(1, first), (2, second)],
            &[("v1", "commit")],
        );
        let view = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        assert_eq!(view.assets.len(), 2);
        assert_eq!(default_asset(&view), None);

        let incompatible = pack("demo.lua", "2.0.0", API_VERSION + 1, &[]);
        let fake = Fake::new(
            vec![release(
                "v2",
                vec![asset(1, "demo-a.millypack"), asset(2, "demo-b.millypack")],
            )],
            &[
                (1, pack("demo.lua", "1.0.0", API_VERSION, &[])),
                (2, incompatible),
            ],
            &[("v2", "commit")],
        );
        let view = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        assert_eq!(default_asset(&view), Some(0));
        assert!(view.assets[1].compatible.is_some());
    }

    #[test]
    fn an_update_scan_ignores_releases_for_other_plugin_ids() {
        let other = pack("other.lua", "1.0.0", API_VERSION, &[]);
        let demo = pack("demo.lua", "1.0.0", API_VERSION, &[]);
        let fake = Fake::new(
            vec![
                release("v2", vec![asset(2, "other.millypack")]),
                release("v1", vec![asset(1, "demo.millypack")]),
            ],
            &[(2, other), (1, demo)],
            &[("v1", "commit-demo")],
        );
        let view = resolve_latest(&fake, &repo(), None, Some("demo.lua"), None).unwrap();
        assert_eq!(view.tag, "v1");
        assert_eq!(view.skipped, None);
        assert_eq!(view.assets[0].manifest.id, "demo.lua");
    }

    #[test]
    fn signature_assets_mark_unsigned_unverified_and_invalid_packages() {
        let package = pack("demo.lua", "1.0.0", API_VERSION, &[]);
        let fake = Fake::new(
            vec![release(
                "v1",
                vec![
                    asset(1, "demo.millypack"),
                    asset(2, "demo.millypack.minisig"),
                ],
            )],
            &[(1, package), (2, b"not a minisign signature".to_vec())],
            &[("v1", "commit")],
        );
        let unverified = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        assert_eq!(unverified.assets[0].signature, SignatureStatus::Unverified);
        let invalid = resolve_latest(
            &fake,
            &repo(),
            None,
            None,
            Some("RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3"),
        )
        .unwrap();
        assert!(matches!(
            invalid.assets[0].signature,
            SignatureStatus::Invalid(_)
        ));
    }

    #[test]
    fn a_valid_signature_is_verified() {
        // Sample key/signature from minisign-verify's README, over b"test".
        let key = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
        let signature = "untrusted comment: signature from minisign secret key\nRWQf6LRCGA9i59SLOFxz6NxvASXDJeRtuZykwQepbDEGt87ig1BNpWaVWuNrm73YiIiJbq71Wi+dP9eKL8OC351vwIasSSbXxwA=\ntrusted comment: timestamp:1555779966\tfile:test\nQtKMXWyYcwdpZAlPF7tE2ENJkRd1ujvKjlj1m9RtHTBnZPa5WKU5uWRs5GoP5M/VqE81QFuMKI5k/SfNQUaOAA==";
        assert_eq!(
            signature_status(b"test", Some(signature), Some(key)),
            SignatureStatus::Verified
        );
        assert!(matches!(
            signature_status(b"tost", Some(signature), Some(key)),
            SignatureStatus::Invalid(_)
        ));
        assert_eq!(
            signature_status(b"test", Some(signature), None),
            SignatureStatus::Unverified
        );
        assert_eq!(
            signature_status(b"test", None, Some(key)),
            SignatureStatus::Unsigned
        );
    }

    #[test]
    fn install_records_github_source_and_caches_the_archive() {
        let vault = tempfile::tempdir().unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = PackageCache::new(cache_dir.path());
        let bytes = pack(
            "demo.lua",
            "0.3.0",
            API_VERSION,
            &[("assets/pixel.png", b"image")],
        );
        let fake = Fake::new(
            vec![release("v0.3.0", vec![asset(1, "demo.millypack")])],
            &[(1, bytes.clone())],
            &[("v0.3.0", "commit-0.3.0")],
        );
        let view = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        install(GithubInstall {
            source: &fake,
            scope: vault.path(),
            cache: &cache,
            repo: &repo(),
            token: None,
            trust_key: None,
            release: &view,
            asset: &view.assets[0],
        })
        .unwrap();
        let folder = vault.path().join(".milly/plugins/demo.lua");
        assert!(folder.join("manifest.toml").is_file());
        assert_eq!(
            std::fs::read(folder.join("assets/pixel.png")).unwrap(),
            b"image"
        );
        let (lock, error) = PluginLock::load(Some(vault.path()));
        assert_eq!(error, None);
        assert_eq!(lock.plugin.len(), 1);
        assert_eq!(lock.plugin[0].source, PluginSource::GitHub);
        assert_eq!(lock.plugin[0].repo.as_deref(), Some("owner/repo"));
        assert_eq!(lock.plugin[0].tag.as_deref(), Some("v0.3.0"));
        assert_eq!(lock.plugin[0].commit.as_deref(), Some("commit-0.3.0"));
        assert_eq!(
            lock.plugin[0].sha256.as_deref(),
            Some(sha256(&bytes).as_str())
        );

        let cached = cache.entries("demo.lua").pop().unwrap();
        assert_eq!(cached.source, PluginSource::GitHub);
        assert_eq!(cached.repo.as_deref(), Some("owner/repo"));
        assert_eq!(cached.tag.as_deref(), Some("v0.3.0"));
        assert_eq!(cached.commit.as_deref(), Some("commit-0.3.0"));
    }

    #[test]
    fn json_cache_round_trips_and_clears() {
        let data = tempfile::tempdir().unwrap();
        let root = data.path().join(CACHE_FOLDER);
        store_cache(
            Some(&root),
            "https://api.example/releases",
            b"body",
            Some("\"etag\""),
        );
        let (body, etag) = read_cache(Some(&root), "https://api.example/releases");
        assert_eq!(body.as_deref(), Some(&b"body"[..]));
        assert_eq!(etag.as_deref(), Some("\"etag\""));
        assert_eq!(
            read_cache(Some(&root), "https://api.example/other"),
            (None, None)
        );
        clear_cache(data.path()).unwrap();
        assert!(
            read_cache(Some(&root), "https://api.example/releases")
                .0
                .is_none()
        );
    }

    #[test]
    fn an_asset_that_changes_after_checking_is_rejected() {
        let vault = tempfile::tempdir().unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = PackageCache::new(cache_dir.path());
        let first = pack("demo.lua", "0.3.0", API_VERSION, &[]);
        let fake = Fake::new(
            vec![release("v0.3.0", vec![asset(1, "demo.millypack")])],
            &[(1, first)],
            &[("v0.3.0", "commit")],
        );
        let view = resolve_latest(&fake, &repo(), None, None, None).unwrap();
        install(GithubInstall {
            source: &fake,
            scope: vault.path(),
            cache: &cache,
            repo: &repo(),
            token: None,
            trust_key: None,
            release: &view,
            asset: &view.assets[0],
        })
        .unwrap();
        let changed = Fake::new(
            vec![release("v0.3.0", vec![asset(1, "demo.millypack")])],
            &[(1, pack("demo.lua", "0.4.0", API_VERSION, &[]))],
            &[("v0.3.0", "commit")],
        );
        let error = install(GithubInstall {
            source: &changed,
            scope: vault.path(),
            cache: &cache,
            repo: &repo(),
            token: None,
            trust_key: None,
            release: &view,
            asset: &view.assets[0],
        })
        .unwrap_err();
        assert!(error.contains("changed"), "{error}");
        let manifest =
            std::fs::read_to_string(vault.path().join(".milly/plugins/demo.lua/manifest.toml"))
                .unwrap();
        assert!(manifest.contains("0.3.0"));
    }
}
