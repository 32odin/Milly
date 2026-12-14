# ADR-0033: GitHub release source for plugins

**Status:** Accepted
**Date:** 2026-12-15

## Context

W7.55 made `.millypack` a self-contained ZIP with assets. Users still had to wait
for a catalog entry before installing a pack, while many authors publish
`.millypack` files directly as GitHub Releases. Private repositories also need
authenticated access. GitHub is a distribution source, not a trust authority:
installed packs still live in the vault and must keep working offline.

## Decision

- `API_VERSION` stays **4**. This slice adds a native distribution source and
  does not change the plugin contract.
- GitHub source lives in `native/src/plugin_github.rs`; Settings → Plugins gains
  a **GitHub** section. Accepted input is `owner/repo` or a `github.com` URL;
  other hosts and extra path segments are rejected.
- Only published GitHub **Releases** are used (not arbitrary branches, tags or
  drafts/prereleases). For every release the installer inspects its
  `.millypack` assets; the newest release with an asset whose manifest passes
  `api_version` is chosen. If the newest release has no compatible asset, the
  next compatible older release is offered and the skipped tag is shown.
- If a release has several `.millypack` assets, all are shown and the user
  chooses. When exactly one asset is API-compatible it is preselected. The
  confirmation shows repository, release/tag, plugin id/name/version,
  permissions, asset SHA-256 and signature status. Nothing installs before the
  user confirms.
- The selected asset is downloaded again at install time and must match the
  previewed SHA-256; a changed asset is rejected. Archive validation and atomic
  folder replacement reuse the W7.55 installer.
- A detached minisign signature made over the raw asset bytes may be published
  as `<asset-name>.minisig`. It is verified with the existing trusted minisign
  key setting. No signature asset means *unsigned*; a signature asset without a
  trusted key means *unverified*; both warn and require confirmation. An invalid
  signature blocks installation. The existing **Require signatures** switch
  remains a catalog policy and does not reject GitHub packs.
- `plugins.lock` gains `source = "github"` with optional `repo`, `tag` and
  `commit` fields. The tag is resolved to a commit SHA through the GitHub API.
  The package cache records the same source fields, so rollback restores the
  full pack and keeps GitHub provenance.
- A GitHub token is optional for public repositories and required for private
  ones. It is stored once in the app-level encrypted secret store under
  `milly.github.token` through a masked Settings field; it never enters the vault,
  settings files or logs. Requests use a bearer token only when one is stored.
- Release/commit JSON responses are cached per URL under
  `<data-dir>/plugin-github-cache/` with their ETag; a conditional `304`
  reuses the body and avoids consuming rate limit. Package artifacts use the
  existing app-level package cache. **Clear cache** clears both caches.
  GitHub API rate-limit responses (403 with no remaining limit) produce a
  clear message suggesting a token and a retry.
- Newer releases are discovered only by the explicit **Check for updates**
  button on a GitHub-sourced plugin. Updates always show the same confirmation
  as a fresh install; nothing installs in the background. Rollback uses the
  cached previous pack when available.

## Consequences

- A repository with a release asset `.millypack` can be installed, updated and
  rolled back from Settings → Plugins without a catalog. After installation the
  vault copy works offline.
- `plugins.lock` keeps enough provenance to show the source and link the
  repository even across restarts.
- Unsigned or unverifiable GitHub releases are an explicit user choice with a
  warning; a configured trusted key still rejects a mismatching signature.
- GitHub API data is cached with ETag validation; package artifacts are cached
  for rollback. Drafts, prereleases, branches, token rotation and automatic
  updates are not part of this slice.

## Related

- [ADR-0024](ADR-0024-plugin-sources.md) - plugin sources and lock format.
- [ADR-0032](ADR-0032-plugin-package-v2.md) - `.millypack` package format.
- [GITHUB-PLUGINS.md](../GITHUB-PLUGINS.md) - user and author guide.
