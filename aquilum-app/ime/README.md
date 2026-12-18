# milly-ime

Pure Android IME synchronization state for Milly.

## Responsibilities

- `ImeState`: editor/selection/composition state converted between UTF-16
  (Android) and UTF-8 byte offsets, including emoji and Cyrillic.
- `AppState`: the editor-side mirror, with preedit/compose conversion
  (`to_ime`).
- `Session`: receives Android `Message`s, ignores stale sessions, converts
  state changes into editor-neutral `Edit`s and reports application state
  back when it differs.
- `Edit` / `ImeEdit`: editor-neutral preedit, commit, delete-surrounding,
  enter and selection edits.
- Test-only `keyboard`/`protocol` simulation fuzzes message ordering across
  the keyboard and app sides.

## Boundaries

- Dependencies: `std` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-plugin-system`, plugins, Masonry, winit, vello or the
  native host.
- The JNI/Android bridge (`native/src/android/ime.rs`), host text-event
  conversion and editor integration (`native/src/host/ime.rs`) stay in
  `native`.
- The native adapter `native/src/ime_sync.rs` re-exports this crate and maps
  `ImeEdit` to `masonry::core::Ime`.
- The module stays compiled in `native` under `cfg(any(target_os = "android",
  test))`; the crate itself is platform-independent.

## Tests

```bash
cargo test -p milly-ime
```

The architecture gate (`aquilum-health`) classifies `milly-ime` as a pure leaf
crate, scans its sources and rejects host/UI imports under `ime/`.
