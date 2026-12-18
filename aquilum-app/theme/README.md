# milly-theme

Pure per-vault custom theme format and validation for Milly.

## Responsibilities

- `VaultTheme` / `ThemeMode` / `Colors`: `.milly/themes/<name>/theme.toml`
  model (mode plus 20 colour overrides), path helpers (`path`, `is_path`) and
  safe custom-folder names (built-in names rejected).
- `VaultTheme::load`: read TOML, fall back once to a read-only Obsidian
  `.obsidian/themes/<name>/theme.css` import (`#rgb`, `#rrggbb`, `rgb/rgba`
  variables mapped to the supported tokens), or report missing/invalid files.
- `VaultTheme::validate(&ThemeBases)`: resolve overrides over supplied
  light/dark base palettes; missing tokens are warnings, invalid colours and
  low-contrast text/background pairs are errors with the same diagnostics.
- `VaultTheme::save(&ThemeBases)`: validate and atomically replace the TOML
  file via `atomic-write-file`.
- `parse_hex` / `contrast`: shared colour parsing and WCAG contrast helpers,
  also used by native `ui::theme` so there is one implementation.
- `Contrast` / `Density` (with `CONTRASTS`/`DENSITIES` and density scale
  factors): settings profile keys and layout factors; native tests verify
  density-factor parity with the design tokens.

## Boundaries

- Dependencies: `serde`, `toml`, `atomic-write-file`. The crate must not depend
  on `aquilum-core`, `milly-kernel`, `milly-export`, `milly-plugin-system`,
  plugins, Masonry, winit, vello or `aquilum-native`.
- Applying colours to native UI tokens, building the starter theme from the
  current `Theme` palette, contrast profile application and the theme UI stay
  in `native/src/vault_theme.rs` and `native/src/ui/theme`.
- The native adapter re-exports the crate types and supplies the token-derived
  `ThemeBases`, so existing `crate::vault_theme::VaultTheme` paths remain
  source-compatible.
- No plugin API or `API_VERSION` change is involved; vault theme files remain
  vault-portable.

## Tests

```bash
cargo test -p milly-theme
```

The architecture gate (`aquilum-health`) classifies `milly-theme` as a pure
leaf crate, scans its sources and rejects host/UI imports under `theme/`.
