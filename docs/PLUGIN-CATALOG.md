# Plugin catalog and installation

This is the server-side distribution format (ADR-0024). The installer is
implemented in `native/src/plugin_catalog.rs`; Settings → Plugins drives it.

The current package format is `.millypack` v2 (ADR-0032); legacy JSON packages
remain accepted for existing catalogs.

GitHub Releases are a separate install source with its own confirmation and
token flow; see [GITHUB-PLUGINS.md](GITHUB-PLUGINS.md). Both sources share the
package cache and rollback mechanics.

## Catalog

The official signed catalog is published by
[`32odin/milly-extras`](https://github.com/32odin/milly-extras) at
`https://32odin.github.io/milly-extras/catalog.json`. An empty **Catalog URL**
uses it automatically; a non-empty value overrides it for self-hosted catalogs.

Settings -> Plugins offers **Open extension catalog** (the Extensions window),
which lists available plugins and themes from this catalog and performs
Install/Update/Apply actions with one click. The technical catalog URL, trust
key and manual refresh stay under Advanced for operators.

The catalog is JSON, served over HTTPS. The optional `themes` array lists
curated themes with `id`, `name`, `description`, `mode`, `download` TOML URL,
`preview` PNG URL and `license`; the optional `presets` array lists vault
profile templates with `id`, `name`, `description` and a `download` TOML URL.
Older clients ignore arrays they do not know:

```json
{
  "plugins": [
    {
      "id": "demo.lua",
      "name": "Demo Lua pack",
      "version": "0.1.0",
      "download": "https://plugins.example/demo-0.1.0.millypack",
      "sha256": "…64 hex chars…",
      "signature": "untrusted comment: …\nRWQ…\ntrusted comment: …\n…",
      "description": "Optional"
    }
  ]
}
```

`Catalog::fetch_cached(url, cache_dir)` downloads and parses it with the shared
`ureq` agent and a transfer timeout. Catalog refresh is conditional (delta
updates, ADR-0035): when the app-level cache `plugin-catalog-cache/` has an
`ETag` or `Last-Modified` validator for the URL, the request sends
`If-None-Match` / `If-Modified-Since`. A `304 Not Modified` response reuses
the cached JSON and shows **Catalog is up to date**; a normal response
replaces the cache. Responses are capped at 8 MiB. `Catalog::fetch(url)` is
the uncached wrapper.

## Package

A `.millypack` is a ZIP archive:

```text
manifest.toml
main.lua
assets/**          # optional images/fonts read by scenes
signature.minisig  # optional metadata, preserved as-is
checksums.toml     # optional metadata, preserved as-is
```

`manifest.toml` is the normal pack manifest (see [LUA-PLUGINS.md](LUA-PLUGINS.md)).
API v4 adds optional `author`, `repo` (legacy `repository` accepted), `homepage`
and `funding_url` fields; `api_version` is checked before anything is written.
API v6 exposes active plugin versions to block/base renderers (`ctx.plugin_versions`),
so Bases `requires` can check version ranges (ADR-0041); API v7 folds duplicated
render request fields into `RenderContext` (ADR-0042); API v8 adds cancellable
subscriptions (ADR-0043); API v9 adds indexed Markdown tasks and clickable scene
hits for Lua blocks (ADR-0060); API v10 adds active-note links/document path
and `open:` hits for fenced blocks (ADR-0061); API v11 adds local
`today`/`hour` context and `modified_ms` note metadata (ADR-0062); API v12
adds host-handled inbox triage block hits (`move:`, `tag:`, `new:`,
`undo:inbox`, ADR-0063); API v13 adds FSRS card review hits (`review:`,
`undo:fsrs`, ADR-0064); API v14 adds the `git` permission and `GitApi` for
explicit local Git commands (ADR-0065); API v15 adds main-area plugin tabs
(`milly.tab`, `CommandResult::tab`) and the host omnibox query (ADR-0067);
older manifests keep loading.

The installer still accepts the legacy JSON object with the manifest and the
Lua source:

```json
{
  "manifest": "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
  "main_lua": "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n"
}
```

`sha256` in the catalog is computed over the **raw package bytes** (ZIP or
legacy JSON). The optional catalog `signature` covers the same raw bytes. The
optional `.millypack` metadata files are preserved but not verified in W7.55.

## Settings

The global settings section **Plugins** stores:

- **Catalog URL** - the JSON catalog endpoint; empty uses the official
  `milly-extras` catalog (`PRODUCTION_CATALOG_URL`).
- **Trusted minisign key** - public key for package signatures. Empty means
  the built-in Milly catalog key (`PRODUCTION_TRUST_KEY`, key id
  `7B35E58BFC4ECADE`, ADR-0035); paste an operator key to override it.
- **Require signatures** - reject unsigned catalog packages (on by default).
- **Plugin settings** - per-plugin text, number and boolean values, stored in
  `.milly/plugin-settings.json` next to the packs.
- **Safe mode** (vault profile `safe_mode`) - new vaults keep third-party
  packs installed but inactive until explicitly enabled; dangerous permissions
  are confirmed and stored per plugin in `vault.toml` (`[plugins.grants]`).
  Legacy profiles without the key keep the old behaviour.
- **Plugin journal** - local `plugin-journal.json` in app data records plugin
  launches, safe-mode denials, failures, grants, installs and enable/disable
  actions; shown in Settings -> Plugins -> Advanced with a clear action.

These are app-wide, not vault-scoped: the same trust root applies to every vault.

## UI

Settings → **Plugins**:

- edit catalog URL and trusted key;
- toggle **Require signatures**;
- **Refresh catalog** fetches the JSON in the background;
- each entry shows name/id/version and an **Install** button;
- the installed version is read from `.milly/plugins/<id>/manifest.toml`:
  - same version → disabled **Installed**;
  - older version → **Update** (re-runs the verified install);
  - not installed → **Install**.

Installing runs in a background job, then reloads the plugin host and refreshes
the settings card. Errors (network, hash, signature, reserved id) stay in the
status row. A row with a cached previous version also offers **Roll back**;
**Package cache** at the bottom shows the cached package count/size and a
**Clear cache** button.

## Cache and rollback

Downloaded packages are cached app-wide in `plugin-cache/<id>/<version>/`
(`package.json` — a historical file name for the raw package bytes, ZIP or JSON
— plus `meta.json` with SHA-256, optional signature and source metadata for
GitHub installs). The vault only holds the active pack. The cache keeps the
current and one previous version per plugin and is never synced. Because the
raw archive is kept, rollback restores the complete pack including assets.

**Roll back** asks for confirmation, re-verifies the cached SHA-256 and signature,
writes that version to the vault pack, and updates `plugins.lock`. It only
offers a cached version older than the installed one. **Clear cache** removes the
cached packages (installed plugins keep working; rollback disappears until a
package is downloaded again); it also clears the catalog HTTP cache and the
GitHub API cache. An install or update first checks the package cache for an
identical id, version and SHA-256 and reuses those bytes without downloading;
verification still runs on the reused package.

## Install flow

1. Download the package bytes (HTTPS).
2. Verify SHA-256 against the catalog entry.
3. Parse the ZIP or legacy JSON package; reject unsafe ids, built-in ids,
   manifest/version/api mismatches and unsafe archive entries. Inspect the
   manifest permissions before writing anything.
   If the package requests dangerous permissions (`vault_write`, `network`,
   `filesystem`, `microphone`, `git`) on install, or adds them / misses a safe-mode
   grant on update, show one confirmation dialog; cancelling writes nothing.
   Confirmed installs grant those permissions in `vault.toml` and enable the
   pack automatically.
4. Write into a staging folder under `<vault>/.milly/` and swap it with:
   ```text
   <vault>/.milly/plugins/<id>/manifest.toml
   <vault>/.milly/plugins/<id>/main.lua
   <vault>/.milly/plugins/<id>/assets/**
   ```
   The swap removes stale assets. A failed parse, extraction or swap keeps the
   previous pack intact.
5. Upsert the entry in `<vault>/.milly/plugins.lock` with
   `source = "server"`, version and SHA-256.
6. Cache the verified package in app data (`plugin-cache/<id>/<version>/`) and
   prune to two versions.
7. The pack becomes active on the next `install_plugins` (open/switch/reload).

The vault copy is the source of truth: it travels with Syncthing and works
offline. A server update is explicit; the lock pins the version.

## Security status

- SHA-256 protects integrity against a corrupted download or a catalog typo.
- HTTPS protects transport.
- A catalog entry may carry a detached **minisign** `signature` over the raw
  package bytes. The installer verifies it against a local `CatalogTrust`:
  ```rust
  CatalogTrust {
      public_key: Some("RWQ…".into()), // minisign public key
      require_signature: true,
  }
  ```
  A signed package with no trust key is rejected; an unsigned package is
  rejected when `require_signature` is set (the recommended production policy).
- Native dylibs are never accepted. Only the portable manifest + Lua pack format.
- `.millypack` entries are checked before extraction: absolute paths, `..`/`.`
  segments, backslashes, drive/ADS colons, duplicate or case-colliding names,
  symlinks, encrypted entries and unknown entries are rejected; extraction is
  capped at 4096 entries and 64 MiB uncompressed.
- Embedded `.millypack` signature/checksum metadata is not trusted by W7.55;
  only the catalog-level artifact hash/signature is enforced.
- Permissions remain manifest-declared and apply while the plugin runs.

The built-in production catalog key is `PRODUCTION_TRUST_KEY` in
`aquilum-app/core/src/settings/models.rs` (minisign public key id
`7B35E58BFC4ECADE`,
`RWTeyk78i+U1e09E90THRCX9lj+AOFy1xTx8wepY/49sOkyt1HxINbGL`). Catalog
installs and server-sourced rollbacks use the operator-supplied `trust_key`
when set, otherwise this key. GitHub releases are a separate trust domain and
only use an explicitly configured operator key. The private signing key is
kept by maintainers outside the repository; rotation means changing the
constant or setting an operator key.

## Publishing and signing

Catalog publishing and signing live in
[`32odin/milly-extras`](https://github.com/32odin/milly-extras): contributors
open pull requests with plugin sources or themes, CI validates and builds
deterministic `.millypack` archives, signs them with the catalog minisign key
stored in the repository's GitHub Actions secret, creates per-version GitHub
Releases and regenerates `catalog.json` on Pages. The app only verifies
signatures.

## Themes from the catalog

Theme entries point at `themes/<id>/theme.toml` on GitHub Pages. Installing a
theme downloads the TOML (capped at 64 KiB), parses and validates it with the
same `milly-theme` rules as a manual theme, saves it atomically to
`.milly/themes/<id>/theme.toml` and sets `appearance.theme` in the vault
profile, so the UI applies it live. If the theme file is already installed, the
Apply button reuses the local copy without downloading again.

## Theme previews and vault presets

- Theme rows in the Extensions window download `preview.png` in the background
  into the app-level catalog cache (`plugin-catalog-cache/previews/<id>.png`)
  and draw a rounded 128x72 thumbnail next to the theme. Previews are
  best-effort: a missing or malformed PNG leaves the row without an image and
  never blocks catalog loading. Clearing the catalog cache removes previews.
- Preset entries point at `presets/<id>/vault.toml` on GitHub Pages. **Apply
  profile** downloads and validates the TOML (64 KiB cap, valid `#rrggbb`
  accent), then atomically replaces `<vault>/.milly/vault.toml`; the vault
  theme and plugin allowlist reload live. Presets contain no app settings,
  tokens or secrets. Existing profile backups are not kept automatically; a
  user can reinstall another preset or edit `vault.toml` to change it.
- A local developer folder for packs is a plugin feature, not a catalog
  source; see LUA-PLUGINS.md (Developer folder).
