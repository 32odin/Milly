# milly-i18n

Pure localization runtime for Milly's interface strings, locale metadata and
date/time styles.

## Responsibilities

- Embedded locale JSON (`assets/locales/*.json`) with lazy one-time parsing.
- Registry metadata in `LANGUAGES`: BCP-47 code, English/native display names,
  text direction (`ltr`/`rtl`), plural rule, number separators, speech model
  flag and a `milly_time::Locale` descriptor (calendar names, clock, day/month
  order, genitive forms, ordinal/meridiem style).
- `Locale` parsing for BCP-47 tags and language selection from `ui.language`
  or the first supported system locale (exact tag -> base language -> English).
- Key lookup with fallback (active locale -> base language -> English -> key),
  `{{name}}` interpolation, locale plural forms and a missing-key registry.
- `audit_locales()` reports missing or unexpected extra keys in every locale
  compared with canonical English; `milly-cli i18n check` prints that report.

## Boundaries

- Dependencies: `milly-time` (pure data descriptors), `serde_json` and
  `sys-locale`. The crate must not depend on `aquilum-core`, `milly-kernel`,
  `milly-export`, `milly-plugin-system`, plugins, Masonry, winit, vello or
  `aquilum-native`.
- Theme-test locking (`i18n::locked`) lives in the native adapter because it
  shares the native theme test mutex; the crate itself has no UI/theme state.
- `native/src/i18n.rs` re-exports this crate so existing `crate::i18n::*`
  paths stay source-compatible. Date/time and number formatting callers read
  metadata from `current_language()` and pass it to pure formatters.
- No plugin API or persistence format change is involved.

## Adding a language

1. Copy `assets/locales/en.json` to `assets/locales/<code>.json` (for example
   `de.json`) and translate the values; keep every key from English. Plural
   locales may add `.few`/`.many`/`.zero`/`.two` forms where the language needs
   them.
2. Add one entry to `LANGUAGES` in `src/lib.rs` with the BCP-47 code, English
   and native names, direction, plural rule, number separators, speech model
   flag and date/time `milly_time::Locale` data (month/weekday names and
   format flags). No changes in `milly-time`, number formatting or dictation
   are needed.
3. Keep the `ui.language` dropdown automatic (it is generated from
   `LANGUAGES`). Unknown or empty settings fall back to the first supported
   system locale, then English.
4. On Android, add `android/app/src/main/res/values-<locale>/strings.xml`
   with the same six resource names as `values/strings.xml`
   (`shortcut_note_short`, `shortcut_note_long`, `shortcut_dictate_short`,
   `shortcut_dictate_long`, `api_permission_label`,
   `api_permission_description`). Use Android resource qualifiers for region
   or script variants (for example `values-zh-rCN` or `values-b+sr+Latn`).
5. Check fonts and layout for the new script (including RTL when
   `direction = Direction::Rtl`): month/weekday and settings strings must fit
   without clipping, and missing glyphs should fall back to a system font.
6. Run the checks:

```bash
cargo test -p milly-i18n
cargo test -p milly-time
cargo test -p milly-cli i18n
cargo test -p aquilum-native i18n
milly-cli i18n check
```

## Tests

```bash
cargo test -p milly-i18n
```

The architecture gate (`aquilum-health`) classifies `milly-i18n` as a pure
leaf crate, scans its sources and rejects host/UI imports under `i18n/`.
