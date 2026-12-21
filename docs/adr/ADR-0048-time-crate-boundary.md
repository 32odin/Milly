# ADR-0048: Pure date/time crate boundary

**Status:** Implemented (amended by ADR-0066: formatters now take `&Locale` instead of `russian: bool` and `i18n::is_russian` is removed)
**Date:** 2026-12-18

## Context

Localized calendar names lived in `core/src/text/calendar.rs`, while
`native/src/dates.rs` and `native/src/placeholders.rs` formatted dates/times
and expanded `{{date}}`/`{{time}}` templates by reading the global UI locale
(`i18n::is_russian`). The formatting logic is pure and shared: core's dataview
date formatter needs the same month/weekday names, and native needs the same
date/placeholder output.

Keeping the names in `core` forced a new pure leaf crate to depend upward on
the upstream engine; keeping the formatters in `native` kept locale-dependent
presentation in the monolith and made deterministic tests depend on global
state.

## Decision

- Add a pure `milly-time` crate under `aquilum-app/time` at the bottom of the
  layer map; it depends only on `chrono`.
- The crate owns localized calendar names (`calendar::{Names, EN, RU}`),
  epoch/clock helpers and localized `day`/`time`/`date_time`/`clock`
  formatting, and `apply_placeholders(text, russian)` with the existing
  template parser. Language is an explicit `russian: bool` parameter.
- `aquilum-core` depends on `milly-time` and re-exports
  `milly_time::calendar` from `core/src/text/mod.rs`, so existing
  `aquilum_core::text::calendar::*` and internal `crate::text::calendar::*`
  paths stay source-compatible.
- `aquilum-native` keeps thin locale adapters:
  `native/src/dates.rs` and `native/src/placeholders.rs` pass
  `i18n::is_russian()`. The public native helpers used by UI/app code keep
  their existing signatures.
- `aquilum-health` classifies `milly-time` as a pure leaf crate, scans its
  sources, and rejects host/UI imports under `time/`; core's allowed
  dependency table includes `milly-time`.

## Consequences

- Date/time formatting, calendar names and template placeholders have one
  implementation with deterministic locale-parameterized tests, usable by
  core and native without a circular dependency.
- `core` gains one small dependency already present in the lockfile via
  native (`chrono`); no new external crate version is introduced.
- No plugin API or `API_VERSION` change is involved.
