# Testing and quality tiers

Use the narrowest tier that can fail for your change. Full workspace tests and
visual regression are session/release gates, not per-slice steps.

## Slice loop

1. Tier 0 for the touched crate, then exact Tier 1/2 filters.
2. UI changes: add `ui::lint`; run visual regression only when the change
   touches frames covered by committed references (see below).
3. Do not run `cargo test --workspace --locked` or `visual_regression` on every
   slice or push. Run the full workspace once at the end of a series of slices,
   before release, or let CI do it.
4. Do not run two cargo commands against the same target directory at once.

## Tier 0 — compile

```bash
cd aquilum-app
cargo check -p milly-api -p milly-kernel -p milly-content

# native work
cargo check -p aquilum-native --tests
```

The `just test-slice <crate> <filter>` recipe runs the native check and one
focused filter without starting the full suite.

## Tier 1 — pure units (seconds)

```bash
cargo test -p milly-api
cargo test -p milly-content
cargo test -p milly-graph
cargo test -p milly-fling
cargo test -p milly-ime
cargo test -p milly-time
cargo test -p milly-keymap
cargo test -p milly-secrets
cargo test -p milly-reader
cargo test -p milly-cover
cargo test -p milly-theme
cargo test -p milly-motion
cargo test -p milly-replay
cargo test -p milly-i18n
cargo test -p milly-export
cargo test -p milly-kernel lua
cargo test -p milly-plugin-bases
cargo test -p milly-editor
cargo test -p milly-cli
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

## Tier 3 — expensive, triggered

```bash
# ~90 s, settings UI
cargo test -p aquilum-native settings

# full workspace: end of a series of slices / before release / CI, not every push
cargo test --workspace --locked
```

Visual regression (ignored by default, run by the dedicated CI workflow):

Run it only when the UI change touches a screen covered by the committed
references. Freeze the UI first and run it once: compare if unsure, otherwise
refresh and review the changed PNGs. Do not run compare, refresh and compare
again for one slice.

The committed references are canonical for the Linux visual-regression job
(font fallback differs on Windows). Refresh them on Linux:

```bash
# compare the gallery and key app screens with committed references
AQUILUM_VISUAL_OUT=../.artifacts/visual \
  cargo test -p aquilum-native --lib visual_regression -- --ignored --nocapture

# refresh the committed references after an intentional UI change
AQUILUM_VISUAL_UPDATE=1 \
  cargo test -p aquilum-native --lib visual_regression -- --ignored --nocapture
```

From a non-Linux workstation, run the `Visual regression` workflow manually
with `update-references=true`, download the `visual-references` artifact, and
copy its PNGs into `aquilum-app/native/testdata/visual/` instead of committing
Windows-rendered frames.

CI workflows pin third-party actions by full commit SHA and Rust to `1.100.1`;
Rust jobs print `rustc -Vv` and `cargo -V` so the selected toolchain is visible
in logs. See `docs/RELEASE.md` for pins and the update cadence.

## Architecture checks

```bash
# layer dependency direction + source import boundaries
cargo test -p aquilum-health --test architecture --test dependencies

# full source-health audit (dead code, duplicates, gateways, unfinished code)
cargo test -p aquilum-health
```

`just architecture` runs the boundary check; `just health` runs the full audit.
The dependency table and ownership invariants live in `docs/ARCHITECTURE.md`.
The full audit is expected to stay green; when `no_copied_code` reports a new
block, extract a shared helper rather than growing an allowlist.

## Quality gates

```bash
cargo deny check
cargo clippy -p milly-api -p milly-content -p milly-graph -p milly-fling -p milly-ime -p milly-time -p milly-keymap -p milly-secrets -p milly-reader -p milly-cover -p milly-theme -p milly-motion -p milly-replay -p milly-i18n -p milly-export -p milly-cli \
  -p milly-plugin-hello -p milly-plugin-books -p milly-plugin-dataview \
  -p milly-plugin-speech -p milly-plugin-math \
  -p milly-plugin-bases --no-deps -- -D warnings
```

`cargo fmt --check` is not a global gate yet: upstream code is not rustfmt-clean.
Keep new files rustfmt-shaped and do not reformat upstream code.

## just shortcuts

- `just test-slice <crate> <filter>` — compile tests and run one focused filter,
  e.g. `just test-slice aquilum-native app::search`.
- `just test-release` — full workspace gate at the end of a series of slices or
  before release. `just test-all` is kept as an alias.
- Full workspace and visual regression are not per-push gates; CI runs the full
  workspace, and visual regression runs when reference frames are affected.

## Fixtures

Prefer a small fixture over a UI test for export/parse behavior:

- a Markdown string in the test for HTML/DOCX;
- a temp image for image embedding;
- a temp `.milly/plugins/<id>` for Lua packs;
- a temp `.milly/vault.toml` + `plugins.lock` for profile/lock tests.

Avoid real user vaults and network in tests.
