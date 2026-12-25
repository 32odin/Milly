# ADR-0070: Versioned vault writes (API v17)

**Status:** Implemented
**Date:** 2026-12-25

## Context

`VaultApi::write(relative, text)` called `gate::write` with
`expected_hash = None`. The lower level already supports optimistic
concurrency (`document::atomic` checks the current file hash before commit),
but plugins doing read-modify-write could silently overwrite a newer revision
written by an external editor or another window (security audit M-04).

## Decision

- `API_VERSION` becomes **17**. Older manifests (`api_version <= 17`) keep
  loading.
- Add `VersionedText { text, hash }` and `VaultApi::read_versioned(relative)`.
  `hash` is the BLAKE3 hash of the raw file bytes (the same hash used by
  `document::hash_file`/`atomic`); text is returned with normalized line
  endings so callers can write it back safely.
- Change `VaultApi::write(relative, text, expected_hash)`:
  - an existing file requires `Some(expected_hash)` matching the current
    content; a mismatch returns an error and leaves the file untouched;
  - `None` is accepted only when creating a new file, using the race-safe
    `gate::create` path (`create_new`), which also rejects a concurrent
    creation;
  - a conflict is reported, not silently merged.
- Add `VaultApi::write_force(relative, text)` as the explicit deliberate
  overwrite path (passes `None` to `gate::write`).
- `KernelVault` implements the versioned methods; `milly.bases` uses
  `read_versioned` + `write(..., Some(hash))`, and `milly.daily-notes` creates
  a new note with `None`. Lua packs still have no direct `VaultApi` binding.

## Consequences

- A stale read-modify-write from a plugin is rejected instead of erasing a
  newer external edit; the plugin can re-read and retry or use `write_force`
  when the user deliberately requests overwrite.
- Host-side file locking/TOCTOU between the hash check and commit is addressed
  separately by [ADR-0071](ADR-0071-conditional-write-locking.md); this ADR
  closes the missing plugin API contract without changing the gate.
- Rust plugins that call `VaultApi::write` must be updated to the new
  signature; existing Lua manifests and secret/setting contracts are
  unaffected.

## Related

- [ADR-0019](ADR-0019-editor-range-edit.md) - range editor edits.
- [ADR-0069](ADR-0069-owner-scoped-secrets.md) - API v16 owner-scoped secrets.
- `aquilum-app/api/src/lib.rs`, `aquilum-app/kernel/src/vault.rs`,
  `aquilum-app/core/src/files/gate/write.rs`
