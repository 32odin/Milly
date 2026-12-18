# ADR-0047: Pure IME synchronization crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/ime_sync` mirrored the editor and Android `InputConnection` across
text, selection, composition and session boundaries. The logic depends only on
`std`, but lived in `aquilum-native` and used `masonry::core::Ime` directly in
its public `Edit` enum, tying the synchronization state machine to a UI
toolkit and keeping a large test-only protocol simulation inside the native
monolith.

The Android JNI bridge that receives messages and reports state is inherently
native, but the mirror and message-to-edit conversion are not. Extracting the
state machine gives it fast isolated tests while preserving exactly one host
conversion point.

## Decision

- Add a pure `milly-ime` crate under `aquilum-app/ime` at the bottom of the
  layer map.
- It may depend only on `std`. It must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- The crate owns `ImeState`, `Message`, `AppState`, `Session` and an
  editor-neutral `Edit` / `ImeEdit` pair (`Preedit`, `Commit`,
  `DeleteSurrounding`, `Enter`, `Select`). The test-only keyboard/protocol
  simulation moves with it.
- `aquilum-native` depends on `milly-ime`; `native/src/ime_sync.rs` re-exports
  the crate and provides `text_ime(ImeEdit) -> masonry::core::Ime` for the host
  text-event path. The existing `crate::ime_sync::*` imports stay
  source-compatible.
- The Android JNI bridge (`native/src/android/ime.rs`), host editor integration
  (`native/src/host/ime.rs`) and `mod ime_sync` gating
  (`cfg(any(target_os = "android", test))`) stay in `native`.
- `aquilum-health` classifies `milly-ime` as a pure leaf crate, scans its
  sources, and rejects host/UI imports under `ime/`.

## Consequences

- The IME state machine and protocol fuzz tests run in milliseconds without
  Masonry; the adapter has a focused conversion test.
- No plugin API or `API_VERSION` change is involved.
- The workspace gains one dependency-free member.
