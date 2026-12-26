# ADR-0073: Platform-protected storage for cloud and MCP tokens

**Status:** Implemented
**Date:** 2026-12-26

## Context

Review finding M8 found cloud OAuth `access`/`refresh` tokens in plain
`dropbox.json`/`yandex.json` files and the MCP token inside `settings.json`,
which is copied with settings and readable from a profile directory copy.
`milly-secrets` already encrypted plugin secrets in `secrets.json`, but the
platform key backend (Windows DPAPI) lived in `native`, so core, sync and the
MCP stdio bridge could not use it. The review also asked to bound rollback
snapshots stored by the MCP journal and to account for diagnostic archives.

## Decision

- `milly-secrets` owns the platform key backends and exposes
  `open_platform`, `seal_with_platform_key`, `open_with_platform_key`,
  `write_private` and `restrict_file` in addition to `SecretStore`. The
  platform key lives at the app data root (`secrets.key`):
  - Windows: DPAPI current-user blob (`CryptProtectData` /
    `CryptUnprotectData`), created with `create_new` so concurrent starts
    agree on one key.
  - macOS: generic password in the login Keychain managed with
    `/usr/bin/security` (`service=dev.milly.app.secrets`, account derived
    from the canonical app data path).
  - Linux: Secret Service item via `secret-tool`; when Secret Service is not
    available (for example headless systems) a random `secrets.key.local`
    file with mode `0600` is used.
  - Other targets (Android): `secrets.key.local` inside the app's private data
    directory with mode `0600` on Unix.
- Plugin secrets (`secrets.json`), the MCP token (`mcp-token.json`) and cloud
  account files (`dropbox.json`/`yandex.json` inside each cloud folder) are
  sealed with the same app-level key using a fresh nonce and authenticated
  envelope, and written atomically with user-only permissions where supported.
- `SettingsManager` removes `mcp.token` from `settings.json`, migrates legacy
  plaintext tokens to `mcp-token.json`, and never writes the token back to
  `settings.json`. The MCP stdio bridge reads `mcp-token.json` (with a legacy
  plaintext fallback). Cloud `Account` migrates legacy plaintext account files
  on open. Sign-out/disconnect deletes the account file; regenerating the MCP
  token or clearing it removes the old sealed value.
- `SyncService` keeps the encryption key directory at the app data root,
  separate from `sync`/`sync-yandex`, so cloud folder cleanup and reconnects
  never delete the key. `Account::new_in`/`open_in` accept the key directory;
  `new`/`open` keep the account folder as the key directory for standalone
  callers and tests.
- MCP rollback snapshots expire after 7 days, are capped at 8 MiB per entry
  and 16 MiB in total; older snapshots beyond the budget are cleared while
  journal entries remain.
- No diagnostic archive feature currently collects app data; if one is added,
  it must exclude `secrets.json`, `secrets.key`, `secrets.key.local`,
  `mcp-token.json`, cloud account files and the MCP journal.

## Consequences

- `aquilum-core` and `milly-sync` depend on `milly-secrets`; the crate keeps
  its pure-layer boundary and allows `unsafe` only for the Windows DPAPI FFI
  (the `windows` crate is already in the workspace lockfile with compatible
  licensing).
- `native/src/secrets.rs` becomes a thin re-export adapter calling
  `milly_secrets::open_platform`, so existing plugin-secret paths are
  unchanged. `milly-secrets` is no longer limited to Windows; non-Windows
  backends are best-effort with a restricted local fallback when no system
  credential service is reachable.
- No plugin API or `API_VERSION` changes; `SecretStore` public methods and
  the `secrets.json` envelope version stay compatible.
- Legacy plaintext tokens are rewritten in encrypted form on the next open;
  users on a copied profile cannot decrypt the Windows DPAPI key without the
  same OS user/profile.
