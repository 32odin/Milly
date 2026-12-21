# ADR-0058: Localization crate boundary

**Status:** Implemented (amended by ADR-0066: `Language`/`Locale` metadata replaces `is_russian()`, and `milly-i18n` depends on pure `milly-time`)
**Date:** 2026-12-18

## Context

`native/src/i18n.rs` held the complete localization runtime: embedded
Russian/English JSON locales, lazy parsing, setting/system language selection,
key lookup with English fallback and key passthrough, `{{name}}`
interpolation and plural forms. It depended only on `serde_json` and
`sys-locale`, plus one native test-only mutex helper (`i18n::locked`) that
coordinates with the native theme test lock.

Keeping the runtime and assets in `native` coupled localization to the UI host
and made plural/fallback tests require the native test binary.

## Decision

- Add a pure `milly-i18n` crate under `aquilum-app/i18n` with `serde_json`
  and `sys-locale` dependencies; move `native/assets/locales/{en,ru}.json` to
  `i18n/assets/locales` and embed them with `include_str!`.
- The crate owns `locale`, `LANGUAGES`, `set_language`, `is_russian`, `t`,
  `t_with` and `plural`, plus the existing locale/plural unit tests.
- `native/src/i18n.rs` re-exports the crate (`pub use milly_i18n::*`) so
  existing `crate::i18n::*` paths and `i18n::locale` test access stay
  compatible; only the `#[cfg(test)] locked(language)` helper remains native
  because it shares `ui::theme::test_lock()`.
- The crate must not depend on `aquilum-core`, plugins, Masonry, winit, vello
  or `aquilum-native`; `aquilum-health` classifies it as a pure leaf crate and
  rejects host/UI imports under `i18n/`.
- `sys-locale` is removed from native dependencies (no remaining usage).

## Consequences

- Locale parsing, language selection, fallback and plurals are tested in
  isolation; native tests still exercise translations across settings, keymap
  and UI.
- No plugin API or persistence format change is involved; the workspace gains
  one small member whose dependencies were already in the lockfile.
