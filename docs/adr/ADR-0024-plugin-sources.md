# ADR-0024: Plugin sources (built-in, vault, server)

**Status:** Partially implemented (built-in + vault packs + server installer + minisign; UI/trust settings next)
**Date:** 2026-12-14

## Context

Milly should work out of the box with a rich built-in set, but also accept
third-party plugins. A plugin can come from three places:

1. **Built-in** — compiled into the app, always present, no download.
2. **Vault** — a portable pack inside `<vault>/.milly/plugins/<id>/`.
3. **Server** — a remote catalog/repository; the user installs a version, which
   is then cached/installed for the vault.

Syncthing carries the vault, not the app. Therefore a vault plugin must be
portable across Windows/macOS/Linux/Android. Native dylibs and Obsidian's
JavaScript/DOM plugins cannot be the third-party format; the runtime format is a
declarative manifest + sandboxed Lua (later) or a compile-time UI plugin.

## Decision

### Sources and precedence

- `PluginSource { BuiltIn, Vault, Server }`.
- Built-in ids are reserved (`milly.core`, `milly.bases`, ...); a vault/server
  pack cannot replace a built-in with the same id.
- For non-built-in ids, a vault pack wins over a server copy of the same version
  (explicit local override); a different version is a visible conflict, not a
  silent pick.
- The active set is still selected per vault (`plugins.enabled/disabled` in
  `.milly/vault.toml`).

### Built-in catalog

- The installer ships a broad default catalog: Obsidian-syntax/properties,
  templates/daily notes, outline, word count, media, themes, Bases, Dataview,
  Mermaid, math, search, history, export, bookmarks, page preview.
- Built-ins that are safe and useful are enabled by default; heavy/opt-in ones
  (Bases, Dataview, Mermaid, math, export) can be disabled per vault.
- Users do not need to find/download the core set; it is already on disk.
- The app version owns built-in versions. A vault that requires a built-in
  version not present reports "update Milly" instead of silently rendering
  differently.

### Vault packs

```text
<vault>/.milly/plugins/<id>/
  manifest.toml     # id, name, version, api_version, permissions, source info
  main.lua          # future runtime
  data.json         # portable plugin settings (optional)
```

- Paths are relative; no device id or absolute path.
- `.milly/plugins` is hidden from the file tree/search but read by the host.
- A pack installed in the vault travels with Syncthing to every device.

### Server catalog

- The client fetches a signed catalog entry: id, version, api range, permissions,
  download URL, SHA-256 and signature.
- Installation writes the pack atomically into `.milly/plugins/<id>/` (portable,
  synced) and records it in `.milly/plugins.lock`. A per-app cache may keep the
  raw download, but the vault copy is the source of truth.
- No silent updates: the lock pins the version; "Update" is explicit and shows
  permissions/changes. Offline use keeps the installed copy.
- The server is optional. Milly does not require an account and sends no vault
  content; only catalog/version requests.

### Lock file

`.milly/plugins.lock` records:

```toml
[[plugin]]
id = "milly.calendar"
version = "0.2.1"
source = "server"       # built-in | vault | server
sha256 = "..."
```

- It is the reproducibility anchor for Bases/views and cross-device output.
- Missing/mismatched lock entries are explicit errors, not fallbacks that change
  the rendered result.

### Security and permissions

- Remote packs are signed; the app verifies the signature and hash before
  installing.
- Permissions stay per manifest and apply only while the plugin runs
  (`vault_read`, `vault_write`, `network`, `filesystem`, `microphone`).
- Third-party code is Lua/declarative, sandboxed; no native libraries from vault
  or server. Built-in Rust plugins are trusted because they ship with the app.
- Obsidian `.obsidian/plugins` is recognized as read-only compatibility input; JS
  plugins are not executed.

### Trust in a vault

- A vault arrives from other people, and its own files choose the active packs,
  their grants and `safe_mode`. They cannot decide whether this device runs
  them, so the answer is stored per device in `<app data>/vault-trust.json`,
  keyed by the canonical vault path, and never read from the vault.
- Until the vault is trusted, packs from `.milly/plugins` do not run, and
  neither does any plugin with the `git` permission, the built-in one included:
  git executes commands from the vault's `.git/config`. Notes, built-ins
  without `git` and developer packs without `git` work as usual.
- The app asks once, on opening, and only when an enabled plugin is waiting.
  After a refusal, turning a plugin on in Settings asks again. A missing or
  broken answers file means no trust.
- A vault created in the app is trusted from the start. Existing vaults with
  packs or git enabled ask once after the update.
- Trust covers the vault, not a version of its content: a pack that appears
  later in a trusted vault runs under the usual profile rules.

## Consequences

- The default install is useful without browsing a store.
- A vault can carry its exact third-party set through Syncthing.
- The server is a distribution channel, not a runtime dependency.
- `plugins.lock`, signing and the Lua sandbox are prerequisites for enabling
  server/vault code; built-in selection already works today.

## Related

- ADR-0022 (vault profile), ADR-0023 (base views/dependencies).
