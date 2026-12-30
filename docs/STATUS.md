# Milly — history and full status

> This file is the full history. For day-to-day continuation read [`NEXT.md`](NEXT.md);
> for task routing read [`INDEX.md`](INDEX.md); for recipes read
> [`COOKBOOK.md`](COOKBOOK.md). Update this file only with durable outcomes.

## Where we are

- **Milly 0.7.3 Beta published (30.12.2026):** versions `0.7.3` in
  `aquilum-app/{core,native,android,cli}/Cargo.toml`, `package.json`,
  `package-lock.json`, `Cargo.lock`; `CHANGELOG.md` `[0.7.3] - 2026-12-30`
  and `docs/RELEASE-NOTES-0.7.3.md` cover the single-engine Mermaid Next
  overhaul, appearance settings, semantic parity/icons/labels, plugin API v18
  and green Linux CI. Release gates passed: full workspace tests 3348 passed /
  0 failed / 61 ignored, clippy new crates and `milly-mermaid`, `milly-cli
  i18n check` clean, `ui::lint` 5, visual regression 88/88 with refreshed
  What's new refs, and the dependency gate after updating `zbus`/`zvariant`
  for RUSTSEC-2026-0741. Tag `v0.7.3` is at `6dbe593a`; Release run
  `52778755052` is green with `skip_macos=true` (macOS runners unavailable)
  across Windows x64/arm64, Linux, Android, signing and manifest. **Milly
  0.7.3 Beta** is published as latest at
  https://github.com/32odin/Milly/releases/tag/v0.7.3 with 24 assets (10
  packages, 10 signatures, PKGBUILD/SRCINFO, `latest.json`,
  `SHA256SUMS.txt`); local checksums verified 23/23, live feed matches the
  artifact and the live updater signature test passed. Optional Windows
  manual smoke remains.
- **Mermaid icon pack name variants (30.12.2026):** the built-in icon-glyph
  registry resolves pack prefixes, common style suffixes (`-outline`, `-fill`,
  `-sharp`, `-o`, etc.) and semantic name segments, so variants such as
  `mdi:cloud-outline`, `fa-solid fa-lock`, `mdi:file-code-outline` and
  `fa:git-branch` paint proper glyphs; truly unknown names keep the
  generic/frame-only fallback. Docs now state no open visual semantic gaps
  remain (Agentflow non-visual metadata is preserved per Mermaid). Validation:
  `milly-mermaid` 89.
- **Mermaid Swimlanes directions (30.12.2026):** verified the shared layout
  honors TB/BT/LR/RL (default TB): LR/RL lanes are horizontal bands stacked
  top-to-bottom, TB/BT lanes are vertical columns side by side, RL/BT reverse
  rank flow, and cross-lane edges route in all four. Added all-direction
  layout coverage and removed the stale fixed-orientation note.
- **Mermaid Agentflow label metadata (30.12.2026):** `label`/`labelType`
  metadata now controls node and container labels: metadata labels default to
  Markdown cleanup, explicit `string`/`text` stays literal, bracket labels
  parse Markdown only with `labelType: markdown`, and metadata-only node
  updates reapply the label. Validation: `milly-mermaid` 88, native Mermaid
  59, `milly-export` 24, `milly-mermaid` clippy clean.
- **Mermaid built-in icon glyphs (30.12.2026):** expanded the shared
  `IconGlyph` registry with cloud/lock/mail/calendar and common pack aliases;
  TreeView and Mindmap SVG/native painters render the new vectors, and Use
  Case `icon(...)` actors paint the matching built-in glyph inside their frame
  while unknown external icon names keep the frame-only fallback. Validation:
  `milly-mermaid` 87, native Mermaid 59, `milly-export` 24, `milly-mermaid`
  clippy clean.
- **Linux CI green (30.12.2026):** Application checks (`52758774831`) and
  Visual regression (`52758774956`) pass on Linux `main` (`a7266458`).
  Clipboard/X11 tests skip headless Linux (`system_clipboard_available()`),
  the blank-line caret test compares a font-independent baseline, the
  large-document relayout guard allows slow runners, Use Case stereotype and
  label spacing avoid Linux fallback-font overlap, the CLI open test uses
  platform executable names, the Git plugin manifest declares API version 18,
  sync OAuth tests accept the local `secrets.key.local` filename, the reader
  loose-book test waits 20s for the search index, and 26 Cyrillic/UI visual
  references were refreshed from the Linux `visual-references` artifact
  (`docs/TESTING.md` now documents the Linux-canonical refresh flow).
- **Mermaid gap polish (30.12.2026):** XY Chart `labelRotation` rotates axis
  labels end-to-end; Gantt draws the today marker (`todayMarker off`,
  injectable `Options.now`); GitGraph rotates commit labels for
  `rotateCommitLabel` with horizontal fallback; Architecture applies
  `align row`/`align column`; C4 applies relation style/offset and layout
  grid directives; Class composition uses a dedicated diamond marker; Wardley
  renders `-.- (x, y)` trend indicators; Block supports `-.->` dotted links;
  Event Modeling switches to shared-column swimlane geometry with rotated lane
  headers and orthogonal edges via `layout: swimlane`; Use Case applies
  `classDef`/`class`/`style` token hues to nodes and boundaries and cleans
  Markdown-string labels; TreeView honors `rowIndent` and `lineThickness`;
  Flowchart enforces minimum link lengths as rank spans; JSON/YAML rejects
  YAML tags/complex keys and resolves anchors/aliases/merges; Flowchart
  Markdown-string labels clean markers, styles/classes/linkStyle paint token
  hues and the named shape catalog maps aliases with text/triangle geometry;
  Block accepts inline nested group tokens; Use Case actor variants paint
  distinct vector glyphs; built-in icon-glyph registry paints common
  TreeView/Mindmap icons; Flowchart honors isolated subgraph directions.
  Further documented family gaps are next.
- **Mermaid final cutover (30.12.2026):** every Mermaid family now renders
  through the single Next parser/model/layout + native/SVG painter pipeline.
  Removed the Classic backend, engine switch, legacy native renderers, export
  fallback and comparison utility; Settings → Mermaid keeps only appearance
  controls and old `mermaidEngine` configs are ignored. Verified with
  `milly-mermaid`, `milly-export`, `aquilum-native` Mermaid/UI/settings tests,
  `aquilum-core` settings tests, `milly-cli i18n check`, `ui::lint`,
  `milly-mermaid` clippy and duplicate-health gates.
- **Mermaid syntax compliance kickoff (29.12.2026):** added
  `docs/MERMAID-COMPLIANCE.md` with the official mermaid.ai v13 family matrix
  and update routine; known unsupported families (`agentflow`, `cynefin`,
  `eventmodeling`, `ishikawa`, `json`/`yaml`, `railroad*`, `swimlane`,
  `treeView`, `usecase`, `venn`, `wardley`) now render an explicit localized
  “not supported yet” card instead of disappearing; added
  `vault_test/Notes/Mermaid — новые семейства.md` with examples and linked it
  from the test-vault README and start note. Tests:
  `ui::editor::embed::mermaid` 53 (including
  `unsupported_official_families_show_an_explicit_card` and
  `every_new_family_example_is_recognized_by_the_notice_or_renderer`),
  `ui::lint` 5, `aquilum-health` duplicates 1, `milly-cli i18n check` clean.
  Next: wrap the current renderer as the Classic engine, then build the Next
  parser/model/layout and grow official fixtures/gallery examples.
- **Milly 0.7.2 Beta prepared (29.12.2026):** closes the 0.7.1 remarks and the
  Mermaid deep pass (shared titles for all families, Journey rewrite, Sequence
  boxes/nested activations, State centering, ER tables/crow's feet, Quadrant
  bounds/collision nudging, Radar rounded geometry, Sankey flow scaling and
  edge cases, Architecture vector icons/groups, Block groups/arrows, real-font
  gallery bounds checks). Also per-vault themes, compact chrome, Properties/
  Bases, embeds/attachments/Math/settings fixes. Versions `0.7.2`, changelog
  `[0.7.2] - 2026-12-29`, `docs/RELEASE-NOTES-0.7.2.md`. Gates passed:
  `cargo test --workspace --locked -- --test-threads=8` 3241 passed / 0 failed
  / 61 ignored (native 1431/49, core 1008/12), clippy new crates clean, full
  `aquilum-health` green, `milly-cli i18n check` clean, `ui::lint` 5, visual
  regression 88/88 (two What's new refs refreshed). Tag `v0.7.2` points at
  `083504fa`; Release workflow run `52457208487` is green across all
  platforms and manifest; **Milly 0.7.2 Beta** is published as latest at
  https://github.com/32odin/Milly/releases/tag/v0.7.2 with 30 assets; local
  SHA-256 verified 29/29, live `latest.json` and `SHA256SUMS.txt` match the
  artifact, and live `verifies_real_release_signature` passed. Optional
  Windows manual smoke remains.
- **Post-0.7.1 UX fixes (28.12.2026):** per-vault themes for built-in/custom
  choices (shared `ui.theme` only as vaultless fallback; starter-theme export
  removed; two vault windows independent); compact/mobile scroll hides
  titlebar + note toolbar + capsule while desktop keeps chrome; Properties
  tags compact (20px chips, 24px dense fields, hint-sized add field) and
  adaptive Bases (columns fit width, measured ellipsis, centered switch pill,
  accurate scene bounds); What's new dark/light text color + wrapped changelog
  line rejoin; `vault_test` reflowed one paragraph/item per line; floating
  Settings drags from the whole header in window coordinates and can extend
  past workspace edges while its header stays reachable; `README.ru.md`
  shortened with current screenshots. Validation: `ui::lint` 5, `i18n check`
  clean, bases 43, appearance 19, windows 6, capsule 11, properties 13,
  widgets 10, whats_new 7, schema 42, settings_panes 9, `aquilum-health` suites green, visual
  references updated (88 images, 2 new What's new); full workspace had one
  stale theme assertion in `settings_dialog_applies_changes`, updated and
  targeted rerun green (`aquilum-core` 1007 passed / 12 ignored).
- **Milly 0.7.1 Beta published (28.12.2026):** versions `0.7.1`, changelog
  `[0.7.1] - 2026-12-28`, `docs/RELEASE-NOTES-0.7.1.md`; gates passed (`cargo
  test --workspace --locked` 3202 passed / 0 failed / 61 ignored, clippy new
  crates, full `aquilum-health`, `milly-cli i18n check`, `ui::lint` 5, visual
  regression 86/86). Tag `v0.7.1` annotated at `162977f8`; Release workflow
  run `52146021659` green across all platforms and manifest; **Milly 0.7.1
  Beta** published as latest at
  https://github.com/32odin/Milly/releases/tag/v0.7.1 with 30 assets;
  `latest.json` matches local artifact (0.7.1, 13 platforms), 29/29 SHA-256
  checks verified and live `verifies_real_release_signature` passed.
- **Test vault plugin guides, emoji check and visual references
  (28.12.2026):** `vault_test` documents opt-in Git and Vim plugins with
  example `.milly/vimrc` and links from the start note/README; editor color
  emoji rendering (including copied report symbols) is covered by a pixel
  regression test; workspace gallery paths are deterministic and all visual
  references were refreshed after the 0.7.x UX changes (visual regression
  compare 86/86).
- **0.7.x UX audit start (27.12.2026):** re-verified the opening editor/reading
  remarks against existing tests; the first concrete visual issue found was
  the bottom-right word counter overlapping note text, now backed by a subtle
  opaque surface plate with hairline border, scrollbar clearance and dictation
  lift. Visual-regression gallery now advances one animation frame before
  capture so modal dialogs actually appear in snapshots, and the delete dialog
  uses the danger confirm style. Validation: native `ui::note::counter` 2,
  `app::tests::notes::words` 5, `ui::lint` 5, native test check. Plugin manuals
  remain blocked on the user's unfinished menu/plugin remarks file.
- **Browser page paste preserves structure (27.12.2026):** pasting a copied
  browser report now produces Markdown headings/lists/tables/code instead of
  flat text. Windows reads raw `HTML Format` clipboard data directly with
  UTF-8/UTF-16 detection and fragment offset/marker fallbacks; converter
  improvements cover non-monospace `white-space: pre` page wrappers, ARIA
  headings, block content in table cells, `data-language`, and GitHub
  highlight wrappers. Full workspace run exposed three additional failures
  outside the new paste path, fixed in the same slice: command-palette exact
  word ranking, table row-resize damage test stabilization (saving caption
  baseline), and custom-theme snippet link color updated to stay readable under
  the contrast guard. Validation: core `markdown::html` 22, native
  `clipboard::desktop::cf_html` 5, `app::palette::tests` 3,
  `app::tests::notes::page::formatted_paste` 1,
  `app::tests::damage::checks::table_row_resize` 1, `app::tests::damage::table`
  5, `vault_theme::tests::snippets_layer` 1.
- **Reader rename and progress regression fixed:** `reader_follows_tab` moves
  the reader's progress key to the renamed book path, preserving pages/read
  percent on the renamed note and exact place restoration after reopen; the
  moves test settles the resize caused by the undo notice before saving, and
  `ReaderView::panel_open` is no longer test-only so non-test builds compile
  the reader actions menu. Validation: native `app::tests::reader::moves` 4/4,
  full `app::tests::reader`, native `cargo check` (lib) clean.
- **Loose-note transfer uses the in-app vault structure:** a separately opened
  `.md` saves through the current vault's folder menu or known vaults (vault
  chooser then folder structure in a single-file window), with a no-vault
  guidance notice instead of OS folder pickers; single-file scopes no longer
  register their folder as a workspace. Validation: native
  `app::tests::notes::transfer` 9, `app::tests::open_file` 6,
  `app::tests::panels::workspaces` 9, `i18n check` clean, `aquilum-health`
  duplicates green.
- **0.7.5 UX - book reader contents panel (work in tree):** flow books add
  **Contents** to the book actions menu; the reader panel lists chapter
  headings (fallback `Chapter N`) and jumps to them, switching title/empty
  state with Quotes and sources; PDFs omit the action and reader features stay
  behind the Books plugin gate. Validation: native `app::tests::reader::sources`
  5, `i18n check` clean, `aquilum-health` duplicates green; full
  `app::tests::reader` 29 passed with a pre-existing failure in
  `reader::moves::renaming_the_book...` (same on parent commit). 0.7.5 closed.
- **0.7.5 UX - Note Reading view affordances (work in tree):** reading view
  treats task checkboxes as text (no pointer cursor/toggle) while Live preview
  keeps toggling; Read-only, hidden frontmatter and collapsed blank-line
  behavior stay locked. Validation: native `ui::editor::tests::options` 9,
  `app::tests::notes::reading_view` 4. Next 0.7.5: book-reader TOC panel.
- **0.7.4 UX - reduced-motion audit (work in tree):** intros, tweens,
  collapse/drawer/dialog, switches, hover effects and graph motion already
  finish immediately with `motion::on()` off; line-delta wheel scrolling now
  jumps to its clamped target instead of gliding. Validation: native
  `ui::scroll::tests` 9, `aquilum-health` duplicates green. 0.7.4 closed.
- **0.7.4 UX - typography scale and semantic contrast guard (work in tree):**
  descriptions, counts, workspace details, shortcut hints, placeholders and
  muted chips use `text_tertiary`; `ensure_readable` guarantees 4.5:1 semantic
  text and 3:1 icons on canvas/surfaces/dialogs/subtle tints across
  light/dark/paper/dusk standard/high contrast; 12-32 UI font scale growth is
  locked by tests. Validation: native `ui::theme::tests` 15,
  `ui::widgets::label::tests` 6, `app::tests::dialogs::appearance` 18,
  `ui::lint` 5, `aquilum-health` duplicates green.
- **0.7.4 UX - touch targets, safe area and compact hints (work in tree):**
  menu rows, file-tree rows, document/list rows and item rows promote to 40px
  on touch via `ControlSize::Xs.fit()` (desktop keeps 28/32px). Compact/touch
  command palette rows and all lookup footers hide desktop key chords/keycaps;
  safe-area and no-hover-only fallbacks audited via existing adaptive, menu,
  cover and reader tests. Validation: native `app::tests::palette` 11,
  `app::tests::adaptive` 13, `app::tests::panels::search` 10,
  `ui::menu::tests` 14, `ui::widgets::focus_tests` 9, `ui::lint` 5,
  `aquilum-health` duplicates green. 0.7.3 closed.
- **0.7.3 UX - keyboard-only and context-menu access (work in tree):** file
  tree rows are focusable with a shared focus ring, move focus/selection with
  Up/Down, activate with Enter/Space (folders keep focus after toggling) and
  open their context menu with the Menu key or Shift+F10. Tree rows, tabs and
  vault rows expose `ShowContextMenu` via AccessKit; editor and note title open
  the edit menu at the caret/selection from Menu/Shift+F10 and toggle it closed
  on repeat. Validation: native `app::tests::tree_keys` 4,
  `app::tests::tree_` 43, `app::tests::notes::menu` 18, `ui::titlebar::tests`
  2, `app::tests::panels::workspaces` 9, `aquilum-health` duplicates green.
- **0.7.3 UX - named held/away save error notices (work in tree):** failed
  background saves of held tabs and away dictation notes now notify with the
  note name prefix (`editor.saveFailedNote`), and the unsaved report matches;
  0.7.2 selection/context actions audit closed. Validation: native
  saving/held and `app::tests::dictation_away` 13, `aquilum-health` duplicates
  green, `i18n check` clean.
- **0.7.2 UX - compact mode state caption (work in tree):** compact note top
  bar names the active mode (Live preview/Source mode/Reading view), updating
  on switches; mode buttons show desktop shortcut tooltips. Validation: native
  `app::tests::notes::capsule` 9.
- **Syncthing conflict copies UX (work in tree):** Syncthing conflict copies
  are parsed, marked in the tree, announced once through the queued notice
  channel with Open, and show a warning banner with Open original, Make main
  (undoable hash-checked resolve) and Delete copy (undoable trash). See
  `docs/SYNCTHING.md`. Validation: core `files::names` 5, native
  `app::tests::syncthing` 4, `app::tests::notices` 5, `ui::file_tree::row` 1,
  `ui::lint` 5, `aquilum-health` duplicates green, `i18n check` clean.
- **0.7.3 UX - saving status indicator (work in tree):** the note bar shows a
  muted "Saving…" caption while an edit is pending or queued for disk, hidden
  in focus/compact layouts and while the save-error banner is visible.
  Validation: native `app::tests::notes::saving` 7, `app::tests::focus_mode` 5
  (+1 ignored), `aquilum-health` duplicates green.
- **0.7.2 UX - editor actions in command palette (work in tree):** Upload
  image, Insert table, Insert frontmatter and context-valid Undo/Redo are
  listed in the palette for editable note tabs (hidden in Reading/readers),
  with action labels/icons/shortcuts. Validation: native
  `app::tests::palette` 10, `aquilum-health` duplicates green.
- **Mermaid fill labels on dark themes fixed (work in tree):** packet,
  treemap, gantt percentage labels and class headers use the new `ON_FILL`
  diagram brush (fixed light ink) instead of accent-dependent
  `text_on_accent`, so light custom accents cannot make dark-theme fill labels
  unreadable; accent pills/tabs keep `ON_ACCENT`; media play triangle uses
  `video_controls_text`. Validation: `ui::editor::embed::mermaid` 32,
  `ui::editor::markdown::brushes` 1.
- **0.7.3 UX - replace-in-folder feedback (work in tree):** replaced count is
  shown via notices; non-active-file batches offer Undo, active-note batches
  show an info notice. Validation: native `app::tests::replace_folder` 5,
  `aquilum-health` duplicates green.
- **0.7.3 UX - undo notices for file actions (work in tree):** file moves,
  deletions to trash, wraps, renames, duplicates, folder dissolve and inbox
  moves show a queued notice with Undo; stale/failed operations cannot undo an
  earlier change and Ctrl/Cmd+Z also clears the notice. Validation: native
  `app::tests::notices` 5, `app::tests::tree_menu` 6, `aquilum-health`
  duplicates green.
- **0.7.2 UX - in-note find ergonomics (work in tree):** single-line selection
  seeds the find query and selects it for retyping (multi-line ignored); Esc
  closes find from the replace field and find buttons; Shift+Enter in replace
  steps to the previous match. Validation: native `app::tests::notes::find` 8,
  `aquilum-health` duplicates green.
- **0.7.1 UX - palette formatting and settings jumps (work in tree):**
  command palette adds formatting marks for an editable note tab (hidden in
  Reading/readers) with shortcut hints and direct jumps to app settings
  sections plus enabled built-in plugin pages. Validation: native
  `app::tests::palette` 9, `aquilum-health` duplicates, `milly-cli i18n check`.
- **0.7.1 UX - shortcut cheat sheet (work in tree):** `Ctrl/Cmd+/` or the
  palette **Keyboard shortcuts** entry opens a searchable read-only overlay
  grouped from the live keymap (user overrides included); arrows highlight
  rows, Enter/click stay inert, Esc/close dismisses. Validation:
  `milly-keymap` 14, native `app::tests::palette` 7, `aquilum-health`
  duplicates green, `milly-cli i18n check`.
- **0.7.1 UX - command palette and UX audit foundation (work in tree):**
  `docs/UX-AUDIT.md` and `docs/UX-ROADMAP.md` capture the scenario audit and
  the 0.7.1-0.8.0 UX packages. `Ctrl/Cmd+Shift+P` opens a searchable command
  palette over app global commands and active plugin commands with live
  shortcut hints and icons; it is also in the note actions menu and respects
  plugin availability. Validation: `milly-keymap` 13, native
  `app::tests::palette` 5, `ui::keymap` 1, `ui::lint` 5, `milly-cli i18n
  check`.
- **0.7.x UX pass from the 27.12.2026 feedback (work in tree):** editor and
  reading fixes (heading click, ordered-list renumbering, double-line-break
  defaults, left/muted line numbers, inline-code weight/background, dynamic
  table columns/rows with compact glyph columns, 75% scroll-past-end), rendered
  focus minimap with heading-to-top/line-end jumps, open-note indicators in
  tree/search/goto, mobile chrome auto-hide on scroll + search in the compact
  capsule + Reading keyboard hide + callout scaling + narrow Mermaid vertical
  layout, Figures tab off by default via `panel_tabs_rev` 3 migration. Desktop:
  in-app attachment image/video previews, middle-click new tabs and empty
  tab-strip double-click new tab, elastic neighbour graph drag with live-node
  rendering, Obsidian `![[img.png]]` insertion with caption/resize/align
  support, complete removal of automatic figure numbering (plain captions and
  references, no figure list/panel counters), HTML-to-Markdown tables/images.
  Settings: three-group navigation (Settings, Built-in, Third-party), floating
  draggable non-dimming desktop window with full-screen compact fallback,
  Reading section removed (Reading uses editor typography), book progress in
  the Books plugin, two shared font selectors, numeric fields commit on
  Enter/blur, motion thumb fix, spellcheck user exception dictionary, and
  starter-theme export moved out of the section header. Plugin manuals/help
  tabs and the menu rework remain pending the user's plugin/menu remarks file;
  HTML examples for malformed copies are still welcome. Validation: full
  `cargo test --workspace --locked` passed (3143 passed, 0 failed, 61 ignored;
  native 1342/49, core 1003/12), all `aquilum-health` suites and
  `milly-cli i18n check` passed.
- **Milly 0.7.0 Beta published (27.12.2026):** versions `0.7.0`,
  `CHANGELOG.md` `[0.7.0] - 2026-12-27` and `docs/RELEASE-NOTES-0.7.0.md`
  published as latest release
  https://github.com/32odin/Milly/releases/tag/v0.7.0 (tag annotated at
  `530951c2`, 30 assets). Release-candidate gates passed: full workspace tests
  (3116 passed, 0 failed, 61 ignored; native 1319/49, core 1001/12, speech 25),
  clippy new crates, visual regression 86/86, full `aquilum-health`,
  `milly-plugin-bases` 41, `milly-cli i18n check` and `git diff --check`.
  Release run `52052065633` green across Windows x64/arm64 (clean
  install/update/uninstall with file-association cleanup), macOS x64/arm64,
  Linux, Android, signing and manifest: 14 packages, 12 signatures, 13 platform
  entries including macOS. Local `SHA256SUMS.txt` verified 29/29 files,
  published digests matched 29/29, live `latest.json`/`SHA256SUMS.txt` match the
  artifact, `/releases/latest` redirects to `v0.7.0`, and the live updater
  signature test passed. Packaging fixes shipped in `9d45f1b1`/`530951c2`
  (NSIS uninstall iterates `association.extensions`, macOS `.app.tar.gz`
  created explicitly, Android license `yes` tolerates SIGPIPE). Pre-existing
  Linux Application-checks clipboard/X11 and caret font-metric failures
  remained in main CI until they were fixed on 30.12.2026 (see Linux CI green
  above).
- **Reader paper card and progress (27.12.2026):** flow reader pages sit on a
  rounded `bg_surface` sheet with `border_subtle` and `elevation_md` shadow
  fitted to visible columns; a `READER_PROGRESS_HEIGHT` top bar fills with
  `bg_accent` from the reader fraction. PDF pages keep their own white paper.
  Validation: native reader 51 + ui::lint 5 green.
- **Rich export content (27.12.2026):** HTML and DOCX exports render math
  fences, `$$` blocks, inline `$...$` formulas and Mermaid diagrams as
  SVG/PNG with theme-mapped Mermaid colors and editor-sized math; syntax or
  render failures keep the raw source. Validation: milly-export 20,
  milly-cli 14, export clippy clean, native check/ui::lint green.
- **Export metrics follow editor typography (27.12.2026):**
  `milly_export::Metrics` drives HTML typography/max-width/radius CSS and DOCX
  body/heading/code/caption/table sizes and line spacing; native maps editor
  font settings and the shared card radius. Validation: milly-export 18,
  milly-cli 13, export clippy clean, native check/ui::lint green.
- **Bases notice chrome (27.12.2026):** Bases error/empty notices paint one
  clean outer embed card without a nested accent outline while keeping message
  and hint layout. Validation: milly-plugin-bases 41 green.
- **Graph focus halo (27.12.2026):** hovered and highlighted graph nodes draw
  a soft accent halo behind the disc, scaled by highlight falloff. Validation:
  native ui::graph 3 + render graph frame test green.
- **Task checkbox outline (27.12.2026):** unchecked task checkboxes draw a
  hairline `border_default` ring inside the box; checked boxes keep the accent
  fill. Validation: native ui::editor 317, ui::lint 5, native check green.
- **Graph edge clarity (27.12.2026):** graph links keep a thicker minimum
  stroke and higher minimum coverage at fit zoom, remaining readable in both
  themes. Validation: native ui::graph 3 + render graph frame test green.
- **Media frame polish (27.12.2026):** image/video frames draw a subtle
  `border_subtle` hairline, pending video placeholders use `bg_surface_subtle`
  and play badges use `bg_scrim`/`text_on_accent`. Validation: native editor
  image 12 + video 1 green.
- **Token-driven export styles (27.12.2026):** `milly_export::Colors` now
  carries active `Theme` tokens (`heading`, `muted`, `subtle`, `surface`,
  `surface_strong`, `surface_stripe`, `code_bg`, `quote_border`) mapped in
  native and defaulted in CLI; HTML CSS consumes tokens directly and DOCX
  styles/table/code/quote/caption colors consume the same palette. Validation:
  milly-export 17 green, milly-cli 13 green, export clippy clean, native check
  and ui::lint green.
- **Polished DOCX export (27.12.2026):** Word exports use Calibri defaults,
  spaced headings, shaded code paragraphs and inline code, Quote and Caption
  styles, styled table headers/zebra rows/cell margins and page margins.
- **Polished HTML export (27.12.2026):** exported HTML uses token variables
  for readable typography, rounded code/table/image/blockquote cards, zebra
  rows, captions and responsive/print rules; offline CSP unchanged.
- **Dataview list polish (26.12.2026):** Dataview `LIST` and `TASK` cards draw
  soft `Tone::Grid` dividers between rows, matching table row separators.
  Validation: native ui::editor 317, ui::lint 5, native check and
  aquilum-health green.
- **Complete Mermaid gallery (26.12.2026):** `vault_test/Notes/Галерея
  Mermaid.md` covers all diagram kinds including timeline, gitGraph, xychart,
  treemap, block-beta, requirementDiagram, C4 and ZenUML; those sources are
  covered by the Mermaid corpus tests.
- **Canvas plugin polish (26.12.2026):** neutral Canvas node frames, group
  outlines, edges and error borders use host theme tokens; edit toolbar
  actions render as rounded surface pills; the Bases active-view pill geometry
  is fixed to a compact pill. Validation: milly-plugin-canvas 9,
  milly-plugin-bases 41, app::tests::plugins 58, native check and
  aquilum-health green.
- **Card header bands (26.12.2026):** code blocks and typed callouts use a
  clipped `bg_surface_subtle` header band above the existing divider, icon and
  copy button. Validation: native ui::editor 316, ui::lint 5, native check and
  aquilum-health green.
- **Rounded quote blocks (26.12.2026):** plain Markdown blockquotes
  (including nested and in-list quotes) render on a subtle rounded surface
  token with the accent bar, matching callout card rhythm. Validation: native
  ui::editor 316, ui::lint 5, native check and aquilum-health green.
- **Bases plugin polish (26.12.2026):** Bases plugin table views use host
  surface/border tokens for header, striped rows, group/summary rows and soft
  grid; list cards use a subtle border; the Table/List switch draws an active
  pill. Validation: milly-plugin-bases 41, app::tests::plugins 58, native check
  and aquilum-health green.
- **Table cards and plugin-scene chrome (26.12.2026):** Markdown tables use the
  shared embed card with subtle grid, header fill, row stripes and hover
  row/column/cell plus coordinate-header highlights; Dataview tables reuse the
  header/stripe tones and softer dividers; plugin scene blocks render inside the
  same padded card frame as math/Mermaid/code. Validation: native ui::editor
  316, app::tests::plugins 58, ui::lint 5, native check and aquilum-health
  green.
- **Math cards and shared embed chrome (26.12.2026):** display math now renders
  through `embed::math` (gated by `milly.math` as before) with
  `embed/math/style.rs` metrics and the shared `embed/card.rs` chrome used by
  math, Mermaid and code cards. Formula cards are centered and padded, follow
  the theme and editor font size, shrink to a minimum then scroll horizontally,
  fit to the page in print, and source previews draw unframed inside code cards.
  Validation: native ui::editor 315, app::tests::plugins 58, ui::lint 5, native
  check and aquilum-health green.
- **Mermaid chain labels and gallery (26.12.2026):** `mermaid/flowchart.rs`
  normalizes flowchart chains into standalone statements before the bundled
  parser, preserving pipe/text labels, dotted/thick/bidirectional links, `&`
  groups, classes, quoted labels and subgraphs; content-level tests scan the
  Mermaid corpus for swallowed link syntax. `vault_test` now includes
  `Notes/Галерея Mermaid.md` with all main diagram kinds and navigation links.
  Validation: native embed::mermaid 31, ui::lint 5, native check and
  aquilum-health green.
- **Theme-adaptive global Mermaid style (26.12.2026):** `mermaid/style.rs` is
  now the single source for diagram typography, spacing, radii, node padding,
  connector widths, arrow sizes, dash pattern and editor-font scaling
  (0.9–1.25). Palette levels use `theme::current()` so accent and custom vault
  themes recolor nodes/edges; soft light/dark `Shade` alphas improve contrast
  and proportions across all diagram kinds. Validation: native
  embed::mermaid 22, app::tests::plugins 58, ui::lint 5, native check and
  aquilum-health green.
- **Native-only Mermaid diagrams (26.12.2026):** Mermaid blocks always render
  through the native `embed::mermaid` path; the `milly.mermaid` Rust/SVG plugin
  was removed from built-ins, settings, locales, CLI plugin list, workspace and
  native dependencies. Legacy vault profiles mentioning `milly.mermaid` remain
  compatible and render natively. ADR-0074, docs and `vault_test` updated.
  Validation: milly-i18n 6, milly-plugin-system 58, CLI plugin 1, core
  mcp::profile 5, native embed::mermaid 21, settings schema 43, app plugins 58,
  ui::lint 5, native check and aquilum-health green.
- **Review fix M13 - bounded unpacking and streamed updates (26.12.2026):**
  reader ZIP caps entries at 64 MiB and cumulative unpacking at 256 MiB,
  validates headers/sizes/CRC and uses bounded fallible reads; updater streams
  downloads to a temp file under the 512 MiB limit, verifies minisign from
  disk (streaming pre-hashed mode) before rename, cleans temp payloads, and
  apply paths read/copy the verified file instead of in-memory bytes.
  Validation: milly-reader 7, updater 14 (1 ignored), milly-reader clippy
  clean, native check green. All H2/M11/M13 full-fidelity follow-ups closed.
- **Review fix M11 - safe export (26.12.2026):** HTML export renders events
  directly with escaped raw HTML, filtered links, safe event-level images,
  highlight tokens and CSP/no-referrer meta; DOCX shares canonical image scope
  and link filtering. External local images require explicit
  `ExportOptions.allow_external_images` / CLI `--allow-external-images`;
  escaping symlinks and remote URLs are skipped. Validation: milly-export 15,
  milly-cli export 3, native notes::page 14, milly-export clippy clean.
  Remaining optional full-fidelity follow-up: M13.
- **Review fix H2 - complete move preview (26.12.2026):** Move-to-vault builds
  a `TransferPlan` before touching disk and shows a confirmation listing the
  note, attachments to move and shared attachments kept in the source; only
  the confirmed plan executes. Preview errors/cancel keep sources intact.
  Validation: core files::transfer 18, native app::tests::notes::transfer 6,
  milly-i18n 6; locale JSON valid. Remaining optional full-fidelity follow-ups:
  M11, M13.
- **Review fix L5 - pinned CI actions and tool versions (26.12.2026):** every
  workflow action is pinned to a full commit SHA with a version comment;
  `dtolnay/rust-toolchain` installs explicit `1.100.1` matching
  `rust-toolchain.toml`; `cargo-deny-action` pins `rust-version: 1.100.1`;
  `cargo-ndk` pinned to `4.1.2`; Rust jobs log `rustc -Vv`, `cargo -V`,
  `cargo install --list` and tool versions; pin list and monthly/pre-release
  update cadence documented in `docs/RELEASE.md`. Workflow YAML parsed. All 40
  review findings have fixes (including earlier documented partial/simplified
  scope for H2, M11 and M13).
- **Review fix M8 - platform-protected tokens (26.12.2026):** `milly-secrets`
  now owns platform key backends (Windows DPAPI, macOS Keychain, Linux Secret
  Service with `0600` local fallback) and seals cloud OAuth and MCP token files
  with the app-level key; legacy plaintext account/MCP tokens migrate on open,
  `settings.json` stays redacted, MCP stdio reads the sealed token, and cloud
  reconnects keep the key outside cloud folders. Rollback snapshots expire
  after 7 days and are capped at 8 MiB per entry / 16 MiB total. ADR-0073 and
  docs updated. Validation: milly-secrets 5, sync oauth 11, core settings 12,
  sync service 23, journal 8, MCP 25, native secret 1; full core 1000 passed /
  12 ignored, aquilum-health green, native check green, milly-secrets
  fmt/clippy green, macOS/Android cross-checks of milly-secrets compile.
  Remaining review item: L5 action pinning/tool versions.
- **Review fix H10 - release signing isolation (26.12.2026):** release builds
  are separated from signing: ref validated to `main`/`vX.Y.Z` and pinned to one
  SHA, build jobs use no signing secrets and upload unsigned packages, and new
  `sign-desktop`/`sign-android` jobs in the `release-signing` environment sign
  artifacts without project checkout. Android unsigned release Gradle build and
  workflow YAML parse passed; GitHub environment protection must be configured
  in repository settings. Remaining static-only: M8 OS credential storage, L5
  action pinning.
- **Review fix M6 — MCP journal ownership (26.12.2026):** MCP journal moved to
  SQLite with stable auto-increment IDs, transactional concurrent access,
  owner-lock liveness for pending entries, legacy JSON migration and mandatory
  durable pending records before dangerous writes. Validation: MCP journal 5,
  MCP tools 25, MCP transfer 9; native check green. Remaining static-only: H10
  full signing isolation, M8 OS credential storage, L5 action pinning.
- **Review fixes batch 4 — remaining code safety (26.12.2026):** addressed M9,
  M11, M14, M15 and M16: Yandex truncated-listing/download revision checks,
  export image confinement and active-content filtering, incomplete search
  scan retention, acknowledged instance delivery, bounded Git output readers,
  quoted manual workflow inputs. Validation: core search sync 3, git 6,
  export 13, native instance 3, updater 4/1 ignored; native check green.
  Remaining static-only: H10 signing isolation, M6 journal multi-process
  ownership, M8 OS credential storage, L5 action pinning/tool logging.
- **Review fixes batch 3 — medium hardening (26.12.2026):** addressed M7, M10,
  M12, M13, M17, M19–M22, L1–L3, L6–L7 plus partial M18/H10 (single SHA,
  `--locked`). Damaged settings/secrets preserved read-only; sync containment;
  CLI export `--force` and atomic writes; ZIP/update size limits; release
  workflow SHA pinning and explicit signature verification; SemVer updater;
  Android versionCode bounds; architecture alias-aware dependency checks;
  metadata/notices cleanup. Validation: listed targeted tests, native check,
  Android debug Gradle build and YAML parse. Remaining review items: H10 full
  signing isolation, M6/M8/M9/M11/M14–M16/L4–L5.
- **Review fixes batch 2 — saves, canvas and update handoff (26.12.2026):**
  fixed H3, H4, H6, H7, H9, H11 and M5: hash-checked editor saves/reloads,
  background held buffers with retry/close blocking, full-content MCP
  attachment comparison, symlink-safe canonical Canvas updates with base-hash
  writes and ordered undo/redo stacks, Base view hash checks, retained
  unavailable vault records, and all-window save before update handoff.
  Validation: native workspace 6, note 4, saving 6, updater 2, canvas 7, core
  MCP transfer 9; native check green.
- **Review fixes batch 1 — data safety (26.12.2026):** fixed findings H1, H2,
  H5, H8 and M1–M4 from the static/dynamic review pair. Safe attachment
  transfer (reserved names, non-overwriting copies, verification/cleanup,
  shared-source retention, explicit file fields, canonical-folder confinement,
  targeted reference rewrites), version-bound MCP full approvals, normalized
  CRLF preview with raw-byte hash, cross-page splices, preflighted batch moves
  and safe-mode fallback for broken `vault.toml`. Validation: core transfer
  17, files 13, parser 9, MCP 24, MCP transfer 8, plugin profile 9. Remaining
  review findings stay queued for the next batches.
- **Android "Open with" Markdown/text and add-to-vault (26.12.2026):**
  `RelayActivity` accepts `ACTION_VIEW` for `text/markdown`,
  `text/x-markdown` and `text/plain` with `content://`/`file://`. The forwarded
  document is copied to a private cache file and opened as a loose note in
  read-only Reading view with a notice; the compact capsule switches to
  Live/Source for editing. Loose notes expose **Add to vault**, which opens a
  searchable folder menu (current vault root and visible subfolders), copies
  the note into the chosen folder, opens the saved copy, keeps the cached
  source and dismisses the external notice. Desktop copy/move uses the same
  in-app menu when a vault is open; mobile hides **Move to vault**. Core/content
  discovery and wiki-link extension stripping now accept `.markdown` too.
  Validation: core paths 14, content 46, native transfer 5 / capsule 6 /
  open_file 6, transfer helper 1, `ui::lint` 5, `aquilum-health`, i18n check,
  plus emulator smoke on the debug APK (Markdown/text `content://`/`file://`
  opens, Reading mode, Live edit switch, folder-menu copy to Vault root,
  source retained, notice cleared).
- **Milly 0.6.4 Beta published (26.12.2026):** versions are `0.6.4` across
  `aquilum-app/{core,native,android,cli}`, `package.json` and `Cargo.lock`;
  `CHANGELOG.md` `[0.6.4] - 2026-12-26` and `docs/RELEASE-NOTES-0.6.4.md` cover
  the post-0.6.3 security audit/API v16–v17, plugin-owned settings placement,
  vault-switch destination dialog, named CLI profiles (ADR-0072), daily notes
  and health fixes, plus the new `vault_test/` demo vault (`b2ed4548`).
  Release-candidate gates passed (full workspace 3046 passed / 0 failed / 61
  ignored; native 1288/49, core 978/12, speech 25; clippy new crates, visual
  86/86, full health, `cargo deny check`, i18n check, `git diff --check`).
  Tag `v0.6.4` is annotated at `3f068f33`. First Release dispatch
  `51898302623` failed only on `macos-15-intel` runner acquisition; after
  switching the matrix to `macos-26-intel` (`841d53d2`), run `51899897991` is
  green across all jobs including macOS x64/arm64 and manifest (14 packages,
  12 signatures, 13 platform entries). **Milly 0.6.4 Beta** is published as
  latest at https://github.com/32odin/Milly/releases/tag/v0.6.4 with 30 assets;
  live `latest.json`/`SHA256SUMS.txt` match byte-for-byte, all 30 asset digests
  match, and the ignored live updater signature test passed. Next major scope:
  0.7.0 UX and correctness improvements; Windows debug/self-update smokes for
  0.6.4 remain optional.
- **Desktop `.md` file associations (26.12.2026):** installed Windows NSIS and
  macOS bundles plus Linux/Flatpak desktop entries register `.md`/`.markdown`
  Markdown documents; Milly appears in the system open-with list and opens
  loose files directly. Desktop arguments accept positional paths and
  `file://` URIs (and repeated `--open`), opening one or more loose notes in
  tabs or a single-file window scoped to their folder. Second launches forward
  files to a matching open window or create a single-file window; macOS
  open-file/open-URL Apple events use the same request queue. Docs: README/
  README.ru, ADR-0026, CHANGELOG. Tests: args 3, instance 3, workspace 6
  (targeted; plus release-workflow association checks).
- **Stale remembered vaults fixed (26.12.2026):** desktop startup picks only
  an existing readable vault folder (`system::usable_vault`) and forgets
  missing/unreadable workspace records; with none left it opens the empty
  welcome workspace instead of watching/indexing a vanished folder. The shared
  predicate is used by startup, external API headless selection, vault-switch
  and forget-fallback selection. Validation: `workspace::tests` 4 passed (new
  stale-vault skip/cleanup tests), `app::tests::panels::workspaces` 9 passed,
  full `aquilum-health` green, `git diff --check`.
- **Formatting rules guide in vault_test (26.12.2026):** added
  `vault_test/Notes/Правила форматирования.md` covering base Markdown, wiki
  links/embeds, inline tags, callouts and list callouts, highlights/colors,
  image captions/figures/labels, math/Mermaid/Dataview/Bases syntax and editor
  input settings; linked from the README tour and related notes, with wiki
  links validated and the COOKBOOK maintenance rule updated.
- **vault_test demo vault (26.12.2026):** a self-contained sample vault with
  project metadata, Bases tables/formulas/summaries/groupBy, optional
  Kanban/Cards/Calendar view samples, Mermaid Kanban and diagrams, Dataview,
  JSON Canvas, daily notes, templates, Markdown/callouts/images and a README
  tour. Maintained as a living demo vault: extend/update examples and the tour
  when formatting features, behavior or display rules change (see
  `docs/COOKBOOK.md`).
- **Named CLI profiles (26.12.2026):** ADR-0072 adds `--profile <name>` to the
  desktop app, companion CLI and `--mcp-stdio`; each profile uses
  `<app-data>/profiles/<name>` (portable `data/profiles/<name>`) with its own
  instance lock/port, settings, vault list, secrets, caches, sync, MCP
  port/journal and window state. Names are validated as a single safe folder
  component and conflict with `--data-dir`; title and Windows-menu labels show
  the profile suffix, and Codex MCP snippets carry `--profile`. BACKLOG §11 is
  complete. Validation: core paths 19 + stdio endpoint 1, native args 2 /
  windows 5 / instance 3 / MCP snippet 1, CLI 11; `ui::lint` 5/5, i18n check,
  full `aquilum-health`, visual regression 86/86 and an isolated-APPDATA CLI
  profile smoke pass.
- **Vault switch destination dialog (26.12.2026):** BACKLOG §11 item 1 is done.
  A non-empty desktop window asks whether to open a newly selected vault
  (workspace list row, Open folder, cloud vault, drag-and-dropped folder) in
  this window or a new one through the shared `ChoiceDialog` (Cancel/Esc safe
  default, focus trap, en/ru strings, `CHOICE_DIALOG_WIDTH`). Empty windows open
  directly, compact/Android stay in place, and a vault already visible in
  another window is focused with an info notice instead of duplicated; cloud
  vaults prepare the folder and sync only after a choice. Window directory
  entries carry the vault path, and app/core-event outcomes propagate focus and
  new-window requests to the host. Validation: `ui::lint` 5/5, `milly-cli i18n
  check` (2 languages), full `aquilum-health` green, visual regression 86/86,
  targeted workspace/cloud/window/dialog tests green.
- **Plugin-owned settings placement (26.12.2026):** Settings navigation lists
  application sections only; plugin-registered settings and native built-in
  plugin pages (Dictation, Reader) live on the owning plugin's page in the
  unified Plugins section, opened via `Action::PluginOpen`. Settings buttons
  appear only on plugins that contribute settings. Global settings search
  excludes plugin-owned sections and legacy `BuiltinPlugins`; legacy saved
  `dictation`/`reader` sections reopen the plugin page or fall back to the
  Built-in plugin list. FigCraft generator/previews (25 previews; new
  `plugin-dictation-light.png` plus `plugin-kanban-light.png`/`-dark.png`,
  removed `plugin-bases-*`) and `docs/DESIGN.md` document the rule.
- **Daily notes legacy lookup fix (26.12.2026):** `milly.daily-notes` declares
  `vault_read` alongside `vault_write`, restoring reuse of an existing root
  `YYYY-MM-DD.md` after M-07 made `KernelVault::exists` require `vault_read`.
  The existing daily-open regression test passes.
- **Health gate cleanup (26.12.2026):** `core::git::wait_with_timeout` uses
  `aquilum_core::threads::spawn` for stdout/stderr readers; child cleanup,
  rollback-state branching and writable-path validation were extracted in
  `core/src/git.rs`, `core/src/mcp/mod.rs` and `kernel/src/vault.rs`. Full
  `aquilum-health` passes again.
- **Milly 0.6.3 Beta published (24.12.2026):**
  App, Android and companion CLI versions are `0.6.3` (Cargo.toml/Cargo.lock/
  package.json); `CHANGELOG.md` `[0.6.3] - 2026-12-24` and
  `docs/RELEASE-NOTES-0.6.3.md` describe this maintenance/polish release
  (reliability fixes, corporate proxy/TLS, internal architecture extraction,
  warning/test stability cleanup). Release-candidate gates passed:
  `cargo test --workspace --locked` (3011 passed, 0 failed, 61 ignored;
  `aquilum-native` 1274/49, `aquilum-core` 970/12, `milly-speech` 25),
  clippy `--no-deps -D warnings` for the new crates, visual regression 86/86,
  full `aquilum-health`, `cargo deny check` (advisories/bans/licenses/sources
  ok), `milly-cli i18n check` (2 languages, no missing/extra keys) and
  `git diff --check`. Tag `v0.6.3` is annotated at `44cad111`. GitHub hosted
  macOS runners cancelled every macOS job before acquisition across
  `macos-26-intel`, `macos-15` and `macos-15-intel` (upstream
  `actions/runner-images#15291`), and no macOS test hardware is available, so
  macOS packages were deferred to the next larger slice. New Release input
  `skip_macos` (`cfe64152`, default `false`) skips both macOS jobs and omits
  macOS files plus `darwin-*` entries from `latest.json`/`SHA256SUMS.txt`. Green
  run `51615860508` (`ref=v0.6.3`, `skip_macos=true`) built Windows x64/arm64
  NSIS + portable ZIP, Linux AppImage/deb/rpm/Flatpak/AUR and Android APK; the
  manifest verified 10 packages, 10 signatures, 9 platform entries in
  `latest.json` and `SHA256SUMS.txt`. **Milly 0.6.3 Beta** is published as the
  latest release at https://github.com/32odin/Milly/releases/tag/v0.6.3 with 24
  assets; live `latest.json`/`SHA256SUMS.txt` match the artifact byte-for-byte,
  all 24 asset digests match, and the ignored live updater signature test
  passed. macOS `0.6.2` remains the current Mac build until the next larger
  slice; Windows debug manual smoke for 0.6.3 is still optional/pending.
- **Post-extraction speech smoke and sync audit (24.12.2026):**
  Ran the ignored Accurate-tier streaming test from `aquilum-core` through
  `CoreSpawner`/`Session` wrapper with the existing isolated model root and
  `russian-16k.wav`: 1 passed, 11 drafts, final Russian transcription with
  punctuation. Audited the remaining `core/src/sync` files: they are host-bound
  (`Core`, files gate/history, SQLite records, fs scan/apply, remote/cloud
  wiring); pure sync decision/view/scan/status/role/halt/watcher primitives
  already live in `milly-sync`. Architecture extraction phase is closed;
  next is product milestone/release scope.
- **Speech crate extraction (24.12.2026):**
  Added the leaf `milly-speech` crate (`aquilum-app/speech`) owning the local
  speech engine, audio pipeline, model catalog/store and WAV/file
  transcription per ADR-0068. `aquilum-core::speech` is now a thin adapter
  re-exporting primitives and injecting the TLS/proxy-aware `Downloader`,
  thread `Spawner`/thread defaults and existing source-compatible wrappers;
  `native/src/dictation` remains host capture/UI. Removed speech runtime deps
  from `aquilum-core`; health architecture/source/dead-code/duplicate/crutch
  gates cover the new crate. Tests: full workspace `cargo test --workspace
  --locked` passed on `ba87b1db` (`aquilum-native` 1274 passed/49 ignored,
  `aquilum-core` 970 passed/12 ignored, `milly-speech` 25 passed); core speech
  smoke 6 ignored, CLI ingest, full health, `cargo deny check` and clippy
  `milly-speech` passed.
- **Speech crate/model contracts ADR (24.12.2026):**
  `docs/adr/ADR-0068-speech-crate-and-model-contracts.md` accepts the
  `milly-speech` leaf crate boundary (engine/audio pipeline, catalog and
  install/unpack; host injects TLS/proxy downloader and thread policy) and
  keeps plugins on the existing observation-only `SpeechApi` (`API_VERSION`
  15); speech models and engines remain host-owned. Next slice: extract
  catalog/store/file helpers.
- **Handoff refresh (24.12.2026):**
  `docs/NEXT.md` and `docs/ARCHITECTURE.md` now reflect the completed
  editor/editor-ui/content extraction series through `2ed85207`: pure editor
  presentation/content helpers live in
  `milly-content`/`milly-editor`/`milly-editor-ui`, while remaining editor
  widgets/layout and sync orchestration are host-bound. Next structural step:
  speech model/plugin-contract ADR.
- **Media overlay geometry extraction (24.12.2026):**
  `milly_editor_ui::media::overlay` owns `MediaHit`, toolbar widths/rects/
  items, grip, minimum media width and overlay hit priority; native
  `MediaView` keeps only player-control hit mapping and re-exports
  `MediaHit`. Tests: `milly-editor-ui` 29, native `ui::editor::embed` 37;
  clippy `milly-editor-ui` clean.
- **Panel geometry extraction (24.12.2026):**
  `milly_editor_ui::panel` owns header padding/height, digit gutter width and
  header button placement; native `embed::panel` keeps token metrics, colors
  and painting. Tests: `milly-editor-ui` panel 3, native `ui::editor::embed`
  37; clippy `milly-editor-ui` clean.
- **Find active-block filtering extraction (24.12.2026):**
  `milly_editor::search::select_only` filters a block's matches down to the
  requested global active index; native `Search::ranges` delegates.
  Tests: `milly-editor` search 6, native widget matching 2; clippy
  `milly-editor` clean.
- **Line diff and change derivation extraction (24.12.2026):**
  `milly_content::diff` owns line diff/hunk/apply primitives and core
  `documents::merge::line_diff` re-exports them; `milly_editor::change::between`
  derives narrowed line/word changes from text, while native `change::between`
  only converts rope input. Tests: `milly-content` diff 2, `milly-editor`
  change 11, core merge 25; clippy `milly-content`/`milly-editor` clean.
- **Blank-line collapse extraction (24.12.2026):**
  `milly_editor_ui::layout::{BlankLine, collapses_blank}` owns the empty-line
  collapse conditions and caret/selection span checks; native document
  delegates. Tests: `milly-editor-ui` 25, native `ui::editor::document` 53;
  clippy `milly-editor-ui` clean.
- **Media image fit extraction (24.12.2026):**
  `milly_editor_ui::media::layout::image_rect` owns cover-fit placement and
  scale math for cropped images; native media painting delegates.
  Tests: `milly-editor-ui` 24, native `ui::editor::embed` 37; clippy
  `milly-editor-ui` clean.
- **Prose paste helper extraction (24.12.2026):**
  `milly_editor::markdown` owns `is_bare_url`, `separate_pasted_frontmatter`
  and `overlaps`; native paste wraps frontmatter bounds detection and
  re-exports `is_bare_url`, while document-local span mapping stays native.
  Tests: `milly-editor` paste 4, native clipboard 7; clippy `milly-editor`
  clean.
- **Find state extraction (24.12.2026):**
  `milly_editor::search` owns `Status`, `status`, `clamp_active`, `visible`,
  `inside_block` and `step`; native find delegates and re-exports `Status`.
  Tests: `milly-editor` search 5, native widget matching 2; clippy
  `milly-editor` clean.
- **Media frame sizing extraction (24.12.2026):**
  `milly_editor_ui::media::layout` owns `Metrics`, `Input`, `Frame`, `room`
  and `frame` (crop-aware aspect zoom, explicit width/height, alignment,
  caption gap); native `MediaView::new` resolves fetched media and delegates.
  Tests: `milly-editor-ui` 23, native `ui::editor::embed` 37; clippy
  `milly-editor-ui` clean.
- **Fence language/body extraction (24.12.2026):**
  `milly_content::markdown::fence` owns `info_language`, `language` and
  `body`; editor `Lang::from_info` and native code embeds delegate to them.
  Native `document::fence_language` and inline body slicing were removed.
  Tests: `milly-content` fence 5, `milly-editor` highlight 7, native
  `ui::editor::document` 53; clippy `milly-content`/`milly-editor` clean.
- **Media crop geometry extraction (24.12.2026):**
  `milly_editor_ui::media::crop` owns `FULL`, crop-rect/handle mapping and
  crop-box drag clamping/rounding; native `MediaView::crop_rect`,
  `handles` and `drag_crop` delegate and `FULL` is re-exported. Tests:
  `milly-editor-ui` 21, native `ui::editor::embed` 37; clippy
  `milly-editor-ui` clean.
- **Wiki-link and book-header extraction (24.12.2026):**
  `milly_content::wiki` owns pure wiki-link `Parts`/`Target` parsing, escaped
  pipe handling, base/attachment helpers and `strip_markdown_extension`; core
  `search::wiki::target` re-exports and keeps filesystem helpers, and
  `search::paths` delegates extension stripping.
  `milly_editor::markdown::book_header` now parses `[[note|alias]]` book
  callout headers; native `document/embeds.rs` delegates to the adapter. Tests: `milly-content` 42
  (wiki 6), `milly-editor` book 1, core target 1 and paths 14, native document
  53.
- **Editor type scaling extraction (24.12.2026):**
  `milly_editor_ui::spacing::TypeTokens` owns heading-size scaling, H1-H3
  spacing rounding, list-item gap scaling and `BlockSpacing` construction;
  native `markdown/metrics.rs` keeps the token constants and thin wrappers.
  Tests: `milly-editor-ui` 18, native document 54, native markdown 10.
- **Parley caret geometry extraction (24.12.2026):**
  `milly_editor_ui::caret` owns point hit-testing, word/all/empty unit ranges
  and visual/word cursor stepping snapped to grapheme boundaries; native
  `ui/editor/caret.rs` re-exports `hit`/`unit`/`step` plus pure `around`/
  `erase_range` from `milly-editor`. Tests: `milly-editor-ui` 17, native
  document 54.
- **Reveal-block entry extraction (24.12.2026):**
  `milly_editor::document::reveal` owns `RevealLines`, `entered_range` (mapping
  a selection to callout/fence/setext block byte spans) and `stale_lines`
  (lines needing layout eviction when a block is left); native `layout/cache.rs`
  adapts the document and evicts cached layouts. Tests: `milly-editor` reveal
  2, native document 54.
- **Suggestion context extraction (24.12.2026):** `milly_editor::suggest`
  owns `slash_offset` (trailing slash, wiki/backtick/word boundaries, code
  flag) and `link_context` (open `[[`, query start, `|`/`#`/`]]` terminator
  shift and close state); native suggest context keeps document and inline
  code guards. Tests: `milly-editor` suggest 3, native suggest app tests 9;
  clippy `milly-editor` clean.
- **Outline continuation extraction (24.12.2026):** `milly_editor::outline`
  owns `OutlineSource` (block/quote/list level/text/start) and `continued`
  for plain and quoted continuation-line ownership; native
  `outline/newline.rs` only invokes the editor newline action. Tests:
  `milly-editor` outline 9, native editor lists 8 and numbering 9.
- **Ordered-list renumbering extraction (24.12.2026):**
  `milly_editor::outline` owns `NumberingSource` and `renumber` (walking back
  to the list boundary, per-level counters, reset after non-list boundaries);
  native `widget/outline/numbering.rs` supplies line blocks/list levels/text.
  Tests: `milly-editor` outline 8, native editor lists 8 and numbering 9;
  clippy `milly-editor` clean.
- **Editor reveal/fold placement extraction (24.12.2026):**
  `milly_editor_ui::layout` owns reveal-run openness (selection/span/source),
  beside-start/beside-end fold choices, cached folded height lookup, far-run
  skipping and open block-reveal preview gating; native `place.rs` applies the
  decisions to document heights and embeds. Tests: `milly-editor-ui` layout 4,
  native document 54.
- **Editor classification extraction (24.12.2026):**
  `milly_editor::document::classify` owns the line-classification pass over a
  loaded window, frontmatter meta/rule handling, block cache updates, invalidated
  line callbacks and early-stop dirty range; native implements the `Source`
  adapter. Tests: `milly-editor` classify 3, native document 54; clippy
  `milly-editor` clean.
- **Corporate proxy support (24.12.2026):** `milly_sync::proxy` parses
  `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` (lowercase too) and `NO_PROXY`
  (hosts, suffix domains, ports, `*`), bypasses loopback and applies proxy only
  to Milly agents, leaving local MCP direct. `web_agent_for`/`agent_for` wired
  through updater, plugin catalog/GitHub, speech downloads, link titles and
  remote images. Tests: `milly-sync` proxy 5, TLS 3; live ignored updater
  signature test passed; clippy `milly-sync` clean.
- **Corporate TLS roots (24.12.2026):** `milly_sync::tls` owns a cached rustls
  client config merging bundled `webpki-roots` with desktop OS roots from
  `rustls-native-certs` (respecting `SSL_CERT_FILE`/`SSL_CERT_DIR`); Android
  keeps bundled roots only. `aquilum-core::web_agent`, `milly-sync::http` and
  plugin/system agents use it, so corporate/antivirus roots (e.g. Ideco) are
  trusted by updates, sync and downloads while public roots stay bundled.
  `milly-sync` 49 tests (3 TLS), live ignored updater signature test passed,
  `cargo deny` advisories/bans/licenses/sources ok; Android cargo tree shows
  no `rustls-native-certs`.
- **Editor block spacing extraction (24.12.2026):** `milly_editor_ui::spacing`
  owns heading/list vertical padding rules (H1-H3 spacing, first/last-line
  clamping, symmetric list gap); native `document/laid.rs` builds the token
  values and keeps font-size scaling. Tests: `milly-editor-ui` 11, native
  document 54; clippy `milly-editor-ui --no-deps -- -D warnings` passed.
- **Sync scope extraction (24.12.2026):** `milly_sync::scope` owns the vault
  service-folder constants (`trash`/`aquilum`/`quantum`/`history`/`progress`),
  hidden-name helpers, sync inclusion and fingerprint rules; core re-exports
  the constants for existing paths and keeps `SyncSettings`/walker adapters.
  Tests: `milly-sync` scope 2, core search paths 14, core sync 106 passed and 2
  ignored.
- **Cloud profile extraction (24.12.2026):** `milly_sync::cloud` owns the
  `Cloud` enum, keys, local sync folders, account filenames and OAuth client
  selection; core `sync/cloud.rs` keeps versioned web-agent wiring, provider
  open/owner/vaults calls and hidden-vault visibility. Tests: `milly-sync` cloud
  3, core sync clouds 8, core sync cloud 2.
- **Sync status model extraction (24.12.2026):** `milly_sync::status` owns the
  `SyncStatus` enum, connection/description helpers, failed extraction and
  severity order; core `state.rs` re-exports it and keeps `VaultState`/`State`
  settling. Tests: `milly-sync` status 2, core sync status 2, service 23.
- **Editor reveal-run extraction (24.12.2026):** `milly_editor::document::runs`
  now holds multi-line reveal-run resolution (`run_end`/`run_start` and book
  callout heads); native `document/runs.rs` implements the `Lines` adapter with
  block state, quote depth, blank lines and plugin renderer decisions. Tests:
  `milly-editor` runs 2, native document 54.
- **Health duplicate cleanup (24.12.2026):** extracted `allow_vault` in
  `SyncService` and `overlapping_spans` in editor widget helpers; the
  `aquilum-health` duplicates check is green again. Tests: core sync service
  23, native widget paste 3, editor keys 4.
- **Sync role protocol extraction (24.12.2026):** `milly_sync::role` now holds
  cloud role markers, `settle` and `assign`; core keeps a re-export adapter and
  wraps network errors at the boundary. Tests: `milly-sync` 41, core sync
  clouds 8, service 23.
- **Figure numbering debt closed (24.12.2026):** `Document::figure_number`
  resolves captions from the cached `FigureIndex` entries by line offset (with
  a local scan fallback for unlaid test documents), removing the duplicate
  block-level figure scan noted in `INDEX.md`; `FigureIndex` is now the single
  numbering source. Tests: native embed 10, reveal 9, `milly-editor-ui` 9.
- **Quoted list layout regression (24.12.2026):** `milly_editor_ui::frame::base`
  ignores list base offset for quoted frames, keeping quote bars aligned while
  list item spacing remains after `>`; fixes native reveal test regression.
  Tests: `milly-editor-ui` 9, native reveal 9, embed 10.
- **DOCX table cell formatting (24.12.2026):** `table_xml` now renders cell
  paragraphs through `mark_runs`, sharing emphasis/highlight/inline-code run
  logic with document paragraphs. Tests: `milly-export` 12.
- **Single-line paste stays verbatim (24.12.2026):** `widget_events` treats
  `single_line` like a literal paste context, skipping frontmatter/list reflow
  so flattened pasted text keeps single spaces. Tests: native
  `single_line_paste_does_not_reflow_frontmatter`, editor input 16, widget
  paste 3.
- **DOCX inline emphasis (24.12.2026):** `emphasis_runs` parses Markdown
  strong/emphasis/strikethrough into styled Word runs (`w:b`/`w:i`/`w:strike`)
  and coalesces adjacent equal-style text; highlight shading composes with
  them. Tests: `milly-export` 11.
- **Literal typing in single-line fields (24.12.2026):**
  `handle_pair_typing`/`handle_pair_backspace` return early for `single_line`
  editors so search, rename and settings fields insert raw characters and
  Backspace deletes one character; multiline markdown pairing stays unchanged.
  Tests: native `single_line_fields_do_not_auto_pair_or_swallow_closers`,
  editor input 15, highlight 14, settings SecretField 4.
- **DOCX inline code (23.12.2026):** `inline_xml` detects inline code spans via
  shared `milly_content::code_ranges`, strips backticks and emits a monospace
  Consolas run. Tests: `milly-export` 10, `milly-content` 36.
- **DOCX tilde code fences (23.12.2026):** `document_xml` uses shared fence
  helpers for `` ``` `` and `~~~` fences, emits `Code` style for fenced content
  and skips fence markers. Tests: `milly-export` 9.
- **Figure references inside inline code (23.12.2026):** `FigureIndex::replace_line`
  detects inline code spans (`code_ranges` with matching backtick runs) and
  leaves `[[#fig:name]]` literal inside them; fenced and prose references behave
  as before. Tests: `milly-content` 36, `milly-export` 8.
- **Pasting quoted lists (23.12.2026):** `paste_items` strips the item's quote
  prefix from pasted quoted lines before removing list markers, preventing
  duplicated `> - > -` markers when copying between quoted lists. Tests:
  `milly-editor` outline 6, native editor lists 8.
- **Smart dashes in link labels (23.12.2026):** `smart_dash` uses `in_code`
  (code/metadata/inline code+math) rather than `literal_context`, keeping
  prose smart dashes in link labels working. Tests: native widget paste 3 and
  input smart-dash test.
- **Double-backtick code suggestions (23.12.2026):** `suggest_context` and
  `slash_typed` consult `TextEditor::in_code` (code blocks, metadata and inline
  `Code`/`Math` spans) so double-backtick inline code no longer triggers `[[`
  or `/` suggestions. Tests: native `no_link_suggestions_in_double_backtick_code`,
  editor suggest 7, keys 4.
- **Formatting shortcuts stay out of code (23.12.2026):** `TextEditor::in_code`
  detects code blocks/metadata and inline code/math spans; `can_format` hides
  formatting UI there and `toggle_mark` rejects wraps in code while allowing
  removal of existing inline-code markers. Tests: native
  `mark_shortcuts_stay_out_of_code`, editor keys 4, highlight 14.
- **No link suggestions in frontmatter (23.12.2026):** `suggest_context` skips
  the frontmatter region (`in_frontmatter`), preventing wiki-link suggestions
  from corrupting YAML keys/values; property suggestions remain handled by
  `property_suggest`. Tests: native `no_link_suggestions_in_frontmatter`,
  editor suggest 6.
- **Verbatim paste in code (23.12.2026):** `widget_events` checks
  `literal_context` before `separate_pasted_frontmatter`/`pasted_items`, and
  `paste_link` skips literals too, so frontmatter-like text and URLs pasted into
  code stay exact. Tests: native `pasted_frontmatter_inside_code_is_not_reflowed`,
  clipboard 7, widget paste 3.
- **Smart URL paste stays out of code (23.12.2026):** `TextEditor::literal_context`
  centralizes the code/metadata/inline-literal check and is used by both
  `smart_dash` and `paste_link`, so bare URLs pasted into code stay plain.
  Tests: native `pasted_url_stays_plain_inside_code`, `pasted_url_becomes_titled_link`,
  editor clipboard 6 and widget paste 3.
- **Smart dashes stay out of code (23.12.2026):** `TextEditor::smart_dash`
  checks the paragraph block (`is_code`/`Meta`) and inline `literal_ranges`
  before replacing `-- ` with an em dash, keeping code snippets and frontmatter
  exact while leaving prose smart dashes unchanged. Tests: native widget paste
  3 (new `smart_dashes_stay_out_of_code`) and input smart-dash test passed.
- **Quoted list block levels (23.12.2026):** `blocks::State::frame` handles
  list indentation inside blockquotes: `Frame.list` reports the owning quoted
  item, `lead` hides the indentation after the quote marker, and quoted list
  items are parsed at `frame.marker` so nested indentation is preserved by
  `Levels`. Quoted continuations and `> \t- child` nested items keep their
  level; `step` no longer resets list levels on continuation text. Tests:
  `milly-editor` 107, native editor lists 8, numbering 9, keys 3, quotes 3.
- **Quoted list continuation Enter (23.12.2026):** `TextEditor::continued`
  falls back to the nearest preceding quoted list item when the block parser
  has no list level for the line, matching indentation after the quote markers.
  Enter on a continuation line inside `> 1. a` opens `> 2. ` and renumbers the
  following items. Tests: `aquilum-native` numbering 9 (new quoted continuation
  test) and lists 8.
- **Typing lists inside quotes (23.12.2026):** `milly_editor::outline` knows
  blockquote prefixes in `Item`, `newline`, `indent_edits` and continuation
  detection, so Enter continues/numbers quoted list items, empty quoted items
  exit to `> `, and Tab/Shift+Tab indent/outdent after the quote prefix.
  Tests: `milly-editor` `outline::` 6, `aquilum-native`
  `enter_and_tab_keep_list_items_inside_quotes` and editor lists 8.
- **DOCX literal brackets (23.12.2026):** `inline_xml` keeps a separate
  `plain` start so an invalid `![` or `[` candidate advances the scan cursor
  without dropping preceding text or the opener. Wiki links (`[[Note]]`), page
  embeds (`![[Note|Alias]]`) and literal brackets now survive DOCX export.
  Tests: `milly-export` 8.
- **DOCX inline images and figure numbering (23.12.2026):** `document_xml`
  computes whether a line is a `figure_line` once and passes it to `inline_xml`,
  so only standalone figures increment `state.figure` and get a figure caption;
  inline captioned images stay embedded without shifting the following figure
  numbers, list or references. Tests: `milly-export` 7; `docs/IMAGES.md`
  updated.
- **Search after guest idle close (23.12.2026):** `SearchService::ensure_open`
  and `with_open_index` reopen a missing or idle-closed index as a visible guest
  beside a different active vault; full-text search, `note_fields_for_filter`,
  `analyze_document`/`incoming_links` and `resolve_wiki_links` now use it (as
  metadata queries already did). The third-workspace guest test checks the slot
  owner directly instead of relying on a failed search. Tests: `aquilum-core`
  `search::` 371 passed / 4 ignored, `aquilum-native` loose-note 7 and search
  scope 1.
- **Quoted figures (23.12.2026):** blockquote-prefixed captioned images are
  counted as figures by `milly_content::figure_line`/`figure_image` (matching
  editor block frames), and blockquote code fences are skipped in figure scans
  and reference substitution. Fixes duplicate editor caption numbers after a
  quoted figure; HTML export keeps the blockquote prefix. Tests: `milly-content`
  35, `milly-export` 6, `aquilum-native` `ui::editor::document::embed_tests` 10;
  `docs/IMAGES.md` updated.
- **Loose note guest index lifetime (23.12.2026):** metadata-backed queries
  (`with_metadata`: backlinks, outgoing, mentions, fields, Dataview, suggest)
  now reopen a missing/idle-closed guest index instead of calling `prepare` and
  promoting the loose folder to the active workspace, which replaced the vault
  index. Guest indexes opened for the visible active scope via
  `open_guest_visible` announce scans and watcher updates, so Search and
  Backlinks refresh live; background MCP/base guests stay quiet. Tests:
  `aquilum-core` `search::` 370 passed / 4 ignored (guest 9), `aquilum-native`
  loose-note tests 7 and search scope test 1.
- **Loose note folder watcher (23.12.2026):** a loose note opened inside a
  vault session now watches its own folder beside the vault, so external edits
  in that folder refresh backlinks and the open note without waiting for a
  manual panel request. `App::sync_note_watch` follows the active note scope,
  `release_index` releases both the vault and guest watch, and
  `WorkspaceWatcher` reference-counts shared roots so closing one window or
  leaving a loose tab does not stop another owner's watch. Tests:
  `aquilum-core` `files::watcher` 21 (new shared-root release test),
  `aquilum-native` new backlinks live-refresh test, existing loose-note
  backlinks test and `app::tests::windows` 4 passed; `Known notes` updated.
- **Figure numbering with page embeds (23.12.2026):** `![[note|alias]]` page
  cards are no longer counted as numbered figures by the editor, Figures panel,
  HTML export or `[[#fig:name]]` references. `milly_content::figure_image` is
  the shared recognition rule for captioned image lines outside page embeds,
  used by `FigureIndex::scan`, HTML `<figure>` rendering and
  `Document::figure_number`. Tests: `milly-content` 34,
  `milly-export` 5, `aquilum-native` `ui::editor::document::embed_tests` 9;
  `docs/IMAGES.md` and `docs/INDEX.md` updated.
- **Multi-window background sync (23.12.2026):** every open window's enabled
  vault now stays registered for cloud sync; focusing another window no longer
  replaces the previous vault. The shared sync service keeps per-vault scope,
  memory, due/retry windows and generations, rotates through due vaults in the
  background, requests only the vault touched by an edit or remote change, and
  unregisters one vault when its window closes or switches workspace without
  stopping the others. Settings large-file/deletion/allow actions are scoped to
  the current vault. Tests: `aquilum-core` `sync::` 109 passed / 2 ignored
  (`every_registered_vault_syncs_and_keeps_the_other_vaults_working`),
  `aquilum-native` `app::tests::windows` 4
  (`every_window_keeps_its_vault_registered_for_background_sync`), cloud-vault
  panel 2, per-vault sync toggle 1. `docs/BACKLOG.md` §11.3 and
  `docs/adr/ADR-0026-multi-window.md` updated; this is the first slice planned
  for the next release after the paused 0.6.2 publication.
- **Milly 0.6.2 Beta prepared (23.12.2026):** app, Android and companion CLI
  versions are `0.6.2` (Cargo.toml/Cargo.lock/package.json); `CHANGELOG.md`
  `[0.6.2] - 2026-12-23` and `docs/RELEASE-NOTES-0.6.2.md` collect the complete
  23.12.2026 feedback batch (desktop mode capsule, image captions, page
  embeds, properties/YAML safety, graph drag/persistence/reset, daily-note
  photos, injected Unicode input hardening) plus release-gate fixes (flat
  toolbar capsule, dictation test helper, editor theme test lock,
  `clippy-new --no-deps`). Release-candidate gates on 2026-12-23 passed:
  `cargo test --workspace --locked` (2924 passed, 0 failed, 61 ignored),
  clippy `--no-deps -D warnings` for new crates, visual regression 86/86 (70
  references refreshed for the flat toolbar capsule), `aquilum-health`,
  local `cargo deny check`, `milly-cli i18n check` and `git diff --check`.
  Tag `v0.6.2` (annotated, `1b509297`) is pushed to `main`. **Milly 0.6.2 Beta
  released 23.12.2026 (UTC):** published at
  https://github.com/32odin/Milly/releases/tag/v0.6.2 (latest, not
  prerelease, 30 assets). Run `51295754801` attempts 1-9 were cancelled by
  GitHub before acquiring `macos-15-intel` (upstream
  `actions/runner-images#15291` capacity issue); the workflow switched to
  `macos-26-intel` (`bb06f55c`) and fresh run `51405880012` attempt 2 (on
  `main` with `ref=v0.6.2`) is green across all macOS/Windows/Linux/Android
  jobs and manifest. Local SHA256SUMS 29/29, draft asset digests 30/30, live
  `latest.json` (13 platform entries, matches artifact) and `SHA256SUMS.txt`
  verified; live `updater::tests::verifies_real_release_signature` passed.
  Windows debug manual smoke on `1b509297` passed in an isolated vault/data
  directory: normal matte interface, Live/Source/Reading/Focus capsule,
  inline and right-side Properties panel, note actions and editor context
  menus, long-note scrolling, and WM_CLOSE exit code 0 without a crash log.
  Live self-update smoke `0.6.1 → 0.6.2` passed on Windows: installed published
  0.6.1 NSIS into `%LOCALAPPDATA%\Milly`, isolated APPDATA, auto-downloaded and
  verified signed 0.6.2 installer, helper completed with exit code 0, registry
  became `0.6.2`, relaunched window appeared, attempt file cleared, window
  state saved and silent uninstall removed app/registry while keeping data.
  Optional speech smoke passed offline: downloaded the Accurate tier
  (291,570,662 bytes) into an isolated root and the ignored streaming session
  test transcribed a synthetic 16 kHz Russian Irina recording into 11 drafts
  and two punctuated finals; physical microphone capture remains
  hardware-dependent.
- **Milly 0.6.1 Beta released 23.12.2026:** published at
  https://github.com/32odin/Milly/releases/tag/v0.6.1 (tag at `014f70b9`,
  latest, 30 assets); app, Android and companion CLI versions are `0.6.1`
  (Cargo.toml/Cargo.lock/package.json); `CHANGELOG.md` `[0.6.1] - 2026-12-23`
  and `docs/RELEASE-NOTES-0.6.1.md` collect the matte design refresh, editor
  typography/leading fix, accessibility finish, plugin scene tokens and
  Windows updater/spellcheck fixes. Release-candidate gates: full workspace
  tests, clippy `--no-deps -D warnings` for new crates, visual regression
  86/86, aquilum-health duplicates, milly-extras validation/tooling 23,
  new-file rustfmt and `git diff --check`. Release workflow run `51200783250`
  (attempt 3; attempts 1-2 were cancelled by GitHub before acquiring the
  `macos-15-intel` x64 runner) is green: Windows x64/arm64 NSIS + portable
  ZIP, macOS x64 and cross-built arm64 (x64 DMG launch/Cmd+Q smoke passed;
  arm64 cross-build smoke skipped), Linux AppImage/deb/rpm/Flatpak/AUR,
  Android and manifest. All 12 signatures verified locally and in CI; live
  `/releases/latest` redirects to `v0.6.1`, live `latest.json` reports `0.6.1`
  with 13 platform entries and matches the artifact, all 29 checksum lines
  match asset digests, and the ignored
  `updater::tests::verifies_real_release_signature` passed against the live
  x64 installer. CI clean-installed `0.6.1` on Windows (portable isolation,
  close window-state save, uninstall keeping data) and verified the Linux
  `.deb` upgrade `v0.6.0` -> `0.6.1`. Windows debug smoke on `014f70b9`
  rendered the matte UI/editor leading and closed cleanly (exit 0). Optional
  follow-ups: speech/transcription manual smoke with the downloaded Accurate
  model and microphone, and live self-update from `0.5.x`/`0.6.0` on
  Windows/macOS/Android (older binaries carry the old updater and exit bugs;
  the first 0.6.1 install is manual).
- **Accessibility finish (23.12.2026):** modal layers trap Tab/Shift+Tab
  inside their own focusable descendants (wrapping, nested confirms included;
  transient menus keep their own dismissal); `Segmented` exposes a
  `RadioGroup` with per-option `RadioButton` children carrying labels,
  toggled state, bounds and disabled state. Tests: `app::tests::keys` 6,
  `ui::settings::controls` 15, `app::tests::dialogs` 56, `ui::dialog` 6.
- **Lint whitelist tightened (23.12.2026):** removed general UI modules from
  the numeric-paint whitelist (plugin view, scene paint, player paint,
  file-tree ghost, window chrome, picker paint, brand logos) and replaced the
  last literal plugin-view stroke with `size::BORDER_1`; `ui::lint` 5 and
  `ui::plugin_view` 10 green.
- **Editor leading default fix (22.12.2026):** `EditorSettings` default line
  height now matches the `1.65` editor token (it was `1.8`, so the app profile
  overrode the token); the theme test checks the pure default font helper and
  restores global fonts; single-line selection grips tolerate half-pixel clip
  rounding; 14 editor visual references and the `compare-editor-*.png`
  previews are refreshed. Tests: `aquilum-core` settings 13, `ui::theme` 15,
  `app::tests::notes::grips` 5, visual references 86/86.
- **Full-gate fixes (22.12.2026):** tab/file menu entry construction is shared
  (`command_menu_entries`) so the duplicate-code health test passes; the
  What's New test follows the changelog's first bullet rather than a `Milly`
  literal. Tests: `ui::whats_new` 2, `aquilum-health --test duplicates` 1;
  clippy `--no-deps -D warnings` on the new crates green; `cargo-deny`
  unavailable locally with no dependency or lockfile changes since its last
  pass.
- **Milly 0.6.0 Beta released 22.12.2026:** published at
  https://github.com/32odin/Milly/releases/tag/v0.6.0 (tag at `c51ade2a`,
  latest, 30 assets); app and CLI versions `0.6.0`,
  `CHANGELOG.md` `[0.6.0] - 2026-12-22` and `docs/RELEASE-NOTES-0.6.0.md`.
  Release gates passed: full workspace tests, `aquilum-health`, clippy
  `--no-deps -D warnings` (after `aee9eaff`), `cargo-deny`, `milly-cli i18n
  check`, extras validation/tooling 23, visual regression 86/86 (`1eb8a257`)
  and `git diff --check`. Release workflow run `50987824070` is green:
  Windows x64/arm64 NSIS + portable ZIP, macOS x64 and cross-built arm64
  (arm64 launch smoke skipped while GitHub arm64 runners were unavailable),
  Linux AppImage/deb/rpm/Flatpak/AUR, Android and manifest; all 12 signatures
  verified, live `latest.json`/checksums match, live
  `verifies_real_release_signature` passed, Linux `.deb` upgrade from `v0.5.2`
  verified and Windows clean-install/portable/uninstall smoke passed. Windows
  debug manual smoke also passed (Today tab/search/task, tab reopen, Git
  panel/journal, semantic settings/rebuild/search, Vim, Footnotes, unlinked
  mentions, focus mode, settings, Canvas, Bases, CLI, OCR/capture). Optional
  follow-ups: speech/transcription manual smoke with the downloaded Accurate
  model and microphone (owner deferred), and live self-update smoke from
  `0.5.2` on Windows/macOS/Android.
- **Input field focus ring consistency (22.12.2026):** input boxes use the
  shared focus ring plus focused border; dead theme helper and redundant mut
  removed; visual references unchanged (86/86). Tests:
  `ui::settings::schema` 49, `ui::theme` 15.
- **Extras scene token audit (22.12.2026):** scene host tokens now cover
  subtle panels, borders and semantic status ink; `surface` maps to the subtle
  panel fill and `border` no longer falls back to text; milly-extras cards and
  chart axes follow the active theme. Validation: 12 plugins, 8 themes, 5
  presets.
- **Settings and Search card ratios in tokens (22.12.2026):** card sizing
  ratios come from `--q-settings-*` and `--q-search-height-ratio` tokens with
  size tests.
- **Dialog accessible descriptions (22.12.2026):** `Modal::describe` exposes
  dialog body text as the accessible description; Confirm/Info dialogs use it.
  Tests: `ui::dialog` 6.
- **Color picker preset keys (22.12.2026):** keys 1–6 choose accent presets
  from the keyboard; en/ru hint updated. Tests:
  `ui::settings::controls::picker` 4.
- **Slider focus ring and disabled contract (22.12.2026):** settings and menu
  sliders use the shared focus ring; disabled settings sliders are inert,
  dimmed, default-cursor and report disabled accessibility state. Tests:
  `ui::settings::controls` 14, `ui::menu` 15.
- **Dialog geometry tokens (22.12.2026):** `window_card_size` and modal scale
  shrink use component tokens instead of literals; `ui::dialog` 6.
- **Submenu anchoring from menu row metrics (22.12.2026):** submenu top offsets
  use a shared `row_top` helper including panel padding and dividers, guarded
  by a test against actual laid-out row positions. Tests: `ui::menu` 15.
- **Shared floating surface helper (22.12.2026):** `theme::apply_floating_surfaces`
  centralizes the solid dialog + matte menu/capsule/dictation contract for
  calm, custom and high-contrast themes.
- **Shared file/tab command menu metadata (22.12.2026):** tab context menus
  reuse `FileCommand` labels/groups through `MenuCommand::Tab`, drop the
  duplicate `TabCommand` enum and magic row-index logic, and both menus build
  `Entry` rows directly. Tests: `app::tests::dialogs::tabs` 10.
- **Editor reading typography (22.12.2026):** softer standard editor ink
  (80% opacity token, full in high contrast), 1.65 line height, scaled H1–H3
  vertical spacing tokens (16/8, 12/6, 8/4 after tuning the first pass down),
  and list rhythm (16px start indent, 24px nesting, 4px item gap), with editor
  tests and refreshed visual references (86/86).
- **Reopen closed tab availability (22.12.2026):** reopen menus disable when
  no remembered tab is still reopenable (deleted file or disabled plugin),
  using the same predicate as the reopen loop. Tests:
  `app::tests::dialogs::tabs` 10.
- **Menu item accessibility states (22.12.2026):** menu items expose
  disabled/checkable/selected state and shortcut descriptions to accessibility,
  keep disabled rows out of the click action path, and dim their icons.
- **Color picker keyboard and tokens (22.12.2026):** `ColorPicker` uses the
  shared focus ring, accessible label/hint and value, full keyboard control
  (arrows, Shift+arrows, Page Up/Down, Enter/Esc), and `--q-color-picker-*`
  geometry tokens; en/ru picker strings added. Tests: `ui::settings::controls`
  12, `app::tests::dialogs::appearance` 17, `ui::lint` 5, `milly-i18n` 6.
- **Segmented control contract (22.12.2026):** `Segmented` uses the shared
  focus ring, stays inert and dimmed while disabled, exposes its disabled state
  and only consumes presses on a segment; `ring` accepts generic `PaintSink`
  painters. Tests: `ui::settings::controls` 12.
- **Button state contract (22.12.2026):** `TextButton`/`IconButton` report
  disabled/toggled state in accessibility, ignore pointer/keyboard activation
  while disabled, use the default cursor, and dim IconButton (including white)
  uniformly; `focus_ring`/`paint_glyph` accept generic `PaintSink` painters.
  Tests: `ui::widgets` 28.
- **Searchable menu keyboard sync (22.12.2026):** searchable menus track
  displayed rows separately from keyboard-selectable positions, skip disabled
  matches and sliders, highlight/scroll the first selectable result on filter,
  and make Enter activate the visibly highlighted row only. Tests: `ui::menu`
  14.
- **Safe destructive confirmations (22.12.2026):** `ConfirmDialog::danger`
  disables modal-layer Enter confirmation and every host focuses the Cancel
  button via `DialogIds::cancel()` (standalone confirms, Settings, Workspaces
  delete). Enter on Cancel closes safely; only an explicitly focused Confirm
  button approves a destructive action. Tests: `ui::dialog` 5,
  `app::tests::tree_files` 4.
- **Typography and air slice (22.12.2026):** `TextRole::Title` is 16px
  semibold (`Scale::Large`), new `TextRole::Section` (12px semibold secondary,
  `text::section`) for settings blocks and side-panel headings, labels 14px,
  descriptions muted 14px, captions 12px, all scaling with the UI font size.
  Dialog padding/gap tokens 16/12 and window body top padding 16; Settings
  pages 24px outer padding, 20px card/intro padding, aligned block titles and
  6px label/description gap. Visual references refreshed (86 written, 24
  changed), compare frames in `docs/design/previews/design-refresh/`. Tests:
  `ui::widgets::label` 5, `ui::dialog` 4,
  `app::tests::dialogs::settings` 24, `ui::lint` 5, visual regression updated
  86/86.
- **Quiet matte chrome slice (22.12.2026):** Primary/Danger buttons are flat
  matte (solid fill, token hover and hairline inner edge, no gloss gradient;
  removed shine tokens), floating elevation uses a quieter two-layer token and
  softer action shadows. Menus, capsule and dictation keep 96% matte
  translucency; dialogs stay solid so content never ghosts through in light,
  dark, calm or custom themes. Visual references refreshed (86 written, 22
  changed) with before/after frames in
  `docs/design/previews/design-refresh/`. Tests: `ui::lint` 5, `ui::theme` 14,
  `vault_theme` 7, visual regression updated 86/86.
- **Matte surfaces and colour-token slice (22.12.2026):** floating chrome
  (menus, dialogs, capsule, dictation) paints through shared matte tokens
  (`--q-matte-opacity` 90%, `--q-menu-bg`, `--q-dialog-bg`, `--q-capsule-bg`,
  `--q-dictation-bg`); high contrast makes these surfaces opaque. Calm themes
  (`Paper`/`Dusk`) moved from Rust string literals into `--q-calm-*` tokens,
  picker/plugin-view/reader/graph/button/player colours use tokens, and the
  new `ui::lint::colours_and_alphas_come_from_tokens` guard blocks raw colour
  and alpha literals outside the documented art/diagram/snapshot whitelist.
  Tests: `ui::lint` 5, `ui::theme` 14, `vault_theme` 7, `ui::menu` 13,
  `ui::dialog` 4, `ui::settings::controls` 11, `ui::widgets` 27,
  `ui::plugin_view` 10, `app::tests::dialogs::appearance` 17.
- **Reopen closed tab UI slice (22.12.2026):** `Ctrl/Cmd+Shift+T`
  (`ReopenTab`) reopens the last closed non-empty tab (up to 20, LIFO). It
  restores notes, graphs, daily feed tabs, plugin tabs and books, replaces an
  active empty tab, focuses an equivalent already-open tab without duplication,
  and skips deleted files or disabled plugins. Settings -> Shortcuts lists the
  localized binding, and both note-tab and non-note-tab context menus show
  **Reopen closed tab** with the shortcut hint (disabled with empty history).
  Tests: `milly-keymap` 12, `aquilum-native` tabs and dialogs::tabs 10.
- **E2 Today plugin tab + API v15 (22.12.2026):** API v15 (ADR-0067) adds
  renderable main-area plugin tabs (`milly.tab`, `TabId`,
  `TabSpec`, `TabNeeds`, `TabRenderRequest`, `Host::tabs()`/`TabRegistrar`,
  `CommandResult::tab`) and a host omnibox query (`ctx.query`). Native adds a
  scrollable embedded `PluginView` page with a native search field; Enter
  activates the first `open:`/`command:`/`task:` hit, and plugin-tab hits
  support `open:` (new tab), `task:` (undoable toggle), `command:` (existing
  plugin command with permissions/feedback) and `refresh`. Disabling/removing
  a pack closes its tabs; plugin tabs are transient across restarts. External
  `milly-extras` `today.panel` 0.2.0 (`c79f0ba`) registers the Today tab with
  notes/tasks context, omnibox filtering, ribbon command `today.open`, a today
  card via `command:daily.open`, recent notes, open tasks and the existing
  fenced dashboard mode. Tests: `milly-api` 27, `milly-kernel` 78,
  `aquilum-native` `app::tests::plugin_tabs` 1 and `ui::plugin_view` 10,
  `ui::lint` 4; extras validation/tooling 23 and local kernel smoke of the
  real pack.
- **E6 Git right-sidebar tab (22.12.2026):** enabling the optional `milly.git`
  plugin adds a right-sidebar **Git** tab with branch/status, clickable changed
  files, recent commits and explicit Stage note/Stage all/Commit/Pull/Push/
  Refresh actions backed by the existing plugin commands and journal; commit
  requires staged changes and `git.message`. Tests: `aquilum-native`
  `panels::git` 2.
- **E8 semantic search settings (22.12.2026):** Settings -> Data -> Local
  semantic search shows model/index status and sizes, offers a native file
  picker for `model.json`, background index rebuild/remove with busy state and
  explicit mismatch hints. Tests: `aquilum-native` `panels::semantic_settings`
  2, schema `semantic_settings_show_model_index_and_actions`; no network or
  bundled models.
- **E8 semantic search UI (22.12.2026):** the search popup gained mutually
  exclusive `Semantic` and `Hybrid` modes alongside FTS and `Regex`. Native
  workers search the optional local model/index, resolve chunk paths in the
  current scope, convert fragment lines to UTF-16 offsets for opening the
  exact note fragment, and label hybrid rows. Missing model/index/mismatch
  states show explicit hints with the model path and CLI commands. Tests:
  `aquilum-native` `panels::search` 10, `app::search::semantic` 1; normal
  search paths remain unchanged.
- **Localization metadata and locale fallback (21.12.2026):** completed
  BACKLOG §9 slices 1–2 (ADR-0066). `milly-i18n` stores `Language` metadata
  (BCP-47 code, names, `ltr`/`rtl`, plural rule, number separators, speech
  flag, `milly_time::Locale`) and parses `Locale` tags; selection and lookup
  fall back exact tag/base → base language → English → key. `is_russian()`
  and the Russian bool are gone. `milly-time` takes `&Locale`; dates,
  placeholders, number formatting, mermaid xychart, dictation and settings
  language options read metadata. Added `audit_locales()` and
  `milly-cli i18n check [--json]`, key/fallback/data-only-locale tests and
  the add-a-language recipe (including Android `values-<locale>/strings.xml`
  and script/font checks) in `aquilum-app/i18n/README.md` and
  `docs/COOKBOOK.md`. Tests: `milly-i18n` 6, `milly-time` 9, `milly-cli`
  i18n 1; no new concrete language added.
- **E9 OCR and local transcription (21.12.2026):** `aquilum-core::ingest`
  and `milly-cli ingest` add optional local ingestion. OCR uses a
  user-supplied glyph-template model pack at device-local
  `<app-data>/ocr/model.json` (not bundled, no network), accepts PNM natively
  plus PNG/JPEG/WebP/GIF/BMP via `image`, segments lines/glyphs with template
  matching confidence, and generates Markdown notes with source/page links.
  Local transcription decodes 16-bit PCM WAV (mono/stereo, linear resample to
  16 kHz) in memory and calls the existing Accurate dictation models through
  `speech::transcribe_wav`, generating notes with source/timecode links.
  Missing models produce explicit hints; source files are not modified;
  `--out` uses the journaled confirmed `create_note` MCP path. Docs:
  `docs/INGEST.md`. Tests: `aquilum-core` ingest 3, `speech::file` 2,
  `milly-cli` 9.
- **E8 local semantic search (21.12.2026):** `aquilum-core::semantic` and
  `milly-cli semantic` add optional local embeddings without bundling a model
  or using network access. A user-supplied JSON model pack lives in
  device-local `semantic/model.json`; the rebuildable/deletable index lives in
  `semantic/index.json` and stores chunks with path, line, byte range, heading,
  excerpt and vector. `status` reports chunk/note counts and vector/file/
  memory byte measurements; missing model/index states are explicit. Semantic
  search returns cosine-ranked source fragments; `--hybrid` fuses with the
  existing FTS results while preserving semantic/lexical flags. Docs:
  `docs/SEMANTIC.md`. Tests: `aquilum-core` semantic 4, `milly-cli` 8.
- **E6 Git panel + API v14 (21.12.2026):** `Permissions.git` and `GitApi`
  (ADR-0065) expose explicit status/diff/history/conflicts/stage/stage_all/
  commit/pull/push operations gated by the dangerous `git` permission.
  `aquilum-core::git` invokes the user's `git` binary with `-C <vault>` (no
  shell), validates relative paths, handles empty/unborn repositories and
  writes a JSONL audit record for every call to device-local
  `git-journal.jsonl`. Built-in `milly.git` is opt-in and adds explicit
  note-menu commands, a status scene panel, active-note diff/history and a
  required `git.message` setting for commits; nothing is staged or committed
  automatically. Docs: `docs/GIT.md`. Tests: `aquilum-core` git 4,
  `milly-api` 25, `milly-plugin-system` 58, `milly-plugin-git` 2, kernel
  permission/journal test, native opt-in scene test.
- **E5 Vim mode (21.12.2026):** optional built-in plugin `milly.vim` (off by
  default) adds modal editing through a pure `milly-editor::vim` engine:
  Normal/Insert/Visual/VisualLine/Command/Search modes, counts, motions,
  `d/c/y` operators and text objects, registers, macros, `.` repeat,
  undo/redo, literal search, `:w/:q/:wq/:q!` and safe `.milly/vimrc` parsing.
  Native `TextEditor` adapts the engine to the existing document/history; live
  preview and table-cell/single-line inputs stay untouched. Docs:
  `docs/VIM.md`. Tests: `milly-editor` vim 4, `aquilum-native` vim mode app
  test, plugin gating/builtin tests.
- **E7 FSRS cards (21.12.2026):** API v13 (ADR-0064) adds fenced-block
  `review:<path>|<again|hard|good|easy|1..4>` and `undo:fsrs` hits.
  `aquilum-core::fsrs` owns FSRS-4.5 weights/scheduling, local date math and
  `review_document` frontmatter updates without touching note bodies; native
  `card_review` writes through `change_note` and the file-undo journal.
  External `milly-extras` `fsrs.panel` (`de66765`) renders due queues with
  daily limits, stats, answer toggle, deck/tag/search filters and grade chips;
  cards stay portable `.md` files with schedule fields in frontmatter. Tests:
  `aquilum-core` fsrs 5, `milly-api` 25, native scene hit + card review app
  tests, local kernel Lua smoke; extras validation 12 plugins, 8 themes,
  5 presets, tooling tests 23, deterministic `fsrs.panel-0.1.0.millypack`.
- **E3 Inbox triage complete (21.12.2026):** API v12 (ADR-0063) adds
  fenced-block triage hits `move:<path>|<folder>`, `tag:<path>|<tag>`,
  `new:<folder>` and `undo:inbox`; `aquilum-core::inbox` owns tag/folder
  validation and inline-tag changes; native maps them to editor requests,
  moves through `gate::rename` with link rewrites, records file-undo steps,
  creates capture notes in Inbox and rejects path/tag escapes. External
  `milly-extras` `inbox.panel` `0.2.0` (`68f7c64`) adds capture button,
  tag/move/archive chips, undo and action-aware README. Tests: `milly-api` 25,
  `aquilum-core` inbox 4, native scene hit tests + inbox action app test;
  extras validation (11 plugins, 8 themes, 5 presets), tooling tests 22,
  deterministic `inbox.panel-0.2.0.millypack`.
- **E4 quick capture + browser clipper (21.12.2026):** `milly://capture`
  links are parsed by `aquilum-core::capture` (`url`/`source`,
  `title`, `text`/`body` aliases), saved as Markdown into `<vault>/Inbox/`
  with `title`/`source`/`created` frontmatter and numbered duplicate names
  through the history-aware file gate. Native argument parsing accepts the
  URI, `instance::Request.capture` forwards it to the matching running window,
  the first launch saves and opens the note, and Windows startup registers
  `HKCU\Software\Classes\milly`; Linux/macOS package declarations include the
  scheme. External `milly-extras` Manifest V3 `browser-extension/` (commit
  `efc5e49`) captures the current page and selected text. Docs:
  `docs/CAPTURE.md`, INDEX/ARCHITECTURE/NEXT/BACKLOG. Tests: `aquilum-core`
  capture 3, native args 1, instance 2, app quick capture 1; extras validation
  and tooling tests 21, `node --check`.
- **E13 CSS snippets (21.12.2026):** limited-scope Obsidian snippets from
  `.milly/snippets/<name>.css` (native wins) and read-only
  `.obsidian/snippets/<name>.css`, selected through `appearance.snippets` or
  the new Settings -> Appearance -> CSS snippets switches. `milly-theme` owns
  safe names, installed listing, restricted colour-variable parsing (selectors,
  arbitrary CSS, `var(...)`, `@import`, `url(...)` ignored), ordered merging
  and watcher path detection; native layers snippet colours over built-in and
  custom themes, derives component tokens and reloads live; catalog presets
  reject path-like snippet names. Docs: VAULT-PROFILE, DESIGN, NEXT/BACKLOG.
  Tests: `milly-theme` 10, `milly-plugin-system` 58, `aquilum-core` watcher
  classify 12, `aquilum-native` vault_theme 6, appearance 17, extensions 6,
  `milly-i18n` 2, `ui::lint` 4, visual regression 86/86 unchanged.
- **E13 wikilink diagnostics (21.12.2026):** external `milly-extras` pack
  `diagnostics.panel` version `0.2.0` (`a00c044`) adds fenced
  `wikilinks`/`linkcheck` blocks for the active note's links: summary counts,
  `xN` duplicate collapsing, unresolved-first ordering, unresolved-only
  filter (`@unresolved`/`@filter`), direction/search/limit directives and
  `open:` hits on resolved rows. Validation (10 plugins, 8 themes, 5 presets),
  tooling tests 20, deterministic `diagnostics.panel-0.2.0.millypack` and a
  local kernel Lua smoke passed. CSS snippets landed in the separate E13
  slice above.
- **E12 companion CLI + agent skill (21.12.2026):** new workspace crate
  `milly-cli` (`aquilum-app/cli`, binary `milly-cli`, excluded from default
  GUI build) exposes headless `search`, `append`, `export`, `open` and
  `plugin list` on top of `aquilum-core`. Added `mcp::invoke_confirmed` for
  unattended confirmed writes (journal/proposal/rollback preserved, write
  setting still enforced, interactive MCP unchanged). `append` requires
  `--yes`; `export` renders HTML/DOCX with frontmatter stripped and localized
  figure labels; `open` starts the sibling `milly` binary with
  `--vault`/`--open`; `plugin list` mirrors `.milly/vault.toml` activation
  for built-ins and vault packs. Docs: `docs/CLI.md`, `skills/milly/SKILL.md`,
  ARCHITECTURE/INDEX/TESTING updates; CI clippy and justfile include
  `milly-cli`. Tests: `milly-cli` 7, `aquilum-core` `mcp::` 92,
  `aquilum-health` architecture 2 + dependencies 1, fmt/clippy clean for the
  new crate.
- **E11 paragraph/sentence focus (21.12.2026):** note menu gains optional
  **Focus on paragraph** / **Focus on sentence** toggles (off by default,
  persisted as `focusScope` in `interface.json`) that dim text outside the
  caret's paragraph or sentence to 32% ink while keeping the active sentence
  or paragraph at full ink. `milly_editor::sentence::around` computes sentence
  boundaries; the editor sheet skips the scope for single-line fields and
  partially loaded lines; no file edits or animation. Tests: `milly-editor`
  sentence 4, `app::tests::focus_mode` 5, `interface::tests` 4, `ui::lint` 4,
  `milly-i18n` 2, visual regression 86/86 unchanged.
- **E2 Today panel + API v11 (21.12.2026):** API v11 (ADR-0062, commit
  `0c3dc9b8`) exposes local `today`/`hour` to block and base-view renderers
  and adds `modified_ms` to `NoteEntry` (from filesystem metadata). Native
  computes local time once per block render. External `milly-extras` pack
  `today.panel` (commit `a1b6d4b`) renders `today`/`daily` dashboard blocks
  with greeting/date, today's-note card, recent notes and open tasks using
  open/task hits. Docs/ADR updated; tests: `milly-api` 25, `milly-kernel` 75,
  plugin crates (bases 40, dataview 2, canvas 8, math 2), `aquilum-native`
  `app::tests::plugins` 52, `ui::lint` 4; extras validation (10 plugins,
  8 themes, 5 presets), tooling tests 20, deterministic pack and kernel smoke.
  The fenced dashboard block was later completed by the E2 plugin tab/omnibox
  (API v15, ADR-0067).
- **E11 path panel (21.12.2026):** right panel gains an optional **Path** tab
  (`Mode::Path`, key `path`, hidden by default) listing persisted navigation
  history with relative folder/current markers, clickable note targets and
  refresh on open/back/forward. Navigation exposes `entries()`/`index()`;
  `ui/backlinks` renders the new mode; i18n keys added in `en`/`ru`; snapshots
  use the default visible panel tabs. Tests: `app::tests::panels::path` 2,
  panels 59, appearance tab toggle 1, `ui::lint` 4, `milly-i18n` 2, visual
  regression 86/86 unchanged. Paragraph/sentence focus landed in the separate
  E11 slice above.
- **E13 extras slice (21.12.2026):** external `milly-extras` pack
  `diagnostics.panel` (commit `1dc86a3`) renders duplicate note names from
  `ctx.notes` in `diagnostics`/`duplicates` fenced blocks with directives,
  case-insensitive grouping by default, sorted groups, clickable `open:` paths
  and a unique-titles hint. Added `journal`, `study` and `project` vault presets
  (5 total). Extras validation (9 plugins, 8 themes, 5 presets),
  `test_tooling.py` 19, deterministic pack and kernel Lua smoke all pass. CSS
  snippets from E13 remain unimplemented.
- **Neighbors panel plugin + API v10 (21.12.2026):** API v10 (ADR-0061, commit
  `ca0a9add`) adds active-note `document_path` and incoming/outgoing `links`
  (`LinkEntry`, `BlockNeeds.links`, Lua `links = true`, `ctx.links`), plus
  `open:<path>` hits in fenced blocks for opening vault notes through wiki
  resolution. Native fetches indexed backlinks/outgoing links for the active
  note and refreshes link blocks on Markdown/link changes. External
  `milly-extras` pack `neighbors.panel` (commit `a2c8cc2`) renders a grouped
  `neighbors`/`neighborhood` panel with typed parent/child/reference roles,
  source-type chips, deduplicated counts, filters/sort/limit and clickable
  rows. Docs/ADR updated; tests: `milly-api` 25, `milly-kernel` 75,
  `milly-plugin-bases` 40, `milly-plugin-dataview` 2, `aquilum-native`
  `app::tests::plugins` 51, `ui::lint` 4; extras validation (8 plugins,
  8 themes, 2 presets) and tooling tests 17; deterministic pack and kernel
  smoke. Latest release remains 0.5.2 Beta.
- **Task panel plugin + API v9 (21.12.2026):** API v9 (ADR-0060, commit
  `656b0e73`) adds indexed `TaskEntry` data to render contexts
  (`BlockNeeds.tasks`, gated by `vault_read`), Lua block needs
  (`notes`/`dataview`/`tasks`), `ctx.tasks`/`ctx.dataview`, Lua scene `hits`,
  and `task:<path>|<line>` hit toggles in fenced blocks using the host's
  undoable task edit with inside-vault path validation. Native fetches tasks
  from the indexed Dataview `TASK WITHOUT ID` query and invalidates block
  scenes after Markdown changes. External `milly-extras` pack `tasks.panel`
  (commit `d534670`) renders a grouped `tasks`/`task` checklist with
  `@title`/`@status`/`@path`/`@search`/`@limit`/`@group`/`@sort`, theme tokens
  and clickable checkboxes. Docs/ADR updated; tests: `milly-api` 25,
  `milly-kernel` 73, `milly-plugin-bases` 40, `milly-plugin-dataview` 2,
  `aquilum-native` `app::tests::plugins` 50, `ui::lint` 4; extras validation
  (7 plugins, 8 themes, 2 presets) and tooling tests 16; deterministic pack and
  kernel smoke. Latest release remains 0.5.2 Beta.
- **Chart blocks plugin (21.12.2026):** external `milly-extras` Lua pack
  `chart.fence` provides a `chart` fenced renderer for bar, line and pie
  charts from CSV/JSON/simple-YAML data using the neutral Scene API; includes
  directives, readable error hints, locale-neutral labels, README and tooling
  tests (`milly-extras` commit `8c9bdc2`). Followed by the `tasks.panel` pack
  recorded above.
- **S10 complete - minor core polish (21.12.2026):** shortcut capture shows the
  unfinished modifier prefix (`Ctrl + Alt + …`) while keys are held and updates
  on modifier changes; Escape/completion clears it. Settings -> Editor gains an
  optional **Reading time** switch (default off) that appends `~N min read`
  (200 words/minute, rounded up) to the existing bottom-right word/character
  counter, refreshes live and remains hidden with the counter on compact
  screens. Covered by `milly-keymap` (11), core word-counter (4), native
  shortcuts/words/display/schema tests and `ui::lint` (4); full
  `aquilum-health` green; visual gallery unchanged after re-render.
- **D2 Flatpak and AUR packages (21.12.2026):** the Linux release job now
  builds a `dev.milly.app` Flatpak bundle from the existing `stage/milly`
  binary, desktop entry, metainfo and icons, signs
  `Milly_<version>_amd64.flatpak`, renders an AUR `milly-bin` PKGBUILD with
  real SHA-256 sums for the AppImage/desktop/icon/LICENSE, builds it with
  `.SRCINFO` in an `archlinux:base-devel` container into
  `Milly_<version>_amd64.pkg.tar.zst`, and signs that package too. The
  manifest job requires both packages, checks their Minisign signatures and
  adds them to `SHA256SUMS.txt` without touching `latest.json`. No core or UI
  code changed; README/README.ru and `docs/RELEASE.md` document the new
  formats. Locally checked with `bash -n`, metainfo XML parsing, manifest
  source-path checks and the PKGBUILD renderer; CI Release run verifies builds.
- **D1 portable ZIP for Windows (21.12.2026):** portable mode is detected by
  the `milly.portable` marker next to the executable and stores all app data in
  `data/` beside it; explicit `--data-dir` still wins and normal installs keep
  `%APPDATA%\dev.milly.app`. Portable processes disable startup registration
  and the self-updater, and the MCP stdio bridge resolves the same data folder.
  The Windows release matrix packages and signs
  `Milly_<version>_<arch>-portable.zip` (x64 and arm64), smoke-tests portable
  launch/data isolation before installer smoke, and the manifest job requires
  these zips and includes them in `SHA256SUMS.txt` without changing
  `latest.json`. README/README.ru and `docs/RELEASE.md` document the portable
  build. Covered by `aquilum-core paths::` tests (18) and native checks; the
  next Release workflow run verifies the packaged artifacts in CI.
- **S11 complete - MCP semantic operations and diff review (21.12.2026):**
  lossless Canvas parse/edit and Bases YAML/fence helpers moved into the pure
  `milly-formats` crate (plugins are thin validation/re-export adapters,
  `aquilum-core` depends on it, architecture table updated). New dangerous MCP
  tools `add_link`, `edit_canvas` and `edit_base` edit one structural piece
  while preserving the rest of the note/file; Canvas/Bases tools are gated by
  `.milly/vault.toml` plugin activation (read-only core mirror) before any
  confirmation prompt, and all writes use the journal/confirmation flow and
  hash-checked paths. Textual proposals attach `history::diff` fragments to
  `McpConfirmationRequest`; the native window-sized panel shows per-file kinds,
  fragment ranges, removed/added lines and accept switches, applies only
  selected fragments with conflict refusal, and leaves full acceptance on the
  merge-safe tool path; successful confirmed actions store hash-checked
  rollback snapshots exposed as Settings -> MCP **Roll back**. Tests:
  `milly-formats` 17, `milly-plugin-bases` 40, `milly-plugin-canvas` 8,
  `aquilum-core` `mcp::` 90, `aquilum-native` `app::tests::mcp` 2,
  `ui::dialog::diff` 2, settings MCP schema 41, `ui::lint` 4 and full
  `aquilum-health` (architecture, crutches, dead code, dependencies,
  duplicates, secrets) green. Next: S10 on demand; no open roadmap slice
  required by this series.
- **S9 complete - source links and quotes panel (21.12.2026):** the reader
  menu inserts Markdown source links for the current page, chapter (title or
  `Chapter N`) and temporal CFI timestamp; links use the existing
  `aquilum-reader:book=…&cfi=…` scheme, open the book at the saved place, and
  survive rename through the core reference rewrite. The reader overlay
  quotes/sources panel lists quote callouts and plain reader links from the
  book note in document order and jumps to them in the reader; PDF and flow
  targets are supported. `milly.books` is `0.2.0`; the built-in remains
  disableable (disabled Books blocks source links too). Covered by
  `milly-reader`/native `reader::sources` and reader integration tests, core
  reference tests, gating, i18n and health checks. Next is S11 (MCP semantic
  operations and review), with S10 on demand.
- **S8 complete - Bases v1.1 (21.12.2026):** `milly.bases` adds top-level
  `formulas` (arithmetic, string, conditional and ISO-date expressions with
  `formula.*` references), `summaries` (`sum`/`avg`/`min`/`max`/`count`, top-level
  or view-level overrides) and per-view `groupBy` (`{ property, direction }` or
  shorthand). Formulas work in filters, cells, sorting, summaries and grouping;
  tables render group headings with per-group summary rows, lists show group
  headings/summary lines, and formula cells keep Notes/Properties hits. Invalid
  formulas, unknown formula references, unsupported summaries and bad groupBy
  directions show readable error scenes; cycles stay empty. Covered by
  `milly-plugin-bases` parser/expression/formula/group/summary tests (including
  5000 notes), native base rendering test and health checks. Next is S9
  (reader source -> note links).
- **S7 complete - JSON Canvas editing (21.12.2026):** `milly.canvas` can move,
  create (text/note/link/edge) and delete canvas nodes/edges, saving atomically
  to the original `.canvas` while preserving unknown JSON fields; the plugin
  view supports node drag/selection (`PluginViewAction::Drag`), edge selection,
  toolbar actions and undo/redo snapshots. Note file cards show live title,
  `tags` and `status` from frontmatter and refresh on content events; note
  renames update file/group references across vault canvas files. The built-in
  remains disableable and styling uses theme tokens for light/dark. Covered by
  canvas edit/scene tests, native canvas editing/rename/live tests, plugin
  view drag tests and health checks. Next is S8 (Bases v1.1).
- **S6 complete - editable Bases (21.12.2026):** `milly.bases` now renders both
  **table** and **list** views, reports malformed YAML/filter expressions as
  readable error scenes, and edits `.base` files and fenced `base` blocks
  without losing unknown keys, comments, key order or line endings
  (`write_base`/`write_fence`, `BasePatch` for filter/view/order/sort/limit).
  Table/list scenes expose cell hits that open the note in the existing
  **Properties** panel, view-switch hits rewrite `.base` files, and
  `bases.viewTable`/`bases.viewList` commands rewrite the active note's base
  fence. Covered by `milly-plugin-bases` parser/edit/list/table tests, kernel
  view tests, native `.base`/fence/error tests and health checks. Next is S7
  (JSON Canvas editing).
- **S5 complete - JSON Canvas read-only preview (21.12.2026):** the new
  built-in `milly.canvas` plugin parses JSON Canvas 1.0 (`text`/`file`/`link`/
  `group`, edges, colours 1-6/hex, coordinates) and renders groups, edges,
  nodes, labels and hit regions as a neutral scene. `.canvas` files open in the
  read-only plugin view without touching the file; clicking file nodes opens
  notes/files, link nodes open URLs, `vault:` image sources resolve to local
  attachment previews, corrupted JSON renders an error scene, and disabling
  `milly.canvas` prevents opening. `PluginViewAction::Hit` routes scene hit
  regions. Covered by `milly-plugin-canvas` parser/scene tests, native canvas
  open/error/disable/hit tests, plugin view tests and health checks. Next is S6
  (editable Bases).
- **S4 complete - safe plugin mode (21.12.2026):** new vaults start with
  `safe_mode = true`; older profiles keep the legacy behaviour and synced
  grants in `vault.toml` activate already-installed packs on another device
  without reinstalling them. Safe mode keeps dropped-in third-party packs
  installed but inactive until enabled and granted dangerous permissions
  (`vault_write`, `network`, `filesystem`, `microphone`), stored in
  `[plugins.grants]`; catalog/GitHub installs and updates ask once with a
  danger confirmation only when dangerous permissions are requested/added, then
  grant and enable automatically. Settings -> Plugins -> Advanced has the safe
  mode switch and a local restart-safe `plugin-journal.json` (launches,
  denials, failures, grants, installs, enable/disable) with clear action.
  Presets preserve safe mode and cannot silently enable third-party packs;
  plugins cannot write `.milly/**` (self-enabling guard in kernel). Covered by
  `milly-plugin-system` (policy, journal, profile, catalog inspect), kernel,
  `plugin` / `extensions` / settings schema tests and health checks. Next is S5
  (JSON Canvas read-only preview).
- **S3 complete - MCP local action journal and confirmations (21.12.2026):**
  every MCP tool call is recorded in `mcp-journal.json` under the app data
  directory (tool, workspace context, affected files, time, status/error;
  newest first, capped at 200, atomic and restart-safe). Settings -> MCP
  shows the journal with status tags and a **Clear journal** action, plus the
  **Ask before changes** switch (`mcp.confirmWrites`, default on). Dangerous
  tools (create/update/rename/move/delete notes, frontmatter, history restore/
  name, trash restore/empty) create a pending entry, emit
  `CoreEvent::McpConfirmation` and wait for an explicit approve/deny dialog;
  denying, timing out or having no interactive host leaves the vault untouched
  and records the refusal. Headless callers are denied rather than writing
  silently, `mcp.allowWrite` still gates all writes, and approved edits keep
  external changes made during the wait via the existing gate retry path.
  Covered by `mcp::tests` and journal unit tests in `aquilum-core`,
  `ui::settings::schema` and `app::tests::mcp` in `aquilum-native`; `ui::lint`,
  `milly-i18n` and all `aquilum-health` checks pass. Next is S4 (safe plugin
  mode).
- **S2 complete - unlinked mentions in Backlinks (21.12.2026):** Backlinks now
  shows linked mentions first and an **Unlinked mentions** section for notes
  whose title or frontmatter aliases appear without `[[...]]`; code, math,
  HTML, Markdown links/images, frontmatter and existing wiki links are
  excluded, with Latin/Cyrillic case-insensitive whole-word matching. Clicking
  a row opens the source at the mention; the link action opens the source and
  converts the occurrence into `[[Title]]` or `[[Title|matched]]` as one
  undoable editor edit. Covered by `core::search::wiki` mentions tests,
  `links::panel` and `app::tests::panels::links`; shared protected-range
  Markdown pruning lives in `milly-content::markdown`; `ui::lint`,
  `milly-content`, `milly-i18n` and duplicate-code health pass. Next is S3
  (MCP local action journal and confirmations).
- **S1 complete - callout polish and focus audit (21.12.2026):** callout titles
  are bold tone accents and list callouts use the shared radius token; metadata
  toggle, titlebar tabs and dictation round buttons gained focus rings plus
  Enter/Space activation. Covered by new metadata, titlebar-tab and dictation
  round-button tests; `ui::lint` and duplicate-code health are green; visual
  references unchanged. S1 is complete; next is S2 Unlinked mentions.
- **S1 next slice - retryable plugin/theme errors (21.12.2026):** broken plugin
  rows and the plugin detail overview show **Retry** next to the reason;
  catalog failures in Settings and Extensions get **Retry**; failed catalog
  plugin/theme rows in Extensions show the failed indicator and inline reason
  while keeping their action. Covered by settings schema and Extensions tests;
  `ui::lint` and duplicate-code health are green.
- **S1 first slice - Footnotes panel (21.12.2026):** the right-sidebar
  Footnotes tab lists `[^id]: text` definitions with continuation lines outside
  frontmatter/fenced code, jumps/flashes definitions on click and refreshes
  while editing. Configurable with the other panel tabs and migrates the old
  default tab list once. Covered by `links::footnotes`,
  `app::tests::panels::footnotes` and core settings tests; added
  `panel-footnotes` visual references (86 total, shell refs refreshed for the
  new tab icon).
- **Outline heading-level badges (21.12.2026):** focus-mode outline and the
  right-panel Outline tab show `H1`-`H6` badges before heading titles while
  preserving relative indentation and guides; `links::Item.level` carries the
  original markdown level and rows refresh on level edits. Covered by
  `links::outline`, `app::tests::panels::outline` and `app::tests::focus_nav`;
  added `panel-outline` visual references and refreshed focus refs.
- **Focus navigator opacity (20.12.2026):** focus-mode outline and document map
  share a group opacity (`focus_nav_opacity`, default 60%, 20-100% in 5%
  steps, persisted in `interface.json`). The focus-mode note menu includes a
  live inline **Navigator opacity** slider (`MenuSlider`/`MenuChoice::Slide`)
  that keeps the menu open while dragging. Covered by `app::tests::focus_nav`
  and `ui::menu::tests`; focus visual references refreshed.
- **Focus-mode navigators (20.12.2026):** focus mode uses its free side
  margins for a translucent chapter outline on the left and a miniature
  document map with viewport band on the right; both are clickable/navigable
  (`OutlineNav`/`Minimap` in `ui::note::focus_nav`), stay outside the centered
  editor column, hide in full-width/narrow layouts and can be toggled from the
  note menu (**Chapter outline**, **Document map**) with state persisted in
  `interface.json`. Covered by `app::tests::focus_nav` and refreshed focus
  visual references.
- **Milly 0.5.2 Beta (20.12.2026):** published at
  https://github.com/32odin/Milly/releases/tag/v0.5.2 (tag `v0.5.2` on release
  commit `dabb2763`, Release run `50625334167` green, 20 assets including
  `SHA256SUMS.txt`; live `latest.json` reports `0.5.2`). Adds spellcheck with
  correction suggestions, configurable shortcuts and sidebar tabs, complete
  custom vault themes, compact properties, mobile editor capsules, and fixes
  Windows layout-switcher input / Enter on headings. Release-candidate gates
  passed (workspace tests, clippy-new, cargo-deny, visual regression 82/82) and
  CI visual, docs, deny and native checks are green on the release commit.
- **0.5.1 review remarks (20.12.2026):** the second manual review batch is
  implemented: duplicated update button/Aquilum author row cleaned up, System
  moved to the bottom, wiki lookup off by default, default folder icons,
  custom vault themes listed/apply with matching derived panel tokens and
  built-in reset, configurable right-sidebar tabs (`ui.panel_tabs`), editable/
  resettable shortcuts (`ui.shortcuts` + per-thread `milly-keymap` overrides,
  conflict rejection and capture), and native Windows spellcheck with wavy
  underlines plus context-menu correction suggestions (`ISpellChecker`, ru/en
  system dictionaries). Covered by settings schema/appearance, vault_theme,
  keymap, shortcuts, spellcheck and core settings tests; affected visual refs
  refreshed on the slice freeze.
- **Slice:** W5 complete; **W6.1–W6.7 + W7.1–W7.59 + catalog track done** (vault profiles, live
  reload, base `requires`/views, plugin sources, `plugins.lock`, custom themes,
  Lua packs with watchdog/settings/views/events/base views/blocks/scenes, server
  installer/catalog browser/updates, minisign, Obsidian theme import, HTML/DOCX
  export, figure captions/numbering, labels and cross-references, `milly-content`,
  `milly-export`, `PluginRuntime`, RenderContext/typed-id foundations,
  multi-window session ids, `WindowHost`, window map with shared core/events,
  open-in-new-window, instance-IPC vault/note requests, scoped per-window themes,
  window shortcuts, the window switcher, vault drag-and-drop, per-window panel
  layout, the settings plugin hub, richer declarative plugin settings,
  app-level secret storage, the `.millypack` package format and the GitHub
  release source; W7.57 (plugin health, GitHub release notes, update
  version/permissions diff and mandatory confirmation for new permissions)
  and W7.58 (Lua hot reload: debounced rebuild when a vault pack changes
  on disk, broken packs report errors while other plugins keep running)
  and W7.59 (safe extension points, API v5: ribbon command buttons,
  note/file menu commands, availability checks, file/document events and
  settings_changed) are done; the catalog track (conditional catalog refresh
  with ETag/Last-Modified, cached package reuse and the built-in production
  minisign catalog key, ADR-0035) and the local developer folder (W7.58:
  Settings → Plugins → Developer pack folder, source `Dev`, not pinned
  in plugins.lock, not cached, Reload plugins) are done too. The plugin
  roadmap is complete; interface work has started: UI audit in
  [UI-AUDIT.md](UI-AUDIT.md), ordered plan in [UI-ROADMAP.md](UI-ROADMAP.md),
  U1 (states, danger confirmations, headers, control chrome, empty state),
  U2 (token hygiene and lint), U3 (platform appearance layer), U4
  (settings controls and rows, including SecretField editing parity and the
  unified InputBox find bar), U5 (typography levels, UI-font-derived line
  heights, non-clipping controls and editor heading tokens), U6 (shared
  dialog header/card chrome, one-action InfoDialog, headerless lookup dialogs
  with accessible titles and footer close, plugin view close button, tokenised
  splash/fallback widths) and U7 (queued notice channel for update bar,
  dictation errors and mutation failures, danger error notices, one save/open
  retry size, focusable graph notice button), U8 (shared focus ring and
  Enter/Space activation for controls, arrow/Enter/Esc navigation for all
  popup menus, accessibility labels and tooltips), U9 (Entry shortcut and
  checked data plus builder, icon-bearing settings menus, 28px menu rows vs
  32px list rows) and U10 (read-only replace preview rows, shared chip/pill
  primitive, tokenised icon metrics, compact/touch size promotion with hidden
  control focus checks, regenerated gallery and visual review checklist) and
  U11 (base icon metric table with component aliases and a lint guard against
  numeric icon size/stroke literals), U12 (public plugin UI design guide with
  slots, view bodies, scenes, limits and host tokens kept in sync by a test)
  U13 (theme authoring kit: starter theme export from the current palette
  plus custom-theme validation for invalid colours, contrast and missing
  tokens), U14 (density profiles: Comfortable / Compact token scale factors
  selected in Settings -> Appearance with live rescale) and colored Markdown
  highlights (emoji/brace aliases, `{#rrggbb}`, theme tokens, hidden/revealed
  markers, HTML/DOCX export, interactive `==` wrapping/auto-pair/brace
  completion (including custom `#rrggbb`) with active-theme menu swatches,
  guards and one-step undo, plus
  Formatting -> Highlight context-menu application/change/toggle/custom
  picker with live preview, Ctrl/Cmd+Shift+H highlight toggle, keyboard
  navigation of nested Highlight submenus, and custom-theme highlight token
  overrides) and visual regression CI (committed light/dark gallery and key
  screen references, pixel comparison with diff artifacts/report, dedicated
  workflow) are done. The UI roadmap is complete.
- **Product vision + settings/motion slice:** [`VISION.ru.md`](VISION.ru.md) records the product assessment and roadmap. Settings now has a fixed search field over four grouped navigation sections, live cross-section results (detail pane on wide windows, list on compact), `Reveal` pane transitions and animated active-item selection. `ui.motion` presets (`swift`, `balanced`, `gentle`) scale duration and travel over the existing `ui.animations` master switch; `ui::lint` remains green and targeted tests cover search, groups, compact navigation, resize and motion profiles. Full workspace tests (`cargo test --workspace --locked`, including `aquilum-health` duplicate checks) and visual regression (78/78) pass locally on Windows.
- **First post-0.5.0 remarks batch (19.12.2026):** 10 items from the first
  manual beta review are recorded in [`BACKLOG.md`](BACKLOG.md) §8 with
  priorities: **P0** — Enter adds no newline on phone (8.4); **P1** — daily
  notes folder default `Daily notes` (8.1), daily note tabs + optional feed
  (8.2), no desktop shortcut hints on phone (8.3), hide mobile word/char
  counter (8.5), outline click jumps to heading (8.7), note-link suggestions
  only after `[[` (8.8), dictation plugin off by default (8.10); **P2** —
  graphical YAML metadata editor in right panel (8.6), music tabs/drums/notes
  plugin (8.9, external Lua pack in `32odin/milly-extras`). Recommended order:
  8.4 → 8.1/8.8 → 8.7 → 8.3/8.5 → 8.10 → 8.2 → 8.6 → 8.9.
- **Editor input and dark-theme text fixes (20.12.2026):** Windows
  `VK_PACKET` Unicode injection from Caramba/Punto layout switchers is read
  from `KeyEvent::text` instead of being dropped as an unidentified key, so
  auto-switch retypes the corrected word (`ghbdtn` -> `привет`, verified with
  real Caramba Switcher); Enter at the end of a heading keeps the new blank
  line expanded while the caret is on it so the next heading shifts and a line
  can be inserted between headings; dark themes apply 0.25px glyph stem
  darkening to compensate for sRGB light-on-dark edge ramp without changing
  advances or layout metrics. Covered by `typed_key`, heading Enter, blank-line
  caret layout and paint embolden tests, plus the page-scroll and editor-menu
  tests that caught an over-wide blank-line selection regression in the wider
  native run; 40 dark visual references refreshed (light references unchanged).
- **Floating editor capsules (20.12.2026):** added a shared floating
  `ui::widgets::Capsule` pill + `FloatingDock` centered above the bottom edge
  with tokenised `capsule_bg`/`capsule_shadow`/`capsule_padding_*`/`capsule_gap`
  and `capsule_divider` styling (subtle Apple-like surface, 1px ring and
  pointer-transparent area outside the pill). Compact/touch note pages now show
  one restrained capsule: Live/Source/Reading mode switcher with active state,
  divider, and Bold/Italic/note-link-brackets/image actions; the action group
  hides in Reading view and the capsule toggles with the 600px breakpoint.
  `TextEditor::insert_note_link` inserts `[[]]` with the caret between the
  brackets or wraps the selection. Covered by 4 capsule app tests, editor input
  tests, `ui::lint` and adaptive tests; new dark/light phone-capsule visual
  references added and `docs/DESIGN.md` documents the shared pattern.
- **Compact properties panel (20.12.2026):** the Properties panel now uses
  compact two-column rows (icon + raw YAML key cell and value cell) instead
  of tall cards. Adding a property offers a menu of common predefined names
  with type icons while keeping the editable key field for custom names.
  `tags` display as palette-tinted removable chips and `aliases`/other YAML
  lists as neutral removable chips with inline add fields; chip removal and
  addition preserve existing frontmatter formatting, validation, duplicate
  checks and undo. All 10 properties panel tests and `ui::lint` pass;
  `panel-properties` light/dark visual references were refreshed.
- **Unsigned beta distribution policy (20.12.2026):** paid Windows
  Authenticode and macOS Developer ID/notarization certificates are
  intentionally deferred for this free Markdown editor; Windows/macOS beta
  builds remain unsigned with documented SmartScreen/Gatekeeper bypasses in
  `README.md`, `README.ru.md` and `docs/RELEASE-NOTES-0.5.1.md`. The Release
  `manifest` job now generates and verifies `SHA256SUMS.txt` covering all
  packages, `.sig` files and `latest.json`; `docs/RELEASE.md` records the
  policy, verification steps and future signing options (SignPath
  Foundation/Certum for open source, Microsoft Trusted Signing, Apple
  Developer Program). `SHA256SUMS.txt` is attached to the published `v0.5.1`
  release (now 20 assets) and its release notes carry the macOS bypass and
  checksum instructions. The Milly minisign auto-update signing path is
  unchanged.
- **Release 0.5.1 Beta preparation (20.12.2026):** versions are bumped to
  `0.5.1` in `aquilum-app/{core,native,android}/Cargo.toml`,
  `aquilum-app/package.json` and `aquilum-app/Cargo.lock`;
  `CHANGELOG.md` has `[0.5.1] - 2026-12-20` and GitHub release notes are in
  `docs/RELEASE-NOTES-0.5.1.md`. Release-candidate gates passed on 2026-12-20:
  full `cargo test --workspace --locked`, `clippy-new`, `cargo-deny`, CI
  Visual regression 80/80, Docs checks and Dependency & license gates.
  Tag `v0.5.1` (`5dcd32a9`) was pushed, Release workflow run `50578825422`
  passed all jobs (preflight, Windows x64/arm64, macOS aarch64/x64, Linux,
  Android, manifest), and **Milly 0.5.1 Beta** was published at
  https://github.com/32odin/Milly/releases/tag/v0.5.1 with 19 assets. Live
  `latest.json` reports 0.5.1, the live signature test passes, and an installed
  0.5.0 build auto-updated via the signed Milly NSIS installer to 0.5.1.
  Authenticode and macOS signing/notarization still require external
  certificates.
- **Gradle daemon hang fix (20.12.2026):** `aquilum-app/android/gradle.properties`
  now sets `org.gradle.daemon=false`. Without it the persistent Gradle daemon
  inherited redirected stdout/stderr handles on Windows and kept build/agent
  commands waiting after Gradle had already finished. Verified `gradle help`
  and `assembleDebug -PappVersion=0.5.0` exit promptly without a daemon; the
  debug APK resolves `res/mipmap-anydpi-v26/ic_launcher.xml` for all densities.
  After enabling Hyper-V/WHPX the `Medium_Phone_API_37.0` emulator booted:
  the debug x86_64 APK installed and cold-launched, rendered the empty state,
  created a note, logged no crash and displayed the full-bleed adaptive icon.
  Installed-binary Aquilum migration smoke on Windows also passed with an
  isolated APPDATA copy: settings/UI/navigation/device/secrets copied
  byte-for-byte, SQLite workspaces preserved, `search-v2` cache skipped, no
  crash. Update-over-previous smoke passed with a local 0.4.9 build: it
  downloaded and verified the signed Milly 0.5.0 NSIS installer from the Milly
  feed, installed over the old binary and relaunched registry version 0.5.0;
  only distribution signing/notarization remains open in `RELEASE.md`.
- **Session close — post-0.5.0 series pushed (20.12.2026):** all local
  post-0.5.0 slices were pushed to `origin/main`; CI **Visual regression**
  passed 80/80 (run `50512696678`) and **Docs checks** passed (run
  `50514831060`). `clippy-new`, health duplicates and targeted suites are
  green. `CHANGELOG.md` keeps `[0.5.0]` as the latest section because
  «What's new» reads the latest non-empty `## [` section and titles it with the
  package version; add the next real version section at release time.
- **Cross-platform app icon suite (19.12.2026):** the simplified
  sunset-gradient Milly mark (full-bleed gradient, gloss, centered white
  glyph) now drives Windows (`icon.ico`, 7 PNG layers 16–256), macOS
  (`icon.icns`, Big Sur 824/1024 padded rounded square, 11 PNG chunks),
  Linux hicolor PNGs 32/48/64/128/256/512 wired into `nfpm.yaml` and
  cargo-packager metadata, the legacy Android mipmap fallback PNGs, the
  in-app window icon (`assets/icon-64.png`, `assets/icon.ico`) and branding
  previews/README logo (`docs/assets/branding`). Android adaptive layers use
  the same composition; all icon sizes and alpha corners were verified.
- **Localized Android, API and PDF error messages (20.12.2026):** Android
  startup/update/document errors use `error.android.*`, external API errors use
  `error.api.*`, and PDF export failures use `pdfExport.errors.*` in both
  languages; the locale-key test covers them and Android `cargo ndk check -p
  aquilum-android --lib` passes.
- **Localized user-facing error messages (20.12.2026):** save panic/read
  interruption/graph read errors, startup data-dir/event-loop and CLI argument
  errors, updater manifest/install errors, and `FileCommandError`
  conflict/already-exists UI text now resolve through `error.*`,
  `graph.errors.readFailed` and `update.errors.*` in English and Russian.
  Locale-key resolution test covers all new keys and interpolation; updater,
  crash, i18n, `ui::lint` and health duplicate tests pass.
- **Localized templates, book insertion and crash dialog (20.12.2026):**
  starter templates use localized `settings.templates.linksHeading` and
  `settings.templates.bookTag` (`Links:` / `book` in English, `Ссылки:` /
  `книга` in Russian), **Insert book** inserts the localized
  `editor.insertBookTitle` placeholder, and the panic dialog uses
  `error.appTitle` plus localized `error.crashPromptCopied` /
  `error.crashPrompt` messages. Tests cover starters, the book context-menu
  insertion and crash dialog strings in both languages; i18n, `ui::lint` and
  health duplicates pass.
- **Localized untitled note/folder names (20.12.2026):** new notes and folders
  without a title now use `editor.untitled` in the active interface language
  (`Untitled.md` / `Untitled` in English, `Без названия.md` / `Без названия`
  in Russian) instead of a hardcoded Russian filename. `file_ops::untitled_note`
  replaced the `UNTITLED_NOTE` constant; file_ops, tree toolbar/menu, i18n,
  `ui::lint` and health duplicate tests pass.
- **Android themed icon layer (20.12.2026):** added
  `mipmap-anydpi-v33/ic_launcher.xml` with a `<monochrome>` layer backed by the
  glyph-only `drawable/ic_launcher_monochrome.xml` vector, so Android 13+
  themed icons use the Milly mark while API 26–32 keep the v26 adaptive icon.
  Verified with `aapt2` and `gradle assembleDebug` (daemon disabled).
- **Android adaptive launcher icon (19.12.2026):** Android now declares an
  adaptive icon in `mipmap-anydpi-v26/ic_launcher.xml` with a full-bleed
  sunset gradient background and a centered white Milly glyph foreground
  (108dp vectors), replacing the launcher's padded white wrapper around the
  legacy raster icon. `aapt2` compilation/linking and resource resolution
  confirmed the adaptive icon is selected on minSdk 26+.
- **Extensions presets and theme previews (19.12.2026):** the catalog gained
  an optional `presets` array (also published by `milly-extras` with `focus`
  and `research` examples); the Extensions window shows 128x72 cached theme
  `preview.png` thumbnails fetched in the background and a new Presets section
  whose Apply profile action downloads/validates `vault.toml` (including accent
  validation) and atomically replaces `.milly/vault.toml`, reloading the theme
  and plugin allowlist live. Catalog cache clearing also drops previews.
  Tests: plugin-system 51, extensions 4, settings schema 46, i18n 2,
  `ui::lint` 4, health duplicates and `milly-extras` tooling 13 pass; docs
  updated in `PLUGIN-CATALOG.md`, `VAULT-PROFILE.md` and `DESIGN.md`; full
  visual regression passed (80/80, no reference changes).
- **Testable update versions (19.12.2026):** the Release workflow accepts an
  optional `version` MAJOR.MINOR.PATCH input validated in preflight; it patches
  `core`/`native`/`android` `Cargo.toml`, `package.json` and `Cargo.lock` for
  the run so all package formats, Android `versionName`/`versionCode` and
  `latest.json` use that version without touching the repository. Locally,
  `aquilum-app/scripts/set-version.ps1` performs the same update. This keeps
  version testing in build/release tooling; no test-version control is exposed
  in regular Settings. Workflow YAML validated, script verified on a temporary
  copy, documented in `docs/RELEASE.md`; `ui::lint` (4) and health duplicates
  pass.
- **Music blocks plugin (8.9, 19.12.2026):** added external Lua pack
  `music.blocks` 0.1.0 to `32odin/milly-extras` under
  `plugins/music.blocks/` (commit `e87448b`, pushed to `main`): fenced `tab`
  (guitar/bass tabs with `[Am]` chords and lyrics), `chords` (4-7 string
  diagrams with high-fret windows and progressions), `drums` (step grid with
  accents, ghosts, beat lines and `@steps`/`@time`) and `score` (treble/bass
  staff with `w/h/q/e/s` durations, rests, bars, flags, ledger lines and
  system wrapping). All renderers use theme-token `Scene` items and scale to
  compact widths; invalid syntax renders muted hints instead of failing.
  `validate.py`, pack/catalog builds and 11 tooling tests pass; render output
  was verified in Milly's Lua host on all block types, bass clef, high frets,
  invalid input and compact 360px width. No Milly host changes were needed.
- **First post-0.5.0 fix - 8.4 Enter on phone (19.12.2026):** Android
  `ImeView.Connection` now commits `\n` through a shared `newline()` batch edit
  (after `finishComposingText()`) for `KEYCODE_ENTER`, `KEYCODE_NUMPAD_ENTER`
  and `performEditorAction`, so keyboards sending Enter as an editor action no
  longer swallow it. Rust tests cover Android IME composition followed by Enter
  with list continuation and line-by-line undo after Enter. `milly-ime`,
  editor input/list/quote tests and Android Java compilation pass; on-device
  smoke remains to be done.
- **Note-link suggestions only after `[[` (8.8, 19.12.2026):** removed the
  implicit whole-word `Source::Link { wrap: true }` suggestion path, so
  ordinary words that match note titles no longer open the note-link menu;
  explicit `[[…` completion still inserts `[[…]]`, and frontmatter/highlight
  suggestions are untouched. Editor suggestion tests (5), app note suggestion
  tests (9) and `ui::lint` (4) pass.
- **Outline clicks jump to headings (8.7, 19.12.2026):** `DocumentItem::heading`
  was non-interactive, so real clicks/taps never produced `ItemAction::Open`;
  outline rows now accept pointer, touch, keyboard and accessibility activation,
  and `jump_to` focuses the editor in addition to closing the drawer, moving the
  caret, scrolling and flashing the heading. Tests use real clicks in normal,
  compact/drawer, source and reading modes; panel tests (44), focus tests (7)
  and `ui::lint` (4) pass.
- **No desktop shortcut hints on phones (8.3, 19.12.2026):** the editor context
  menu hides shortcut labels on compact layouts and mobile platforms via
  `Platform::shortcut_hints`; desktop keeps them and the visibility flag is
  part of the menu cache key. Compact/desktop menu, platform and `ui::lint`
  tests pass.
- **Hide the word counter on phones (8.5, 19.12.2026):** compact note pages
  omit the `Counter` overlay even while `editor.show_counter` remains enabled;
  desktop keeps the saved setting behavior. Word-counter and `ui::lint` tests
  pass.
- **Dictation off by default (8.10, 19.12.2026):** `milly.speech` is now in
  `vault_profile::DEFAULT_OFF`; with an empty `enabled` list it stays off until
  opted in, while explicit allowlists/disables keep their old meaning. The UI
  toggle for an opt-in plugin writes an explicit allowlist containing the
  currently active built-ins plus Speech. Default-off gating, opt-in
  persistence, dictation/adaptive/profile tests and `ui::lint` pass.
- **Daily notes as tabs and feed toggle (8.2, 19.12.2026):** `daily.open` opens
  each daily note in its own regular tab and reuses today's open tab; the rail
  feed button toggles the single `Feed` tab and returns to the previously
  active tab; feed rows open/focus daily note tabs without closing Feed;
  `Content::Feed` persists in sessions and is closed (with its entry point
  hidden) when the plugin is disabled, including on restore. Feed (6), session
  (7), plugin and `ui::lint` tests pass.
- **Daily notes folder (8.1, 19.12.2026):** `milly.daily-notes` registers a
  per-vault `daily.folder` plugin setting (default `Daily notes`, normalized
  with `aquilum_core::files::names::normalize_folder`) exposed on its built-in
  plugin detail page; `daily.open` creates nested folders and opens/writes
  `<folder>/YYYY-MM-DD.md` (with legacy fallback to an existing root note for
  today), and the feed reads only that folder. Feed/plugin/UI/schema/locale and
  `ui::lint` tests pass.
- **Graphical YAML metadata editor (8.6, 19.12.2026):** the right panel gained
  a `Properties` mode that lists frontmatter fields as cards with localized
  names, inferred types (text, number, boolean, date, list, link) and raw
  keys/aliases (`Book_cover`, `Page_cover`, `Путь к файлу`, arbitrary keys).
  Users can add, edit and delete fields, and the first add creates a
  frontmatter block when missing; writes go through `frontmatter::set`,
  preserving order, comments and unknown keys. Add-form validation keeps the
  draft and accepts Enter; duplicate detection respects aliases; link values
  stay quoted. Panel edits are undoable in the editor (including block
  creation and field deletion), refresh the hero, and stay in sync with
  external changes and tab switches. en/ru strings, empty state, compact/drawer
  layout and `panel-properties-{dark,light}` gallery references were added;
  properties tests (8), all panel tests (52), i18n (2), adaptive header/tab
  checks and `ui::lint` (4) pass. Panel-header references were refreshed in the
  end-of-series visual pass; full workspace tests (native 1107 passed),
  `clippy-new`, `cargo-deny` and visual regression (80/80) are green.
- **Release 0.5.0 Beta preparation:** Milly's first public release is chosen
  as `0.5.0` positioned as Beta. Versions are bumped in
  `aquilum-app/{core,native,android}/Cargo.toml`, `aquilum-app/package.json`
  and `aquilum-app/Cargo.lock`; `CHANGELOG.md` now contains the `[0.5.0] -
  2026-12-18` section (including the native unloading crate list) and the
  curated release title/description/notes live in
  `docs/RELEASE-NOTES-0.5.0.md`. `docs/RELEASE.md` marks the changelog and
  Beta decisions done. Local release gates for the prepared commit pass:
  `cargo test --workspace --locked` (including `aquilum-health`),
  `clippy-new`, `cargo fmt --check` for the new crates, `cargo deny check`
  (temporary 0.22.3) and visual regression (78 passed, 0 failed); the release
  binary builds with `--features installed` and migration tests pass (14/14).
  Release workflow now skips previous-release downloads for the first beta
  (Windows clean-install/update branch; Linux deb upgrade check only when a
  prior release exists). The first workflow runs exposed CRLF endings added by
  the PowerShell secret upload (fixed with `gh secret set --body` and
  re-upload), Android clipboard stubs for primary selection, and explicit
  Intel/arm64 macOS runners with AGPL `license_file` EULA acceptance. Tag
  `v0.5.0` is on commit `d815b751`; run `50440882432` is fully green (Windows
  x64/arm64, macOS arm64/Intel, Linux, Android, manifest), all package
  signatures are verified (10 packages, 8 `.sig` files), and the downloaded
  `release` artifact includes `latest.json` for `0.5.0`. **Milly 0.5.0 Beta**
  is published as a normal latest GitHub release at
  https://github.com/32odin/Milly/releases/tag/v0.5.0 with all 19 assets, so
  `/releases/latest/download/latest.json` serves the updater manifest. Android
  device install smoke, previous-build update smoke, installed Aquilum
  migration smoke and Authenticode/notarization remain open.
- **Native unloading final gate:** `cargo test --workspace --locked` and
  `clippy-new` pass; the crates created during the unloading series are
  `cargo fmt --check` clean. `milly-api`, `milly-content` and `milly-export`
  retain pre-existing rustfmt differences and were left untouched; `cargo-deny`
  is not installed on the local machine, so CI remains the dependency/license
  gate.
- **Settings cursor test stability:** `a_secondary_button_shows_a_hand`
  scrolls the settings content target into view before moving the pointer, so
  it no longer depends on system-font row heights keeping the author button
  visible.
- **Attachment path helpers in core:** `normalize_folder`, `split_name`,
  `attachments_dir` and `resolve` moved from `native/src/vault_files.rs` into
  `aquilum-core::files::names` with their two tests; native re-exports the
  public helpers and keeps settings/gate/import wiring. This completes the
  native unloading series; remaining native modules are host/UI/platform
  adapters. Core naming tests (4), native checks and the full health audit
  pass.
- **File naming helpers in core:** `sanitize_file_name`, `title_target` and
  `rename_target` moved from `native/src/file_ops.rs` into
  `aquilum-core::files::names` with their tests; native re-exports them.
  Core naming tests (2), native file_ops tests (2), native checks and the full
  health audit pass.
- **State-file persistence in core:** JSON `load` and atomic `save` moved from
  `native/src/state_file.rs` into `aquilum-core::state_file` with tests for
  round-trip/corrupt files and write failures; `native/src/state_file.rs` keeps
  `load` re-exported and `save` with the `report!` error wrapper. Core
  state-file tests (2), native navigation persistence test (1), native checks
  and the full health audit pass.
- **History diff presentation in core:** `Change`, `diff` and `hunk_lines`
  moved from `native/src/history/diff.rs` into `aquilum-core::history::diff`
  with their two tests; native keeps a thin re-export adapter and its
  integration history tests. Core diff tests (2), native history tests (4),
  native checks and the full health audit pass.
- **Vault frontmatter helpers in core:** keys, aliases, `Fields`
  parsing/setters, templates, page parsing and note bounds helpers moved from
  `native/src/frontmatter` into `aquilum-core::frontmatter` with their tests;
  `native/src/frontmatter.rs` is a thin re-export adapter. Core frontmatter
  tests (7), native checks and the full health audit pass.
- **Query ranking in core:** `order`/`rank` moved from `native/src/rank.rs`
  into `aquilum-core::text::rank` beside the matcher with its test; native is
  a thin re-export adapter. Core rank test (1) and the full health audit pass.
- **Path helpers in core:** `join`, `relative`, `absolute` and `tree_folder`
  (plus existing `percent_decode`) now live in `aquilum-core::paths`;
  `native/src/paths.rs` is a thin re-export adapter (`tree_folder` gated to
  Android). Core path tests (3) and the full health audit pass.
- **Frame metrics in `milly-replay`:** `Metrics` (window/frame timings, live
  FPS summary gated by the `installed` feature, JSON output) moved from
  `native/src/metrics.rs` into `milly-replay::metrics`; native forwards its
  `installed` feature and keeps a thin re-export adapter. `milly-replay`
  fmt/clippy/4 tests (default and `--features installed`), native checks and
  the full health audit pass.
- **Localization crate (`milly-i18n`):** localization runtime and embedded
  Russian/English locale JSON moved into the pure `milly-i18n` crate
  (ADR-0058); `native/src/i18n.rs` re-exports it and keeps the `cfg(test)`
  theme lock helper, and `sys-locale` left native dependencies. `milly-i18n`
  fmt/clippy/2 tests, native keymap translation test and the full health audit
  pass.
- **Theme profiles in `milly-theme`:** `Contrast`/`Density` profile keys,
  `CONTRASTS`/`DENSITIES` and density scale factors moved from
  `native/src/ui/theme` into `milly-theme` with tests; native adapters
  re-export them and assert density factors still match design tokens.
  `milly-theme` fmt/clippy/9 tests, native appearance tests (14) and the full
  health audit pass.
- **Cover selection/rendering in `milly-cover`:** `DEFAULT_PATTERN`,
  `pattern_id`, `random_pattern`, `centered`, `base_color` and
  `render_pattern` moved from `native/src/cover/mod.rs` into `milly-cover`
  with selection tests; native keeps ranked `suggest_patterns`, async jobs,
  brush cache and UI. `milly-cover` fmt/clippy/4 tests, native suggestion
  tests (9) and the full health audit pass.
- **Cover motion in `milly-cover`:** animated cover motion (`city`, `dreams`,
  `tunnel`), the city PNG asset, `Target`/`Pixels` and shared
  `over`/`canvas_order` pixel helpers moved from `native/src/cover/motion`
  into `milly-cover::motion`; `aquilum_core::recent` was replaced by a
  `Mutex<Option<Tile>>` cache, `image` was added to the crate and native
  `render::{over,in_canvas_order}` delegate to the shared helpers.
  `milly-cover` fmt/clippy/3 tests, native page-cover tests and the full
  health audit pass.
- **Transfer execution in core:** standalone-note transfer execution
  (`TransferMode`, `TransferReport` with cleanup `warnings`, `transfer_note`
  copy/move ordering) moved from `native/src/transfer.rs` into
  `aquilum-core::files::transfer` beside the plan; native forwards warnings
  to the notice channel in a thin adapter. Core transfer tests (11), native
  transfer tests (4) and the full health audit pass.
- **Replay/metrics crate (`milly-replay`):** measurement summaries (`mean`,
  `percentiles`, `mb`) and deterministic replay scenarios (`Replay`, `Kind`,
  `Step`, frame accumulation, JSON summary) moved from
  `native/src/{stats,replay}.rs` into the dependency-free `milly-replay`
  crate (ADR-0056); native adapters re-export them. `milly-replay`
  fmt/clippy/3 tests and the full health audit pass.
- **Motion profile crate (`milly-motion`):** the pure UI animation profile
  runtime (`Style`, thread-local active style, duration/travel scaling and
  progress helpers) moved into the dependency-free `milly-motion` crate
  (ADR-0055); `native/src/ui/motion.rs` re-exports it alongside design-token
  timing/easing constants and keeps the test-only setter and token test.
  `milly-motion` fmt/clippy/3 tests, native motion/appearance tests and the
  full health audit pass.
- **Plugin update permission diff:** the pure added/removed permission diff
  (`PERMISSION_IDS`, `added_permissions`, `removed_permissions`) moved from
  `native/src/plugin_update.rs` into `milly-plugin-system::plugin_update`
  with unit tests; the native adapter keeps only localized labels. Plugin
  system tests (2), the native GitHub update test and the full health audit
  pass.
- **Vault theme crate (`milly-theme`):** per-vault theme TOML model,
  path/name rules, Obsidian CSS import, validation over supplied light/dark
  base palettes, atomic save and shared `parse_hex`/WCAG `contrast` helpers
  moved into the pure `milly-theme` crate (ADR-0054). `native/src/vault_theme.rs`
  is a thin adapter for token-derived bases and token application;
  `ui/theme/colors.rs` reuses the shared parse/contrast helpers. `milly-theme`
  fmt/clippy/7 tests, native vault-theme/appearance tests and the full health
  audit pass.
- **Cover rasterizer in `milly-cover`:** pattern preparation, gradient/conic
  sampling, tiling, cell rendering and scanline rasterization moved from
  `native/src/cover/raster` into `milly-cover::raster`; `aquilum_core::threads`
  was replaced by scoped `std` workers capped at two from
  `available_parallelism`. The native `cover/css.rs` adapter was removed and
  `native/src/cover/raster.rs` is the re-export adapter; jobs, motion, caches
  and UI stay native. `milly-cover` fmt/clippy/2 tests, the native
  multithreaded cover render test and the full health audit pass.
- **Cover CSS crate (`milly-cover`):** the cover pattern CSS parser/model
  (calc, colors, gradients, backgrounds, pattern rules), `PATTERN_IDS`,
  embedded `CSS`/`patterns()` and pattern assets moved into the pure
  dependency-free `milly-cover` crate (ADR-0052); `native/src/cover/css.rs`
  re-exports it and raster/motion/jobs/UI stay native. `milly-cover`
  fmt/clippy/2 tests, native `cover` tests (31 passed) and the full health
  audit pass.
- **Regex helpers in `milly-editor`:** shared regex compilation and
  replacement edits (`compile`, `edits`, `changed_edits`) moved from
  `native/src/patterns.rs` into `milly-editor::patterns`, reusing the
  editor crate's existing `regex` dependency. `native/src/patterns.rs` is a
  thin re-export adapter; editor clippy/pattern tests (3), native replace
  tests (4) and the full health audit pass.
- **Reader crate (`milly-reader`):** pure book parsing and reading-flow
  primitives (FB2/EPUB/MOBI/AZW opening with lazy chapter DOMs, XML/HTML DOM,
  minimal ZIP/PalmDOC/CP1251 decoders, EPUB CFI parse/format/resolve/extract,
  neutral flow blocks, Russian/English hyphenation assets and title
  extraction) moved into the pure `milly-reader` crate (ADR-0051).
  `native/src/reader/mod.rs` re-exports it and keeps pages, PDF, quotes,
  sessions and UI; local UTF-16/percent-decode helpers removed the core
  dependency and `roxmltree` left native. `milly-reader` fmt/clippy/4 tests,
  native `reader` tests (43 passed) and the full health audit pass.
- **Secrets crate (`milly-secrets`):** the encrypted app-level secret store
  (versioned authenticated envelope, key derivation, stream encryption, MAC,
  atomic persistence, rollback on write failure, unavailable state) now lives
  in the pure `milly-secrets` crate (ADR-0050), using `atomic-write-file`
  directly instead of `aquilum_core`. `native/src/secrets.rs` keeps only the
  Windows DPAPI / unavailable-backend adapter and re-exports `SecretStore`,
  `FILE` and `KEY_FILE`; `app` opens it via `crate::secrets::open`.
  `milly-secrets` fmt/clippy/3 tests, native `secret` tests and the full
  health audit pass.
- **Keymap crate (`milly-keymap`):** all keyboard shortcuts, scope commands,
  chord matching/labels, layout-independent `shortcut_key`, pointer helpers
  and gesture constants now live in the Masonry-facing `milly-keymap` crate
  (ADR-0049), which depends only on Masonry input types and carries the
  `installed` feature. `native/src/ui/keymap.rs` is a re-export adapter; the
  i18n shortcut-label test stays in native and unused `Platform::is_mac` was
  removed. `milly-keymap` fmt/clippy/8 tests, native `ui::keymap` test, default
  and `installed` feature checks and the full health audit pass.
- **Pure time crate (`milly-time`):** localized calendar names (moved from
  `core/src/text/calendar.rs` and re-exported by core), epoch/clock helpers,
  localized date/time formatting and `{{date}}`/`{{time}}` template
  placeholders now live in the `milly-time` crate (ADR-0048) with an explicit
  `russian` flag and only a `chrono` dependency. `native/src/{dates,placeholders}.rs`
  are thin locale adapters; `milly-time` fmt/clippy/8 tests, core dateformat
  tests, native slash tests and the full health audit pass.
- **Pure IME crate (`milly-ime`):** Android IME synchronization state
  (UTF-16/UTF-8 state mapping, editor mirror, session message handling and
  editor-neutral `Edit`/`ImeEdit`, plus the keyboard/protocol simulation) was
  extracted from `native` into the dependency-free `milly-ime` crate
  (ADR-0047). `native/src/ime_sync.rs` re-exports it and maps `ImeEdit` to
  `masonry::core::Ime`; JNI and host editor integration stay in `native`.
  `milly-ime` fmt/clippy/18 tests, native `ime_sync` and `host::ime` tests and
  the full health audit pass.
- **Pure fling crate (`milly-fling`):** touch/touchpad inertia physics (trail
  sampling and prediction, velocity fitting, spline fling and the Windows
  glide release curve) were extracted from `native` into the dependency-free
  `milly-fling` crate (ADR-0046). `native/src/fling.rs` is a re-export
  adapter; input detection and Direct Manipulation stay in `native`.
  `milly-fling` fmt/clippy/17 tests, native `host::touch` tests and the full
  health audit pass.
- **Pure graph crate (`milly-graph`):** note-graph primitives (snapshot
  decoding, adjacency/spatial-grid queries, camera motion, node metrics, row
  culling and software rasterization) were extracted from `native` into the
  new `milly-graph` crate (ADR-0045). `native/src/graph.rs` keeps only the
  `aquilum-core` snapshot bridge and re-exports; `aquilum-health` classifies
  the crate as pure and scans its sources. `milly-graph` fmt/clippy/tests,
  native graph tests and the full health audit pass.
- **Calm colour themes:** `ui.theme` adds `paper` (warm light) and `dusk`
  (muted dark) palettes patched over the base light/dark tokens (canvas,
  surfaces, sidebar, tabs, dialog, blocks, code, table borders), preserving
  accent recolouring, high contrast and explicit light/dark behaviour; the
  Appearance theme control is a dropdown with six options.
- **What's new dialog:** Settings → System adds a What's new button opening a
  modal with the latest non-empty changelog section embedded at build time,
  localized section titles (Fixed/Changed/Added/...), deferred items removed,
  scrollable markdown and close via Done/header/Escape.
- **Daily notes feed tab:** the rail gains a Daily notes button (hidden while
  the plugin is disabled) that opens a separate Feed tab. It scans the vault
  root for `YYYY-MM-DD*.md` notes, groups them by date newest-first, shows
  localized date headings and body previews, opens a note in a new tab on
  click, and offers Today's note creation through the `daily.open` plugin
  command; an empty state explains the next step. `TabKind::Feed` persists in
  sessions; disabling the plugin closes feed tabs.
- **Closed table cell parity and workspace health (18.12 review):** closed
  table cells respect `editor.indent_guides` like the open cell editor; shared
  caption style, update-button and plugin row/list helpers replace duplicated
  blocks flagged by `aquilum-health`; test-only theme/slot helpers are under
  `#[cfg(test)]`; reader-place sync and loose-note search tests wait for the
  disk queue/expected result instead of racing; full workspace test gates,
  architecture/health checks and visual regression pass.
- **Release performance check (18.12 review):** release build passes and
  benchmarks at 1000×600 stay around 2.65 ms per ordinary frame, 5.6 ms per
  settings scroll frame and 1.9–2.5 ms per panel animation frame; the reported
  slowdown came from the debug executable.
- **Counter clearance and vault accent hint (18.12 review):** the note counter
  reserves `SCROLLBAR_WIDTH` on the right so its text clears the vertical
  scrollbar; Appearance explains when a vault profile overrides the accent
  (`appearance.accent` in `.milly/vault.toml`); the picker's preset palette is
  documented and tested as fixed rather than following the current accent.
- **Unified Plugins section and disabled renderer gating (18.12 review):**
  the settings sidebar has one Plugins item in the general list with a
  Built-in / Third-party segmented switch; third-party keeps Available /
  Advanced tabs, enabled built-in settings pages remain accessible, and the
  legacy `builtin-plugins` key opens the built-in scope. Fenced Math, Mermaid,
  Dataview and Bases blocks no longer render while their built-in plugin is
  disabled; disabled plugin settings stay out of the active registry snapshot.
- **Table header and coordinates toggle (18.12 review):** table row 0 renders
  as a header with the tokenised subtle background and bold cell text (editing
  header cells keeps the bold weight); `editor.table_coordinates` (default on)
  controls the row/column label strips and removes their layout/hit area when
  off, applying live to the open note; print layout stays unchanged.
- **BM25F and tunable setting explanations (18.12 review):** Analysis methods
  and every BM25F parameter row (`k1`, `k3`, `b` title/text, title weight) have
  en/ru descriptions; non-obvious rows (accent `#rrggbb`, MCP port, dictation
  button) are explained too, and the hints are searchable from settings search.
- **Counter/dictation overlap (18.12 review):** the bottom-right word/character
  counter now lifts above the dictation capsule while it is visible, and follows
  dictation state changes without rebuilding the note.
- **Accent swatch/picker sync (18.12 review):** `Swatch` updates from typed and
  previewed hex values, `Changed::OpenColor` uses the field binding rather than
  saved config, and `ColorPicker::new` falls back to the active theme accent.
- **Plugin gating correctness (18.12 review):** third-party Available excludes
  built-ins and hidden `milly.core`; empty state counts only real third-party
  plugins; disabling Speech stops dictation and blocks its capsule, shortcut
  and hidden page; disabling Books closes the reader and blocks book opening
  and hero book controls; disabled plugin pages are filtered from settings
  search and persisted-section reopening.
- **Plugin lists and detail overview:** plugin rows in Built-in plugins and
  Available now use tokenised icon tiles (existing runtime built-ins mapped to
  real icons, source fallbacks otherwise), shared non-interactive status chips
  and inline error text. The plugin detail page starts with an untitled
  overview card (large tile, name, status, description, switch), keeps
  update/rollback/source actions in a separate Actions row, then grouped
  settings and Details from real manifest data. No plugins or settings pages
  were invented; Available/Advanced and all app settings sections remain.
- **Editor display and input options:** Settings -> Editor now exposes line
  numbers (tokenised left gutter), indent guides, inline title, word/character
  counter (bottom-right `ui::note::Counter` overlay, frontmatter excluded),
  YAML properties (Visible / Hidden / Source), double line break (off collapses
  empty Markdown preview lines, on keeps them as paragraph spacing),
  auto-pair brackets and quotes, and spellcheck (system IME hint); settings
  apply live and tests cover schema rows, editor rendering/behavior, note
  display modes and live rebuilds.
- **Test policy:** per-slice compile, targeted tests and `ui::lint` for UI
  changes; full workspace and visual regression are gates at the end of a series
  of slices, before release, or in CI, not per-push steps. `just test-slice
  <crate> <filter>` is the narrow loop; `just test-release` is the full gate.
- **Find a setting shortcut:** `Ctrl/Cmd+,` opens Settings with the search field
  focused from the main window; `Ctrl/Cmd+Shift+,` jumps/refocuses settings
  search, preserving the query and returning compact detail views to the list
  pane. Physical `Code::Comma` normalization keeps both shortcuts working on
  non-Latin layouts; keymap and app search tests cover the flow.
- **Guided empty states and hints:** the no-vault page, empty knowledge-base
  list and empty templates dialog use the shared “What can you do here” panel
  (`search::empty_state_guided`) with concrete examples. Plugin settings add a
  guidance block and `Control::Note` empty notes for the catalog, installed
  plugins, all plugin settings and empty search matches; app/schema tests and
  the refreshed `no-vault` visual references cover it.
- **Settings section intro cards:** every settings section starts with a
  short localized description and up to two contextual quick actions
  (`schema::intro` + `layout::intro_widget`): open folder/create templates,
  refresh/reload plugins, open trash, check updates, export starter theme and
  dictation download/cancel. The new `Action::OpenVaultFolder` opens the
  current knowledge-base folder; plugin detail pages skip the generic card.
  Schema/app tests cover localized descriptions, action state and quick-action
  binding; updated Settings shortcut visual references cover the card layout.
- **Motion audit:** menu items and icon submenus animate hover/current
  highlight, workspace rows fade hover surface, tabs fade hover and close
  controls, dialog lift uses `motion::travel(SPACE_8)`, graph fades/camera
  settle and spinner use motion tokens. `ui::lint::animations_use_motion_tokens`
  rejects raw `Duration::from_*` literals and numeric animation timings or
  distances outside explicit timer/gesture/feedback whitelists; menu highlight
  test covers motion-off immediacy.
- **Settings groups and built-in plugins:** the Settings sidebar now has three
  groups: Settings (application sections), Built-in plugins and Third-party
  plugins. Built-in plugins opens a localized list of user-facing built-in
  plugins (Daily notes, Mermaid, Math, Bases, Dataview, Dictation, Reader) with
  search, state tags, switches and a gear only on enabled plugins with native
  settings pages (Speech → Dictation, Books → Reader). Enabled pages appear in
  the sidebar under Built-in plugins and disappear when the plugin is turned
  off; plugins without settings only have a toggle. The demo Hello plugin is
  removed from the runtime and native dependencies, the internal Milly core
  plugin stays hidden from the list, and the existing Available/Advanced plugin
  catalog stays under Third-party plugins for now.
- **Visual fixes:** app icons are regenerated from the branding SVG with
  transparent rounded corners (`assets/icon-64.png`, `icons/*.png`, multi-size
  `icon.ico`, PNG-based `icon.icns`); the built-in hello plugin no longer
  registers its demo `hello.status` view, so the status bar stays clean; the
  right-panel header wraps its mode buttons inside the space left by the
  window-controls inset instead of clipping the next icon in half.
- **Available plugins and Advanced tab:** the Plugins section opens with two
  tabs (Available / Advanced). Available merges installed plugins and catalog
  entries with state tags (enabled, disabled, error, not installed), search over
  metadata and plugin settings, an inline enable/disable switch on every
  installed row, a Settings button into the detail page, and Install/Update/
  Rollback buttons for catalog packages. Advanced holds GitHub install, catalog
  URL, trust key, signature policy, developer folder, cache and reload controls.
  Detail pages use `Available / name` breadcrumbs, keep the header actions and
  enable switch, group settings without repeated owner/key text or tags, show
  the secret-storage note once per group and move id/source/permissions/health
  into a Details block. Schema, layout (tab strip + row extra actions), app and
  plugin tests cover the flow.
- **Plugin settings subpages (superseded):** the earlier hub/Installed plugins
  subpage pair was folded into the Available/Advanced tabs above.
- **Onboarding removed:** the first-run onboarding card and its persisted
  `OnboardingStep` progress were removed; the new tab always uses the shared
  plain empty state with create/open actions. Unused onboarding locale keys,
  the `--q-onboarding-width` token, UI hooks and tests were deleted, and old
  `interface.json` files still load because unknown fields are ignored.
- **Reading presets and high-contrast profile:** Reading settings start with a
  preset dropdown (Compact / Balanced / Calm / Custom) that writes text size,
  line height and column width while leaving family and weight untouched;
  edited values show Custom. Appearance adds a Standard / High contrast
  segmented row (`ui.contrast`); `ui::theme::Contrast` applies the
  `--q-contrast-*` tokens after accent recolouring and custom vault theme
  overrides, strengthening primary/secondary/muted text, editor/sidebar/tab
  text, icons and borders for light and dark themes. Standard remains the
  default and existing visual references stay unchanged. Tests cover preset
  selection/custom reporting, live reading font updates, schema/search rows,
  contrast ratios, custom-theme high contrast and the settings toggle.
- **Repo housekeeping:** local branches were consolidated into `main`; Craft
  Anything artifacts and duplicate skill instruction wrappers were removed and
  ignored; app icons for Windows, macOS, Linux, Android and the window use
  Milly's brand icon instead of the old Aquilum icon (fixes the stale app icon
  that survived the rebrand).
- **Release identity:** Milly auto-update feed/key is `32odin/Milly` + a Milly
  minisign key with a guard test; release workflow, packaging (`milly`
  executable/package/desktop entry), README/DEVELOPMENT links and Android
  identity (`dev.milly.app`, Milly labels/API authority) are rebranded. Desktop
  startup migrates legacy `com.dmitriy.aquilum-app` (and older quantum) data into
  `dev.milly.app`. Remaining release tasks are tracked in `docs/RELEASE.md`
  (GitHub secrets now verified; tag/release notes, signing, clean-install smoke). First version chosen: `0.4.0`.
- **Trial build and README:** the first local Windows release trial (0.4.0) was
  built from `main` and launched from an isolated English/light demo profile.
  Startup, the Markdown table/tasks note, file tree, tabs and global search were
  smoke-checked; graph, tags and settings were exercised through the same render
  path. No application-code blockers were found. `README.md` and `README.ru.md`
  now present Milly as a concise standalone product with five fresh light-theme
  screenshots in `docs/assets/screenshots/readme/`. Release gate: `cargo test
  --workspace --locked` passed (native 1112 passed, 49 ignored; core 907 passed,
  12 ignored); visual regression passed 78/78.
- **Security guards:** `.gitignore` blocks key/keystore/certificate/env files;
  `aquilum-app/health/tests/secrets.rs` scans the tree for private-key markers
  and forbidden secret filenames and checks required ignore rules; the release
  workflow has a secret preflight job; Android release builds require a
  dedicated release keystore (`ANDROID_KEYSTORE*` + `ANDROID_CERT_SHA256`)
  instead of the debug key; local secret backups live in gitignored
  `.artifacts/release/` with restricted ACL and can be uploaded with
  `aquilum-app/native/scripts/set-release-secrets.ps1`.
- **Architecture contract:** `docs/ARCHITECTURE.md` is the working layer map,
  data-ownership and debt document; `docs/ROADMAP.md` §14C records technical
  answers for questions 8-15. `health/tests/architecture.rs` enforces crate
  dependency direction and source import boundaries, and `just architecture`
  runs it with the unused-dependency check. The full `aquilum-health` audit is
  green after extracting shared helpers for duplicated code; keep it green by
  extracting helpers rather than adding allowlists. `milly-plugin-system` now
  owns headless plugin packages, vault profile/lock/settings/TOML persistence,
  cache, catalog, GitHub installation and the runtime builder (built-ins,
  vault/dev packs, activation, lock drift), with thin native adapters; API v7
  folds the shared renderer fields into `RenderRequest`/`BaseViewRequest`'s
  `RenderContext` (ADR-0042); API v8 adds cancellable `Subscription`s across
  every registrar (ADR-0043). `milly-editor` extraction has pure
  `change`/`history`, the Markdown table engine (including pure widget
  navigation/selection/reorder-gap helpers), the highlight tokenizer,
  Markdown inline spans/marks/reveal rules, Markdown block
  classification/state/items/callouts/frames, and document indexing/checkpoint
  primitives (`Lines`, `Blocks`, `Heights`, `Sparse`, `Fold`, `Checkpoints`,
  `Walker`, `Batcher`), plus outline/list editing, caret text and pairing helpers;
  shared Markdown grammar and embed detection live in `milly-content`.
  `milly-sync` now holds pure sync protocol primitives (remote trait/errors and
  descriptors, retrying HTTP dialect transport, decision table, record/view
  models, SQLite records store, local scan descriptors/path helpers, progress
  and memory models, Dropbox content hashing, full OAuth login/account
  persistence and local HTTP server framing) and `milly-content` owns the
  byte-content abstraction; core keeps provider adapters, filesystem walk/settings
  and the sync worker. `milly-editor` owns pure layout height estimation, window
  geometry, line-range/fold queries with span merging and aligned-slot fill.
  UI-bound presentation extraction started with `milly-editor-ui` (ADR-0044,
  Masonry/Parley `Fonts` metrics); remaining architecture debt is the rest of
  the UI layout/widget portions; the speech engine is deferred by product
  decision.
- **Multi-select tabs:** Ctrl/Cmd-click toggles tabs and Shift-click extends the
  range without changing the active tab. Selected tabs use accent styling; the
  tab menu has Close selected / Close others for document, graph, book and empty
  tabs. Closing a group clears the selection and leaves a surviving neighbour.
- Working branch: `main` targeting `32odin/Milly:main`. Run `git log -1` for the latest commit.

## Done

- **Phase 0:** rebrand to Milly, AGPL-3.0-only, `NOTICE`/`AUTHORS`/`CHANGELOG`, logo,
  app id `dev.milly.app`.
- **W0:** license gate `cargo-deny` (`deny.toml`, `.github/workflows/deny.yml`).
- Cleanup: removed `aquilum-app/native/probes` and stale `scripts/`; docs images moved to
  `docs/assets/{branding,screenshots}`.
- `Workspace.root` is now `enum Root { Empty, Vault, SingleFile }`; `Workspace::open`
  accepts an `open_file` argument to open a standalone `.md` without a vault.
- `native/src/transfer.rs` executes a transfer plan: copy the note + its files
  into a vault, then remove the originals on Move. The plan itself is shared.
- **W1.2:** the transfer plan moved into `core/src/files/transfer.rs`. Both the
  app and MCP `move_note` now use one discovery of referenced files: body embeds
  (`![[...]]`, local `![](...)`) and text frontmatter fields (book path, cover).
  Execution stays separate: the app writes files directly, MCP goes through
  `gate`. This removed the duplicated discovery in `mcp/tools/notes/transfer.rs`
  and made "Move/Copy to vault…" carry a book named in the frontmatter.
- **W1.3:** live preview ↔ source mode. `Ctrl+E` (and the note actions menu)
  shows raw Markdown — frontmatter, markers and all — while keeping the same
  editable text and undo history. Inline code moved to `Ctrl+Shift+E`.
  The mode is remembered per tab in memory; a new tab starts from
  `editor.mode` (`"live"` or `"source"`, default `"live"`).
- **W1.4:** read-only reading view on `Ctrl+Shift+R` (and the note actions
  menu): rendered Markdown, frontmatter hidden, slightly airier type, no caret,
  no typing/paste, but selection, links and media stay live. `Ctrl+E` returns
  to live editing. The mode is remembered per tab; `editor.mode` also accepts
  `"reading"` for new tabs.
- **W1.5:** "Open file…" on `Ctrl+Shift+O` and on the empty tab's button. The
  system dialog accepts `.md`, `.markdown` and `.txt`. Inside a vault the note
  opens as a tab (so "Move to vault…" stays available); with no vault its folder
  becomes `Root::SingleFile`, so attachments and embeds resolve from it.
- **W2.1:** word count in the note bar (`Words: N` / `Слов: N`) updates while
  typing, ignores frontmatter and Markdown markers, and is hidden in focus mode
  and compact layout. The outline panel works for a loose note opened with
  `Root::SingleFile`; covered by a dedicated test.
- **W2.2:** Goto Anything on `Ctrl+P` — a quick file switcher over the current
  scope (folder or vault). Enter opens the file, `Ctrl+Enter` in a new tab;
  typing filters by name and path. The existing `Ctrl+O` search is confirmed to
  index and search a loose note's folder (`Root::SingleFile`) by a test.
- **W2.3:** replace in the note. The find bar gains a "Replace with…" field and
  "Replace" / "Replace all" buttons: `Replace` swaps the active match and moves
  on, `Replace all` rewrites every match as one undoable step.
- **W2.4:** replace across the folder on `Ctrl+H`. The modal has find/replace
  fields, a preview list of matching notes with per-file counts, and Enter
  applies. The open note is replaced through the editor (normal undo); the rest
  are written through `gate::edit` and journaled, so the file undo restores
  them.
- **W2.5:** the links panel follows the note's own folder. Inside a vault that
  stays the scope; a loose note opened as a tab uses its parent folder instead,
  so backlinks/outgoing no longer come back empty because the note sits outside
  the vault root.
- **W2.6:** word count and the outline refresh at most once per 120 ms while
  typing, not on every keystroke. The pending refresh rides the existing
  deadline/tick loop; opening, external changes and mode switches still refresh
  immediately.
- **W2.7:** recent loose files (`Ctrl+R`) — opening a note outside every vault
  remembers it in `interface.json`, and the picker reopens it after a restart.
  Search (`Ctrl+O`) and Goto Anything (`Ctrl+P`) now share `note_scope` with the
  links panel: a loose note is searched/listed inside its own folder, and the
  search dialog title names that folder.
- **Search regex:** the vault search dialog has a `Regex` toggle. It scans saved
  Markdown bodies in the current scope in the background, skips YAML
  frontmatter, defaults to case-insensitive multiline matching with inline flags,
  highlights results and reports invalid patterns.
- **Replace regex:** Replace in folder (`Ctrl+H`) gains the same `Regex` toggle,
  preview counts, capture-group replacement (`$1`, `${name}`) and invalid-pattern
  state. The open note is replaced through the editor as one undo step; other
  files go through the file gate and undo journal.
- **Find regex:** the in-note find bar (`Ctrl+F`) gains the same `Regex` toggle,
  match highlighting and stepping, capture-group replacement, an invalid-pattern
  state in the counter and one-step undo for Replace / Replace all.
- **W3.1:** `api/` (`milly-api`) v0: `PluginId`, `Plugin`/`Host`/`Log`,
  `Subscription`, `Error`, `plugin.toml` parsing with an `api_version` check, and
  a neutral `Scene` display list. The crate depends only on std/serde/toml/
  thiserror; ADR-0002 records the contract and versioning. No host or plugin is
  wired up yet.
- **W3.2:** `kernel/` (`milly-kernel`) with `KernelHost` (log collector) and
  `PluginRegistry`: manifest/api_version validation, id match, duplicate
  rejection, activation in id order, per-plugin errors. The app registers one
  built-in `milly.core` plugin at startup and reports its activation; adr-0001
  layering holds (`native → kernel → api`).
- **W3.3:** ADR-0003 adds `Host::commands`/`Host::vault`, `CommandRegistrar`,
  `CommandResult` and `VaultApi` (root/exists/read/write/create_note) while
  keeping `API_VERSION = 0` (additive). `kernel` gets `CommandRegistry` and
  `KernelVault` over core. The first real plugin, `milly.daily-notes`, adds a
  note-menu command that creates/opens today's note; the app follows the plugin
  scope when tabs change.
- **W3.4:** `plugins/` catalog with the `hello` template crate (api-only,
  manifest + one command), a plugin README, workspace inclusion and one
  registration line in `native/src/plugins.rs`. Health now discovers
  `plugins/*/src` and workspace members dynamically, so a new plugin crate is
  covered by the gates without editing a table.
- **W3.5:** ADR-0004 adds `Host::events`/`Host::settings`, `EventBus` (note
  opened/saved, workspace changed), `SettingsApi` and `Error::Settings`; the
  kernel keeps event/settings registries. Manifest `permissions` are enforced:
  each plugin's rights apply only while its command runs, and `KernelVault`
  requires `vault_read`/`vault_write`. The app emits workspace/note events, and
  the `hello` plugin demonstrates settings.
- **W3.6:** ADR-0005 adds `CommandResult::scene` and a native `PluginView` that
  paints the neutral `Scene` (rects, paths, text, groups with transform/clip)
  without exposing Masonry to plugins. A command returning a scene opens the
  view; Escape or a click closes it. The `hello` plugin has a card command that
  exercises the adapter.
- **W3.7:** ADR-0006 adds `Host::renderers`, `RendererRegistrar::register_block`
  and `RenderRequest`; the kernel keeps a shared `RendererRegistry`. Editor
  fences whose language a plugin registered are drawn as `Drawing`s built from
  the returned `Scene` (new `Item::PaintedText`); the resolver API gained
  `can_render`/`render_block`. `hello` renders a `hello` fence, and PDF export
  uses the same registry.
- **W3.8:** ADR-0007 makes `Scene` text span-based (`TextSpan`, per-span brush)
  and adds `TextMeasure`/`Host::measure_text` (neutral `Approximate` fallback,
  Parley-backed native measurer, `RenderRequest.measure`). New
  `plugins/mermaid` uses upstream `mermaid-rs-renderer` for SVG and an
  SVG→`Scene` adapter (groups/transforms, shapes, text/tspans) registered as the
  `mermaid` block renderer; native Mermaid stays as a fallback. Marker heads,
  gradients, CSS classes and path arcs are documented as deferred.
- **W3.9:** ADR-0008 adds neutral `GlyphRun`/`GlyphFont`/`Glyph` to `Scene`,
  rendered by both the plugin view and block drawings. New `plugins/math`
  parses and lays out RaTeX, maps glyphs to runs and lines/paths to scene items,
  and registers the `math` language (`$$...$$`); KaTeX faces are cached and
  glyph ids come from `skrifa`. Dashes and missing-glyph fallback are deferred.
- **W4.1:** ADR-0009 makes `frontmatter::set` block-aware: replacing or removing
  a key also drops its continuation lines (indented values, block scalars,
  indented and null-indented list items), while comments, blank lines, unknown
  keys, order and the original key spelling (including quotes) survive. UI
  properties and MCP `set_frontmatter` share the fixed core path.
- **W4.2:** ADR-0010 adds `VaultApi::notes` (`NoteEntry`/`NoteField`/
  `FieldValue`, `vault_read` required) and a shared `kernel::scan_notes` over
  markdown files. `BlockNeeds { notes }` + `RenderRequest.notes` let block
  renderers receive scope notes; the registry enables them only for plugins
  with `vault_read`.
- **W4.3:** `plugins/bases` renders ` ```base ` tables from YAML: filters
  (`and`/`or`/`not`, comparisons, `file.hasTag`/`inFolder`/`hasLink`,
  `contains`, `startsWith`/`endsWith`), ordered properties, sort and limit.
  Broken YAML/expressions leave the source visible. Table has no formulas,
  summaries or grouping yet.
- **W4.4:** ADR-0011 adds Date/Link field kinds (ISO dates and `[[wiki]]`
  links; Dataview sees `Value::Date`/`Value::Link`), `Host::dataview` with a
  neutral `DataviewResult`, `BlockNeeds { dataview }` and
  `RenderRequest.dataview`. `plugins/dataview` renders the result through the
  shared `api::table_scene`; the editor keeps the native Dataview grid for
  horizontal scroll, progress bars and `EVERY` refresh until that parity moves
  into Scene.
- **W4.5:** `.base` files open from the file tree as a read-only Bases table in
  a plugin view; no text tab is created. Goto/Search still list notes only.
- **W5.1:** bookmarks (ADR-0012): note actions toggle a bookmark, paths live in
  `interface.json`, renames move the bookmark, and a new `Bookmarks` panel mode
  lists existing bookmarked notes. Hidden `.obsidian/`, conflict copies,
  version history and property round-trip were already covered.
- **W5.2:** ADR-0014 adds `Host::editor` (`EditorQueue` + `note_path`/
  `insert_text`) and `Host::speech` (`active`/`toggle`) with the
  `microphone` permission. `plugins/speech` registers the dictation toggle;
  the existing native engine starts/stops after the command. `hello` gains an
  insert command as the EditorApi example.
- **W5.3:** ADR-0015 adds a Tags panel mode: frontmatter tags counted per note,
  sorted by count/name, nested matching (`book` matches `book/fiction`), and a
  note menu opened next to the clicked tag. Frontmatter and inline `#tags` are
  merged per note from the shared `milly-content` scanner (ADR-0036); the tag
  menu uses the same set.
- **W5.4:** ADR-0016 adds a link hover preview: `Document::link_hover_at` and
  `Resolver::preview` show `Title — first line` for relative/wiki links. Reads
  are capped at 512 KB, cached per note/target, and cleared on core events;
  warnings still take priority in the tooltip.
- **W5.5:** ADR-0017 extends `SpeechApi` with `SpeechAction`
  (Toggle/Pause/Resume), `control`, and `active/paused/ready/source`; native
  applies queued actions after the command. `plugins/speech` gains pause/resume
  and a status command (state, source, model readiness). Streaming partial
  results remain the next speech slice.
- **W5.6:** ADR-0018 adds `SpeechEvent { text, is_final }` and
  `SpeechApi::subscribe` (observation only). The native pipeline emits each
  `Update::Draft`/`Final`; `plugins/speech` counts observed results and reports
  them via a new `speech.stats` command — it never writes text, so insertion is
  not duplicated.
- **W5.7:** ADR-0019 adds `EditorApi::replace_range(range, text)` for plugins
  that own partial text. The kernel `EditorQueue` now carries ordered `TextEdit`
  values (`Insert`/`Replace`); the host clamps offsets to the note and applies the
  replace through the editor's selection (char-boundary safe, undoable).
- **W5.8:** ADR-0020 v0 fixes the view contract: `Host::views`,
  `ViewRegistrar::{register,update}`, `View { id, slot, placement, body }`,
  declarative `ViewBody { Text, Button, Row }` and fixed slots
  (`Overlay/Toolbar/NoteHeader/Statusbar/Panel`). The kernel keeps a
  `ViewRegistry` queryable per slot. Native rendering and hit routing come next.
- **W5.9:** ADR-0020 native slice: the `Statusbar` slot is rendered as a bottom
  strip (`root_ui::statusbar`) using existing widgets for `Text`/`Button`/`Row`;
  the `hello` plugin registers a demo status view. View buttons are drawn as
  labels for now; `ViewEvent` hit routing and the `Overlay` slot are next.
- **W5.10:** ADR-0020 hit routing: `ViewBody::Button` renders a real `TextButton`;
  a click is mapped to a structured `ViewEvent { view, hit, kind }` and dispatched
  to plugin subscribers (`ViewRegistrar::subscribe`/`ViewRegistry::emit`). The
  `hello` status view now has a "Poke" button.
- **W5.11:** ADR-0020 adds the `Overlay` slot: the renderer is generalized to
  `slot_views(slot)` and the overlay is a non-blocking top-aligned layer in the
  workspace `ZStack` (same buttons/hits). Empty by default; the native speech
  capsule already covers the overlay UX.
- **W5.12:** ADR-0021 adds `DocumentApi`: `DocumentInfo { path, title, format,
  pages, position }`, `active()` and a queued `open()`. Native publishes the
  active tab before a plugin command and opens queued documents through the
  normal `open_at` path; reader progress feeds `position`. The new `books`
  plugin reports the active note/book (`books.info`) and supported formats
  (`books.formats`).
- **W6.1:** ADR-0022 makes themes and plugins vault-scoped. `<vault>/.milly/vault.toml`
  selects `appearance.theme/accent` and `plugins.enabled/disabled`; `.milly` is
  hidden from the tree/search. Opening or switching a vault reloads the profile
  and rebuilds the plugin host, so home and work vaults do not leak commands,
  views or subscriptions. The profile carries only portable values; device-local
  state stays in app data. Custom theme files and `.obsidian` import are next.
- **W6.2:** the watcher now delivers `.milly/vault.toml` even though the folder is
  hidden; a Syncthing write reloads the profile live (theme + plugin set) without
  restarting. Malformed profiles keep the previous set and report the error.
  [`BASES.md`](BASES.md) records how Bases v1 works as the baseline for ADR-0023.
- **W6.3:** a base can declare `requires` (string or `{ id, version }`). Renderers
  receive the active plugin ids for the vault and a missing dependency draws an
  explicit notice instead of a potentially different table. Version-range checks
  and `plugins.lock` are still to come.
- **W6.4:** ADR-0023 base view registry: `views[].type` dispatches to a plugin
  (`BaseViewRegistrar`/`BaseViewLookup`) with the built-in `table` fallback; an
  unknown type shows an explicit notice. `plugins/hello` registers a demo view.
- **W6.5:** ADR-0024 fixes the plugin source model: built-in catalog shipped with
  the app, portable vault packs in `.milly/plugins`, and an optional signed
  server catalog. A vault pack travels with Syncthing; built-in ids are reserved;
  `plugins.lock` pins version/source/hash; third-party runtime is Lua/declarative,
  not native dylibs or Obsidian JS.
- **W6.6:** `.milly/plugins.lock` is read on install/switch and compared with the
  active `(id, version)` pairs; missing plugins and version drift are reported.
  Lock changes are watched live. Signature/hash verification lands with the
  server catalog.
- **W6.7:** custom vault themes: `.milly/themes/<name>/theme.toml` with `mode` and
  curated colour tokens. `theme = "<name>"` in `vault.toml`; missing/unsafe files
  fall back to built-ins. Theme files are watched live. See
  [`VAULT-PROFILE.md`](VAULT-PROFILE.md).
- **W7.1:** sandboxed Lua packs: `<vault>/.milly/plugins/<id>/manifest.toml` +
  `main.lua` are discovered after built-ins and filtered by the vault profile.
  `milly.command` registers commands; callbacks receive `ctx.note_path`/
  `ctx.document` and return `message/open/insert/replace`. The safe Lua subset,
  16 MB memory limit and manifest version check are in place; server signatures,
  settings/views/events and an instruction watchdog are next. See
  [`LUA-PLUGINS.md`](LUA-PLUGINS.md).
- **W7.2:** Lua API adds `milly.setting` (string/number/bool defaults, exposed as
  `ctx.settings`) and static `milly.view` bodies (`text`/`button`/`row`, all
  slots). The Lua hook enforces a wall-clock budget (250 ms activation, 150 ms
  per command) every 100k instructions, so a runaway script becomes an error
  instead of freezing the UI.
- **W7.3:** Lua API adds observation-only `milly.event` (`note_opened`,
  `note_saved`, `workspace_changed`; event `kind`/`path`) and
  `milly.base_view(kind, fn)`. Base views receive `kind`, YAML `body`, width/font
  size, notes (`path/title/fields`) and active plugin ids; they return
  `title`/`text`/`lines` which the host turns into a `Scene`. Arbitrary shapes and
  host-mutating events are next.
- **W7.4:** server catalog installer: JSON catalog/package, HTTPS download,
  SHA-256 verification, id/manifest/version/api checks, atomic install into
  `.milly/plugins/<id>` and an upsert into `.milly/plugins.lock`
  (`source = "server"`). Built-in ids are rejected. See
  [`PLUGIN-CATALOG.md`](PLUGIN-CATALOG.md).
- **W7.5:** catalog signatures: an entry may carry a detached minisign signature
  over the raw package bytes, checked against a local `CatalogTrust` public key.
  `require_signature` rejects unsigned packs; a signed pack with no trust key is
  rejected. The production key/settings field and catalog UI remain.
- **W7.6:** read-only Obsidian theme import: if a vault selects a custom theme
  that has no `.milly/themes/<name>/theme.toml`, Milly reads
  `.obsidian/themes/<name>/theme.css` and maps the common background/text/accent/
  border variables. `.theme-dark`/`.theme-light` selects the mode; `var(...)` and
  unsupported values are ignored. `.obsidian` is never written.
- **W7.7:** a global **Plugins** settings section stores the catalog URL, trusted
  minisign key and `require_signature` (on by default). These feed
  `CatalogTrust`.
- **W7.8:** catalog browser in settings: **Refresh catalog** fetches JSON in a
  background job; entries show name/id/version/description with **Install**
  buttons, installed packs are disabled, install runs in the background with
  hash/signature checks, then the plugin host and settings are refreshed.
- **W7.9:** Lua Scene API: command results and base views accept a `scene`
  list (`rect`/`text`/`line`, hex or token colours), commands can push
  `view_update`, and `milly.block(language, fn)` registers a fenced-block
  renderer with `language/body/width/font_size/notes/plugins` context.
- **W7.10:** HTML export: note actions now have **Export to HTML**. The note body
  (frontmatter stripped) is converted with pulldown-cmark (tables,
  strikethrough, task lists, footnotes) into a standalone page with the current
  theme colours, safe title escaping and print-friendly CSS.
- **W7.11:** catalog updates: the installed version is read from
  `.milly/plugins/<id>/manifest.toml`; the row shows **Install**, **Update**
  (when the catalog has a different version) or a disabled **Installed**
  (same version).
- **W7.12:** DOCX export: note actions have **Export to DOCX**. A standalone OOXML
  package is generated (content types, rels, document, styles) with headings,
  bullet lines, code blocks and escaped text. Tables, images and hyperlinks are
  not mapped yet.
- **W7.13:** standalone HTML embeds local images found next to the note, in
  `attachments/` or the vault root as `data:` URIs (png/jpeg/gif/webp/svg/bmp,
  capped at 10 MB). Remote and existing data URIs are left untouched.
- **W7.14:** DOCX maps Markdown pipe tables to Word tables with borders and
  preserves cell text (escaped).
- **W7.15:** DOCX hyperlinks: inline `[label](url)` becomes a Word hyperlink with
  an external relationship (`TargetMode="External"`).
- **W7.16:** DOCX images: inline `![alt](path)` resolves local png/jpeg/gif/webp/
  bmp files, adds them under `word/media`, creates image relationships and emits
  a drawing (max width 600 px). Missing/unsupported images fall back to alt text.
- **W7.17:** figure captions: alt text is the caption; size/alignment/crop tokens
  are still parsed out. Captioned images are auto-numbered in document order,
  rendered under the image in the editor/PDF, as a DOCX caption line and as an
  HTML `<figure>/<figcaption>`. Numbers are never written into the note. See
  [`IMAGES.md`](IMAGES.md).
- **W7.18:** `milly-content` extracted: image parsing/formatting, caption/parameter
  split and the per-document `Figures` counter are shared by the editor and
  export. Native media delegates to it; `milly-content` has its own tests.
- **W7.19:** agent/quality ergonomics: `docs/INDEX`, `COOKBOOK`, `NEXT`,
  `ARCHITECTURE`, `TESTING`; `justfile`; workspace dependencies/lints; clippy CI
  for `milly-api` + all plugins. This cuts the default context and avoids running
  the 90-second settings suite for unrelated changes.
- **W7.20:** `PluginRuntime` builder in `native/src/plugins.rs`: built-ins + vault
  Lua packs + activation + active ids + `plugins.lock` drift are one function.
  `App::install_plugins` only swaps the result. `milly-content` extraction is
  covered by its own tests; test tiers/fixtures are in `docs/TESTING.md`.
- **W7.21:** `milly-export` extracted: pure HTML/DOCX rendering, figure captions,
  local image embedding, OOXML tables/links/images. Native `export.rs` is now
  only dialogs/jobs/splash/PDF. Export tests live in `milly-export` and run in
  milliseconds.
- **W7.22:** ADR-0025 design for `RenderContext` + typed ids; `Plugin::deactivate`
  (default no-op) is implemented and called by `PluginRegistry::deactivate`
  before the runtime is replaced. Migration is additive first; API_VERSION bumps
  only when fields are removed.
- **W7.23:** additive `RenderContext` with `RenderRequest::context()`/
  `BaseViewRequest::context()`, and `CommandId`/`ViewId`/`SettingKey`/
  `BaseViewKind` newtypes. Call-site migration is next; existing fields stay for
  compatibility.
- **W7.24:** ADR-0026 accepts **one window = one vault**, multiple desktop windows.
  `Session` now stores a real `window_id` (default `main`) instead of a hard-coded
  constant, so the future window manager will not collide sessions.
- **W7.25:** `WindowHost` extracted: all per-window state/methods (`App`, window,
  root, renderer, input/IME, accessibility, window state, plugin/runtime state)
  live there; `Host` is a thin process shell implementing `ApplicationHandler`.
- **W7.26:** multi-window is live for desktop. `Host` keeps a
  `HashMap<WindowId, WindowHost>`, dispatches events by `WindowId`, sizes geometry
  per window (`window-state-<id>.json`) and exits only with the last window.
  `Workspace::attach` puts every window on one shared `Core`; `EventHub`
  broadcasts core events to each window; the file watcher watches several vaults
  at once. The base menu has **Open in a new window** (focused window wins if the
  vault is already open).
- **W7.27:** the instance IPC now carries the second launch's vault and note
  (`instance.port` greeting + JSON). The running process focuses that vault's
  window, opens a new window for another vault, and opens the requested note;
  a plain second launch still just raises the first window. Sync follows the
  focused window; per-window theme scoping is the remaining slice.
- **W7.28:** theme reads are scoped per window: `theme::with_scope` sets a
  thread-local theme/dark pair while the host dispatches a window's events,
  layout and paint; `publish` keeps an active scope in sync. Each `App` stores its
  resolved theme after applying its appearance. Two vaults with different themes
  now paint in their own colours. Fonts/language stay global and are re-applied
  on focus.
- **W7.29:** window affordances: `Ctrl/Cmd+Shift+N` opens the vault chooser;
  dropping a folder that is a vault (`.milly`, `.obsidian` or already known) on a
  window opens it in its own window; other dropped files still become attachments.
  Panel layout and zoom are now per window (`interface.json` for the first,
  `interface-<id>.json` for the rest), so one window can no longer overwrite the
  other's sidebar/zoom by saving a stale copy.
- **W7.30:** figure labels and cross-references. `milly-content` parses a
  `{#fig:name}` token out of the caption (`ImageSpec::label`), round-trips it
  through the editor, and exposes `FigureIndex` to number captioned images
  (skipping fenced code) and replace `[[#fig:name]]` with the localized
  "Рис. N" / "Figure N". HTML and DOCX exports use the same index, so captions
  and references stay in sync after reordering. Editor/PDF still show the
  reference literally; that is the next slice.
- **W7.31:** editor/print figure references. `Document` caches a `FigureIndex`
  for the whole note (invalidated on edit) and `text::build` prelays a "Рис. N" /
  "Figure N" layout for each `[[#fig:name]]` on the line; `style_spans` replaces
  the hidden source with an inline box. Selecting the reference reveals the raw
  source, so caret mapping is unchanged. PDF print uses the same layout.
- **W7.32:** figure list: `FigureIndex::entries()` keeps number/caption/label in
  document order. HTML/DOCX append a localized "Figures" / "Список рисунков"
  section with numbered captions; HTML gives labeled figures `id="fig-name"`
  anchors and links the list to them. `milly-export` now takes one `Labels`
  bundle (caption, reference, figures) instead of separate callbacks.
- **W7.33:** in-app figure panel. `Mode::Figures` reads the active note text
  (including unsaved edits), lists captions with numbers and jumps to the image
  line. Refreshes when the note text settles after typing. Adds the Figures mode
  button, title/empty strings, and a panel test.
- **W7.34:** clicking a `[[#fig:name]]` reference in the editor now jumps to the
  labeled figure line (same-note anchors only); other heading anchors keep the
  old behaviour.
- **W7.35:** `RenderRequest` and `BaseViewRequest` gained accessors
  (`width()`, `font_size()`, `measure()`, `notes()`, `plugins()`, `dataview()`,
  `base_views()`) and the kernel plus built-in plugins now use them instead of
  reading the fields. Fields stay for source compatibility; removing them is the
  API-versioned slice.
- **W7.36:** host registries use typed keys internally: commands by `CommandId`,
  views by `ViewId`, settings by `SettingKey`, base view kinds by `BaseViewKind`.
  Public specs/manifests stay strings, so no API-version bump; the kernel/UI
  convert at the boundary.
- **W7.37:** public specs expose typed ids without changing their fields:
  `CommandSpec::command_id`, `KeybindingSpec::command_id`, `ViewSpec::view_id`/
  `kind_id`, `View::view_id`, `ViewEvent::view_id`, `SettingSpec::setting_key`,
  `BaseViewRequest::kind_id`. The kernel registries use them instead of ad-hoc
  `CommandId::from(...)` calls.
- **W7.38:** API v1 (ADR-0027). Public specs use typed ids: `CommandSpec.id`,
  `ViewSpec.id`/`kind`, `View.id`, `ViewEvent.view`, `SettingSpec.key`, and
  `BaseViewRequest.kind`; base-view registration/lookup and view updates take
  typed ids. TOML serde treats ids as transparent strings, Lua packs keep string
  calls, and `api_version = 0` manifests still load. Rust plugins must recompile
  against API v1.
- **W7.39:** reading polish: Space / Shift+Space page the note in reading mode
  (readonly) without typing; hovering a `[[#fig:name]]` reference shows the
  numbered caption ("Рис. N. …" / "Figure N. …") instead of the raw anchor.
- **W7.40:** dedicated reading typography. `AppConfig.reading` stores font family,
  weight, size, line height and column width; `theme::reading_font_settings` is
  set from it, `style::reading_text` and the note column use that font in Reading
  mode while the editor keeps `config.editor`. Adds a Reading settings section
  and re-styles when those values change.
- **W7.41:** reading progress in the note bar: `ScrollArea::fraction()` reports
  how far the viewport is through the note (0-100%, a note that fits is 100%);
  the caption updates on scroll, page keys and Space paging.
- **W7.42:** reading progress is optional: `config.reading.showProgress`
  (default on) adds a switch in Reading settings. Turning it off rebuilds the note
  bar without the percentage; turning it on restores it. The note keeps its
  scroll position while the bar is rebuilt.
- **W7.43:** catalog safety: downloaded packages are cached app-wide
  (`plugin-cache/<id>/<version>/`, two versions per plugin, SHA-256 + signature
  metadata); catalog rows offer **Roll back** to a cached version after
  confirmation, and a **Package cache** row shows count/size with **Clear
  cache**. The vault still holds only the active pack; rollback rewrites it and
  pins `plugins.lock`.
- **W7.44:** `Ctrl/Cmd+Shift+W` asks the host to close the current window
  (`WindowCommand::Close`), matching the titlebar button; `Ctrl/Cmd+Shift+N`
  still opens the vault chooser.
- **W7.45:** Lua scenes can draw `path` items: `move`, `line`, `quad`, `cubic`
  and `close` segments with optional fill, stroke and width. The host converts
  them to `SceneItem::Path`, so plugins can draw charts and custom shapes.
- **W7.46:** Lua scenes support `group`: translation/scale (or a 6-number
  matrix), optional clip and nested items, converted to `SceneItem::Group`.
- **W7.47:** catalog polish: an installing/rolling-back row disables its buttons and
  shows a spinning indicator; a row named in the error shows a failed indicator;
  installed/rolled-back status text uses the success tone.
- **W7.48:** Lua scenes can draw `image` items (pack-relative files or `data:`
  URIs) and raw `glyphs` runs using a font inside the pack. Plugin views and
  fenced-block scenes fit and centre images, so Mermaid SVG images now render.
- **W7.49:** window switcher: the host publishes a process-wide window list and
  every app sees the vault labels. The titlebar **Windows** menu lists open
  windows with a checkmark on the current one, ``Ctrl/Cmd+` `` cycles forward and
  ``Ctrl/Cmd+Shift+` `` backward (physical key, so it works on any layout), and a
  switched-to window is restored when minimized. The button hides on a phone.
- **W7.50:** mutating events (ADR-0028): event handlers can return `message`,
  `open`, `insert`, `replace` and `view_update`; the host applies them through
  the existing editor/document/view queues. Note edits require `vault_write`,
  `note_saved` edits suppress their own follow-up save event, and Lua `replace`
  uses `stop` (with `["end"]` accepted for older scripts). Native reports event
  messages and flushes startup actions after the root exists.
- **W7.51:** persistent plugin settings (ADR-0029): `SettingsRegistry` keeps
  specs, owners and saved values; the vault file `.milly/plugin-settings.json`
  is seeded before activation and written only after a real change. Settings →
  Plugins gains a **Plugin settings** block with text, number and switch rows
  (text `plugin · key` description), and `Setter::Plugin` verifies the owner.
- **W7.52:** plugin hub: Settings → Plugins lists every built-in and vault pack
  (source, version, enabled state and load errors) and opens one detail page with
  permissions, repo/folder link, settings, update/rollback and an enable switch.
  The switch writes `.milly/vault.toml` atomically and rebuilds the plugin host.
  **All plugin settings** is one flat, live-searchable list by title, key, plugin
  name or description; the catalog and cache rows stay as they were.
- **W7.53:** richer declarative settings (ADR-0030, API v2): `SettingSpec` and
  Lua `milly.setting(key, title, default, options)` gain optional description,
  group, order, choice dropdown, number min/max, `show_if` and field validation.
  Values stay text/number/bool; hosts reject invalid writes and show the field
  error. Settings → Plugins groups/describes settings and searches by description
  and group; old 3-argument calls and api_version 0/1 manifests still load.
- **W7.54:** secret storage (ADR-0031, API v3): `SettingSpec.secret` /
  Lua `secret = true` keeps a text setting in the app-level encrypted secret
  store (`<data-dir>/secrets.json`, Windows DPAPI-protected key) instead of the
  vault; `.milly/plugin-settings.json` stores only `secret:<key>`. Plugins read
  values by name through `ctx.secrets`/`ctx.settings`; the UI uses a masked
  field with Save/Clear and shows an explicit warning when no secure key
  backend is available.
- **W7.55:** package format v2 (ADR-0032, API v4): `.millypack` ZIP archives
  carry `manifest.toml`, `main.lua`, `assets/**` and optional
  `signature.minisig`/`checksums.toml`; the installer validates archive paths
  and size, stages the whole pack and swaps it atomically, and legacy JSON
  packages still install. The cache stores raw archive bytes, so rollback
  restores assets. Manifest metadata adds optional `author`, `repo` (legacy
  `repository` alias), `homepage` and `funding_url`; embedded metadata is
  preserved but is not used for trust.
- **W7.56:** GitHub release source (ADR-0033): Settings → Plugins accepts
  `owner/repo` or a GitHub URL, lets the user confirm the newest compatible
  release and select among several `.millypack` assets, and shows manifest,
  permissions, SHA-256 and signature status. Unsigned/unverified packages warn;
  invalid signatures and changed assets are rejected. A masked app-level token
  (`milly.github.token`) supports private repositories. Release/commit JSON responses
  use ETag caching and package artifacts reuse the rollback cache. The plugin
  page shows GitHub provenance and offers explicit update checks and rollback;
  `plugins.lock` stores `source = "github"` with repo, tag and commit.
- **Bases requirement versions (API v6, ADR-0041):** render requests and Lua
  contexts expose active plugin versions (`ActivePlugin`, `ctx.plugin_versions`);
  Bases `requires` checks version constraints (`>=0.2,<0.3`, comparators, exact,
  `^`, `~`, `*`) and reports missing, incompatible or invalid requirements
  explicitly. `plugins.lock` drift compares only plugins that actually activated.
- **W1.1:** "Move to vault…" / "Copy to vault…" in the note actions menu. Shown
  only for notes opened from outside every known vault. Picks the vault and a
  folder inside it, transfers in the background, then switches to that vault and
  opens the note. Attachments go to `<vault>/attachments`; path links become
  relative to the new note folder (`../attachments/pic.png`). Files are copied
  first and the originals are removed only after the note is written, so a
  failure never leaves broken links. Errors open an in-app dialog with
  "Try again" (re-picks the vault and folder).

## Next steps (in order)

1. **Multi-window (ADR-0026):** window map, shared core/event fan-out, per-window
   state geometry, focus-existing, "Open in a new window", instance-IPC vault/note
   requests, scoped per-window themes, new/close window shortcuts, vault
   drag-and-drop, per-window panel layout and the window switcher menu are done.
2. Figure labels/cross-references: parsing, numbering, HTML/DOCX, editor/print
   substitution, the exported figure list and the in-app Figures panel are done.
3. Reading polish: paging, hover previews, dedicated typography and optional
   scroll progress are done; annotations are intentionally deferred.
4. Plugin platform: paths, groups, images and glyphs are done, and events can
   return host actions (ADR-0028); persistent settings (ADR-0029), the plugin
   hub with all-settings search, richer declarative settings (ADR-0030),
   secret storage (ADR-0031), package format v2 (ADR-0032), the GitHub
   release source (ADR-0033) and active plugin versions for Bases requirements
   (ADR-0041, API v6) are done.
5. **Plugin platform expansion** - ordered plan in
   [`PLUGIN-ROADMAP.md`](PLUGIN-ROADMAP.md): W7.57 update preview and
   plugin transparency, W7.58 Lua hot reload/dev source, W7.59 safe extension
   points. The catalog track (delta updates, production trust key) stays after
   or alongside it.
   [`VAULT-PROFILE.md`](VAULT-PROFILE.md), [`LUA-PLUGINS.md`](LUA-PLUGINS.md),
   [`PLUGIN-CATALOG.md`](PLUGIN-CATALOG.md), [`PLUGIN-ROADMAP.md`](PLUGIN-ROADMAP.md)
   and [`BASES.md`](BASES.md) are the current references.
3. Later plugin slices: document events/renderers, the remaining view slots
   (`NoteHeader`/`Toolbar`/`Panel`), then the Lua/Rust SDK scripting layer.

## How to continue (from any machine)

```bash
git clone https://github.com/32odin/Milly.git   # or: git pull
cd Milly/aquilum-app
cargo check
cargo test -p aquilum-native
cargo test -p milly-api
```

Prerequisites: Rust (stable, MSVC toolchain), Visual Studio Build Tools (C++),
Git. See `DEVELOPMENT.md`.

## Conventions

- New code comments: **English**. Do not translate the existing Russian comments.
- "No mass moves", "no vendor patches" — see `AGENTS.md` and `docs/adr/ADR-0001-architecture.md`.
- The full plan lives in `docs/ROADMAP.md`.

## Known notes

- On a machine with a fresh stable toolchain, `cargo fmt --check` and
  `cargo clippy -D warnings` report pre-existing upstream code (the checkout is
  not rustfmt-clean, and newer clippy adds lints the upstream never had). Fixing
  that is a separate chore slice; it must not touch `native/vendor/*`.
- Git: `origin` = the fork, `upstream` = Aquilum. Editing `.github/workflows` needs a
  token with the `workflow` scope.
