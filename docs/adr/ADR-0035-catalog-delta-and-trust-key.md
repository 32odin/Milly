# ADR-0035: Catalog delta updates and built-in trust key

**Status:** Accepted
**Date:** 2026-12-15

## Context

The catalog track was the last open part of the plugin platform plan: catalog
refreshes always downloaded the full JSON, reinstalls always downloaded the
package again, and the catalog trust key had to be pasted by the operator
because no production public key existed. Signed catalog packages therefore
failed on a fresh install with "signed package but no trust key".

## Decision

- **Delta refresh.** `Catalog::fetch_cached(url, cache_dir)` sends
  `If-None-Match` / `If-Modified-Since` when the app-level cache
  (`plugin-catalog-cache/<sha256(url)>.json` plus `.etag` / `.modified`) has
  validators. A `304 Not Modified` response reuses the cached JSON without
  downloading it and reports `CatalogStatus::UpToDate` ("Catalog is up to
  date"); a normal response updates the cache. Responses are capped at 8 MiB.
  The old `Catalog::fetch` remains as an uncached wrapper.
- **Delta install.** `cached_package_bytes(cache, entry)` looks for a package in
  the app-level package cache with the same id, version and SHA-256 as the
  catalog entry. When found, `install_catalog` reuses those bytes and skips the
  download; verification (SHA-256, signature, manifest, atomic write) still
  runs, and the package is not stored twice. A different digest or version is
  downloaded again.
- **Clear cache** also removes the catalog HTTP cache
  (`plugin-catalog-cache/`), next to the package cache and GitHub API cache.
- **Built-in production key.** `PRODUCTION_TRUST_KEY` in
  `core/src/settings/models.rs` holds the Milly catalog minisign public key
  (key id `B235C33605096AFD`,
  `RWT9agkFNsM1sh4XgOgBn9MjNVKMEFy/NSVbctqzo0kLXreiBu0LtU4b`).
  `PluginsSettings::effective_trust_key()` returns the operator-supplied
  `trust_key` when non-empty, otherwise the built-in key. Catalog installs and
  server-sourced rollbacks use it, so signed catalog packages verify on a fresh
  install; the Settings row notes that an empty field means the built-in key.
- **Scope of the built-in key.** It is a catalog trust root only. GitHub
  releases are a separate trust domain and keep using only an explicitly
  configured operator key (empty means unsigned/unverified handling as in
  ADR-0033).
- The private signing key is not stored in the repository; maintainers keep it
  outside the source tree and sign `.millypack` artifacts and catalog
  signatures with it.

## Consequences

- Repeat catalog refreshes transfer nothing when the catalog has not changed;
  reinstalling an identical version does not download the package again.
- Fresh installs verify signed catalog packages out of the box, and an
  operator can still override the trust key in Settings or rotate it by
  changing the constant.
- No public format change; catalog JSON stays the same.
