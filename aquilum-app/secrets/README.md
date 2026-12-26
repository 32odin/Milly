# milly-secrets

Pure encrypted app-level secret store for Milly.

## Responsibilities

- `SecretStore`: app-wide map of named secret values persisted encrypted in
  `secrets.json` under the app data directory; `set`/`remove` roll back memory
  state if persistence fails.
- Authenticated envelope format (version 1): random 16-byte nonce, keyed
  BLAKE3 stream encryption for confidentiality, keyed BLAKE3 MAC over
  nonce+ciphertext for integrity, base64 JSON envelope.
- Atomic persistence via `atomic-write-file`, plus private writes (`0600` on
  Unix) for token files.
- Platform key backends (ADR-0073): Windows DPAPI (`CryptProtectData`) for
  `secrets.key`; macOS login Keychain (`/usr/bin/security`); Linux Secret
  Service (`secret-tool`) with a `0600` `secrets.key.local` fallback on
  headless systems; Android/other targets use the private local key file.
  `open_platform`, `seal_with_platform_key` and `open_with_platform_key`
  expose the same app-level key to plugin secrets, MCP and cloud tokens.
- `SecretStore::unavailable(data_dir, reason)`: read-only-empty store carrying
  a host-provided reason when no secure OS key backend exists.

## Boundaries

- Dependencies: `std`, `serde`, `serde_json`, `base64`, `blake3`, `uuid`,
  `atomic-write-file`, and `windows` (DPAPI only, Windows target). The crate
  must not depend on `aquilum-core`, `milly-kernel`, `milly-export`,
  `milly-plugin-system`, plugins, Masonry, winit, vello or `aquilum-native`.
- `unsafe` is allowed only for the Windows DPAPI FFI; all other code stays safe.
- The native adapter (`native/src/secrets.rs`) re-exports `SecretStore` and
  forwards `open` to `open_platform`, so existing `crate::secrets::*` paths
  stay source-compatible. Core and sync call `seal_with_platform_key` /
  `open_with_platform_key` directly for MCP and cloud tokens.
- No plugin API or vault file format is involved; secrets remain app-local and
  are never copied into a vault. Diagnostic archives, if added, must exclude
  `secrets.json`, `secrets.key`, `secrets.key.local`, `mcp-token.json` and
  cloud account files.

## Tests

```bash
cargo test -p milly-secrets
```

The architecture gate (`aquilum-health`) classifies `milly-secrets` as a pure
leaf crate, scans its sources and rejects host/UI imports under `secrets/`.
