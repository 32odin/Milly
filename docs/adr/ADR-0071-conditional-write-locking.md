# ADR-0071: Locked conditional file replacement

**Status:** Implemented
**Date:** 2026-12-25

## Context

ADR-0070 made `VaultApi::write` require the current BLAKE3 hash for an
existing file, and `core::files::document::atomic` checked that hash before
committing the pending replacement. The check and `AtomicWriteFile::commit`
were not serialized: another Milly window/process could write between them, and
an external editor could change the file in the same window. The security audit
documented this as a residual TOCTOU limitation requiring OS-level file
locking or merge.

## Decision

`core::files::document::atomic` now acquires a `WriteLock` after filling and
hashing the pending temp file and holds it across the hash check and commit:

- **Per-path sidecar lock.** Every writer first takes an exclusive OS file lock
  on a lock file under `<temp>/milly-write-locks/`, keyed by the BLAKE3 hash
  of the canonical absolute target path. The sidecar survives inode replacement
  by the atomic rename, so all Milly windows/processes serialize even though
  `commit` replaces the target file.
- **Target file lock.** When the target exists, the writer also opens it and
  takes an exclusive OS lock (`File::try_lock`, backed by `flock` on Unix and
  `LockFileEx` on Windows) before reading the current hash through the same
  handle. Cooperative editors that honor file locks wait for Milly; on Windows
  the lock is mandatory for writes to the locked range. The handle is kept
  open through `commit`.
- **Bounded wait.** Lock acquisition retries with backoff and fails with
  `ErrorKind::TimedOut` after five seconds instead of blocking a writer
  forever.
- **Conflict contract unchanged.** A lost race is still rejected with
  `FileCommandError::Conflict` and leaves the file untouched. No public API
  or `API_VERSION` change; `write_force`/`None` writes still take the same
  lock so they cannot slip between another writer's check and commit.

## Consequences

- The check/commit race is closed between all Milly writers, and against
  editors that observe advisory locks or write in place on Windows during the
  critical section.
- A cooperative lock cannot force an uncooperative process on Unix to stop
  modifying the file between check and rename; a full guarantee there would
  require filesystem transactions or mandatory locking that is not portable.
  This residual is documented rather than hidden.
- Sidecar lock files are intentionally never deleted (unlinking a lock file
  while another process waits would create two independent locks); they are
  empty files in the per-user temporary directory.
- If the target is renamed by a non-Milly process while the lock is held,
  the lock applies to the old inode; Milly's sidecar still serializes Milly
  writers.

## Related

- [ADR-0070](ADR-0070-versioned-vault-writes.md) - versioned vault writes.
- `aquilum-app/core/src/files/write_lock.rs`,
  `aquilum-app/core/src/files/document.rs`.
