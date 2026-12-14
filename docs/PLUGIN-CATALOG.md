# Plugin catalog and installation

This is the server-side distribution format (ADR-0024). The installer is
implemented in `native/src/plugin_catalog.rs`; the catalog browser UI is the next
slice.

## Catalog

The catalog is JSON, served over HTTPS:

```json
{
  "plugins": [
    {
      "id": "demo.lua",
      "name": "Demo Lua pack",
      "version": "0.1.0",
      "download": "https://plugins.example/demo-0.1.0.json",
      "sha256": "…64 hex chars…",
      "signature": "untrusted comment: …\nRWQ…\ntrusted comment: …\n…",
      "description": "Optional"
    }
  ]
}
```

`Catalog::fetch(url)` downloads and parses it with the shared `ureq` agent and a
transfer timeout.

## Package

A package is JSON with the manifest and the Lua source:

```json
{
  "manifest": "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
  "main_lua": "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n"
}
```

`sha256` in the catalog is computed over the **raw package bytes**.

## Settings

The global settings section **Plugins** stores:

- **Catalog URL** - the JSON catalog endpoint.
- **Trusted minisign key** - public key for package signatures.
- **Require signatures** - reject unsigned catalog packages (on by default).
- **Plugin settings** - per-plugin text, number and boolean values, stored in
  `.milly/plugin-settings.json` next to the packs.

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
(`package.json` plus `meta.json` with SHA-256 and optional signature). The vault
only holds the active pack. The cache keeps the current and one previous version
per plugin and is never synced.

**Roll back** asks for confirmation, re-verifies the cached SHA-256 and signature,
writes that version to the vault pack, and updates `plugins.lock`. It only
offers a cached version older than the installed one. **Clear cache** removes the
cached packages (installed plugins keep working; rollback disappears until a
package is downloaded again).

## Install flow

1. Download the package bytes (HTTPS).
2. Verify SHA-256 against the catalog entry.
3. Reject unsafe ids, built-in ids and manifest/version/api mismatches.
4. Write:
   ```text
   <vault>/.milly/plugins/<id>/manifest.toml
   <vault>/.milly/plugins/<id>/main.lua
   ```
   with temp-file + rename.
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
- Permissions remain manifest-declared and apply while the plugin runs.

The production catalog public key and a settings/UI field for it are still to be
chosen; until then the code supports verification and tests with a sample
minisign key.

## Not implemented yet

- The production trust key for a public catalog (the settings field and
  verification already work with an operator-supplied key).
- Delta updates.
- A shared app-level plugin install cache (the package cache is only for
  rollback; installed packs still live in the vault).
