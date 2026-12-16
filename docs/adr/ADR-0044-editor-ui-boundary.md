# ADR-0044: Editor UI presentation crate boundary

**Status:** Implemented
**Date:** 2026-12-16

## Context

`milly-editor` is deliberately UI-free: it may depend only on `milly-content`
and holds pure editor models/parsers/document logic. The remaining editor
layout/widget code in `native/src/ui/editor` uses Masonry/Parley types, but is
not all equally tied to the host: text metrics, layout computation and widget
state can be separated from app theme tokens, OS integration, i18n and host
services without moving the whole editor at once.

Putting Masonry/Parley types into `milly-editor` would break its pure-layer
guard and increase dependencies of exports/core consumers. Leaving everything
in `native` makes the UI-bound portion untestable in isolation and keeps the
last architectural boundary implicit.

## Decision

- Add a narrow `milly-editor-ui` crate between `milly-editor` and
  `aquilum-native`.
- It may depend on `milly-editor` (and `milly-content` when needed), plus
  Masonry/Parley from the pinned upstream revision. It must not depend on
  `aquilum-core`, `milly-kernel`, `milly-export`, `aquilum-native` or plugin
  crates.
- `aquilum-native` may depend on `milly-editor-ui`; health gates classify the
  new crate and scan its sources like other Milly crates.
- The crate starts with `Fonts` (`Fonts::new`, cached text metrics and per-digit
  Parley layouts) moved from `native/src/ui/editor/markdown/metrics.rs`;
  native re-exports it so existing editor code stays source-compatible.
- Theme tokens, brushes/palette, embed panels, i18n and app services stay in
  `native`; later slices may move layout/widget logic that does not require
  those host concerns into `milly-editor-ui`.

## Consequences

- Masonry/Parley-facing editor primitives now have an explicit boundary and a
  place for isolated tests.
- `milly-editor` remains dependency-light and pure.
- No plugin API or `API_VERSION` change is involved.
- The workspace gains one member with a pinned Masonry dependency already
  present in the lockfile; health gates cover its dependency directions.
