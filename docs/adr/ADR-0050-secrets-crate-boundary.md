# ADR-0050: Pure secrets crate boundary

**Status:** Implemented (amended by [ADR-0073](ADR-0073-platform-token-storage.md): platform key backends moved into the crate and reused for MCP/cloud tokens)
**Date:** 2026-12-18

## Context

`native/src/secrets.rs` owned both the encrypted app-level secret store and
the platform key backend. The store format (versioned authenticated envelope,
key derivation, stream encryption, MAC check, JSON/base64 serialization,
rollback on failed writes and atomic persistence) is pure, security-sensitive
logic; only loading/creating the OS-protected key (Windows DPAPI) and choosing
the unavailable-backend warning are host concerns.

Keeping both together in `native` made the crypto/format tests run only with
the native test binary and tied the store to `aquilum_core`'s atomic writer.
At the same time the store must never write plaintext when no secure key
backend exists.

## Decision

- Add a pure `milly-secrets` crate under `aquilum-app/secrets` at the bottom of
  the layer map. It depends on `serde`, `serde_json`, `base64`, `blake3`,
  `uuid` and `atomic-write-file`; it must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- The crate owns `SecretStore` (`open_with_key`, `unavailable`, `warning`,
  `names`, `values`, `set`, `remove`), the versioned authenticated envelope,
  encryption/decryption, rollback on persistence failure and atomic writes via
  `atomic-write-file`.
- The OS key backend stays in `native/src/secrets.rs`: `open(data_dir)` loads
  or creates the Windows DPAPI-protected key and calls
  `SecretStore::open_with_key`, or returns `SecretStore::unavailable` with the
  platform reason. `native` re-exports `SecretStore`, `FILE` and `KEY_FILE` so
  existing `crate::secrets::*` paths remain compatible; the app init uses
  `crate::secrets::open`.
- `aquilum-health` classifies `milly-secrets` as a pure leaf crate, scans its
  sources and rejects host/UI imports under `secrets/`.

## Consequences

- The secret envelope and store behavior (round trip, wrong key/broken
  store, unavailable store, atomic writes) are tested in isolation; the native
  test covers the Windows DPAPI key protection and reload path.
- Secrets remain app-local and are never copied into a vault; no plugin API or
  `API_VERSION` change is involved.
- The workspace gains one member using dependencies already present in the
  lockfile; no new external versions are introduced.
