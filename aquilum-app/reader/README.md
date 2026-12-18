# milly-reader

Pure book parsing and reading-flow primitives for Milly's reader.

## Responsibilities

- `Book` / `Section`: open FB2, EPUB and MOBI/AZW/PRC books, lazily decode
  EPUB chapters, expose resources and resolve/format EPUB CFI locations.
- `Dom` / `NodeId` and format parsers: XML/HTML DOM model, FB2 sections,
  EPUB container/OPF parsing, MOBI/PalmDOC decompression, CP1251/UTF-8 text
  decoding and a minimal ZIP reader.
- `cfi`: parse, format, resolve and extract EPUB CFI points/ranges and text.
- `flow`: turn a DOM chapter into neutral text/image/rule blocks with styles,
  alignment and byte/UTF-16 origins.
- `hyphen`: Russian and English Liang hyphenation patterns (assets under
  `assets/hyph` with their NOTICE).
- `title`: fast title extraction for FB2/EPUB/MOBI with a bounded file head.

## Boundaries

- Dependencies: `std`, `base64`, `flate2`, `roxmltree`. The crate must not
  depend on `aquilum-core`, `milly-kernel`, `milly-export`,
  `milly-plugin-system`, plugins, Masonry, winit, vello or `aquilum-native`.
- Native layout, pagination, PDF rendering, quotes, sessions, caches and UI
  stay in `native/src/reader`; `native/src/reader/mod.rs` re-exports this
  crate so existing `crate::reader::*` paths stay source-compatible.
- UTF-16 helpers and percent decoding are local to the crate, so it stays
  independent of `aquilum-core`; native `aquilum_core` remains free to use its
  own engine implementations.
- No plugin API or persistence format changes are involved.

## Tests

```bash
cargo test -p milly-reader
```

Reader integration tests (fixtures, golden CFI checks, frontmatter titles)
remain in `aquilum-native`; the architecture gate (`aquilum-health`)
classifies `milly-reader` as a pure leaf crate, scans its sources and rejects
host/UI imports under `reader/`.
