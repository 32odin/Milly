# Testing and quality tiers

Use the narrowest tier that can fail for your change; run the full suite before a
push/release.

## Tier 0 — compile

```bash
cd aquilum-app
cargo check -p milly-api -p milly-kernel -p milly-content
```

## Tier 1 — pure units (seconds)

```bash
cargo test -p milly-api
cargo test -p milly-content
cargo test -p milly-export
cargo test -p milly-kernel lua
cargo test -p milly-plugin-bases
```

## Tier 2 — focused native behavior

```bash
cargo test -p aquilum-native plugins
cargo test -p aquilum-native embed::media
cargo test -p aquilum-native html_export
cargo test -p aquilum-native docx_export
cargo test -p aquilum-native vault_theme
cargo test -p aquilum-native plugin_catalog
cargo test -p aquilum-native snapshot
```

## Tier 3 — slow

```bash
# ~90 s, settings UI
cargo test -p aquilum-native settings

# full workspace, before push/release
cargo test --workspace --locked
```

Visual regression (ignored by default, run by the dedicated CI workflow):

```bash
# compare the gallery and key app screens with committed references
AQUILUM_VISUAL_OUT=../.artifacts/visual \
  cargo test -p aquilum-native --lib visual_regression -- --ignored --nocapture

# refresh the committed references after an intentional UI change
AQUILUM_VISUAL_UPDATE=1 \
  cargo test -p aquilum-native --lib visual_regression -- --ignored --nocapture
```

## Quality gates

```bash
cargo deny check
cargo clippy -p milly-api -p milly-content -p milly-export \
  -p milly-plugin-hello -p milly-plugin-books -p milly-plugin-dataview \
  -p milly-plugin-speech -p milly-plugin-mermaid -p milly-plugin-math \
  -p milly-plugin-bases -- -D warnings
```

`cargo fmt --check` is not a global gate yet: upstream code is not rustfmt-clean.
Keep new files rustfmt-shaped and do not reformat upstream code.

## Fixtures

Prefer a small fixture over a UI test for export/parse behavior:

- a Markdown string in the test for HTML/DOCX;
- a temp image for image embedding;
- a temp `.milly/plugins/<id>` for Lua packs;
- a temp `.milly/vault.toml` + `plugins.lock` for profile/lock tests.

Avoid real user vaults and network in tests.
