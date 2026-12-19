# ADR-0059: External extensions repository

**Status:** Implemented
**Date:** 2026-12-19

## Context

Milly keeps built-in plugins (`aquilum-app/plugins/*`, Rust crates compiled into
the app) and built-in themes/tokens (`native/assets/styles/*`) inside the main
repository. Third-party plugins are already distributed outside it: the
catalog installs signed `.millypack` archives, and GitHub releases install from
an author's own repository. Custom vault themes live in
`<vault>/.milly/themes/<name>/theme.toml` and vault profiles in
`<vault>/.milly/vault.toml`.

The official catalog had no public home or publishing tooling: `catalog_url`
defaulted to an empty string and `docs/PLUGIN-CATALOG.md` listed catalog
publishing/signing as not implemented. Curated themes and starter presets had
no shared repository either.

## Decision

- Add a separate repository `32odin/milly-extras` for external extensions:
  plugin sources, curated vault themes, vault preset templates, catalog and
  signing/publication tooling. Its Pages site serves the signed
  `catalog.json` at `https://32odin.github.io/milly-extras/catalog.json`.
- Built-in plugins, built-in themes/tokens and all host code stay in the main
  repository; they are compiled into the app, versioned with `API_VERSION` and
  covered by workspace tests and `ui::lint`.
- `PRODUCTION_CATALOG_URL` in `aquilum-core::settings::models` points to the
  official catalog. An empty `PluginsSettings::catalog_url` resolves to it via
  `effective_catalog_url()` (mirroring `effective_trust_key()`); a non-empty
  value overrides it. The catalog endpoint is still editable in
  Settings -> Plugins -> Advanced.
- Catalog packages remain signed with the existing minisign production key
  (`PRODUCTION_TRUST_KEY`, currently key id `7B35E58BFC4ECADE` after the
  pre-launch rotation on 2026-12-19); the private key lives only in the
  `milly-extras` GitHub Actions secret. Contributors submit pull requests, CI
  builds, signs and publishes after merge; authors may also keep their own
  GitHub release source.
- Themes and presets are distributed from `milly-extras`; the catalog carries
  an optional backward-compatible `themes` array (id, name, description, mode,
  TOML download URL, preview URL) and the Milly Extensions window installs and
  applies a theme to the vault profile. Only MIT/CC0-compatible themes with
  upstream attribution are curated.
- A note page cover/banner feature (frontmatter banner at the top of a note or
  fenced-block cover pack) is a separate future UI/API slice; it is not part of
  this distribution decision.

## Consequences

- A fresh Milly install can refresh and install official catalog packages
  without pasting a URL, while custom/self-hosted catalogs keep working.
- No plugin API or settings persistence format changes; `API_VERSION` stays 8.
- The main repository stays focused on the app; community content and its
  release pipeline live in `32odin/milly-extras` under AGPL-3.0-only with
  per-theme MIT licenses preserved.
