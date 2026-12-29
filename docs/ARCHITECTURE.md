# Milly architecture

This document is the architecture contract for Milly: the boundaries, the data
ownership rules and the debt we are deliberately paying down. Decisions that
change a contract live in `docs/adr/`; this file records the working model.

Milly is a fork of Aquilum reworked toward a thin core and a plugin platform.
The source of truth is always plain Markdown on disk. The architecture exists to
keep that invariant while letting the app grow through plugins instead of
through vendor patches.

## Layer map

```text
plugins/*  ──►  api  ◄──  kernel  ◄──  editor (target)  ◄──  native  ◄──  android
                  ▲          │                              ▲
                  │          └── core                       └── plugin-system
                  │             (upstream engine: files, search, merge, sync, speech, MCP)
       content/mermaid ◄── export

health (architecture and source checks only; no workspace dependencies)
```

### Crates and responsibilities

| Crate | Responsibility | Internal dependencies allowed |
| --- | --- | --- |
| `api` (`milly-api`) | Plugin contract: `Host`, commands, events, settings, views, blocks, documents, speech, scenes, manifests, `ActivePlugin` | none |
| `content` (`milly-content`) | Pure Markdown content primitives shared by core, editor and exports: images/figures, media extension classification, HTML image detection, highlight syntax/choices/filtering, tags, embed detection, pure Markdown grammar (indent/fence/language/body/line/list/quote), wiki-link target/attachment parsing and markdown-extension stripping, line-level diff/hunk primitives, generic byte-content abstraction + read/splice/collect/Blake3 hashing | blake3 |
| `sync` (`milly-sync`) | Pure sync protocol primitives: remote trait/errors and file/delta descriptors, retrying HTTP transport/dialect/auth hook and stream copy, Watch/Halt stop wrappers, full OAuth login (PKCE, loopback/app-link callbacks, token refresh) and token-account persistence, local HTTP server framing, Dropbox/Yandex Disk provider clients, civil time conversion, local/remote decision table/backup remapping/version drift, record model, SQLite records store/migrations, local file descriptors/path normalization/scanning helpers, sync scope service-folder/hidden-name/inclusion rules, full/delta view lookup, progress counters/stages, sync status model/severity, cloud profile keys/folders/OAuth clients, persisted memory/large/size models, Dropbox block-content hashing, cloud main/backup role markers and assignment and the shared hybrid TLS root configuration (bundled webpki + desktop OS store, webpki-only on Android) and environment proxy resolution with `NO_PROXY` bypass | `content`, sha2, ureq, rustls, webpki-roots, rustls-native-certs (desktop), serde_json, rusqlite |
| `speech` (`milly-speech`) | Local speech engine, audio pipeline, model catalog and install/unpack/file transcription (ADR-0068): sherpa-onnx FFI, streaming draft/accurate recognizers, resampling, DTLN echo cancellation, gain/mix/voice/track phrase handling, session updates, WAV decode, pinned model descriptors and checksum/atomic download; host injects network streams and thread spawning, no core/API/plugin/UI dependencies | serde, serde_json, sha2, tar, bzip2, libloading, ort |
| `mermaid` (`milly-mermaid`) | Pure Mermaid parser/model/layout/SVG layer: neutral `Scene`, flowchart/graph parsing, deterministic layered layout with groups/edges/labels and SVG output; native and export consume the same scene for migrated families | none |
| `export` (`milly-export`) | Pure HTML/DOCX rendering, figure captions, safe offline HTML profile (escaped raw HTML, filtered links, CSP, event-level local image embedding), DOCX OOXML, shared canonical image/link scope with explicit external-image opt-in, and Next Mermaid SVG export for migrated families | `content`, `mermaid` |
| `graph` (`milly-graph`) | Pure note-graph primitives: snapshot decoding, adjacency/spatial-grid queries, camera fit/glide/zoom motion, node metrics, row culling and software rasterization (ADR-0045) | none |
| `fling` (`milly-fling`) | Pure fling and inertia physics for touch/touchpad scrolling: trail sampling/prediction, spline fling and Windows glide release curves (ADR-0046) | none |
| `ime` (`milly-ime`) | Pure Android IME synchronization state: UTF-16/UTF-8 state mapping, editor mirror, session message handling and editor-neutral edits (ADR-0047) | none |
| `time` (`milly-time`) | Pure date/time formatting, localized calendar names, data-driven `Locale` descriptors and `{{date}}`/`{{time}}` template placeholders (ADR-0048, ADR-0066); shared by core date formatting and native UI adapters | chrono |
| `keymap` (`milly-keymap`) | Masonry-facing input mapping without widgets/theme/host (ADR-0049): command table, chord matching and labels, layout-independent shortcut keys, pointer helpers and gesture constants; `installed` feature gates developer commands | masonry (input types) |
| `secrets` (`milly-secrets`) | Pure encrypted app-level secret store (ADR-0050, ADR-0073): authenticated versioned envelope (BLAKE3 stream key/MAC), named values with rollback on write failure, atomic/private persistence, platform key backends (Windows DPAPI, macOS Keychain, Linux Secret Service with restricted local fallback) and sealing helpers shared by plugin secrets, MCP and cloud tokens | serde, serde_json, base64, blake3, uuid, atomic-write-file, windows (DPAPI, Windows only) |
| `reader` (`milly-reader`) | Pure book parsing and reading-flow primitives (ADR-0051): FB2/EPUB/MOBI/AZW book opening and lazy chapter DOMs, XML/HTML DOM, bounded minimal ZIP/PalmDOC/CP1251 decoders (64 MiB entry / 256 MiB cumulative limits, header/CRC checks), EPUB CFI parse/format/resolve, neutral flow blocks, hyphenation assets and title extraction; native keeps pages/layout/sessions/quotes/PDF/UI | base64, flate2, roxmltree |
| `cover` (`milly-cover`) | Pure cover pattern model, rasterizer and animated motion (ADR-0052, ADR-0053, ADR-0057): pattern catalogue and embedded stylesheet, `calc()`/color/gradient/background/rule parsing, pattern id/default/random/centered/base-color selection and `render_pattern`, premultiplied tiling, cell rendering and scoped-worker scanline rasterization, city/dreams/tunnel animation and shared `over`/canvas-order pixel helpers; native keeps async jobs, brush cache, ranked suggestions and UI | image |
| `theme` (`milly-theme`) | Pure per-vault custom theme model, validation and settings profiles (ADR-0054): TOML load/save, path/name rules, Obsidian CSS import, palette resolution, color parse and WCAG contrast helpers, validation diagnostics, `Contrast`/`Density` profile keys and layout factors; native keeps token palettes, starter/apply, token parity checks and theme UI | serde, toml, atomic-write-file |
| `motion` (`milly-motion`) | Pure UI animation profile runtime (ADR-0055): transition character (`Swift`/`Balanced`/`Gentle`/`Off`), thread-local active style, duration/travel scaling and progress/running/step/eased/approach helpers; native keeps token timings/easing and widget animation code | none |
| `replay` (`milly-replay`) | Pure measurement summaries (`mean`, `percentiles`, `mb`), frame metrics (`Metrics`, live FPS summary gated by the `installed` feature, JSON output) and deterministic replay scenario driver (`Replay`, `Kind`, `Step`, frame accumulation and JSON summary); native keeps CLI/host wiring and scripts | none |
| `i18n` (`milly-i18n`) | Pure localization runtime (ADR-0058, ADR-0066): embedded locale JSON, `Language`/`Locale` metadata (direction, plurals, numbers, speech, date/time style), language selection from setting/system locale, lookup/fallback/interpolation, plurals and locale key audit; native keeps the theme-test lock helper and UI | milly-time, serde_json, sys-locale |
| `formats` (`milly-formats`) | Pure lossless vault format helpers shared by plugins and MCP: JSON Canvas 1.0 parsing plus node/edge/file-link edits that preserve unknown fields, and Bases lossless YAML/fence patching that preserves comments, key order, CRLF and unknown keys; plugins remain thin semantic-validation adapters | serde_json, yaml-rust2 |
| `core` (`aquilum-core`) | Upstream engine: files (including standalone-note transfer planning/execution, path join/relative/absolute/tree helpers, cross-platform file/folder naming and attachment path resolution), vault frontmatter keys/field helpers, SQLite metadata, Tantivy search, history (including diff presentation), diff/merge, bases/links, sync transport/worker, speech adapter (TLS/proxy downloader, thread defaults and re-exported `milly-speech` primitives), text matcher/ranking, atomic JSON state files, quick capture (`milly://capture` URI parser and `Inbox/` note builder), MCP; re-exports shared byte-content/Markdown primitives from `content`, pure sync protocol types from `sync`, localized calendar names from `time` and format helpers from `formats` | `content`, `sync`, `speech`, `time`, `formats` |
| `kernel` (`milly-kernel`) | Headless plugin runtime: manifests, commands, events, settings, secrets, views, base views, renderers, documents, Lua packs | `api`, `core` |
| `plugin-system` (`milly-plugin-system`) | Headless plugin system: `.millypack` parsing/atomic install, vault `vault.toml`/`plugins.lock`/`plugin-settings.json`/TOML persistence, app package cache, server catalog/trust, GitHub release source, update permission diffs, runtime builder for built-ins + vault/dev packs, activation and lock drift | `api`, `kernel`, `core` |
| `plugins/*` | Compile-time plugins; depend only on `milly-api`, shared pure helpers from `milly-formats` where needed, plus their own rendering engine (for example `yaml-rust2`, `ratex`) | `api`, `formats` |
| `cli` (`milly-cli`) | Headless companion CLI: search, append (`--yes`, journaled through core MCP `invoke_confirmed`), HTML/DOCX export, open via GUI binary, plugin list; no UI dependencies | `core`, `export`, `i18n` |
| `native` (`aquilum-native`) | Masonry/vello UI, OS integration, editor, reader, settings screens, file pickers, jobs, built-in plugin implementations/i18n adapters and host wiring | `api`, `kernel`, `plugin-system`, `editor`, `editor-ui`, `graph`, `fling`, `ime`, `time`, `keymap`, `secrets`, `reader`, `cover`, `theme`, `motion`, `replay`, `i18n`, `content`, `mermaid`, `export`, `core`, built-in plugins |
| `android` | Mobile wrapper | `native` |
| `editor` (`milly-editor`) | Pure editor primitives extracted so far: document changes/mapping and narrow line/word change derivation, undo/redo history/edit derivation, document line index/interned block cache/Fenwick heights/sparse cache/checkpoint tracking/line walker/scan batching, Markdown table model/parse/serialize/merge/move/column fitting/widget navigation/selection text/reorder gaps/context commands, syntax-highlighting language table/tokenizer, inline Markdown spans/extra marks/bare URLs, mark selection/toggle/highlight-change helpers, ATX heading closing-hash detection and reveal rules, Markdown block classification/state/items/callouts/frames, prose paste helpers (bare URLs, frontmatter separation, span overlap), outline/list item continuation/renumbering helpers including continuation-line ownership and list-boundary traversal, caret text primitives (grapheme boundaries, erase, around, surrounding excerpt), bracket/quote pairing and suggestion-context helpers (slash boundaries and wiki-link query context), shared regex compile/replacement edits (`patterns`) and find state/status/selection/active-block helpers, pure layout height estimation, window geometry, line-range/fold queries including span merging, multi-line reveal-run ranges, line-classification passes, reveal-block entry/stale tracking, book-header parsing and aligned-slot computation; layout and widgets still live in `native/src/ui/editor` | `content` |
| `editor-ui` (`milly-editor-ui`) | Masonry/Parley-facing editor presentation primitives without app theme/token/host dependencies (ADR-0044); currently `Fonts`, frame layout math, block vertical-rhythm/type-scaling rules, reveal/fold placement and blank-line collapse rules, Parley caret hit-testing/stepping, Parley paint geometry/background range filling, the masonry-aligned media line model, media frame sizing, crop-box geometry, overlay hit-testing/toolbar geometry and panel header/gutter geometry; native keeps theme/token adapters and re-exports | `editor`, `content` (optional) + masonry |
| `health` (`aquilum-health`) | Repository checks: dependency direction, dead code, duplicates, single gateways, unfinished code | none |

Hard rules:

- Dependencies point **down** the layer map only. An upward reference or a
  plugin importing `kernel`/`native` is an architecture failure, not a style
  preference.
- `plugins/*` never receive Masonry widgets or raw coordinates; they return
  declarative `Scene`/`ViewBody` data through `api`.
- `api` changes require a new ADR and an `API_VERSION` bump. Additive defaults
  keep older manifests loading.
- No mass moves and no vendor patches. Extract a new crate beside the old code
  and keep a thin adapter in `native`.

`cargo test -p aquilum-health --test architecture` enforces the dependency table
and the source-level import boundaries. `health` also guards dead code, unused
dependencies, copied blocks and duplicate SQLite/thread gateways; see
`docs/TESTING.md` for the tier commands. The full audit is kept green: extract a
shared helper when a block repeats instead of adding an allowlist.

## Ownership and invariants

### Vault and disk

- Markdown files, attachments, `.milly/vault.toml`, `.milly/themes/<name>/theme.toml`,
  `.milly/plugins/<id>/` and `.milly/plugins.lock` are **vault-portable**. They
  travel with Syncthing, git or a USB stick.
- App data (`settings.json`, `ui-state.sqlite3`, search index/metadata, caches,
  secrets, sync records) is **device-local** and never copied into the vault.
  Named `--profile <name>` runs keep a full independent app-data set under
  `<app-data>/profiles/<name>` (ADR-0072); the default profile keeps the base
  folder.
- The vault is the source of truth. The search index and metadata are
  rebuildable caches: SQLite stores `PRAGMA user_version` and every schema change
  ships with a migration and a migration test; Tantivy indexes live beside the
  metadata in app data.
- Hidden and service folders (`.git`, `.obsidian`, `.milly`, `.trash`, history
  folders, conflict copies) are excluded from indexing and link scans.
- External file changes are reconciled through the watcher, history snapshots
  and conflict copies; keep the note text authoritative instead of adding a
  private document format.

### Plugins

- `kernel::PluginRegistry` validates manifests (`api_version`, unique ids,
  plugin/manifest id match) before activation and isolates activation failures.
- `Host` capabilities are optional methods returning `None`/clear errors; new
  capabilities are added as default methods when possible.
- Permissions (`vault_read`, `vault_write`, `network`, `filesystem`,
  `microphone`) are enforced in the kernel/host while the owning plugin runs.
- `native/src/plugins.rs::build_runtime` is the single place that builds
  built-ins + vault packs + developer packs, activates them, publishes active
  plugins with versions and checks `plugins.lock` drift.
- Plugins are compile-time Rust crates or sandboxed Lua packs (plus `.millypack`
  archives); there is no native dylib loading or Obsidian JavaScript execution.
- A base requirement must fail explicitly (missing plugin, incompatible version,
  invalid constraint) instead of silently rendering a different table.

### Editor and UI

- The editor is a UI/view over the document model: shared pure Markdown syntax
  lives in `content`, pure editor parsing/model primitives in `milly-editor`,
  and layout/interaction in `native/src/ui/editor`. Keep pure parsers/scanners
  in those crates instead of duplicating them in the editor.
- Plugin block/base renderers produce neutral `Scene` values; the editor and PDF
  paint them through the same renderer registry.
- UI appearance uses semantic tokens (`ui::theme`, `ui::tokens`), platform
  decisions go through `ui::platform`, and controls use shared widgets. Rules
  are in `docs/DESIGN.md`; `ui::lint` guards them.

### Change protocol

1. A slice is one vertical result: code + targeted tests + docs + one commit.
2. Start with `cargo check -p <crate> --tests`, then the narrow test filter
   (`just test-slice <crate> <filter>`). No two cargo commands against the same
   target directory at once.
3. Full workspace and visual regression are session/release/CI gates, not
   per-slice steps. Run visual regression only for screens covered by committed
   references (`docs/TESTING.md`).
4. API/format changes get an ADR and an `API_VERSION` update; architecture
   answers and decisions are recorded in `docs/ROADMAP.md` §14C or an ADR, not
   only in chat.
5. Before commit: `git diff --check`, targeted tests, architecture check, clean
   `git status`.

## Known debt and extraction order

The target is a thin core with small focused crates; the existing `native` and
`core` trees are moved by strangler-fig slices, never by wholesale moves.

1. **`milly-editor` extraction (largest, last; in progress).** Done so far:
   `change` (mapping/narrowing; rope diff adapter stays in native), `history`
   (undo/redo, merge, rebase), the pure table engine (model, Markdown
   parse/serialize, merges, structural edits, column fitting, widget navigation/
   selection/reorder-gap helpers), the pure
   highlight language table/tokenizer, inline Markdown span parsing/marks/bare
   URLs, reveal rules, Markdown block classification/state/items/callouts/frames, prose paste helpers (bare URLs, frontmatter separation, span overlap),
   and the document windowing primitives (line offsets, Fenwick line heights,
   sparse per-line cache, interned per-line block cache, `Fold`, checkpoint
   point/edit tracking, the line-driven block-state walker, checkpoint scan
   batching, and outline/list editing primitives (item continuation, outdent
   width, unmarking and ordered-list renumbering, and caret text primitives
   for boundaries/erase/around/surrounding excerpts and bracket/quote pairing,
   pure line/region height
   estimation, window geometry/offset projection, line-range/fold queries and
   span merging, reveal-run ranges, line-classification passes, reveal-block
   entry/stale tracking, aligned-slot fill) live in `milly-editor` (using `milly-content` for media
   classification, embed/HTML detection and pure Markdown grammar) with thin
   native adapters. UI-bound presentation primitives have a narrow
   `milly-editor-ui` crate (ADR-0044), currently owning Masonry/Parley `Fonts`
   text metrics, frame layout math, caret hit-testing/stepping, paint geometry,
   pure block vertical rhythm/type-scaling rules, reveal/fold placement and
   blank-line collapse rules, media frame sizing/crop/overlay geometry and
   panel header/gutter geometry; layout/
   widget code that needs app theme tokens or host services stays in native for
   now.
2. **Speech and sync engines.** Pure sync protocol pieces are being extracted
   into `milly-sync` (decision table, progress, remote contract/descriptors,
   retrying HTTP transport/dialect, record/view models, SQLite records store,
   local scan descriptors/path helpers, memory models, Dropbox content
   hashing, OAuth login/account persistence, local HTTP server framing,
   cloud main/backup role markers/assignment, sync status model, cloud profile
   identity, sync scope/skip rules, shared hybrid TLS roots, environment proxy
   resolution and Dropbox/Yandex provider clients); the sync orchestration
   worker, cloud network wiring,
   filesystem scan walker and sync state/conflict engine remain in
   `core/src/sync`. ADR-0068 speech boundary is implemented: the leaf
   `milly-speech` crate owns the engine/audio pipeline, catalog and
   install/unpack logic, while `core/src/speech` is a thin adapter wiring the
   TLS/proxy-aware downloader and thread spawner/defaults, and
   `native/src/dictation` keeps capture/UI. Speech models/engines remain
   host-owned and deliberately unexposed to untrusted plugins; any plugin
   model/provider contract needs a later ADR and API version bump.
3. **Native pure-module extraction (editor series completed 24.12.2026).**
   Small, self-contained pieces of `native` move into focused crates as their
   own slices, leaving thin adapters in `native`. Done so far: note-graph primitives in
   `milly-graph` (ADR-0045) — snapshot decoding, graph build, spatial queries,
   camera motion, node metrics, row culling and rasterization, with
   `native/src/graph.rs` keeping only the `aquilum-core` snapshot bridge; and
   touch/touchpad inertia physics in `milly-fling` (ADR-0046) — trail sampling,
   velocity estimation, spline fling and Windows glide release curves, with
   `native/src/fling.rs` as a re-export adapter; and Android IME synchronization
   state in `milly-ime` (ADR-0047) — UTF-16/UTF-8 state mapping, editor mirror,
   session handling and editor-neutral edits, with `native/src/ime_sync.rs`
   mapping edits to `masonry::core::Ime`; and date/time formatting, calendar
   names, data-driven date/time `Locale` descriptors and template placeholders
   in `milly-time` (ADR-0048, ADR-0066) — `native`
   passes the current UI language through thin `dates.rs`/`placeholders.rs`
   adapters and `aquilum-core` re-exports `milly_time::calendar` for existing
   core paths; and input mapping in `milly-keymap` (ADR-0049) — command table,
   chord matching/labels, shortcut-key layout handling, pointer helpers and
   gesture constants, with `native/src/ui/keymap.rs` as a re-export adapter
   and `installed` feature forwarding; and the encrypted app-level secret
   store in `milly-secrets` (ADR-0050, ADR-0073), with platform key backends
   and token sealing inside the crate, `native/src/secrets.rs` as a thin
   re-export adapter, and core/sync sealing MCP and cloud tokens with the same
   app-level key; and book parsing /
   reading-flow primitives in `milly-reader` (ADR-0051) — DOM, FB2/EPUB/MOBI,
   CFI, flow, hyphenation assets and title extraction, with
   `native/src/reader/mod.rs` re-exporting the crate and keeping pages, PDF,
   quotes, sessions and UI; and shared regex compilation/replacement helpers
   moved into `milly-editor::patterns`, with `native/src/patterns.rs` as a
   thin re-export adapter; and the cover pattern parser, catalogue/assets and
   rasterizer in `milly-cover` (ADR-0052, ADR-0053), with
   `native/src/cover/raster.rs` as a re-export adapter while async jobs,
   motion/caches/selection/UI stay in `native`; and per-vault theme
   model/file format/Obsidian import/validation in `milly-theme` (ADR-0054),
   sharing `parse_hex` and WCAG `contrast` with native `ui::theme` while
   token palettes and application stay in `native`; and the plugin-update
   permission diff in `milly-plugin-system::plugin_update`, with
   `native/src/plugin_update.rs` keeping only localized labels; and the UI
   animation profile runtime in `milly-motion` (ADR-0055), with
   `native/src/ui/motion.rs` re-exporting it beside design-token constants plus
   `#[cfg(test)]` setter; and the dev measurement/replay helpers in
   `milly-replay` (ADR-0056), with `native/src/{stats,replay}.rs` as thin
   re-export adapters; and standalone-note transfer execution moved into
   `aquilum-core::files::transfer` beside the existing plan, with
   `native/src/transfer.rs` forwarding cleanup warnings; and animated cover
   motion (`city`/`dreams`/`tunnel`, pixel `over`/canvas-order helpers and the
   city asset) moved into `milly-cover::motion` (ADR-0057), with
   `native/src/cover/motion.rs` as a re-export adapter and native
   `render::{over,in_canvas_order}` delegating to the shared helpers;
   and cover pattern selection/rendering (`pattern_id`, `DEFAULT_PATTERN`,
   `random_pattern`, `centered`, `base_color`, `render_pattern`) moved into
   `milly-cover`, with native keeping jobs/cache, ranked suggestions and UI;
   and `Contrast`/`Density` profile keys plus density factors moved into
   `milly-theme`, with native adapters re-exporting them and a native test
   asserting density-factor parity with design tokens; and the localization
   runtime, `Language` metadata and embedded locale assets in `milly-i18n`
   (ADR-0058, ADR-0066), with
   `native/src/i18n.rs` re-exporting it and keeping theme-test locking; and
   frame metrics moved into `milly-replay::metrics` with the `installed`
   feature forwarded from native, leaving `native/src/metrics.rs` as a
   re-export adapter; and path helpers (`join`, `relative`, `absolute`,
   `tree_folder`) moved into `aquilum-core::paths` alongside `percent_decode`,
   with `native/src/paths.rs` as a thin re-export adapter; and query ranking
   moved into `aquilum-core::text::rank` beside the matcher, with
   `native/src/rank.rs` as a thin re-export adapter; and vault frontmatter
   keys, field parsing/setters, templates and page parsing moved into
   `aquilum-core::frontmatter` beside the analyzer and file modules, with
   `native/src/frontmatter.rs` as a thin re-export adapter; and history diff
   presentation (`Change`, `diff`, `hunk_lines`) moved into
   `aquilum-core::history::diff` beside the history changes module, with
   `native/src/history/diff.rs` as a thin re-export adapter; and JSON
   state-file loading/atomic saving moved into `aquilum-core::state_file`,
   with `native/src/state_file.rs` keeping the `report!` error wrapper and
   re-exporting `load`; and file naming helpers (`sanitize_file_name`,
   `title_target`, `rename_target`) moved into `aquilum-core::files::names`,
   with `native/src/file_ops.rs` re-exporting them; and attachment folder/file
   name helpers (`normalize_folder`, `split_name`, `attachments_dir`,
   `resolve`) moved into `aquilum-core::files::names`, with
   `native/src/vault_files.rs` keeping only settings/gate wiring. The
   editor/editor-ui/content extraction series then moved pure document/reveal/
   outline/search/paste/change helpers, media/crop/overlay/panel geometry,
   type scaling, caret hit-testing and fence/wiki/book/line-diff primitives
   into `milly-content`, `milly-editor` and `milly-editor-ui` with thin native
   adapters (through `2ed85207`). Remaining native modules are host/UI adapters
   (Masonry/vello/winit, OS integration, plugin host, settings screens and
   file gates); remaining editor widgets/layout need host/theme state. Full
   workspace tests passed on `96e9dea0`; targeted tests, health and new-crate
   clippy passed through `2ed85207`. Speech extraction landed in
   `milly-speech` (ADR-0068): the engine/catalog/store/file pipeline moved out
   of `core/src/speech`, which now keeps only downloader/thread adapters and
   ignored model smoke tests. The sync tail audit (24.12.2026) found the
   remaining `core/src/sync` files host-bound (`Core`, files gate/history,
   SQLite records, fs scan/apply, remote/cloud wiring); pure sync primitives
   already live in `milly-sync`. Architecture extraction phase is closed; next
   is product milestone/release scope.

## Related documents

- [`ROADMAP.md`](ROADMAP.md) §14C — recorded answers to the Aquilum author
  architecture questions.
- [`DESIGN.md`](DESIGN.md) — UI design system and visual rules.
- [`TESTING.md`](TESTING.md) — test tiers, slices and gates.
- [`adr/`](adr/) — accepted architecture decisions (API versions, plugin
  boundaries, multi-window, vault profile, Bases views).
