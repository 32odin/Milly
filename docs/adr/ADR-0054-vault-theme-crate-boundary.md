# ADR-0054: Vault theme crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/vault_theme.rs` mixed a pure vault-portable theme format (TOML
model, path rules, Obsidian CSS import, validation diagnostics) with native
token application (`tokens::LIGHT`/`DARK`, `Theme` patching, starter export
and contrast-profile application). Validation also duplicated color parsing
and WCAG contrast math from `ui/theme/colors.rs`.

Keeping the format in `native` coupled it to generated UI token types and made
the Obsidian importer and validation tests require the native test binary. A
new pure crate can own the format and color/contrast helpers while the native
adapter supplies the current token palettes and applies the resolved colors.

## Decision

- Add a pure `milly-theme` crate under `aquilum-app/theme`:
  - `ThemeMode`, `VaultTheme`, `Colors` (20 optional color overrides),
    `ThemeValidation`, `ThemeBases` (light/dark base palettes) and path/name
    helpers (`path`, `is_path`, built-in-name and safe-folder checks);
  - `VaultTheme::load(scope, name, &ThemeBases)` with TOML reading, single
    fallback to read-only Obsidian `.obsidian/themes/<name>/theme.css`, and
    validation diagnostics; `VaultTheme::save(scope, name, &ThemeBases)` with
    validation and atomic replacement via `atomic-write-file`;
  - `VaultTheme::validate(&ThemeBases)` resolving overrides over base colors,
    warning on missing tokens and erroring on invalid colors or low-contrast
    pairs;
  - shared `parse_hex` and RGBA-aware WCAG `contrast` helpers.
- `aquilum-native` depends on `milly-theme`. `native/src/vault_theme.rs`
  becomes a thin adapter: re-exports the crate types, derives `ThemeBases`
  and `starter` from native `tokens::LIGHT`/`DARK` or a resolved `Theme`, and
  applies a theme to native tokens with `apply_with_contrast` (calling
  `ui::theme::apply_custom_with_contrast`). Existing call sites use
  `crate::vault_theme::load/starter/save/apply_with_contrast`; the native
  adapter keeps `validate` under `#[cfg(test)]` because only tests call it.
- `ui/theme/colors.rs` now re-exports `milly_theme::parse_hex` and delegates
  its `contrast(Color, Color)` to `milly_theme::contrast` instead of keeping
  duplicate luminance/parse implementations.
- The crate depends on `serde`, `toml` and `atomic-write-file`, and must not
  depend on `aquilum-core`, plugins, Masonry, winit, vello or `aquilum-native`.
  `aquilum-health` classifies it as a pure leaf crate and rejects host/UI
  imports under `theme/`.

## Consequences

- Vault theme loading, Obsidian import, validation and save are tested in
  isolation with explicit base palettes; native tests keep starter export,
  highlight overrides, high-contrast application and app integration.
- Color parsing and WCAG contrast now have one implementation shared by the
  vault theme validator and native theme recolouring.
- No plugin API, `API_VERSION` or vault file format change is involved; the
  workspace gains one member with dependencies already in the lockfile.
