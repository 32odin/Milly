# ADR-0051: Book reader crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/reader` held two different concerns: pure book parsing/reading-flow
primitives (DOM, FB2/EPUB/MOBI parsing, ZIP/PalmDOC/CP1251 decoding, EPUB CFI,
neutral flow blocks, hyphenation patterns and title extraction) and native
Masonry/UI layout (pages, sessions, PDF worker, quote UI). The parser layer
only needed XML, ZIP/deflate and base64 helpers, plus two tiny utilities
(UTF-16 offset conversion and percent decoding) that lived in `aquilum-core` and
`native::paths` only by accident.

Keeping both concerns in `native` made parser tests require the native test
binary and coupled a pure parser to the host. Moving the core helpers instead
would create an upward dependency from a pure crate to `aquilum-core`.

## Decision

- Add a pure `milly-reader` crate under `aquilum-app/reader` at the bottom of
  the layer map. It depends on `std`, `base64`, `flate2` and `roxmltree`; it
  must not depend on `aquilum-core`, `milly-kernel`, `milly-export`,
  `milly-plugin-system`, plugins, Masonry, winit, vello or `aquilum-native`.
- The crate owns `Book`/`Section`/`Dom`/`NodeId`/`Point`, FB2/EPUB/MOBI/AZW
  parsing, the minimal ZIP/PalmDOC/CP1251/text decoders, EPUB CFI parse/format/
  resolve/extract, neutral `flow` blocks/styles/origins, Russian/English
  hyphenation patterns (moved to `reader/assets/hyph` with NOTICE) and
  `title`. `Book::keep_section`, `resolve_parsed`, `text` and `Section.dom`
  are exposed for the native session/cache layer; the lazy DOM cache remains
  owned by the crate.
- UTF-16 helpers and EPUB percent decoding are implemented locally in the
  crate so it does not depend on `aquilum-core` or native `paths`.
- `aquilum-native` depends on `milly-reader`; `native/src/reader/mod.rs`
  re-exports the crate (`Book`, `Dom`, `NodeId`, `Point`, `Section`, `flow`,
  `hyphen`, `title`, and crate-private `cfi`) and keeps `page`, `pdf`,
  `quotes`, `session` and `tests` in `native`. The title extraction test and
  golden/fixture reader tests remain native because they use native fixtures
  and frontmatter/quotes helpers.
- `aquilum-health` classifies `milly-reader` as a pure leaf crate, scans its
  sources and rejects host/UI imports under `reader/`. `roxmltree` was removed
  from native dependencies.

## Consequences

- Book parsing, CFI, flow and hyphenation can be tested and reused without
  Masonry or the native host; native integration tests still cover book
  opening, sessions, quotes, PDF and UI behaviour.
- No plugin API or `API_VERSION` change is involved.
- The workspace gains one member with dependencies already present in the
  lockfile.
