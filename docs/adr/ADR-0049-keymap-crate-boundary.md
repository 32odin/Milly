# ADR-0049: Keymap crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/ui/keymap` held the complete command table, chord matching and
labels, pointer/gesture helpers and gesture constants. Most of it depends only
on Masonry's input types (`Key`, `Modifiers`, `NamedKey`, `Code`, `TextEvent`,
`PointerButton`, `PointerType`, `CursorIcon`) plus one platform check for
macOS modifier labels; widgets, theme tokens, host event routing and i18n are
not involved.

Keeping the table and matching logic in `native` made the mapping harder to
test in isolation and tied a `milly-keymap` candidate to host-only test
helpers. The `installed` feature also gated developer commands in the native
crate, which should not need to know about the command list.

## Decision

- Add a Masonry-facing `milly-keymap` crate under `aquilum-app/keymap`, at the
  same presentation boundary as `milly-editor-ui`: it depends only on the
  pinned Masonry revision (input types), not on `aquilum-core`,
  `milly-kernel`, `milly-export`, `aquilum-native`, plugins, winit or vello.
- The crate owns `Command`, `Scope`, `BINDINGS`/`Binding`, `Chord`, `Name`,
  `Shift`, `Os`, keyboard/pointer/gesture constants, `shortcut_key`,
  `command`, `pressed`, `closes`, `gesture`, `label`, `groups`, `cycle`,
  `action`, `action_key`, `extend`, `typing` and the `pointer::*` helpers.
- Platform modifier detection uses `cfg!(target_os = "macos")` (equivalent to
  the native platform profile's `is_mac`); `Platform::is_mac` is removed as
  unused glue.
- The crate has an `installed` feature that drops developer-only commands;
  `aquilum-native` forwards its own `installed` feature to
  `milly-keymap/installed`.
- `native/src/ui/keymap.rs` re-exports the crate so existing
  `crate::ui::keymap::*` paths stay source-compatible. Host event routing,
  widgets, platform shell decisions and i18n stay in `native`; the test
  asserting shortcut labels have en/ru translations stays in the native
  adapter test.
- `aquilum-health` classifies `milly-keymap` as a Masonry-facing leaf crate,
  scans its sources and rejects host/core imports under `keymap/` while
  allowing Masonry input types.

## Consequences

- The full binding table and chord matching are covered by isolated tests
  with a local command-modifier helper instead of `native` test utilities.
- `aquilum-native` keeps a thin re-export adapter; no plugin API or
  `API_VERSION` change is involved.
- The workspace gains one member that uses the already-pinned Masonry source
  and lockfile entry.
