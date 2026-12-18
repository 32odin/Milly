# milly-keymap

Milly keyboard, pointer and gesture command mapping.

## Responsibilities

- `Command`, `Scope` and the static binding table (`BINDINGS`, `Binding`):
  every shortcut, hidden platform chord, mouse gesture and localized label key.
- Chord matching (`Chord`) with platform-aware `Cmd`/`Ctrl`, Shift, Alt and
  OS-only rules, layout-independent `shortcut_key`, and display labels.
- Pointer helpers (`pointer::*`: primary/secondary buttons, cursor roles,
  touch vs mouse zones, drag slop) and gesture constants (`gesture::*`:
  touch slop, tap/long-press timings, wheel/page/zoom units, grip metrics).
- `pressed`, `closes`, `gesture`, `label`, `groups` and `cycle` helpers used by
  host event routing and settings.

## Boundaries

- Depends on Masonry input types only (`Key`, `Modifiers`, `NamedKey`, `Code`,
  `TextEvent`, `PointerButton`, `PointerType`, `CursorIcon`); no theme tokens,
  widgets, host services, `aquilum-core`, plugins, winit or vello.
- OS detection is limited to `cfg!(target_os = "macos")` for modifier labels
  and platform chords; shell appearance remains in `native/src/ui/platform`.
- The `installed` feature removes developer-only commands, mirroring the
  native release feature; `aquilum-native` enables it from its own
  `installed` feature.
- `native/src/ui/keymap.rs` is a thin re-export adapter; i18n coverage of
  shortcut labels stays in native tests.

## Tests

```bash
cargo test -p milly-keymap
```

The architecture gate (`aquilum-health`) classifies `milly-keymap` as a
Masonry-facing leaf crate, scans its sources and rejects host/core imports
under `keymap/`.
