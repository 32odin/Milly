# milly-secrets

Pure encrypted app-level secret store for Milly.

## Responsibilities

- `SecretStore`: app-wide map of named secret values persisted encrypted in
  `secrets.json` under the app data directory; `set`/`remove` roll back memory
  state if persistence fails.
- Authenticated envelope format (version 1): random 16-byte nonce, keyed
  BLAKE3 stream encryption for confidentiality, keyed BLAKE3 MAC over
  nonce+ciphertext for integrity, base64 JSON envelope.
- Atomic persistence via `atomic-write-file`.
- `SecretStore::unavailable(data_dir, reason)`: read-only-empty store carrying
  a host-provided reason when no secure OS key backend exists.

## Boundaries

- Dependencies: `std`, `serde`, `serde_json`, `base64`, `blake3`, `uuid`,
  `atomic-write-file`. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- OS key protection/loading (Windows DPAPI on Windows, unavailable elsewhere)
  stays in `native/src/secrets.rs`; it calls `SecretStore::open_with_key` or
  `SecretStore::unavailable`.
- The native adapter re-exports `SecretStore` so existing
  `crate::secrets::SecretStore` paths stay source-compatible.
- No plugin API or vault file format is involved; secrets remain app-local and
  are never copied into a vault.

## Tests

```bash
cargo test -p milly-secrets
```

The architecture gate (`aquilum-health`) classifies `milly-secrets` as a pure
leaf crate, scans its sources and rejects host/UI imports under `secrets/`.
