# milly-i18n

Pure localization runtime for Milly's interface strings.

## Responsibilities

- Embedded Russian/English locale JSON (`assets/locales/{ru,en}.json`) with
  lazy one-time parsing.
- Language selection from `ui.language` or the first supported system locale.
- Key lookup with English fallback and key passthrough, `{{name}}`
  interpolation, and Russian/English plural forms (`.one`/`.few`/`.many`/
  `.other` + `{{count}}`).

## Boundaries

- Dependencies: `serde_json` and `sys-locale`. The crate must not depend on
  `aquilum-core`, `milly-kernel`, `milly-export`, `milly-plugin-system`,
  plugins, Masonry, winit, vello or `aquilum-native`.
- Theme-test locking (`i18n::locked`) lives in the native adapter because it
  shares the native theme test mutex; the crate itself has no UI/theme state.
- `native/src/i18n.rs` re-exports this crate so existing `crate::i18n::*`
  paths stay source-compatible.
- No plugin API or persistence format change is involved.

## Tests

```bash
cargo test -p milly-i18n
```

The architecture gate (`aquilum-health`) classifies `milly-i18n` as a pure
leaf crate, scans its sources and rejects host/UI imports under `i18n/`.
