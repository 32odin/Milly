# milly-time

Pure date/time formatting, calendar names and template placeholders for Milly.

## Responsibilities

- `calendar`: localized English/Russian month and weekday names (`Names`,
  `EN`, `RU`), shared by the core date formatter and native UI.
- `locale`: data-driven `Locale` descriptors (`RUSSIAN`, `ENGLISH`) with
  calendar names, 12/24-hour clock, day/month order, genitive month forms,
  year/connector strings and ordinal/meridiem styles.
- `dates`: epoch/clock conversion, localized `day`, `time`, `date_time` and
  `clock` formatting, `now_ms` / `offset_seconds` helpers.
- `placeholders`: `{{date}}` / `{{time}}` template expansion with optional
  custom moment patterns and an explicit `Locale`.

## Boundaries

- Dependencies: `chrono` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- Formatters accept a `Locale`; the UI language registry and system locale
  detection stay in `milly-i18n` and `native`. Adding a language supplies
  another `Locale` value from the registry, without changing date or
  placeholder logic.
- `native/src/dates.rs` and `native/src/placeholders.rs` are thin adapters that
  pass `i18n::current_language().time`; `aquilum-core` re-exports
  `milly_time::calendar` so existing core paths stay source-compatible.
- No plugin API or persistence format is involved.

## Tests

```bash
cargo test -p milly-time
```

The architecture gate (`aquilum-health`) classifies `milly-time` as a pure leaf
crate, scans its sources and rejects host/UI imports under `time/`.
