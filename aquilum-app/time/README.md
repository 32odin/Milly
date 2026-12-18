# milly-time

Pure date/time formatting, calendar names and template placeholders for Milly.

## Responsibilities

- `calendar`: localized English/Russian month and weekday names (`Names`,
  `EN`, `RU`), shared by the core date formatter and native UI.
- `dates`: epoch/clock conversion, localized `day`, `time`, `date_time` and
  `clock` formatting, `now_ms` / `offset_seconds` helpers.
- `placeholders`: `{{date}}` / `{{time}}` template expansion with optional
  custom moment patterns and explicit language selection.

## Boundaries

- Dependencies: `chrono` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- The UI language (`i18n::is_russian`) is passed in as a `russian: bool` flag;
  locale detection stays in `native`.
- `native/src/dates.rs` and `native/src/placeholders.rs` are thin adapters that
  pass the current language; `aquilum-core` re-exports `milly_time::calendar`
  so existing core paths stay source-compatible.
- No plugin API or persistence format is involved.

## Tests

```bash
cargo test -p milly-time
```

The architecture gate (`aquilum-health`) classifies `milly-time` as a pure leaf
crate, scans its sources and rejects host/UI imports under `time/`.
