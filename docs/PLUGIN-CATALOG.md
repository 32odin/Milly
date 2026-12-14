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
  "manifest": "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 0\nentry = \"main.lua\"\n",
  "main_lua": "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n"
}
```

`sha256` in the catalog is computed over the **raw package bytes**.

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
6. The pack becomes active on the next `install_plugins` (open/switch/reload).

The vault copy is the source of truth: it travels with Syncthing and works
offline. A server update is explicit; the lock pins the version.

## Security status

- SHA-256 protects integrity against a corrupted download or a catalog typo.
- HTTPS protects transport.
- **Signatures are not verified yet.** The catalog/package format has room for a
  detached Ed25519/minisign signature; the public key and verification step are
  the next security slice.
- Native dylibs are never accepted. Only the portable manifest + Lua pack format.
- Permissions remain manifest-declared and apply while the plugin runs.

## Not implemented yet

- Catalog browser / install-update UI.
- Signature verification and a trusted public key.
- Delta updates, rollback and per-version package cache.
- Installing into a shared app-level cache (vault copy is currently the only
  destination).
