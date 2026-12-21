# ADR-0066: Language and locale metadata instead of a Russian flag

**Status:** Implemented
**Date:** 2026-12-21

## Context

`milly-i18n` supported only `ru`/`en` with an `AtomicBool` and
`is_russian() -> bool`. `milly-time`, number formatting (`trash.rs`, mermaid
charts), templates and dictation all branched on that flag, so adding a
language meant editing logic across `time`, `native` and Android resources.
The locale JSON files were already key-parity-tested, but there was no
metadata for text direction, number separators, speech model or date/time
style.

## Decision

- `milly-i18n` owns a `Language` registry entry per locale: BCP-47 `code`,
  English and native names, `Direction` (`ltr`/`rtl`), `PluralRule`,
  `NumberFormat` separators, speech-model flag and a `milly_time::Locale`
  descriptor (calendar names, 12/24-hour clock, day/month order, genitive
  month forms, year/connector strings, ordinal and meridiem style). Locale
  JSON stays data-only (`assets/locales/<code>.json`).
- `Locale::parse` accepts BCP-47 tags (`ru_RU`, `en-GB`, `zh-Hans-CN`) and
  selection resolves exact tag, then base language, then English. Lookup
  falls back from active locale to base language, then English, then the key.
- `milly-time` takes `&Locale` instead of `russian: bool`; all formatting
  branches read descriptor fields. `milly-i18n` may depend on the pure
  `milly-time` crate, and `aquilum-health` records that allowed dependency.
- Number formatting reads `current_language().number`, dictation reads
  `current_language().speech_english`, and date/placeholder adapters pass
  `current_language().time`. No runtime `is_russian()` branch remains.
- `audit_locales()` compares every registered locale with canonical English
  (allowing plural-only `.few`/`.many`/`.zero`/`.two` forms); `milly-cli i18n
  check` exposes the report in text or JSON.
- Adding a language is documented in `aquilum-app/i18n/README.md` and
  `docs/COOKBOOK.md`, including Android `values-<locale>/strings.xml` and
  script/font-width checks. No concrete third language is added in this slice.

## Consequences

- Existing `ru`/`en` output is unchanged; `milly-time`, number formatting,
  templates and dictation no longer contain language-specific branches.
- `milly-i18n` now depends on the pure `milly-time` crate; no UI/host crate is
  referenced and no new external dependency is introduced.
- No plugin API or `API_VERSION` change is involved. Future languages are a
  locale JSON, a registry entry and Android string resources, followed by
  font/layout verification for the new script.
