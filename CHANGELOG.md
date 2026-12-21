# Changelog

All notable changes to the **Milly** fork (derived from Aquilum upstream) are
documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Added

- Backlinks unlinked mentions: the panel lists notes where the current note's
  title or frontmatter aliases appear without `[[...]]` (excluding frontmatter,
  code, math, HTML, Markdown links/images and existing wiki links; Latin and
  Cyrillic case-insensitive whole-word matching). Clicking a row opens the
  source at the mention; **Convert to link** opens the source and replaces the
  occurrence with `[[Title]]` or `[[Title|matched]]` as one undoable edit.
- MCP local action journal and confirmations: every tool call is journaled in
  `mcp-journal.json` (tool, workspace context, affected files, time, outcome)
  and survives restarts; Settings -> MCP lists recent entries with status tags,
  a **Clear journal** button and an **Ask before changes** switch
  (`mcp.confirmWrites`, on by default). Dangerous calls (note writes, moves,
  deletes, frontmatter and history/trash changes) wait for an explicit
  approve/deny dialog before touching the vault; denying, timing out or a
  missing interactive host leaves files unchanged, while confirmed edits keep
  concurrent external changes through the existing merge-safe gate.
- Safe plugin mode: new vaults keep third-party packs installed but inactive
  until explicitly enabled and dangerous permissions (`vault_write`, `network`,
  `filesystem`, `microphone`) are confirmed; grants live in `vault.toml` and
  travel with the vault, while old profiles keep the legacy behaviour. Catalog
  and GitHub installs/updates ask once when dangerous permissions appear, then
  enable the pack automatically. Settings -> Plugins -> Advanced gains a safe
  mode switch and a local plugin launch/permission journal; presets preserve
  safe mode, and plugins can no longer write Milly's `.milly/**` configuration
  to enable themselves.
- JSON Canvas read-only preview: new built-in `milly.canvas` plugin opens
  `.canvas` files in the plugin view and renders text, file, link and group
  nodes, edges with sides/labels/arrows, colour presets and coordinates. File
  nodes open notes/files, link nodes open URLs, image attachments show local
  previews, corrupted files show a readable error scene, and the built-in can
  be disabled. Preview never modifies the canvas file.
- Editable Bases: built-in **list** view, clear YAML/filter error scenes,
  lossless rewriting of `.base` files and fenced `base` blocks preserving
  unknown keys, comments and field order, view switch hits, and cell hits that
  open the note with the existing **Properties** panel. Two commands
  (`Bases: switch the base block to table/list view`) rewrite the active
  note's base fence.
- JSON Canvas editing: move, create and delete canvas nodes/edges with toolbar
  actions, drag/selection, undo/redo and atomic saves to the original
  `.canvas`, preserving unknown JSON fields. Note cards on the canvas show
  live title, tags and status from frontmatter and note renames update canvas
  file references.
- Reader source links and quotes panel: the reader menu inserts page, chapter
  and timestamp links as ordinary Markdown (`aquilum-reader:book=…&cfi=…`) that
  open the book at that place and are rewritten when the book or note is
  renamed. A reader overlay panel lists quotes and sources from the book note
  and jumps to them in the book; `milly.books` metadata updated to `0.2.0`.
- Bases v1.1: top-level `formulas` with arithmetic, string, conditional and
  ISO-date expressions (usable in filters, sort, summaries and grouping),
  `summaries` (`sum`/`avg`/`min`/`max`/`count`, top-level or per-view) and
  `groupBy` (property + direction, formula columns included). Tables show group
  headings with per-group summary rows; lists show group headings and summary
  lines; formula cells keep Notes/Properties hits. Invalid formulas, summaries
  and groupBy values render readable error scenes.

## [0.5.2] - 2026-12-20

Milly 0.5.2 Beta adds spellchecking with correction suggestions, configurable
keyboard shortcuts and right-sidebar tabs, complete custom-theme support,
compact properties and mobile editor capsules.

### Added

- Editor spellchecking: misspelled words get a subtle wavy underline and the
  context menu offers up to five corrections; choosing one replaces the word
  as an undoable edit. On Windows the checker uses the system Spell Checking
  API with installed Russian/English dictionaries; frontmatter, code, URLs and
  acronyms are skipped.
- Configurable shortcuts (`Settings -> Shortcuts`): click a shortcut and press
  a new chord, with in-scope conflict rejection, Escape to cancel, per-row undo
  and **Reset shortcuts**. Overrides persist in `ui.shortcuts` and labels update
  in menus and tooltips.
- Right-sidebar tab visibility (`Settings -> Interface -> Right sidebar tabs`):
  users can hide unused tabs; the canonical order is preserved, the last
  visible tab cannot be disabled and a hidden current tab falls back to the
  first visible one.
- Custom vault themes from `milly-extras` now appear in the Appearance theme
  dropdown and apply derived panel, tab, dialog, tree, icon and border colours
  from their `bg_accent`; selecting a built-in theme clears the vault override.
- Compact right-panel **Properties** rows with a predefined key picker and
  removable tag/alias chips.
- Floating editor capsule on compact/touch note pages: one restrained bottom
  pill with Live/Source/Reading switching plus Bold, Italic, note-link and image
  actions (the action group hides in Reading view).

### Changed

- Settings cleanup: **System** moved to the bottom of navigation, its intro
  keeps only **What's new** (update checks live in the Updates block), and the
  redundant Aquilum author/Telegram row was removed.
- Folders in the file tree show an open/closed folder icon by default; custom
  icons can still override it.
- Wikipedia/Wikixiv lookup is opt-in and disabled by default.
- Release workflow writes and self-checks `SHA256SUMS.txt`; READMEs and release
  notes document checksum verification and unsigned beta bypasses.
- Documented the future localization-extensibility plan (generic locale,
  fallback chain and key-parity tests; no new language added yet).

### Fixed

- Windows Unicode text injected by layout switchers such as Caramba/Punto
  (`VK_PACKET`) no longer drops already typed symbols.
- Pressing Enter on a heading keeps the new blank line expanded so the next
  heading moves down and a line can be inserted between two headings.
- Dark themes apply subtle 0.25px glyph stem darkening so light text keeps its
  weight without changing advances.

## [0.5.1] - 2026-12-20

Milly 0.5.1 Beta is the first post-release update: it adds the Extensions
window with catalog presets and theme previews, refreshes every platform icon,
adds the graphical YAML properties editor and completes a localization pass.

### Added

- Extensions window (`Settings -> Plugins -> Open extension catalog`) with
  one-click **Plugins**, **Themes** and **Presets** sections from the official
  catalog; installing a theme downloads and validates `theme.toml` into
  `.milly/themes/<id>/` and applies it live.
- Theme previews in the Extensions window: catalog `preview.png` images are
  fetched in the background, cached under `plugin-catalog-cache/previews/`,
  and drawn as 128x72 rounded thumbnails.
- Vault profile presets in the catalog (`presets` array): **Apply profile**
  downloads and validates `vault.toml`, atomically replaces
  `.milly/vault.toml` and reloads the vault theme and plugin allowlist live.
  `milly-extras` publishes `focus` and `research` presets.
- Default official catalog: an empty **Catalog URL** now uses
  `https://32odin.github.io/milly-extras/catalog.json` automatically; the
  catalog trust key was rotated to `7B35E58BFC4ECADE` and catalog refresh
  status is shown on the Available plugins tab.
- Right-panel **Properties** editor for YAML frontmatter: localized field
  cards with types and aliases, add/edit/delete, creation of a missing block,
  preserved comments/order/unknown keys, undo/redo and compact/drawer layout.
- Daily notes: configurable per-vault folder (default `Daily notes`), each
  daily note opens in its own tab with reuse of the existing today tab, a rail
  **Feed** toggle opens/closes the grouped Feed tab without losing notes, and
  the feed reads only the configured folder.
- Android: full-bleed adaptive launcher icon (sunset gradient background and
  centered white glyph, legacy mipmap fallbacks refreshed) and an Android 13+
  monochrome layer for themed icons.
- Unified cross-platform icon suite from the simplified sunset-gradient mark:
  Windows `icon.ico` (7 sizes, 16-256), macOS Big Sur padded `icon.icns` (11
  PNG chunks), Linux hicolor PNGs 32/48/64/128/256/512 wired into `nfpm.yaml`
  and cargo-packager metadata, window icon and refreshed branding assets.
- Release tooling: optional `version` input on the **Release** workflow and
  `aquilum-app/scripts/set-version.ps1` for test builds without committing a
  version override; regular Settings are unchanged.
- Localized untitled notes/folders (`Untitled.md` / `Без названия.md`),
  starter template headings/tags, **Insert book** placeholder, crash dialog,
  and user-facing errors across saving, graph loading, updater, Android,
  external API, PDF export and CLI startup.

### Changed

- `milly.speech` (Dictation) is disabled by default in new vault profiles;
  enabling it records an explicit allowlist without dropping other built-ins.
- Android Gradle builds set `org.gradle.daemon=false` so redirected build
  commands exit cleanly instead of waiting on an inherited daemon handle.

### Fixed

- Android IME Enter/Numpad Enter and editor actions now insert a newline
  (including list/quote continuation and undo).
- Note-link suggestions appear only after explicit `[[`, not for ordinary
  words matching note titles.
- Outline rows are clickable/tappable and jump to the heading, close the
  compact drawer and focus the editor.
- Phone editor menus hide desktop shortcut hints and compact note pages no
  longer build the word/character counter.
- Shared helpers removed duplicate-code health findings; visual regression
  references were refreshed for the updated panel/header controls.

## [0.5.0] - 2026-12-18

First public beta release of Milly, a local-first Markdown workspace forked
from Aquilum.

### Fixed

- Visual regression markdown snapshots are deterministic across platforms: the
  fixture wiki link points at the existing indexed `a.md` note so link
  resolution no longer races between normal and missing-link colors on Linux.

### Changed

- Renamed the project to **Milly** (the name "Aquilum" and its logo are not
  licensed for modified versions).
- Changed the desktop application identifier from `com.dmitriy.aquilum-app`
  to `dev.milly.app` (data directory, packaging identifier) and the Android
  application id to `dev.milly.app`; existing Aquilum desktop data is migrated
  into `dev.milly.app` when the new directory is empty.
- Release packaging and branding now use Milly identity: `Milly_*` artifacts,
  `milly` executable, `milly` deb/rpm package and desktop entry, Milly install
  directory/uninstall entry, `dev.milly.app` data directories, Milly Android
  labels/API authority and Milly repository links.
- Updated checks now use Milly's own GitHub Releases feed and a dedicated
  minisign public key; release signing uses Milly-named secrets and never the
  Aquilum feed/key. Added a guard test for the feed URL and key independence.
- `RenderRequest` and `BaseViewRequest` now store one `RenderContext` instead of
  duplicating width/font size/measure/notes/plugins/dataview fields; existing
  accessors delegate to it and `API_VERSION` bumps to 7 (ADR-0042). Older
  manifests keep loading.
- `Subscription` tokens are now cancellable through every registrar's `cancel`
  method; kernel command/event/settings/view/base-view/renderer/speech
  registries remove matching entries and `API_VERSION` bumps to 8 (ADR-0043).
- Added the pure `milly-editor` crate with document change mapping, undo/redo
  history, the Markdown table model/parser/serializer/structural operations, the
  syntax-highlighting language table/tokenizer, Markdown inline spans, extra
  marks, bare URLs, mark selection/toggle/highlight-change helpers, heading closing-hash detection and reveal rules, table navigation/
  selection/reorder-gap/context-command helpers, Markdown block
  classification/state/items/callouts/frames, plus document line offsets,
  Fenwick line heights, sparse per-line cache, interned per-line block cache,
  `Fold`, background-scan checkpoint tracking, the line-driven block-state
  walker and scan batching, outline/list item continuation, pasted-item reflow, indent/outdent edits, newline actions, quote continuation and ordered-list
  renumbering primitives, and caret boundary/erase/around/surrounding-window
  helpers, bracket/quote pairing, multi-cursor range normalization, pure layout height estimation, window geometry/offset projection,
  line-range/fold queries with span merging and aligned-slot fill;
  content media classification/HTML-image detection/embed
  detection and pure Markdown grammar moved to `milly-content` (re-exported by
  `aquilum-core::markdown`). The native editor keeps thin adapters and UI-only
  layout/session code.
- Added the `milly-editor-ui` presentation crate (ADR-0044) between pure `milly-editor` and native, with Masonry/Parley `Fonts` text metrics, frame layout math, paint geometry helpers and the media line model.
- Extracted shared helpers for duplicated UI, Lua-host, settings, plugin-cache
  and vault-TOML code; the full source-health audit (architecture boundaries,
  unused dependencies, dead code, duplicated blocks, gateways) is green.
- Extracted pure host-independent logic from `native` into small crates
  (`milly-graph`, `milly-fling`, `milly-ime`, `milly-time`, `milly-keymap`,
  `milly-secrets`, `milly-reader`, `milly-cover`, `milly-theme`, `milly-motion`,
  `milly-replay`, `milly-i18n`) and `aquilum-core` modules (`paths`,
  `frontmatter`, `history::diff`, `state_file`, `files::names`, `text::rank`),
  leaving thin native adapters.
- Added the pure `milly-sync` crate for sync protocol primitives: remote file and
  delta descriptors, local/remote decision table/backup/version drift, record and full/delta view
  models, progress counters/stages and persisted memory/large/size models; core
  sync modules re-export them while transport adapters, OAuth/account and worker
  stay in core; the remote trait/error contract, retrying HTTP transport/dialect,
  SQLite records store, local scan/path models, Dropbox block-content hashing,
  full OAuth login/token persistence, local HTTP server framing, Dropbox/Yandex
  provider clients and civil time conversion also live in `milly-sync`.
- Moved the generic byte-content abstraction and Blake3/read/splice helpers into
  `milly-content::content`; core re-exports it under `text::content`. Highlight
  picker choices and alias/label filtering moved into `milly-content::highlight`.
- Added the headless `milly-plugin-system` crate for portable plugin packages,
  vault profile/lock/settings/TOML persistence, package cache, server
  catalog/trust, GitHub installation and the plugin runtime builder; native
  keeps thin adapters and only built-in plugin implementations/i18n and host
  wiring.
- Updated user-facing branding strings: window title, dialogs, crash
  messages, autostart name, MCP messages, HTTP User-Agent.
- Rewrote `README.md` and `README.ru.md` as concise standalone Milly landing
  pages with five fresh light-theme screenshots of a demo vault.

### Added

- Release security hardening: `.gitignore` covers keystores/certificates/env
  files, a health test blocks committed private keys and secret files, the
  release workflow validates required secrets in a preflight job, Android
  release signing uses a dedicated release keystore config instead of the debug
  key, and a helper script uploads local secret files without printing them.
- `NOTICE` and `AUTHORS` files (attribution).
- `CHANGELOG.md` (this file).
- Inline `#tags` from note bodies are counted in the Tags panel and included
  when opening a tag's note menu. The scanner is shared by the editor and the
  panel (`milly-content::tags`) and skips code, math, links, images, raw HTML
  markup and Obsidian comments.
- Regex mode in the vault search dialog (`Ctrl+O`): a `Regex` toggle scans saved
  note bodies in the current scope in the background, skips YAML frontmatter,
  highlights matches, reports invalid patterns and opens results at the first
  match.
- Regex mode in Replace in folder (`Ctrl+H`): the find field has a `Regex`
  toggle, preview counts regex matches, replacements expand capture groups
  (`$1`, `${name}`), invalid patterns show an error state and the open note is
  still undone as one editor step.
- Regex mode in the in-note find bar (`Ctrl+F`): the same `Regex` toggle,
  highlighted matches, capture-group replacement, a regex-error counter state
  and one-step undo for Replace / Replace all.
- Multi-select tabs with Ctrl/Cmd-click toggling and Shift-click range
  selection. Selected tabs are highlighted; the tab menu can close selected
  tabs or every other tab, including graph, book and empty tabs.
- Open a single `.md` file without a vault (`Workspace::open` takes an
  `open_file` argument; `Root::SingleFile`).
- "Move to vault…" / "Copy to vault…" in the note actions menu for notes that
  live outside every known vault: the vault and a folder inside it are picked
  in the app, the note and its referenced files are transferred, and the note
  opens in that vault. Move removes the originals only after the vault copy is
  written. Path-based image links and frontmatter file paths (book, cover) are
  rewritten relative to the note's new folder.
- One shared transfer plan in `core/src/files/transfer.rs` for the app and the
  MCP `move_note` tool: the same rules decide which files a note references
  (body embeds and text frontmatter fields) and how their links are rewritten.
- Source mode for note tabs: `Ctrl+E` (or the note actions menu) shows the raw
  Markdown, including frontmatter, while the text stays editable. The mode is
  remembered per tab; `editor.mode` in settings (`"live"` / `"source"`) picks the
  starting mode for new tabs. Inline code moved to `Ctrl+Shift+E`.
- Reading view for note tabs: `Ctrl+Shift+R` renders the note read-only with
  hidden frontmatter and no caret; typing and paste are ignored while selection,
  links and media still work. `Ctrl+E` returns to editing, and `editor.mode`
  also accepts `"reading"`.
- "Open file…" via `Ctrl+Shift+O` or the empty tab's button: a system dialog
  filtered to Markdown/text opens a loose note without the `--open` flag. When a
  vault is open the note becomes a tab; with no vault its folder becomes the
  scope so attachments and embeds resolve.
- Word count in the note bar, updated while typing and excluding frontmatter and
  Markdown markers; hidden in focus mode and compact layout. The outline panel
  now has an explicit test for a loose note under `Root::SingleFile`.
- Goto Anything on `Ctrl+P`: a quick file switcher over the current scope
  (folder or vault) that opens the picked file (Enter) or in a new tab
  (`Ctrl+Enter`). The `Ctrl+O` search is now confirmed to index and search a
  loose note's folder scope.
- Replace in the note: the find bar now has a "Replace with…" field and
  "Replace" / "Replace all" buttons. "Replace all" is one undoable edit.
- Replace across the folder on `Ctrl+H`: a preview lists matching notes with
  counts, Enter applies. The open note uses the editor's undo; other files are
  written through the file gate and restored by the file-undo journal.
- The links panel now scopes a loose note to its own folder: opening a note from
  outside the vault shows backlinks/outgoing from that folder instead of an
  empty panel.
- Word count and the outline now refresh at most once per 120 ms while typing,
  instead of rescanning the note on every keystroke.
- Recent loose notes on `Ctrl+R`: opening a note outside every vault remembers it
  (persisted in `interface.json`) and the picker reopens it after a restart.
  Search and Goto Anything now use the same folder scope as the links panel; the
  search dialog title names the folder.
- New `api/` crate (`milly-api`) with the v0 plugin contract: `PluginId`,
  `Plugin`/`Host`, `Subscription`, `plugin.toml` manifests with `api_version`, and
  a neutral `Scene` display list. Depends only on std/serde/toml/thiserror.
- New `kernel/` crate (`milly-kernel`): `KernelHost` and `PluginRegistry` check
  the manifest/API version, reject duplicate ids, activate plugins in id order
  and isolate activation errors. The app registers and activates a built-in
  `milly.core` plugin at startup.
- Plugin commands and vault access (ADR-0003): `Host::commands`/`Host::vault`,
  `CommandRegistrar`, `CommandResult` and `VaultApi`; the kernel has a command
  registry and a core-backed vault. The first real plugin, `milly.daily-notes`,
  opens/creates today's note from the note menu.
- `plugins/` catalog with a `hello` template crate (depends on `milly-api` only),
  registration instructions, and health gates that discover plugin crates and
  workspace members automatically.
- Plugin events, settings and permissions (ADR-0004): `Host::events`/`Host::settings`,
  `EventBus`, `SettingsApi`, and enforcement of `vault_read`/`vault_write` from
  the manifest only while the owning command runs. The app emits workspace,
  note-opened and note-saved events.
- Plugin scenes (ADR-0005): `CommandResult::scene` and a native plugin view that
  paints rects, paths, text and transformed/clipped groups. The `hello` plugin
  shows a card command as a working example.
- Plugin block renderers (ADR-0006): `Host::renderers`,
  `RendererRegistrar::register_block` and `RenderRequest`; a fenced block whose
  language a plugin registered is drawn from the returned `Scene`. The `hello`
  plugin renders a `hello` fence, and block scenes are shared by the editor and
  PDF export.
- Text spans and host measurement (ADR-0007): `SceneItem::Text` carries
  `TextSpan`s, `Host::measure_text` works with a neutral fallback and a
  Parley-backed native measurer, and block renderers get `RenderRequest.measure`.
- Mermaid plugin: `plugins/mermaid` renders Mermaid with upstream
  `mermaid-rs-renderer` and an SVG→`Scene` adapter (groups/transforms, shapes,
  text/tspans), registered as the `mermaid` block renderer.
- Glyph runs and Math plugin (ADR-0008): `SceneItem::Glyphs` with neutral font
  bytes, ids and positions; `plugins/math` lays out RaTeX and registers `math`
  for `$$...$$` blocks. Dashes and font fallback are documented as deferred.
- Obsidian properties (ADR-0009): replacing or removing a frontmatter key now
  removes its whole block (nested maps, block scalars, indented and
  null-indented lists) while keeping comments, blank lines, unknown keys, order
  and key spelling. Shared by the properties UI and MCP `set_frontmatter`.
- Vault query API (ADR-0010): `VaultApi::notes` with typed fields and
  `vault_read` enforcement; `BlockNeeds { notes }` gives block renderers the
  scope notes through `RenderRequest.notes`.
- Bases plugin: ` ```base ` tables with filters (`and`/`or`/`not`, comparisons,
  `file.hasTag`/`inFolder`/`hasLink`, `contains`, `startsWith`/`endsWith`),
  property order, sort and limit.
- Typed properties and Dataview (ADR-0011): Date/Link field kinds, neutral
  `Host::dataview`/`DataviewResult`, and `plugins/dataview` rendering results
  through the shared `table_scene`. The editor still uses the native Dataview
  grid for scroll/progress/EVERY parity.
- `.base` files open as a read-only Bases table in a plugin view; `==highlight==`
  and `%%comments%%` syntax was already in place.
- Bookmarks (ADR-0012): the note actions menu toggles a bookmark, paths persist
  in `interface.json`, renames move the bookmark, and a Bookmarks panel mode
  lists existing bookmarked notes.
- Direction (ADR-0013): speech and books stay in the tree but move behind the
  plugin boundary — speech first (`EditorApi`, `SpeechApi`), books second
  (`DocumentApi`/`ViewRegistrar`); upstream changes are ported manually.
- Plugin host services (ADR-0014): `Host::editor` queues text insertions,
  `Host::speech` toggles dictation, `microphone` permission enforced.
  `plugins/speech` exposes the toggle; `hello` inserts text through EditorApi.
- Tags panel (ADR-0015): frontmatter tags counted per note with nested matching;
  clicking a tag opens a note menu. Inline `#tags` are not counted yet.
- Link hover preview (ADR-0016): hovering a relative/wiki link shows the target
  title and first line; reads are capped, cached and cleared on core events.
- Speech controls (ADR-0017): `SpeechApi` gains Toggle/Pause/Resume plus status
  (active/paused/ready/source); `plugins/speech` adds pause/resume and a status
  command. Streaming partial results are still native.
- Active plugin versions in render requests (API v6, ADR-0041): renderers and
  Lua contexts receive each active plugin's manifest version; Bases `requires`
  checks version constraints (`>=0.2,<0.3`, comparators, `^`, `~`, `*`) and
  reports missing, incompatible or invalid requirements explicitly. Lock drift
  is compared against plugins that actually activated.

### Deferred (planned, not yet done)

- Release workflow run, artifact signature verification, clean-install,
  update-from-previous and uninstall smoke tests on Windows, macOS, Linux and
  Android, plus the Aquilum data migration smoke test (see `docs/RELEASE.md`).
- Windows Authenticode and macOS signing/notarization for wider public
  distribution.
