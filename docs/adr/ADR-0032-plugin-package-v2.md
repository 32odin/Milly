# ADR-0032: Plugin package format v2 and manifest metadata

**Status:** Accepted
**Date:** 2026-12-14

## Context

The catalog package is JSON containing `manifest` and `main_lua` only. Lua
scenes can reference images and fonts, so a package must carry its assets, and
a GitHub release needs one portable artifact that can be installed, updated and
rolled back as a whole. Manifest metadata useful for the plugin page and update
preview is also missing from the public contract.

## Decision

- `API_VERSION` becomes **4**. `Manifest::check` still accepts older manifests
  (`api_version <= expected`, so 0, 1, 2, 3 and 4 load).
- `Manifest` gains optional `author`, `repo`, `homepage` and `funding_url`
  fields. `repo` also accepts the legacy `repository` key. Missing fields stay
  `None`, so existing manifests load unchanged.
- A `.millypack` is a ZIP archive. Its root contains `manifest.toml`,
  `main.lua` and an optional `assets/**` tree. Root files `signature.minisig`
  and `checksums.toml` may be included as signature/checksum metadata.
- W7.55 preserves the optional metadata files but does not verify them.
  Catalog-level SHA-256/minisign verification of the raw artifact remains the
  trust check; W7.56 may consume the embedded metadata for GitHub releases.
- The installer accepts both the new ZIP package and the legacy JSON package
  (`manifest` + `main_lua`). The JSON path remains available until the old
  catalog format is retired.
- Archive entries are checked before extraction: absolute paths, `..` or `.`
  segments, backslashes, drive/ADS colons, duplicate or case-colliding names,
  symlinks, encrypted entries and unknown entries are rejected. Extraction is
  capped at 4096 entries and 64 MiB uncompressed to bound ZIP bombs and stray
  files.
- A package is written into a staging directory under `<vault>/.milly/` and
  swapped with the active pack directory. A failed extraction or swap leaves
  the previous pack intact; a successful update removes stale assets. The
  package cache stores the raw archive bytes, so rollback restores the complete
  pack including assets.
- The manifest `id`/`version` still have to match the catalog entry, and
  `api_version` is checked before the pack is written.

## Consequences

- One `.millypack` can be installed from a catalog, cached and restored
  offline. A pack with an image or glyph asset renders from the installed vault
  copy without any extra step.
- Old JSON packages and old `repository` manifests continue to work.
- Embedded signature/checksum files are not trusted by W7.55; verification
  stays on the catalog artifact until the GitHub source slice defines its trust
  flow.
- Existing Rust plugins must be rebuilt for API v4 only to pick up the new
  manifest fields; Lua packs and older manifests do not need to change.

## Related

- [ADR-0024](ADR-0024-plugin-sources.md) - plugin sources and lock format.
- [ADR-0031](ADR-0031-secret-storage.md) - secret settings and API v3.
- [LUA-PLUGINS.md](../LUA-PLUGINS.md) - pack manifest and assets.
- [PLUGIN-CATALOG.md](../PLUGIN-CATALOG.md) - catalog package and install flow.
