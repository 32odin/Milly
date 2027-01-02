# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

> **Sync note (22.12.2026):** `main` history was rewritten to split E2 into
> `1cfa643c..e3846f01` (old tip `540040d9` / E2 `04f90aac`). A checkout that
> still has the old history must run `git fetch origin` and then
> `git reset --hard origin/main` before continuing.

## Next tasks (handoff)

- [x] **Document and gate vendored forks with an allowlist (03.01.2027):**
  added `docs/VENDOR.md` describing every crate under `native/vendor/`
  (upstream/revision, version, license, reason/consumer and patch-rule
  boundary) and `health/tests/vendor.rs`, which fails on any unlisted vendor
  directory, missing/undocumented allowlist entry, or manifest reference to an
  unlisted/missing vendor path. `docs/INDEX.md` links the new guide and test.
  Tests: `aquilum-health --test vendor`; architecture/dead_code/duplicates
  remain green.
- [x] **Formalize event origins, causes and deferred plugin effects (03.01.2027):**
  bumped the plugin API to v19 (`ADR-0076`): `Event` now carries
  `origin: EventOrigin::{App,Watcher,Plugin}` and a `cause: EventCause` chain;
  the kernel collects all handler results before applying any, rejects
  re-entrant emits, and drops follow-ups whose cause chain repeats
  `(kind, path)` or reaches depth 8 with a warning. Native queues follow-up
  events, applies handler actions after dispatch, carries causal parents
  through async document opens and the next plugin-triggered save, and removes
  `quiet_save_event`. Lua events expose `origin`/`cause`; git manifest bumped
  to 19. Tests: API 27, kernel event 13 (origin/cause, cycle/depth,
  re-entrant guard, Lua metadata), native event insert/save-loop/open-cascade
  1 each, workspace events 1, feed 8.
- [x] **Extract built-in plugin registry into `milly-builtins` (03.01.2027):**
  added the `milly-builtins` crate owning `milly.core`/`milly.daily-notes`/
  `milly.vim`, all built-in manifests, profile-filtered registration and the
  runtime builder; each plugin crate is an optional feature (all enabled by
  default) so heavy plugins such as `math` can be left out at compile time.
  `native/src/plugins.rs` is now a thin adapter that re-exports plugin-system
  types and supplies the native text measure; native no longer depends directly
  on `math`, `dataview`, `speech` or `books`. The architecture health table
  classifies the new layer and the pure-layer test covers `builtins/`.
  Tests: `milly-builtins` 3 (folder normalization, feature-driven manifest
  list, profile filtering), `--no-default-features` check, native builtin
  activation 1, feed 8, daily-notes settings 1, health architecture/dead_code/
  duplicates green.
- [x] **One vault file classifier for tree, search, Goto and attachments (03.01.2027):**
  added `aquilum_core::files::vault::{FileClass, VaultFiles}` as the single
  format classifier and walk layer; the vault tree, Go-to Anything, markdown
  search/wiki walks, attachment index and watcher now share it. Media extension
  lists (`MEDIA_EXTENSIONS`, `VIDEO_EXTENSIONS`, `is_media`) live in
  `milly_content::media`; the tree no longer carries its own attachment/text
  whitelist and the attachment watcher invalidates only for non-markdown paths.
  Tests: `milly-content` media 4, `files::vault` 2 (class matrix and shared
  visible/markdown/attachment set), `workspace_filters_and_sorts_entries`,
  watcher 21, attachments 6, native Goto 5, tree files 9, `aquilum-health`
  architecture/dead_code/duplicates green.
- [x] **Green health gates and explicit DAG check (03.01.2027):** removed the
  unused `VIEW_EXTENSIONS` constant (now enforced by `milly_content::media::view`)
  and refactored all 17 copied-code findings in the preview mount path, root
  mounting, window creation, source-shape drawing and Mermaid Next painting
  helpers (`Canvas::source_box_at`/`source_circle`/`source_label`/`source_line_at`,
  `source_group`, `source_node_card`, `source_edge`, `finish_diagram`).
  `aquilum-health` now also checks the workspace dependency graph for cycles.
  Tests: `aquilum-health` architecture 3, crutches 2, dead_code 2,
  dependencies 1, duplicates 1, secrets 1; native Mermaid UI 66 green.
- [x] **Share vault extensions, safe lock fallback and visible state errors (03.01.2027):**
  book/viewable extension lists now live in `milly_content::media` and are reused
  by the vault tree, book reader and previews; an unavailable `TEMP` falls back
  to app-data `write-locks` first and only then to a hidden folder beside the
  target; background state-save failures are drained on the next UI tick and
  shown via `error.saveStateFailed`; both Architecture canvases are re-aligned
  on a shared grid with edges/labels verified not to cross nodes, and the
  Architecture note Mermaid diagrams drop raw `<br/>` labels, shorten nodes
  and keep groups/edges within a narrow editor column. Tests:
  `milly-content` media 3, `files::write_lock` 4, state-file queue test,
  localized i18n key, `workspace_filters_and_sort_entries`.
- [x] **Polish vault navigation, lock files and Base group headings (03.01.2027):**
  formula groups in Bases now render as `value (count)` without leaking the
  internal `formula.*` key (table and list); Goto Anything lists every visible
  vault file through `visible_files`, matching the tree; write locks are
  hashed into 256 bounded shards and fall back to a hidden `.milly-write-locks`
  folder beside the target when `TEMP` is unavailable; plugin file save errors
  use the localized `error.saveFailedFile` message; the stale Mermaid note
  wording in `vault_test/00 Начало.md` is fixed and `Карта системы.canvas` is
  re-laid out in a compact readable grid. Tests: `milly-plugin-bases` 44,
  `files::write_lock` 3, `workspace_filters_and_sorts_entries`,
  `goto_anything_lists_viewable_vault_files`, i18n localized error key.
- [x] **Complete the visible vault file whitelist (03.01.2027):** the file tree
  now recognizes the `.markdown` alias as a note (displayed without the
  extension) and lists the book formats `azw`/`prc` alongside `pdf`, `epub`,
  `mobi`, `azw3`, `fb2`, `txt`, media, `.base` and `.canvas`. Hidden/service
  folders such as `.milly` stay hidden. Tests:
  `workspace_filters_and_sorts_entries`,
  `base_and_canvas_files_are_listed_in_the_tree_and_open_as_previews`.
- [x] **Show `.base` and `.canvas` files in the file tree (03.01.2027):**
  `read_directory_impl` now lists plugin-rendered vault formats alongside
  Markdown notes and attachments, so `Bases/`, `Canvas/` and
  `Architecture/*.base`/`*.canvas` are visible in the sidebar and open as
  editor-area preview tabs from the tree. Tests:
  `workspace_filters_and_sorts_entries`,
  `base_and_canvas_files_are_listed_in_the_tree_and_open_as_previews`.
- [x] **Settings compact header and plugin gear sidebar cursor (02.01.2027):**
  the wide Settings header is split along the two panes and uses compact 4px
  vertical padding (40px tall on desktop): the sidebar header carries
  `Настройки` within the navigation column while the detail header shows the
  current page title (scope name for plugin lists, plugin name for plugin
  pages) and the close button within the detail column; both header parts drag
  the window. Pressing the Settings gear on a plugin list row moves the active
  cursor to the plugin's entry in the sidebar plugin card and scrolls it into
  view (the Built-in/Third-party scope row deactivates while a plugin page is
  open), instead of drilling deeper inside the list section; the detail scroll
  resets to the top. Tests:
  `builtin_daily_notes_settings_open_from_the_builtin_list`,
  `wide_settings_keep_both_columns`, `dialogs::settings` 29, plugins 57,
  `ui::lint` 5 green.
- [x] **Remove duplicate plugin scope tabs (02.01.2027):** the Plugins pages no
  longer show the Built-in / Third-party segmented switch above content because
  the Settings navigation rows already choose the scope (`Setter::PluginScope`
  removed). The third-party page keeps Available / Advanced tabs; the built-in
  page has no top tabs. Tests: `the_plugins_section_switches_between_builtin_and_third_party`,
  `a_plugin_settings_gear_sits_left_of_an_unmoving_switch`, `ui::lint` green.
- [x] **Settings plugin groups follow enable/disable live (02.01.2027):**
  built-in/third-party plugin nav cards list enabled installed plugins only;
  toggling a plugin updates its row immediately (disabled disappears, enabled
  returns) through the settings reload. Tests: `ui::settings` 3 and
  `settings_navigation_plugin_cards_open_scopes_and_plugin_details` cover the
  toggle round-trip.
- [x] **Settings plugin menu structure (02.01.2027):** Settings navigation now
  mirrors the reference screens: uppercase section captions over rounded
  `CARD` groups with divider-separated rows and trailing chevrons. The main
  **Settings** card ends with **Built-in plugins** and **Third-party plugins**
  rows opening the unified Plugins section in the matching scope
  (`Section::ThirdPartyPlugins` + existing `BuiltinPlugins`); separate
  **Built-in plugins** and **Third-party plugins** cards list every installed
  plugin except the internal core, each opening its plugin detail page. Search
  skips the two list rows; saved sections keep opening. Tests: `ui::settings`
  tests 3, schema tests 44, dialogs settings/search 29, new
  `settings_navigation_plugin_cards_open_scopes_and_plugin_details`,
  `ui::lint` 5 green.
- [x] **Preview-tab polish 2 (02.01.2027):** embedded video previews expose the
  player controls in the editor area; the expand button opens the full-window
  player and closing it returns focus to the editor preview (so Escape closes
  the preview tab). Tests: `notes::videos` 3 green.
- [x] **Preview-tab polish (02.01.2027):** embedded image previews focus when
  shown so Escape closes the preview tab, support wheel zoom around the pointer
  (0.25×–8×), drag pan and double-click reset; preview tabs follow renames,
  close on deletion, reopen from the closed-tab stack, and close automatically
  when their owning `.base`/`.canvas` plugin is disabled. Tests: viewer zoom/
  pan test, tabs preview test, canvas-disable preview test, `tree_files` 8,
  `ui::lint` 5 green.
- [x] **Non-Markdown files open in editor-area preview tabs (02.01.2027):**
  images/videos, `.base` queries and `.canvas` boards now open as regular tabs
  in the editor area (`Content::Preview`, new `Page::Preview` slot) instead of
  full-window Viewer/PluginView modal layers. The embedded `Viewer` renders on
  the editor background without close-on-click; embedded `PluginView` keeps
  canvas/base hit routing and live reload. Sidebar/tabs stay visible and the
  next vault file can be selected right after previewing, replacing the tab
  (or opening a new one with modifier). Escape/Back closes preview tabs.
  Tests: native `tree_files` 8, `plugins` 56, `tabs::tests` 12, `notes::videos`
  2, `ui::lint` 5 green.
- [x] **Desktop Settings separate window (02.01.2027):** Settings now opens as
  its own resizable OS window filled by the settings card (`CardSize::Fill`),
  with header dragging handled natively (`DragArea` → `WindowCommand::Drag`)
  so it can move outside the main app window and across monitors; the
  unnecessary double-arrow move-grip button was removed from the header. The
  main window stays usable while Settings is open; reopening focuses the
  existing Settings window and navigates to the requested section/search.
  Regression tests: native `settings_panes` 9 green, `ui::lint` green.
- [x] **Milly 0.7.3 Beta prepared and published (30.12.2026):** versions
  `0.7.3` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
  `package.json`, `package-lock.json`, `Cargo.lock`; `CHANGELOG.md`
  `[0.7.3] - 2026-12-30` and `docs/RELEASE-NOTES-0.7.3.md` cover the
  single-engine Mermaid Next overhaul, appearance settings, semantic
  parity/icons/labels, plugin API v18 and green Linux CI. Release gates
  passed: full `cargo test --workspace --locked -- --test-threads=8` (3348
  passed, 0 failed, 61 ignored), clippy for new crates and `milly-mermaid`,
  `milly-cli i18n check` clean (2 languages), `ui::lint` 5, Linux visual
  regression 88/88 after refreshing the What's new dark/light references, and
  `git diff --check`; the dependency gate caught RUSTSEC-2026-0741, fixed by
  updating `zbus`/`zvariant`, and passed on `2058fdb0`. Tag `v0.7.3` points at
  `6dbe593a`; Release run `52778755052` is green with `skip_macos=true`
  (macOS `macos-26-intel` hosted runners were unavailable) across Windows
  x64/arm64, Linux, Android, signing and manifest. **Milly 0.7.3 Beta** is
  published as latest at https://github.com/32odin/Milly/releases/tag/v0.7.3
  with 24 assets (10 packages, 10 signatures, PKGBUILD/SRCINFO, latest.json,
  SHA256SUMS.txt; macOS deferred to 0.7.2); local checksums verified 23/23,
  live feed/SHA256SUMS match the artifact, and the live updater signature test
  passed. Optional Windows manual smoke remains.
- [x] **Mermaid remaining limits - icon pack name variants (30.12.2026):**
  the shared icon-glyph registry now resolves Iconify/Font Awesome prefixes,
  common style suffixes (`-outline`, `-fill`, `-sharp`, `-o`, etc.) and
  semantic name segments (`mdi:cloud-outline`, `fa-solid fa-lock`,
  `mdi:file-code-outline`, `fa:git-branch`, ...); unknown names still use the
  generic/frame-only fallback like Mermaid without a registered icon pack.
  Docs now record no open visual semantic gaps (Agentflow non-visual metadata
  is preserved as metadata per Mermaid). Tests: `milly-mermaid` 89.
- [x] **Mermaid remaining limits - Swimlanes directions (30.12.2026):**
  verified and documented that the shared swimlane layout honors `TB`/`BT`/
  `LR`/`RL` with `TB` default: LR/RL lanes are horizontal bands stacked
  top-to-bottom, TB/BT lanes are vertical columns side by side, and rank flow
  reverses for RL/BT; cross-lane edges route in all four. Added a layout test
  for all directions and removed the stale fixed-orientation limitation.
- [x] **Mermaid remaining limits - Agentflow labels (30.12.2026):**
  `label`/`labelType` metadata now drives node and container labels: metadata
  labels default to Markdown cleanup (`**`/`*`/`<br>`), explicit
  `string`/`text` stays literal, bracket labels parse Markdown only with
  `labelType: markdown`, and metadata-only node updates reapply the label.
  Tests: `milly-mermaid` 88, native Mermaid 59, `milly-export` 24,
  `milly-mermaid` clippy clean.
- [x] **Mermaid remaining limits - built-in icon glyphs (30.12.2026):**
  expanded the shared `IconGlyph` registry with cloud/lock/mail/calendar and
  common pack aliases; TreeView/Mindmap SVG and native painters render the new
  vectors, and Use Case `icon(...)` actors paint the matching built-in glyph
  inside their frame while unknown external names keep the frame-only
  fallback. Tests: `milly-mermaid` 87 (registry aliases, Use Case actor
  variants), native Mermaid 59 (real-font icon actor glyph), `milly-export` 24,
  `milly-mermaid` clippy clean.
- [x] **Mermaid semantic gaps polish (post-cutover, completed 30.12.2026):**
  - [x] XY Chart `labelRotation`: axis labels rotate by configured degrees in
    shared layout, native Canvas (`Item::RotatedText`) and SVG export; layout
    reserves rotated label extents and tests cover both engines.
  - [x] Gantt today marker: shared layout positions the line when `now` falls
    inside the date range, native/SVG draw it with the success token, and
    `todayMarker off`/`false` (directive or frontmatter) hides it; `Options.now`
    makes tests deterministic.
  - [x] GitGraph `rotateCommitLabel`: commit labels rotate -45° by default in
    LR/TB/BT with reserved layout extents; `false` keeps them horizontal, while
    branch/tag labels stay horizontal. SVG/native/export tests updated.
  - [x] Architecture `align row`/`align column`: directives move parsed
    services to a shared row/column before grid metrics, avoiding occupied
    cells; layout tests and docs updated.
  - [x] C4 `UpdateRelStyle`/`UpdateLayoutConfig`: relation text/line token
    hues and label offsets apply in shared layout/SVG/native; layout config
    switches C4 to statement-order grid rows honoring shape/boundary counts;
    parser/layout/SVG/native/export tests updated.
  - [x] Class composition marker: `*` relations use a dedicated filled
    diamond end marker (`End::Diamond`) in shared model/SVG/native instead of
    the cross approximation; tests/docs updated.
  - [x] Wardley trend indicators: `Component -.- (x, y)` parses standard
    `(evolution, visibility)` coordinates and renders a dashed success arrow
    from the component in layout/SVG/native; tests/docs updated.
  - [x] Block `-.->` dotted links: shared model marks dashed edges and
    SVG/native paint dashed connectors with labels/arrowheads; tests/docs
    updated.
  - [x] Event Modeling `layout: swimlane`: top-level or `config:` frontmatter
    packs frames into shared time-order columns, rotates lane headers
    vertically and routes edges orthogonally between lanes; official
    swimlane fixture, parser/layout/SVG/native/export tests/docs updated.
  - [x] Use Case style/class paint: `classDef`/`class`/`style` fill/stroke
    hues resolve with default/multi-class/direct precedence for actors, use
    cases, JSON tables and system boundaries; SVG/native/export tests and
    docs updated.
  - [x] Use Case Markdown labels: Markdown strings clean `*`/`**` markers
    and `<br>` while plain/unquoted labels keep markers literally; multiline
    labels and relationship/note Markdown strings covered by parser, export
    and official fixture tests/docs.
  - [x] TreeView `rowIndent`/`lineThickness`: config drives per-depth offsets,
    spine placement and SVG/native connector stroke widths; parser/layout/SVG/
    native/export tests/docs updated.
  - [x] Flowchart minimum link lengths: extra dashes/equals/dots parse into
    edge `min_length` metadata (including labeled links) and extend rank
    spans in shared layout; parser/layout/native tests/docs updated.
  - [x] JSON/YAML YAML semantics: reject tags (`!!str`, `!custom`) and
    complex `?` keys as syntax errors; resolve anchors/aliases for block and
    inline values with `<<` merge precedence; parser/export tests and docs
    updated.
  - [x] Flowchart Markdown labels: Markdown strings clean `*`/`**` markers
    and `<br>` in node and edge labels while plain/unquoted labels stay
    literal; parser/export/official fixture tests and docs updated.
  - [x] Flowchart styles/classes/linkStyle: `classDef`/`class`/`style`
    resolve fill/stroke token hues for nodes and subgraphs (default,
    multi-class and direct precedence) and `linkStyle default`/index selectors
    apply edge line hues in SVG/native; parser/layout/SVG/native/export tests
    and docs updated.
  - [x] Flowchart named shape catalog: documented aliases map onto shared
    core shapes, with dedicated text-block and triangle SVG/native geometry
    instead of rectangle fallback; parser/SVG/native tests and docs updated.
  - [x] Block inline nested group tokens: `block:id[...]` headers accept
    children on the same line and optional same-line/multi-line `end`; parser/
    layout/SVG/export tests and docs updated.
  - [x] Use Case actor variants: distinct SVG/native vector glyphs for normal,
    hollow outline body, awesome silhouette and icon frame fallback; official
    fixture and parser/SVG/native tests/docs updated.
  - [x] Built-in icon-glyph registry: common TreeView/Mindmap icon pack/name
    families (folder/file, code/languages, book/markdown, image, data,
    config/package, user, git, terminal, star) resolve to distinct SVG/native
    vector glyphs with generic fallback; parser/SVG/native/export tests and
    docs updated.
  - [x] Flowchart subgraph direction: `direction` statements are stored on
    groups; isolated top-level subgraphs reflow recursively in the target
    orientation, while groups with external node links inherit parent
    direction; layout/SVG/native tests and docs updated.
- [x] **Mermaid syntax compliance — completed 30.12.2026:**
  first slice `967b5c3a` added the `docs/MERMAID-COMPLIANCE.md` family matrix,
  explicit "not supported yet" cards for official families not rendered yet, and
  `vault_test/Notes/Mermaid — новые семейства.md`. The full assignment
  (official fixtures/audit → Classic/Next engine seam → shared `milly-mermaid`
  layer → all families one per slice → final cutover) is recorded in
  [`docs/MERMAID-NEXT.md`](MERMAID-NEXT.md) and completed: every Mermaid family
  now uses the single Next parser/model/layout + native/SVG painter pipeline.
  - [x] Final Classic cutover: removed `mermaid/classic.rs`, `engine.rs`, the
    unused legacy native renderers/helpers, the Classic/Next setting and
    `mermaidEngine` config field, the export `mermaid_next` switch and legacy
    `mermaid-rs-renderer` SVG fallback, the Classic/Next comparison utility,
    and the fallback-card paths. Settings → Mermaid now has only appearance
    controls; old configs ignore `mermaidEngine`; the editor and HTML/DOCX/CLI
    export always use the shared Next model (`milly-export` no longer depends
    on `mermaid-rs-renderer`). Native tests now exercise the single Next
    renderer directly; `mermaid_snapshots` remains for local Next PNG review.
  - [x] Wave 5 ZenUML Next end-to-end slice: `zenuml`/`zenuml-beta` translate
    annotations, starter, calls/returns/frames/groups into the shared Sequence
    model and reuse sequence layout/painters. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy ZenUML renderer.
  - [x] Wave 5 Sequence Next end-to-end slice: `sequenceDiagram`/
    `sequenceDiagram-v2` parse participants/actors/boxes, autonumber, message
    arrows and activation signs, explicit activation, notes and nested frames
    into `Sequence`/`FamilyModel::Sequence`; shared sequence layout computes
    columns, lifelines, frames/tabs, activation bars, numbered badges, notes
    and self-loops; native Next and SVG/export share the layout. Gallery,
    official fixture, parser/layout/SVG/export tests, comparison case and docs
    updated; Classic keeps its legacy Sequence renderer.
  - [x] Wave 4 Entity Relationship Next end-to-end slice: `erDiagram` parses
    entity attribute blocks, inline entities, identifying/dotted relations,
    labels and crow's-foot cardinalities into shared graph edge metadata;
    metadata-sized entity cards and native Next/SVG crow's-foot markers plus
    shared edge routing. Gallery, official fixture, parser/layout/SVG/export
    tests, comparison case and docs updated; Classic keeps its legacy ER
    renderer.
  - [x] Wave 4 State Next end-to-end slice: `stateDiagram`/`stateDiagram-v2`
    parse directions, state alias/description forms, nested composite groups,
    scope-local start/end and choice/fork/join pseudostates, labelled
    transitions, attached notes and class/style token hues into shared graph
    structures; custom state/note sizing and native Next/SVG pseudostate
    painters; composite-group edges routed. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy State renderer.
  - [x] Wave 4 Class Next end-to-end slice: `classDiagram`/`classDiagram-v2`
    parse direction, class blocks/stereotypes/attrs/methods, generics, inline
    members, implicit classes, relation markers/multiplicities and
    classDef/cssClass/style token hues into shared graph metadata; layout sizes
    class cards and native Next/SVG paint stereo/name/sections and shared
    edges. Gallery, official fixture, parser/layout/SVG/export tests,
    comparison case and docs updated; Classic keeps its legacy Class renderer.
  - [x] Wave 4 Mindmap Next end-to-end slice: `mindmap`/`mindmap-beta` parse
    indentation trees, shapes, markdown labels, icons/classes and
    colorBy/padding/width config; shared tidy tree layout handles depth
    columns, wrapped lines, branch/depth hues and curved edges; native Next
    and SVG/export share the layout. Gallery, official fixture, parser/layout/
    SVG/export tests, comparison case and docs updated; Classic keeps its
    legacy Mindmap renderer.
  - [x] Wave 3 C4 Next end-to-end slice: all five C4 headers parse elements
    (+Db/Queue/_Ext variants), nested boundaries/deployment nodes, Rel/BiRel/
    Rel_Back/RelIndex relations, UpdateElementStyle token hues, titles and
    accessibility into the shared graph; layout sizes metadata-driven C4 cards
    and native Next/SVG paint stereo/name/tech/description cards. Gallery,
    official fixtures, parser/layout/SVG/export tests, comparison case and docs
    updated; Classic keeps its legacy C4 renderer. Documented gap:
    UpdateRelStyle/UpdateLayoutConfig hints parsed only.
  - [x] Wave 3 Architecture Next end-to-end slice: `architecture`/
    `architecture-beta` parse groups/services/icons/in parents/junctions,
    side-anchored edges with group modifiers/arrows, align directives and
    titles; shared side-guided grid layout builds nested frames, moves
    non-members out and routes ports; native Next and SVG/export paint vector
    icon cards and frames. Gallery, official fixture, parser/layout/SVG/export
    tests, comparison case and docs updated; Classic keeps its legacy
    Architecture renderer. Documented gap: align directives stored only.
  - [x] Wave 3 Block Next end-to-end slice: `block`/`block-beta` parse
    columns, spans, spaces, nested groups, block arrows, links/labels and
    class/style token hues; shared grid layout handles nested frames, fitted
    shapes and connector paths; native Next and SVG/export share the layout.
    Gallery, official fixture, parser/layout/SVG/export tests, comparison case
    and docs updated; Classic keeps its legacy Block renderer.
  - [x] Wave 2 GitGraph Next end-to-end slice: `gitGraph` parses LR/TB/BT
    orientations, frontmatter gitGraph config, branches/order, checkout/switch,
    commits with ids/tags/types, merges with parent links and cherry-pick with
    parent validation; shared layout orders branch lanes and renders guides,
    curved/straight edges, commit marks/labels/tag chips across orientations;
    native Next and SVG/export share the layout. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy GitGraph renderer. Documented gap: rotateCommitLabel
    labels render horizontally.
  - [x] Wave 2 Sankey Next end-to-end slice: `sankey`/`sankey-beta` parse CSV
    quotes/doubled quotes/commas and positive flows, nested `config.sankey`
    (`showValues`, dimensions, linkColor mapped to token hues/source/target/
    gradient, nodeAlignment, labelStyle, nodeWidth/Padding, nodeColors→token
    hues); shared layout computes layers/sinks, barycenter ordering,
    proportional nodes and curved bands, and native Next/SVG paint shared
    tokens. Gallery, official fixture, parser/layout/SVG/export tests,
    comparison case and docs updated; Classic keeps its legacy Sankey renderer.
  - [x] Wave 2 Gantt Next end-to-end slice: `gantt` parses date/time formats,
    tickInterval/weekday, excludes/weekend rules with working-day arithmetic,
    sections, statuses/ids, explicit/after/sequential/until scheduling,
    milestones and vertical markers; shared layout computes adaptive ticks,
    excluded bands, rows/lanes, bars/progress, diamonds and marker pills;
    native Next and SVG/export share the layout. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy Gantt renderer. Documented gap: today marker line.
  - [x] Wave 2 XY Chart Next end-to-end slice: `xychart`/`xychart-beta`
    parse orientation, title, categorical/numeric x-axis, ranged/auto y-axis,
    named bar/line series, per-point line labels, bar data labels and nested
    `config.xyChart`/axis/palette options; shared layout computes ticks,
    grid/axes, grouped bars, line points/areas, axis titles and legends;
    native Next and SVG/export share the layout. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy XY Chart renderer. Remaining gap noted in semantics:
    `labelRotation` parsed but not painted.
  - [x] Wave 2 Kanban Next end-to-end slice: `kanban` parses id/bracket
    columns and cards, indentation nesting, `@{...}` ticket/assigned/priority
    metadata with extra keys, fallback ids and flattened `ticketBaseUrl`;
    layout wraps long task text and places colored columns, headers/counts,
    cards, tag chips and priority bars; native Next and SVG/export share the
    layout. Gallery, official fixture, parser/layout/SVG/export tests,
    comparison case and docs updated; Classic keeps its legacy Kanban renderer.
  - [x] Wave 2 Pie Next end-to-end slice: `pie` parses title, `showData`,
    ordered positive slices (first duplicate wins) and flattened frontmatter
    config (`textPosition`, `donutHole`, `legendPosition`, `highlightSlice`);
    layout renders token-hued clockwise slices, rounded percentage labels with
    under-1% slices kept only in the legend, donut total, pulled highlight and
    positioned legends; native Next and SVG/export share the layout. Gallery,
    official fixture, parser/layout/SVG/export tests, comparison case and docs
    updated; Classic keeps its legacy Pie renderer.
  - [x] Wave 1 Requirement Next end-to-end slice: `requirementDiagram` parses
    all SysML requirement types and elements, id/text/risk/verifymethod/type/
    docRef fields, quoted names/values, direction, forward/reversed typed
    relations and classDef/class/`:::`/direct style hues into shared graph
    nodes/edges; layout sizes tokenized requirement cards from metadata and
    native Next/SVG paint kind chips, names, field columns and risk-coloured
    values. Gallery, official fixture, parser/layout/SVG/export tests,
    comparison case and docs updated; Classic keeps its legacy Requirement
    renderer.
  - [x] Wave 1 User Journey Next end-to-end slice: `journey` parses title,
    sections, task names, clamped 1–5 scores and comma-separated actor lists
    with deduped actor registration into `Journey`/`FamilyModel::Journey`;
    layout renders colored section bands, wrapped task cards with actor dots,
    score guides 5→1 with numeric labels, stems, axis arrow, mood faces and
    actor legend; native Next and SVG/export share the layout. Gallery,
    official fixture, parser/layout/SVG/export tests, comparison case and docs
    updated; Classic keeps its legacy Journey renderer.
  - [x] Wave 1 Treemap Next end-to-end slice: `treemap`/`treemap-beta` parse
    quoted indentation/tab hierarchies, parent value summation, `:::class` and
    `classDef` fill/stroke mapped to token hues, and padding/diagramPadding/
    showValues/valueFormat/borderWidth/font-size/node-size config into
    `Treemap`/`FamilyModel::Treemap`; layout renders squarified nested cells
    with parent headers, fitted names/values and shared value formatting;
    native Next and SVG/export share the layout. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy Treemap renderer.
  - [x] Wave 1 Radar Next end-to-end slice: `radar`/`radar-beta` parse
    multiple axis/curve lines, positional and key-value curve values, title,
    min/max/ticks/graticule (circle default, polygon opt-in), showLegend and
    chart config (width/height/margins/axisLabelFactor/curveTension) into
    `Radar`/`FamilyModel::Radar`; layout renders sampled circle/polygon
    graticules, wrapped axis labels, rounded curve areas via the shared
    rounded closed path helper and wrapped legend rows; native Next and
    SVG/export share the layout. Gallery, official fixture, parser/layout/SVG/
    export tests, comparison case and docs updated; Classic keeps its legacy
    Radar renderer.
  - [x] Wave 1 Quadrant Chart Next end-to-end slice: `quadrantChart` parses
    title, low/high x/y axes, quadrant-1..4 labels, clamped points with
    direct/class styles mapped to shared token hues/radii/strokes and
    chartWidth/chartHeight/quadrantPadding/pointRadius/yAxisPosition config
    into `Quadrant`/`FamilyModel::Quadrant`; layout renders four hue cells with
    wrapped quadrant labels, collision-aware point labels and axis columns;
    native Next and SVG/export share the layout. Gallery (including long-label
    regression), official fixture, parser/layout/SVG/export tests, comparison
    case and docs updated; Classic keeps its legacy Quadrant renderer.
  - [x] Wave 1 Packet Next end-to-end slice: `packet`/`packet-beta` parse
    explicit/single/`+count` ranges, `bitsPerRow`, `showBits` and
    `bitOrder: descending` config into `Packet`/`FamilyModel::Packet`; layout
    splits fields across rows preserving real sub-ranges, mirrors rows and bit
    labels for descending order and paints hue cells with fitted labels;
    native Next and SVG/export use shared tokens. Gallery, official fixture,
    parser/layout/SVG/export tests, comparison case and docs updated; Classic
    keeps its legacy Packet renderer.
  - [x] Wave 1 Timeline Next end-to-end slice: `timeline` parses title,
    sections, periods with multiple events and continuation lines, `<br>`
    breaks, LR/TD directions and `disableMulticolor` config into
    `Timeline`/`FamilyModel::Timeline`; layout renders period cards on a
    tone-gradient axis with section chips in LR/TD; native Next and SVG/export
    consume the shared layout with style tokens. Gallery, official fixture,
    real-font/gallery tests, export test, comparison case, docs and changelog
    updated; Classic keeps its legacy Timeline renderer.
  - [x] Wave 0b model consolidation: `Scene`/`Layout` family payloads moved
    from eight optional fields to `FamilyModel`/`FamilyLayout` enums; all
    parsers, layout/SVG/native dispatch and tests updated with unchanged
    rendering. Ready for Wave 1 chart families to add one variant per slice.
  - [x] Semantic audit Wave 0a against mermaid.ai: added
    `docs/MERMAID-SEMANTICS.md` and fixed meaning bugs found across Next
    families — long/tight/invisible Flowchart links and edge IDs, ellipse
    shape/entity codes and link-start circle/cross markers, Use Case
    multiline labels/metadata and JSON table duplicate/surrogate semantics,
    TreeView icon config resolution, Event Modeling quoted inline data,
    YAML block scalars, JSON duplicate keys/unicode and quoted data paths.
    Native/export/Mermaid tests cover the fixes; remaining gaps are listed per
    family in the audit file.
  - [x] Next stabilization audit guardrails: native and export tests now
    iterate every gallery, official fixture and regression-corpus block,
    requiring every `milly_mermaid`-parsed family to render/export through Next
    directly (no silent Classic fallback) while Classic-only families stay
    unclaimed. `docs/MERMAID-COMPLIANCE.md` records the coverage counts and
    remaining checks before the default-engine switch.
  - [x] Event Modeling Next end-to-end slice: `milly-mermaid` parses compact
    and relaxed `tf`/`timeframe`, `rf`/`resetframe`, UI/processor/command/
    read-model/event kinds, namespaces, inline and referenced `data` blocks,
    inferred timeline relations with reset breaks and explicit multi `->>`
    references; layout renders horizontal lane bands, frame cards and gradient
    links; native Next and SVG/export share the layout. Gallery, official
    fixture, real-font tests, comparison case with mermaid.ai link and docs
    updated; Classic fallback card remains.
  - [x] JSON & YAML Next end-to-end slice: `json`/`yaml` (and `-beta` aliases)
    parse strict JSON and indented YAML mappings/sequences/flow values into
    nested key-value cards with linked child records, `direction`,
    path `@{ view: collapsed/expanded }`, `json.collapseDepth`, and
    `classDef`/`class`/`style` token hues; native Next and SVG/export paint
    tokenized cards/rows and smooth gradient links. Gallery, official
    fixtures, real-font tests, comparison cases with mermaid.ai links and docs
    updated; Classic fallback card remains. All official Mermaid families now
    have a Next implementation.
  - [x] Mermaid appearance + shared connector layer: added six global
    Settings → Mermaid appearance keys (connectors smooth default/straight,
    shadows, connector line width, density, gradients, corners) with
    backward-compatible config defaults and live note/export propagation.
    `milly_mermaid::Appearance` + `connector_path` drive smooth quadratic
    corners, tokenized hue-gradient SVG/native edges, connector-only stroke
    scaling, Canvas-wide shadow toggle and Next/SVG density/corner scaling;
    Classic native arrows share straight/smooth modes and line scaling, and
    future families must use the shared connector API. Export tests cover
    curve/flat/scale/density options; dark/light comparison screenshots
    regenerated.
  - [x] Agentflow Next end-to-end slice: `milly-mermaid` parses `agentflow`
    / `agentflow-beta` into the neutral flowchart-compatible model with nested
    `flow … end` containers, `global` scope, collapsed containers (rewriting
    crossing edges), connectors, domain shape aliases (task/tool/input/
    decision/refdoc/action + canonical shapes), sequence/reference/failure
    edges with labels, title/accessibility/direction/config spacing and
    single/multi-line `@{…}` metadata (prototype keys stripped). Layout adds
    group-endpoint edge routing, cycle-aware ranking, sibling-container
    separation and free-node placement outside containers; bidirectional edges
    attach at distinct node boundary ports (no overpainted arrowheads/crosses)
    and strokes use tokenized hue gradients between connected nodes/groups,
    with semantic chips and Danger reserved for the failure cross; official
    failure and Coffee Team comparison cases;
    native Next paints tokenized semantic hues, document/connector/collapsed
    shapes, shadows, line styles and chips, and SVG/export shares domain shape
    and edge colors from the theme palette. Gallery, official fixture,
    real-font/theme tests, comparison case with mermaid.ai link and docs
    updated; Classic fallback card remains.
  - [x] Railroad Next end-to-end slice: `milly-mermaid` parses EBNF (W3C/ISO),
    ABNF, PEG and IR primitive grammars (`railroad-ebnf`, `railroad-abnf`,
    `railroad-peg`, `railroad` and `-beta` aliases) into `RailroadExpr` rules
    with terminals/nonterminals/special sequences, sequence/choice, optional,
    repetition, bounded repeats, difference and predicates, plus title,
    accessibility, comments and frontmatter. Layout draws rule labels, start/end
    dots, terminal/nonterminal/special boxes, branch trunks, skip/loop paths,
    repeat badges and arrows; native Next and SVG/export share the layout with
    shared style tokens. Gallery, official fixture, real-font tests, comparison
    case with mermaid.ai link and docs updated; Classic fallback card remains.
  - [x] Cynefin Next end-to-end slice: `milly-mermaid` parses
    `cynefin`/`cynefin-beta` (fixed five domains, quoted item badges,
    confusion capped at 3 + `+N more`, labelled transitions with self-loops
    ignored, frontmatter config width/height/padding/showDomainDescriptions/
    boundaryAmplitude/title, accTitle/accDescr) into a `Cynefin` model. Layout
    places four colored quadrants + center confusion ellipse, domain header/
    description/practice texts, item badges, wavy ordered/unordered boundary +
    danger cliff zigzag, and collision-aware transition labels; native Next and
    SVG/export consume the same layout with shared style tokens. Gallery,
    official fixture, real-font overlap/bounds tests, comparison case with
    mermaid.ai link and docs updated; Classic fallback card remains.
  - [x] Cynefin visual/theme polish: quadrant cards leave a corridor for the
    wavy/cliff boundaries, boundaries pass behind the Confusion ellipse and
    use theme Edge/Danger strokes, transitions use one theme Accent color, and
    SVG/export domain colors come from the theme palette (verified in dark and
    light themes).
  - [x] Mermaid Next common style/token pass: centralized Next arrow side
    ratios, thick link width, endpoint marker radius and Wardley marker/
    annotation/force sizes in `mermaid/style.rs`; generic Next nodes and Use
    Case shapes now pass explicit `Ink` hue borders and shape `details()`
    lines; Wardley map got horizontal visibility grid lines and an anchor ring
    in both native and SVG output. All migrated comparison screenshots
    regenerated.
  - [x] Wardley Next end-to-end slice: `milly-mermaid` parses
    `wardley`/`wardley-beta` maps (title/size, visibility-evolution coords and
    standard [x,y] links, anchors/components with label offsets, build/buy/
    outsource/market/inertia decorators, pipelines, dependency/dashed/flow/
    reverse/bidirectional/labelled links, evolve arrows, notes, numbered
    annotations/box, accelerators/deaccelerators, custom/dual/width evolution
    stages) into a neutral `Wardley` model. Layout renders the map grid, stage
    headers, scaled canvas, clamped labels/notes/forces, pipeline ticks,
    annotation markers/legend and evolution arrows; native Next and SVG/export
    share the layout with token colors. Gallery, official fixture, real-font
    tests, comparison case with mermaid.ai link and docs updated; Classic
    fallback card remains.
  - [x] Venn Next end-to-end slice: `milly-mermaid` parses `venn`/`venn-beta`
    sets (labels, `:size`, nested `text` nodes), unions of 2+ earlier sets with
    labels/sizes/texts and style statements. Layout places 1/2/3/many-set
    overlapping circles with size scaling and searches grid regions for set
    exclusive and union intersection label anchors (with nesting fallback);
    native Next draws translucent hue circles and token labels, SVG/export
    mirrors them. Gallery, official fixture, real-font overlap/bounds tests,
    comparison case with mermaid.ai link and docs updated; Classic fallback
    card remains.
  - [x] Ishikawa Next end-to-end slice: `milly-mermaid` parses
    `ishikawa`/`ishikawa-beta` into `Fishbone` (first line event, indented
    categories/causes/subcauses, comments/frontmatter/title), lays out a
    horizontal spine with alternating top/bottom category bones, tick-connected
    cause rows, subcause dashes and event head; native Next and SVG/export
    paint the shared layout with tokenized bones/event/labels. Gallery,
    official fixture, real-font overlap/bounds tests, comparison case with
    mermaid.ai link and docs updated; Classic fallback card remains.
  - [x] Use Case Next end-to-end slice: `milly-mermaid` parses
    `usecase`/`usecase-beta` (direction header/statement, actors with
    normal/hollow/awesome/icon variants, business slash and stereotypes,
    ellipse/rectangle use cases incl. quoted labels, systemBoundary with
    package tabs and later metadata, notes, JSON tables with ordered flattening,
    associations, circle/cross endpoints, include/extend and generalization
    triangles, class/style statements). Layout handles actor glyph space,
    ellipse/notes/JSON sizes and boundary frames; native Next paints tokenized
    actors, boundaries/package tabs, notes, JSON tables and UML arrows; SVG
    export mirrors it. Gallery, official fixture, real-font tests, comparison
    case with mermaid.ai reference link and docs updated; Classic fallback card
    remains.
  - [x] TreeView Next end-to-end slice: `milly-mermaid` parses
    `treeView`/`treeView-beta` from indentation or standard/heavy box-drawing
    into `TreeItem` rows (quoted labels, trailing-`/` directories, `##`
    descriptions, `icon(...)`/`icon(none)`, `:::`/`highlight`, flattened
    frontmatter `showIcons`/`title`), lays rows out with parent/child
    connector links, and exports SVG; native Next paints token-based
    connectors, file/folder/icon badges, highlight rows and directory bold
    accent labels. Official fixture, gallery box-drawing example, real-font
    overlap/bounds tests and comparison case added; Classic keeps fallback
    card, docs/compliance updated.
  - [x] Mermaid Next swimlane lane polish: `LaidGroup.lane` now selects neutral
    `SurfaceSubtle` bands with `Border` outline, header divider (`Grid`) and
    bold `TEXT` titles; flowchart/nested subgraph frames keep hue `Bound`
    styling. SVG export adds the same header line; the comparison screenshot
    uses a complete TB Customer/Support/Engineering escalation flow so lanes
    read as swimlanes rather than colored groups.
  - [x] Mermaid Next theme-token pass: Next Flowchart/Swimlane edges and
    arrowheads now take the source/target hue gradient and `Tip` token like
    Classic (no neutral white strokes), edge labels became hue chips, group
    frames use bound-hue tokens, and Next layout spacing/min widths come from
    `style` size tokens (16/10 pads, 112 min width, 56 node gap, 72 rank gap,
    16 group pad, 24 margin) instead of smaller hardcoded gaps; the pure
    `milly-mermaid` defaults match for export parity. Regression tests assert
    stroke/tip shades and real-font gallery bounds; comparison screenshots
    regenerated.
  - [x] Mermaid Next visual comparison + routing fix: ignored
    `mermaid_engine_compare` renders the same notes with Classic and Next into
    side-by-side PNG pairs and an HTML index (`screenshots/mermaid-compare/`),
    trimming the card area automatically. Comparing the first screenshots
    exposed skip-rank edges crossing intermediate nodes/labels; `milly-mermaid`
    now detours them around the obstacles with regression tests. Generated
    Flowchart and Swimlanes comparison screenshots are local and ignored.
  - [x] Swimlanes Next end-to-end slice: `milly-mermaid` parses
    `swimlane`/`swimlane-beta` (shared flowchart grammar, accessibility
    metadata, first-lane ownership, duplicate-lane cleanup, nested plain
    boxes) and lays top-level lanes out as LR/TB bands; native Next renders
    lane frames/labels/edges, SVG/export consumes the same model, gallery and
    official fixture cover handoffs. Classic stays the default and keeps its
    fallback card for Swimlanes; docs/compliance updated.
  - [x] Mermaid engine setting slice: Settings → Mermaid now offers **Classic**
    (default) and **Next (preview)**; the editor resolver and HTML/DOCX/CLI
    export honor the selected engine. Next falls back to Classic for families
    not migrated yet, and older configs default to Classic. Tests cover the
    setting row, note rebuild/resolver switch, default export staying Classic
    and Next Flowchart export; docs/i18n updated.
  - [x] Next Flowchart path completed end-to-end: `milly-mermaid` has layered
    layout (groups, ranks, routing, labels) and SVG output; native Next adapter
    paints Flowchart scenes with the shared Canvas; HTML/DOCX export uses the
    same Next SVG for Flowchart while other families keep Classic. Classic
    remains the default until Next passes the full gallery and visual review.
  - [x] Pure `milly-mermaid` crate started with the first family: flowchart /
    graph parser builds the neutral `Scene` (frontmatter/title, comments and
    `%%{...}%%` directives, directions, node shapes/labels, `@{...}` metadata,
    chained/ampersand edges with labels/styles/ends, nested subgraphs, classes
    and styles). Official Flowchart fixtures parse; Next layout/native adapter
    is the next slice.
  - [x] Classic/Next engine seam: `mermaid/engine.rs` defines the internal
    `Engine` (`Classic` default, `Next` placeholder) and unified `render`;
    the existing renderer moved unchanged into `mermaid/classic.rs`; no user
    setting is exposed until Next draws a real family.
  - [x] Official fixture audit slice: `testdata/mermaid-official.md` now holds
    27 official-style examples across all 23 supported families (including
    C4 Context/Container/Component/Dynamic/Deployment) with family/source and
    `%% expect:` labels; `official_mermaid_fixtures_render_expected_composition`
    checks real-font labels/shapes for every fixture. Gallery gained Flowchart
    subgraph and C4 component/dynamic/deployment examples; compliance matrix
    updated.
  - [x] Gallery expanded with C4Container, pie showData, xychart horizontal,
    gitGraph TB, nested Architecture groups/junction, State choice/fork/join
    with notes, Sequence boxes/conditions, class annotations/relations, Block
    vertical arrows and requirement/ZenUML branches. Added a real-font
    text-overlap invariant over the whole gallery; fixed nested Architecture
    group frames sharing a title line (parent now wraps child frame padding).
- [x] **Milly 0.7.2 Beta prepared (29.12.2026):** versions `0.7.2` in
  `aquilum-app/{core,native,android,cli}/Cargo.toml`, `package.json`,
  `package-lock.json`, `Cargo.lock`; `CHANGELOG.md` `[0.7.2] - 2026-12-29`
  and `docs/RELEASE-NOTES-0.7.2.md`. Release gates passed: `cargo test
  --workspace --locked -- --test-threads=8` (3241 passed, 0 failed,
  61 ignored; native 1431/49, core 1008/12), clippy for new crates clean
  (fixed one `manual_clamp` warning in Bases), full `aquilum-health` green,
  `milly-cli i18n check` clean, `ui::lint` 5, visual regression 88/88 (two
  What's new refs refreshed). Tag `v0.7.2` points at `083504fa`; Release
  workflow run `52457208487` is green across all platforms/manifest and
  **Milly 0.7.2 Beta** is published as latest at
  https://github.com/32odin/Milly/releases/tag/v0.7.2 with 30 assets; local
  SHA-256 verified 29/29, live `latest.json` and `SHA256SUMS.txt` match the
  artifact, and live `verifies_real_release_signature` passed. Optional
  Windows manual smoke remains for the user.
- [x] **0.7.1 remarks follow-up (29.12.2026):**
  - [x] Open-note dot in the file tree and search results now has a larger
    core and a subtle accent halo using shared `ui::widgets::open_dot` metrics.
  - [x] Settings rows with switches place extra action buttons before the
    switch, so a plugin's gear stays left of the toggle and toggling does not
    shift the switch.
  - [x] The note actions menu has a separate "Show in vault" command: it opens
    the sidebar (also on compact drawer and in focus mode), clears a hiding
    filter, expands parents, selects the current note's row and focuses it.
    "Show the file in its folder" remains the OS folder action.
  - [x] Line numbers are outset into the page margin so they sit around the
    middle between the pane edge and the text column instead of touching the
    document body.
  - [x] Math plugin gating is unified: disabling Math turns off inline formulas
    as well as fenced blocks, showing raw delimiters; the embed resolver is
    rebuilt on plugin changes so already-open notes pick up the new renderer
    set.
  - [x] Attachment links in `attachments/` and `Files/` resolve by bare name and
    by relative Markdown path before any note is considered. Existing images,
    videos and books open with Milly handlers, other files go to the OS
    handler, and no stub note is created for a real attachment.
  - [x] `![[Note]]` page embeds render headings, bullets and tasks as readable
    lines and make links inside the embedded note clickable navigation targets.
    Non-media note embeds resolve synchronously instead of waiting for the
    async media probe, removing the live-mode appear/disappear flicker.
  - [x] Mermaid quality follow-up: real-font layout tests check actual label
    widths/heights stay inside cards for representative families and every
    gallery diagram; the ignored `mermaid_snapshots` utility now includes the
    test-vault gallery.
  - [x] Mermaid edge cases: Journey wraps/ellipsizes long tasks and caps actor
    dots on narrow cards; Sankey handles cycles, zero flows and empty columns
    without non-finite scale; Quadrant nudges colliding point labels; Radar
    fills and strokes the same rounded polygon.
  - [x] Mermaid ER/Block/Architecture follow-up: ER entity tables split rows
    into type and attribute columns; Block draws real left/right/up/down block
    arrow polygons; Architecture icon badges attach to the node edge without
    touching long labels.
  - [x] Mermaid State start markers also align inside their own composite
    frames while still refusing to jump into foreign frames or nodes; corpus
    overlap/label checks stay green.
  - [x] Mermaid Sequence polish: `box ... end` participant groups draw labelled
    frames, nested activations widen on deeper levels, arrows attach to active
    bar edges, and nested frame backgrounds paint outer-to-inner so inner
    frames stay visible.
  - [x] Mermaid heading follow-up: all families accept YAML frontmatter
    `title:` or top-level `title ...`, keeping renderer-specific titles and
    legends; graph/sequence/architecture/block/sankey/git/kanban/zenuml now
    render the shared centered heading too.
  - [x] Mermaid diagrams: shared centered semibold heading recipe with equal top
    padding for every titled diagram; User journey now draws actor legend,
    section bands, task cards, axis and smiley score markers; Quadrant wraps
    cell labels, keeps point labels inside the chart and stacks left axis
    captions vertically; simple State start markers center over their target
    when no composite frame or node is in the way; Radar strokes use round joins; Sankey band height is
    flow-scaled without outflow inflation and nodes have wider vertical gaps;
    ER crow's-foot cardinalities draw real symbols and entity attributes use
    type + name columns; Sequence draws activation bars; Architecture uses
    vector icon badges, parses `in` outside labels and keeps non-members out of
    group frames; Block diagrams parse labelled/nested blocks, block arrows,
    spaces and skip style/direction directives. Gallery expanded with
    regression examples and automated coverage/clean-render tests; `COOKBOOK`
    documents the Mermaid workflow.
- [x] **Post-0.7.1 UX fixes (28.12.2026):**
  - Themes are saved per vault (`vault_profile.appearance.theme`) for built-in
    and custom choices; `config.ui.theme` stays a fallback only for vaultless
    windows. Starter-theme export row/action/i18n removed; two vault windows
    keep independent themes.
  - Compact/mobile scroll hides the app titlebar together with the note toolbar
    and bottom capsule; desktop keeps all top navigation visible.
  - Properties tags use 20px compact pills, 24px dense fields and lighter list
    row padding; the add-tag field sizes to its localized hint instead of a
    fixed 6rem box. Bases table/list fit `RenderRequest::width`, ellipsize by
    measured pixel width, center the Table/List switch pill and use accurate
    scene text bounds.
  - What's new uses the `FIELD` content class (readable text on dark theme),
    rejoins soft-wrapped changelog paragraphs/bullets while preserving
    structure, and has dark/light visual references. `vault_test` guides were
    reflowed to one paragraph/item per source line.
  - Floating desktop Settings drags from the whole header with
    window-relative pointer deltas (no feedback jerks), and can extend past
    workspace edges while its header stays reachable.
  - `README.ru.md` shortened and refreshed with current screenshots
    (`properties.png`, `history.png`, `search-ru.png`, `settings-ru.png`).
  - Validation: native check, `ui::lint` 5, `i18n check` clean, bases 43,
    appearance 19, windows 6, capsule 11, properties 13, focus/widgets 10,
    whats_new UI 5 + app 2, schema 42, settings_panes 9, health suites (including duplicates,
    crutches, dead code) green; visual references refreshed (88 images, 2 new
    What's new screens). Full workspace run had 1 stale theme assertion in
    `settings_dialog_applies_changes`, updated for per-vault themes and
    targeted rerun green (`aquilum-core` 1007 passed / 12 ignored).
- [x] **Milly 0.7.1 Beta published (28.12.2026):** versions `0.7.1`,
  `CHANGELOG.md` `[0.7.1] - 2026-12-28` and `docs/RELEASE-NOTES-0.7.1.md`.
  Release gates: `cargo test --workspace --locked` 3202 passed / 0 failed /
  61 ignored (`aquilum-native` 1395 passed / 49 ignored, `aquilum-core` 1007 /
  12), clippy new crates clean, full `aquilum-health` green, `milly-cli i18n
  check` clean, `ui::lint` 5, visual regression 86/86. Tag `v0.7.1` is
  annotated at `162977f8`; Release workflow run `52146021659` is green across
  all platforms and the manifest verified 14 packages, 12 signatures,
  `latest.json` and `SHA256SUMS.txt`; GitHub Release
  https://github.com/32odin/Milly/releases/tag/v0.7.1 is published as latest
  with 30 assets, live `latest.json` matches the local artifact (0.7.1, 13
  platforms), local `SHA256SUMS.txt` verified 29/29 and the live
  `verifies_real_release_signature` test passed. Optional Windows manual smoke
  remains for the user; menu/plugin remarks continuation still expected later.
- [x] **Test vault plugin guides, emoji check and visual references:** added
  `Notes/Плагин Git.md`, `Notes/Vim режим.md`, `.milly/vimrc` and links from
  `00 Начало.md`/README so the opt-in Git and Vim plugins are understandable
  from the test vault; added an emoji example to the formatting guide and a
  regression test proving report emojis render in color in the editor; made
  workspace gallery paths deterministic and refreshed all visual references
  (visual regression compare 86/86). Validation: native
  `ui::editor::tests::emoji` 5 (including the new report emoji render check),
  visual regression 86/86.
- [x] **0.7.x UX audit start - counter readability and dialog gallery:** rechecked
  the first editor/reading remarks from the top: heading clicks in Reading,
  ordered-list renumbering, double line break defaults, line numbers, compact
  table columns, open-note dots, inline code weight/backdrop, whole-note word
  counts, 75% scroll-past-end and the rendered focus map are covered by
  existing tests. Visual review found the bottom-right word counter could sit
  directly over note text; it now paints a subtle opaque surface plate with a
  hairline border, stays clear of the vertical scrollbar and lifts with the
  dictation capsule. Validation: native `ui::note::counter` 2,
  `app::tests::notes::words` 5, `ui::lint` 5. Visual-regression gallery also
  advanced one animation frame before capture so modal settings/search/
  workspace/dialog snapshots show the settled layer, and the delete dialog
  reference uses the danger confirm style. Next remarks item (plugin manuals)
  still waits for the user's unfinished plugin/menu remarks file; they will
  work through the settings menu first.
- [x] **Browser page paste keeps report structure:** copying an agent report
  from a browser now pastes as Markdown with headings, lists, tables, code
  fences and inline markup instead of flat text. Windows reads the raw
  `HTML Format` clipboard packet (UTF-8/UTF-16, valid or stale fragment
  offsets, marker/fragment fallbacks); the HTML converter no longer rejects a
  page wrapped in a non-monospace `white-space: pre` container, supports
  `role="heading"`/`aria-level`, separates block content in table cells, and
  inherits code language from `data-language` and GitHub highlight wrappers.
  Windows clipboard parser tests 5, core `markdown::html` 22, app formatted
  paste test 1. Full-workspace run also exposed three stale/failing tests:
  palette exact-word ranking, table row-resize damage (note-bar saving caption
  baseline), and custom-theme snippet link color vs the contrast guard; all
  fixed and green in focused reruns. Validation: core `markdown::html` 22,
  native `clipboard::desktop::cf_html` 5, `app::palette::tests` 3,
  `app::tests::notes::page::formatted_paste` 1,
  `app::tests::damage::checks::table_row_resize` 1, `app::tests::damage::table`
  5, `vault_theme::tests::snippets_layer` 1.
- [x] **Reader rename and progress regression:** renaming the book while it is
  open now updates the reader's saved-progress key to the moved path, so the
  renamed note receives pages/read percent and closing/reopening restores the
  exact place; the reader test waits for the post-notice resize settle so its
  saved CFI matches the visible layout. `ReaderView::panel_open` is available
  in non-test builds (the reader menu referenced it). Validation: native
  `app::tests::reader::moves` 4/4, full `app::tests::reader` suite, native
  `cargo check` (lib) clean.
- [x] **Loose-note transfer uses the in-app vault structure:** saving a
  separately opened `.md` no longer treats its own folder as a vault or opens
  OS folder pickers: the current vault's folder menu is used; a single-file
  window offers known vaults (vault chooser when several, then that vault's
  folder structure); with no known vaults the app asks to open or create one.
  Single-file scopes no longer register their folder as a known workspace.
  Validation: native `app::tests::notes::transfer` 9 (including single-file
  known-vault folders, multiple-vault chooser and no-vault guidance),
  `app::tests::open_file` 6, `app::tests::panels::workspaces` 9, `i18n check`
  clean, `aquilum-health` duplicates green.
- [x] **0.7.5 UX - book reader contents panel (work in tree):** flow books
  add **Contents** to the book actions menu; the right panel lists chapter
  headings (fallback `Chapter N`) and jumps to the selected CFI, switching
  cleanly with Quotes and sources; PDFs omit it and everything stays under the
  Books gate. Validation: native `app::tests::reader::sources` 5, `i18n check`
  clean, `aquilum-health` duplicates green; `app::tests::reader` 29 passed with
  one pre-existing failure (`reader::moves::renaming_the_book...` also fails
  on the parent commit). 0.7.5 now closed; next 0.8.0 consolidation.
- [x] **0.7.5 UX - Note Reading view affordances (work in tree):** reading
  view task checkboxes no longer show a pointer cursor or imply editing while
  Live preview still toggles them; hidden frontmatter, collapsed blank lines,
  read-only typing/paste and no-caret rules stay covered.
  Validation: native `ui::editor::tests::options` 9,
  `app::tests::notes::reading_view` 4. Next 0.7.5: dedicated book-reader TOC
  panel (typography/position/quotes/sources already gated under Books).
- [x] **0.7.4 UX - reduced-motion audit (work in tree):** audited intros,
  tweens, collapse/drawer/dialog, switches, hover effects and graph motion;
  fixed line-delta wheel scroll (`ScrollArea::glide_by`) to jump directly to
  its clamped target when `motion::on()` is false. Validation: native
  `ui::scroll::tests` 9, `aquilum-health` duplicates green. 0.7.4 now closed;
  next 0.7.5 Note Reading view / Books plugin polish.
- [x] **0.7.4 UX - typography scale and semantic contrast guard (work in tree):**
  12-32 UI font scale locks line-height/control growth; Description and
  informational muted text/counts/details/shortcut hints/placeholders/muted
  chips moved to `text_tertiary`; `theme::colors::ensure_readable` keeps
  semantic text >=4.5:1 and icons >=3:1 on canvas/surface/dialog/subtle tints
  for light/dark/paper/dusk and standard/high contrast. Validation: native
  `ui::theme::tests` 15, `ui::widgets::label::tests` 6,
  `app::tests::dialogs::appearance` 18, `ui::lint` 5, `aquilum-health`
  duplicates green. Next 0.7.4: reduced-motion audit; then 0.7.5 reading/books.
- [x] **0.7.4 UX - touch targets, safe area and compact hints (work in tree):**
  menu/file-tree/document/item rows use `ControlSize::Xs.fit()` height floor
  (40px on touch, desktop 28/32px unchanged); compact/touch command palette
  rows and all lookup footers hide desktop key chords/keycaps; safe-area and
  hover-fallback tests audited. Validation: native
  `app::tests::palette` 11, `app::tests::adaptive` 13,
  `app::tests::panels::search` 10, `ui::menu::tests` 14,
  `ui::widgets::focus_tests` 9, `ui::lint` 5, `aquilum-health` duplicates
  green. 0.7.3 now closed. Next 0.7.4: scale/contrast checks across 12-32 UI
  font sizes and reduced-motion audit.
- [x] **0.7.3 UX - keyboard-only and context-menu access (work in tree):**
  file tree rows focus with a visible ring, Up/Down move focus/selection,
  Enter/Space open or toggle without dropping focus; Menu/Shift+F10 opens the
  row menu. Tree rows, tabs and workspace rows expose `ShowContextMenu`; the
  editor/title open the edit menu at the caret/selection (toggle on repeat).
  Validation: native `app::tests::tree_keys` 4, `app::tests::tree_` 43,
  `app::tests::notes::menu` 18, `ui::titlebar::tests` 2,
  `app::tests::panels::workspaces` 9, `aquilum-health` duplicates green.
  Next 0.7.3/0.7.4: touch target/safe-area audit and scale/contrast checks.
- [x] **0.7.3 UX - named held/away save error notices (work in tree):**
  `note_save_error` prefixes background save errors with the note name
  (`editor.saveFailedNote`); held tabs and away dictation notes notify when a
  save failure first appears; unsaved report uses the same prefix. 0.7.2 is
  now closed (selection/context actions audited against existing touch/compact
  tests). Validation: native `app::tests::notes::saving::failed_save_of_a_held_note_notifies_with_its_name`,
  `app::tests::dictation_away` 13, `aquilum-health` duplicates green,
  `i18n check` clean. Next 0.7.3: keyboard-only/focus/screen-reader pass.
- [x] **0.7.2 UX - compact mode state caption (work in tree):** the note top
  bar gained a compact-only mode caption (`Bar::set_mode`, `mode_label`)
  updated by `apply_mode`; mode buttons show desktop shortcut tooltips
  (`ToggleSource`/`ToggleReading`). Validation: native
  `app::tests::notes::capsule` 9. Next 0.7.2 item: selection/context actions
  on desktop/Android.
- [x] **Syncthing conflict copies UX (work in tree):** added
  `aquilum_core::files::names::{syncthing_conflict, syncthing_original}` for
  `<name>.sync-conflict-YYYYMMDD-HHMMSS-<device>.<ext>`; file tree rows carry
  `Row::conflict` with a warning triangle and accessibility description;
  existing/new conflict copies are queued as `NoticeKey::Conflict` (Open
  action opens the copy in a tab; rescans/startup and watcher paths are
  scanned once per path); opening a conflict note shows a warning banner
  (`ui/note/error.rs`, `style::WARNING`) with Open original (new tab), Make
  main (hash-checked write to original + trash copy, restore on failure, undo
  restores both) and Delete copy (trash + undo); both resolution actions use
  the undo notice channel and switch the tab to the original. Docs:
  `docs/SYNCTHING.md`, INDEX/AUDIT/ROADMAP/CHANGELOG updated. Validation:
  core `files::names` 5, native `app::tests::syncthing` 4,
  `app::tests::notices` 5, `ui::file_tree::row` 1, `ui::lint` 5,
  `aquilum-health` duplicates green, `i18n check` clean.
- [x] **0.7.3 UX - saving status indicator (work in tree):** the note bar has
  a hidden muted `editor.saving` caption (`Bar::set_save`) shown while the
  active note is pending/queued for disk, updated on edits, commits, ticks,
  retries and save-error changes; hidden in focus/compact layouts and while
  the error banner is visible. Validation: native `app::tests::notes::saving`
  7, `app::tests::focus_mode` 5 (+1 ignored), `aquilum-health` duplicates
  green. Next 0.7.3 candidates: conflict/held copy audit, shell tabs/panels.
- [x] **0.7.2 UX - editor actions in command palette (work in tree):** for an
  editable note tab (not Reading/readers) the palette adds Upload image,
  Insert table, Insert frontmatter (hidden when frontmatter exists) and
  Undo/Redo only when history has a step, with their action names/icons and
  shortcuts; `EditorCommand::{entry,shortcut}` and `App::editor_command` are
  visible in `app`. Validation: native `app::tests::palette` 10,
  `aquilum-health` duplicates green. Next 0.7.2/0.7.3 candidates: mode state
  clarity on mobile, save/conflict status.
- [x] **Fix Mermaid fill labels on dark themes (work in tree):** packet,
  treemap, gantt bar percentages and class headers used `ON_ACCENT`
  (`text_on_accent`), which flips to dark ink when a light custom accent has
  low contrast with white. Added the dedicated `ON_FILL` brush (fixed light
  `tokens::LIGHT.text_on_accent`) for hue solid/header fills in
  `ui/editor/markdown/brushes.rs`; real accent pills/tabs keep `ON_ACCENT`.
  Media video play triangle on `bg_scrim` uses `video_controls_text` instead
  of `text_on_accent` too. Validation: `ui::editor::embed::mermaid` 32,
  `ui::editor::markdown::brushes` 1. Note: `ON_FILL` must stay separate from
  `ON_ACCENT` in future diagram code.
- [x] **0.7.3 UX - replace-in-folder feedback (work in tree, unpublished):**
  apply-replace now reports `fileNotice.replaced` with the replaced count; when
  only non-active files changed it raises an undo notice that restores them,
  while batches touching the active note show an info notice (active note undo
  remains editor undo). Validation: native `app::tests::replace_folder` 5,
  `aquilum-health` duplicates green. Next 0.7.3: save/conflict status.
- [x] **0.7.3 UX - undo notices for file actions (work in tree, unpublished):**
  `file_ops::Journal` tracks a monotonic version; trash, tree move, wrap into
  folder, rename, duplicate, dissolve and inbox move push a queued
  `NoticeKey::Undo { text, after }` with an **Undo** button rendered through the
  shared notice channel. Clicking Undo waits for the disk queue, only runs when
  the journal advanced past `after`, and dismisses the notice; stale/failed
  actions leave earlier changes intact. Ctrl/Cmd+Z and file-menu Undo also
  dismiss the undo notice. Validation: native `app::tests::notices` 5,
  `app::tests::tree_menu` 6, `aquilum-health` duplicates green. Next 0.7.3
  candidates: replace-in-folder feedback, save/conflict status.
- [x] **0.7.2 UX - in-note find ergonomics (work in tree, unpublished):**
  `Ctrl/Cmd+F` seeds the find query from a non-empty single-line editor
  selection, searches immediately, selects the field text for retyping and
  refreshes the counter; multi-line selections are ignored. Esc closes the
  find bar from the replace field, regex toggle and action buttons as well as
  the query field; Shift+Enter in the replace field steps to the previous
  match. Validation: native `app::tests::notes::find` 8, `aquilum-health`
  duplicates green. Next 0.7.2 candidates: mode clarity on mobile and
  selection/context action audit.
- [x] **0.7.1 UX - palette formatting and settings jumps (work in tree,
  unpublished):** command palette lists Bold/Italic/Strikethrough/Inline
  code/Highlight while an editable note is active (hidden in Reading view and
  readers), with Editor-scope shortcut hints, and direct Settings section
  jumps (all `Section::APP_SECTIONS` plus enabled Books/Speech plugin pages,
  disabled plugin pages filtered). Validation: native `app::tests::palette` 9,
  `aquilum-health` duplicates, `milly-cli i18n check`. Remaining 0.7.1 work:
  decide note-specific palette entries after the user's menu remarks file;
  otherwise 0.7.2 editing package can start.
- [x] **0.7.1 UX - shortcut cheat sheet (work in tree, unpublished):**
  `Ctrl/Cmd+/` or the palette **Keyboard shortcuts** command opens a read-only
  lookup overlay (`Popup::Palette` in `PaletteMode::Shortcuts`) listing every
  localized shortcut group/action/keys from `keymap::groups()` so user
  overrides appear immediately. Filtering matches action, group or key
  combination; arrows move the highlight and Enter/click stay inert; Esc, the
  footer close or the backdrop close it. Command palette gains the **Keyboard
  shortcuts** entry (`Command::ShowShortcuts`, label `shortcutsSheet`).
  Validation: `milly-keymap` 14, native `app::tests::palette` 7, `aquilum-health`
  duplicates green. Next 0.7.1 slice: editor/formatting palette entries and
  settings-section jumps.
- [x] **0.7.1 UX - command palette and UX audit foundation (work in tree,
  unpublished):** added `docs/UX-AUDIT.md` (scenario matrix and prioritized
  gaps) and `docs/UX-ROADMAP.md` (0.7.1-0.8.0 packages, Books-plugin gate and
  invariants). `Ctrl/Cmd+Shift+P` opens a searchable command palette listing
  app global commands and active plugin commands with live shortcut hints
  (user overrides applied), per-command icons, category captions, filtered
  empty state and keyboard navigation; unavailable plugin commands and
  context-free file commands are hidden, running a command closes the palette
  first, and the note actions menu includes a **Command palette** entry with
  the desktop shortcut hint. Search cards gained an optional leading icon and
  `ResultCard::command`; the dev-only live metrics debug chord moved from
  `Ctrl+Shift+P` to `Ctrl+Shift+M`. Validation: `milly-keymap` 13, native
  `app::tests::palette` 5, `ui::keymap` 1, `ui::lint` 5, `milly-cli i18n
  check` (no missing or extra keys). Next 0.7.1 slice: shortcut cheat sheet
  overlay; editor/formatting palette entries follow. Menu rework and plugin
  manuals still await the user's menu/plugin remarks file.
- [x] **0.7.x UX pass from the 27.12.2026 feedback (work in tree,
  unpublished):** Reading view no longer reveals `#` on heading click; ordered
  lists renumber on deleting the first item; `double_line_break` defaults on
  in the editor and off in Reading; line numbers sit left and muted; inline
  code is medium-weight with a stronger token background; tables size columns
  dynamically, keep short `✓`/`✗` columns compact and rows near text height;
  the note scroll area allows reading past the last line by 75% of the
  viewport; the focus minimap renders a block preview instead of raw Markdown
  and outline clicks put the caret at line end; open notes get a dot in the
  tree, search and quick-open; the compact/phone note hides top chrome and the
  capsule on scroll down and restores them on scroll up; Reading hides the
  mobile keyboard; capsule search sits next to the mode switch without an
  ellipsis; callouts scale cleanly with reduced font/line height; narrow
  non-print Mermaid LR/RL diagrams re-layout to TD; Figures is off by default
  via `panel_tabs_rev` 3 migration. Desktop: attachment images/videos preview
  in the in-app viewer from the tree and wiki links; middle-click opens tabs
  from tree/search/quick-open and double-clicking the empty tab strip adds a
  tab; graph drags pull connected neighbours elastically and dragged nodes are
  drawn from live positions (no row-culling clip); image insertion uses
  `![[img.png]]` with `|width` only when wider than the column and Obsidian
  caption/resize/align forms parse; automatic figure numbering is removed end
  to end (plain captions/references, no figure list, no panel counters);
  HTML-to-Markdown now converts tables (inline cell markup preserved) and
  images. Settings: sidebar groups Settings / Built-in plugins / Third-party
  plugins; desktop settings are a floating non-dimming window moved by a
  header grip while compact is full-screen; Reading section removed (Reading
  follows editor fonts/width); book progress lives in the Books plugin and is
  gated by it; font selectors are only UI and Editor (plus Book in its plugin);
  numeric fields commit on Enter/blur; motion segmented thumb never sticks
  under gentle motion; starter-theme export is no longer a header quick
  action; spellcheck has a user exception dictionary (`editor.spellcheckExceptions`).
  Open follow-ups: plugin manuals/help tabs and full menu rework await the
  user's plugin/menu remarks file; more HTML examples are still needed for
  malformed browser copies. Validation: targeted native editor 321, notes 132
  (2 ignored), settings/dialogs, plugins 53, reader 7, ui::settings 69,
  ui::graph 4, ui::lint 5, core html 19, core settings 17, milly-export 20,
  milly-cli 14, spellcheck 9; full `cargo test --workspace --locked` passed
  (3143 passed, 0 failed, 61 ignored; native 1342/49, core 1003/12) plus all
  `aquilum-health` suites (architecture, crutches, dead_code, dependencies,
  duplicates, secrets) and `milly-cli i18n check` (no missing/extra keys).
- [x] **Milly 0.7.0 Beta published (27.12.2026):** versions `0.7.0`,
  `CHANGELOG.md` `[0.7.0] - 2026-12-27` and `docs/RELEASE-NOTES-0.7.0.md`
  cover rich HTML/DOCX formulas and Mermaid, native-only theme-adaptive
  Mermaid, math/table/card polish, reader paper card and progress, OS "Open
  with" on desktop/Android, and post-0.6.4 review hardening. Release-candidate
  gates passed: full workspace tests (3116 passed, 0 failed, 61 ignored;
  native 1319/49, core 1001/12, speech 25), clippy new crates, visual
  regression 86/86 (two markdown-end references refreshed), full
  `aquilum-health`, `milly-plugin-bases` 41, `milly-cli i18n check` and
  `git diff --check`; stale `milly-plugin-mermaid` clippy entries and unused
  `ratex-font` export dependency were removed. Tag `v0.7.0` is annotated at
  `530951c2` (advanced before publication from `b46e43ac` to bundle the NSIS
  association-cleanup template and macOS `.app.tar.gz` build step). Release
  run `52052065633` on `main` with `ref=v0.7.0` is green across preflight,
  Windows x64/arm64 (including clean install/update/uninstall with association
  cleanup), macOS x64/arm64, Linux, Android, signing and manifest: 14
  packages, 12 signatures, 13 platform entries including macOS, 30 assets.
  Published latest release with 30 assets:
  https://github.com/32odin/Milly/releases/tag/v0.7.0. Local `SHA256SUMS.txt`
  verified 29/29 files, published asset digests matched 29/29, live
  `latest.json` and `SHA256SUMS.txt` match the artifact byte-for-byte,
  `/releases/latest` redirects to `v0.7.0`, and the ignored live updater
  signature test passed.
- [x] **Linux CI green (30.12.2026):** Application checks (`52758774831`) and
  Visual regression (`52758774956`) are green on Linux `main`: clipboard/X11
  tests skip headless Linux (`system_clipboard_available()`), the blank-line
  caret test compares a font-independent baseline, the large-document relayout
  guard allows slow runners, Use Case stereotype and label spacing no longer
  overlap with Linux fallback fonts, the CLI open test uses platform executable
  names, the Git plugin manifest declares API version 18, sync OAuth tests
  accept the local `secrets.key.local` filename, the reader loose-book test
  waits 20s for the search index, and 26 Cyrillic/UI visual references were
  refreshed from the Linux `visual-references` artifact. `docs/TESTING.md`
  documents Linux-canonical visual references.
- [x] **Reader paper card and progress (27.12.2026):** flow reader pages draw
  a rounded `bg_surface` paper sheet with `border_subtle` and `elevation_md`
  shadow around the visible text columns; PDF keeps its page fill. A thin top
  progress bar uses `READER_PROGRESS_HEIGHT` with `bg_accent` fill following
  the reader fraction. Tests: native reader 51 + ui::lint 5 green.
- [x] **Rich export content (27.12.2026):** HTML/DOCX exports render fenced
  `math`, `$$` blocks, inline `$...$` formulas and `mermaid` diagrams as
  SVG/PNG instead of raw code; Mermaid maps the export colors to its theme,
  math inherits editor font size/foreground, and failures fall back to source.
  Tests: milly-export 20, milly-cli 14, export clippy clean, native check/ui::lint
  green.
- [x] **Export metrics follow editor typography (27.12.2026):** added
  `milly_export::Metrics` and `html_styled`/`docx_styled`; native derives font
  size, line height, max width and card radius from `editor_font_settings()`
  and `RADIUS_2XL`, CLI/defaults keep the previous profile. Tests:
  milly-export 18, milly-cli 13, export clippy clean, native check/ui::lint
  green.
- [x] **Bases notice chrome (27.12.2026):** Bases error/empty notices draw one
  outer embed card without a nested accent outline; message/hint layout stays.
  Validation: milly-plugin-bases 41 green.
- [x] **Graph focus halo (27.12.2026):** hovered/highlighted graph nodes draw a
  soft accent halo scaled by highlight falloff. Tests: native ui::graph 3 +
  render graph frame test green.
- [x] **Task checkbox outline (27.12.2026):** unchecked task checkboxes draw a
  hairline `border_default` ring inside the box; checked boxes keep the accent
  fill. Validation: native ui::editor 317, ui::lint 5, native check green.
- [x] **Graph edge clarity (27.12.2026):** raised minimum edge half-width and
  coverage at fit zoom so graph links stay readable in both themes. Tests:
  native ui::graph 3 + render graph frame test green.
- [x] **Media frame polish (27.12.2026):** image/video frames draw a subtle
  `border_subtle` hairline, pending video placeholders use `bg_surface_subtle`
  and play badges use `bg_scrim`/`text_on_accent`. Tests: native editor image
  12 + video 1 green.
- [x] **Token-driven export styles (27.12.2026):** expanded
  `milly_export::Colors` with theme semantic tokens (`heading`, `muted`,
  `subtle`, `surface`, `surface_strong`, `surface_stripe`, `code_bg`,
  `quote_border`) mapped from `theme::current()` in native and light defaults
  in CLI. HTML CSS consumes tokens directly; DOCX styles/table/code/quote/
  caption colors consume the same palette. Tests: milly-export 17 green,
  milly-cli 13 green, export clippy clean, native check and ui::lint green.
- [x] **Polished DOCX export (26.12.2026):** Word styles with Calibri defaults,
  heading spacing/colors, shaded code/inline code, Quote/Caption styles,
  styled table headers/zebra rows/cell margins and page margins.
- [x] **Polished HTML export (26.12.2026):** readable typography, rounded
  code/table/image/blockquote cards, striped rows, figure captions and
  responsive/print rules while keeping the offline CSP.
- [x] **Dataview list polish (26.12.2026):** Dataview `LIST` and `TASK` cards
  separate rows with soft `Tone::Grid` dividers; added a shape-loop test.
  Validation: native ui::editor 317, ui::lint 5, native check and
  aquilum-health green.
- [x] **Complete Mermaid gallery (26.12.2026):** expanded
  `vault_test/Notes/Галерея Mermaid.md` with timeline, gitGraph, xychart,
  treemap, block-beta, requirementDiagram, C4 and ZenUML; README updated.
  These sources already pass the Mermaid corpus tests.
- [x] **Canvas plugin polish (26.12.2026):** neutral Canvas frames/groups,
  edges and error borders now use host theme tokens, and toolbar actions draw
  as rounded surface pills; also fixed the Bases active-view pill geometry to
  a compact pill. Tests: milly-plugin-canvas 9, milly-plugin-bases 41,
  app::tests::plugins 58, native check and aquilum-health green.
- [x] **Card header bands (26.12.2026):** code blocks and typed callouts paint
  a subtle `bg_surface_subtle` header band clipped to the shared card radius,
  with the existing divider/icon/copy button on top. Validation: native
  ui::editor 316, ui::lint 5, native check and aquilum-health green.
- [x] **Rounded quote blocks (26.12.2026):** plain, nested and in-list Markdown
  blockquotes now draw on a subtle rounded surface token with the accent bar,
  matching callout card rhythm; callout cards keep their tone panels. Tests:
  native ui::editor 316, ui::lint 5, native check and aquilum-health green.
- [x] **Bases plugin polish (26.12.2026):** Bases plugin tables use host
  surface/border tokens for header, striped note rows, group/summary rows and
  subtle grid; list cards use a subtle border; the Table/List switch has an
  active pill. Tests: milly-plugin-bases 41, app::tests::plugins 58, native
  check and aquilum-health green.
- [x] **Table cards and plugin-scene chrome (26.12.2026):** Markdown tables now
  render inside the shared embed card with a subtle grid, header fill, row
  stripes, hover row/column/cell highlights and matching coordinate header
  highlights; Dataview tables use the same header/stripe tones and softer
  dividers; plugin scene blocks (`base`, Lua, music, etc.) get the same padded
  card frame as math/Mermaid/code. Added scene card metrics assertions and
  table card fill/outline parity tests. Validation: native ui::editor 316,
  app::tests::plugins 58, ui::lint 5, native check and aquilum-health green.
- [x] **Math cards and shared embed chrome (26.12.2026):** display math blocks
  now use the native renderer (the `milly.math` plugin still gates them) with
  `embed/math/style.rs` proportions and shared `embed/card.rs` chrome for
  math, Mermaid and code: one radius, surface/border, optional dark diagram
  glow, centered padded formula cards, theme/editor-size scaling, shrink-then-
  horizontal-scroll, print fit and unframed previews inside source code cards.
  Added card fill/outline parity tests for math and a wide formula sample in
  `vault_test`. Validation: native ui::editor 315, app::tests::plugins 58,
  ui::lint 5, native check and aquilum-health green.
- [x] **Mermaid chain labels and gallery (26.12.2026):** added
  `embed/mermaid/flowchart.rs` preprocessing so the bundled parser keeps all
  nodes/edges/labels for chained links (`-->|label|`, `-- label -->`,
  `-.->`, `==>`, `<-->`, `&` groups, `:::classes`, quoted labels, subgraphs)
  and normalizes chains into standalone statements. Added content-level
  regression tests across Mermaid corpus files and expanded `vault_test` with
  `Notes/Галерея Mermaid.md`, linked from `00 Начало.md`, `README.md`,
  `Диаграммы и математика.md` and `Правила форматирования.md`. Tests: native
  embed::mermaid 31, ui::lint 5, native check and aquilum-health green.
- [x] **Theme-adaptive global Mermaid style (26.12.2026):** added
  `embed/mermaid/style.rs` with shared typography, padding, radii, gaps, line
  widths, arrow sizes, dash pattern and editor-font scale (0.9–1.25). Mermaid
  diagrams now read `theme::current()` palette levels so accent/custom vault
  themes affect nodes and edges; `Shade` gradients/line alphas softened for
  calmer light/dark contrast; node padding/width and radii unified. Tests:
  native embed::mermaid 22, app::tests::plugins 58, ui::lint 5, native check
  and aquilum-health green.
- [x] **Native-only Mermaid diagrams (26.12.2026):** `Lang::Mermaid` always
  routes to `embed::mermaid`; the built-in `milly.mermaid` SVG plugin, its
  settings/i18n entries, workspace member, native dependency and CLI builtin
  entry were removed. Legacy profiles listing `milly.mermaid` still load and
  draw natively. ADR-0074 added; docs and `vault_test` updated. Validation:
  milly-i18n 6, milly-plugin-system 58, CLI plugin 1, core mcp::profile 5,
  native embed::mermaid 21, settings schema 43, app plugins 58, ui::lint 5,
  native check and aquilum-health green.
- [x] **Review fix M13 - complete bounded unpacking and streamed updates
  (26.12.2026):** reader ZIP now caps entries at 64 MiB and cumulative
  unpacking at 256 MiB, validates local/central headers, declared vs actual
  sizes and CRC, and uses bounded reads with fallible allocation. Updater
  downloads stream to `update-payload.part` (512 MiB capped for header and
  actual bytes), verifies minisign from disk (streaming pre-hashed mode,
  legacy fallback), renames to the verified payload only on success, cleans
  temp files on failure/handoff, and apply paths consume the verified file
  instead of bytes in memory. Tests: milly-reader 7, updater 14 (1 ignored);
  milly-reader clippy clean, native check green. All H2/M11/M13 full-fidelity
  follow-ups are now closed.
- [x] **Review fix M11 - complete safe export (26.12.2026):** HTML export now
  renders Markdown events directly (escaped raw HTML, filtered links, safe
  event-level images, highlight tokens, CSP/no-referrer) instead of scanning
  generated HTML; DOCX uses the same canonical-path image scope and link
  filter. Local images outside the note folder/vault (including escaping
  symlinks) require `ExportOptions.allow_external_images` /
  `milly-cli export --allow-external-images`; remote images are never fetched.
  Tests: milly-export 15, milly-cli export 3, native notes::page 14; clippy
  clean for milly-export. Remaining optional full-fidelity follow-up: M13.
- [x] **Review fix H2 - complete move preview (26.12.2026):** desktop
  "Move to vault" now runs `transfer::preview` in the background, shows a
  danger confirmation listing the note, moved attachments and shared
  attachments kept in the source, and executes that exact `TransferPlan` only
  after confirmation. Cancel/preview errors leave source and vault untouched.
  Tests: core files::transfer 18, native app::tests::notes::transfer 6,
  milly-i18n 6; locale JSON validated. Remaining optional full-fidelity review
  follow-ups: M11 and M13.
- [x] **Review fix L5 - pinned CI actions and tool versions (26.12.2026):** all
  workflow actions pinned by full commit SHA; `dtolnay/rust-toolchain` uses
  explicit `1.100.1`; `cargo-deny-action` sets `rust-version: 1.100.1`;
  `cargo-ndk` pinned to `4.1.2`; Rust jobs log `rustc -Vv`, `cargo -V`,
  `cargo install --list` and tool versions; pin policy/update cadence and pin
  list documented in `docs/RELEASE.md`. All workflow YAML parsed. All 40
  review findings have fixes (including earlier documented partial/simplified
  scope for H2, M11 and M13).
- [x] **Review fix M8 - platform-protected tokens (26.12.2026):** moved
  platform key backends into `milly-secrets` (Windows DPAPI, macOS Keychain,
  Linux Secret Service with `0600` local fallback) and sealed cloud OAuth
  tokens and the MCP token with the app-level key. Legacy plaintext account
  and MCP token files migrate on open; `settings.json` stays redacted; MCP
  stdio reads the sealed token; cloud reconnects keep the key outside cloud
  folders; rollback snapshots expire after 7 days and are capped at 8 MiB per
  entry / 16 MiB total. ADR-0073 added. Tests: milly-secrets 5, sync oauth 11,
  core settings 12, sync service 23, journal 8, MCP 25, native secret 1;
  full core 1000 passed / 12 ignored, aquilum-health green, native check green,
  milly-secrets fmt/clippy green; macOS/Android cross-checks of milly-secrets
  compile. Remaining review item: L5 action pinning/tool versions.
- [x] **Review fix H10 - release signing isolation (26.12.2026):** manual ref
  restricted to `main`/`vX.Y.Z` and pinned to one preflight SHA with
  `--locked`; build jobs have no signing secrets and upload unsigned packages;
  new `sign-desktop`/`sign-android` jobs in the `release-signing` environment
  sign artifacts without checking out project code, verify Android certificate
  digest and updater signatures. Android Gradle produces an unsigned release
  APK when signing variables are absent; local unsigned release Gradle build
  passed, workflow YAML parsed. GitHub environment protection rules must be
  configured in repository settings. Remaining static-only: M8 OS credential
  storage, L5 action pinning.
- [x] **Review fix M6 — MCP journal ownership (26.12.2026):** moved the MCP
  journal to SQLite (`mcp-journal.sqlite3`) with transactionally allocated IDs,
  per-instance owner locks for live pending confirmations, one-time legacy JSON
  migration and durable pending journaling before dangerous writes (journal
  errors now abort the write). Tests: MCP journal 5, MCP tools 25, MCP transfer
  9; native check green. Remaining static-only: H10 full signing isolation, M8
  OS credential storage, L5 action pinning.
- [x] **Review fixes batch 4 — remaining code safety (26.12.2026):** addressed
  M9 (Yandex truncated listing/version check), M11 (export image confinement,
  raw HTML escaping, unsafe link filtering), M14 (search keeps entries on
  incomplete walks/transient metadata errors), M15 (instance delivery waits
  for port, requires ack, reports failures), M16 (Git readers bounded by
  deadline), L4 (manual workflow inputs via quoted env). Tests: core search
  sync 3, git 6, milly-export 13, native instance 3, updater 4 (1 ignored);
  native check green. Remaining static-only items: H10 signing isolation, M6
  journal multi-process ownership, M8 OS credential storage, L5 action
  pinning/tool version logging.
- [x] **Review fixes batch 3 — medium hardening (26.12.2026):** addressed M7
  (damaged settings/secrets preserved read-only), M10 (sync path containment),
  M12 (CLI export `--force`/no source overwrite/temp atomic write), M13
  (reader ZIP and update download limits), M17 (CI path coverage), M18/H10
  partial (single preflight SHA + `--locked` builds), M19 (explicit all-signed
  release verification), M20 (removed unused `ratex-parser` patch and fixed
  notices), M21 (secret store merges latest file on write), M22 (per-profile
  update attempt dir/unique staging), L1 (SemVer), L2 (Android versionCode
  bounds), L3 (architecture dependency package aliases), L6/L7 (deny comment,
  package-lock/notices versions). Tests: core settings 11, secrets 4, sync
  scope 3 and safety 7, CLI export 2, reader 4, updater 4, architecture 2;
  native check and Android debug Gradle build green. Remaining: H10 signing
  isolation, M6/M8/M9/M11/M14–M16/L4–L5 and other static-only items.
- [x] **Review fixes batch 2 — saves, canvas and update handoff (26.12.2026):**
  addressed H3 (always hash-check saves, content-based reload), H4 (held
  background buffers after leaving a tab, retry/notice, close blocked while
  unsaved), H6 (full-content cross-vault attachment compare), H7/M5 (safe
  Canvas traversal, canonical root check, base-hash writes, ordered undo/redo
  stacks, Base view hash check), H9 (missing remembered vaults are skipped but
  kept, usable_vault also checks read_dir) and H11 (host saves all windows
  before update handoff). Tests: native workspace 6, note 4, saving 6,
  updater 2, canvas 7, core MCP transfer 9; native check green.
- [x] **Review fixes batch 1 — data safety (26.12.2026):** addressed static and
  dynamic review findings H1, H2, H5, H8, M1, M2, M3 and M4. Attachment
  transfer reserves destination names across the plan, copies with
  `create_new`, verifies copies, cleans partial output, keeps shared sources,
  trusts only explicit file fields, rejects paths escaping the canonical note
  folder and rewrites only parsed reference ranges. MCP full confirmations
  verify previewed targets and hashes (append/prepend remain merge-safe),
  preview hashes come from the diffed bytes, CRLF preview offsets use the
  normalized text while keeping the raw hash, multi-page splices track ranges
  across pages, and batch moves preflight duplicate targets/unreadable scans.
  Broken `vault.toml` falls back to safe mode. Tests: core transfer 17, files
  13, parser 9, MCP 24, MCP transfer 8, plugin profile 9. Remaining review
  findings are tracked in the static/dynamic reports for follow-up batches.
- [x] **Android "Open with" Markdown/text and add-to-vault (26.12.2026):**
  `RelayActivity` accepts `ACTION_VIEW` for `text/markdown`,
  `text/x-markdown` and `text/plain` with `content://`/`file://`;
  `MainActivity` copies the document into a private cache file and hands the
  path to Rust, which opens it as a loose note in read-only Reading view with
  a notice. The compact capsule offers Add to vault for loose notes; choosing
  a folder from the searchable current-vault menu copies the note, opens the
  saved copy, keeps the cached source and dismisses the external notice.
  Desktop copy/move uses the same in-app menu when a vault is open; mobile
  hides Move to vault. `.markdown` is recognized by core/content discovery and
  wiki-link stripping. Validation: core paths 14, content 46, native transfer
  5 / capsule 6 / open_file 6, transfer helper 1, `ui::lint` 5, `aquilum-health`
  and i18n check, plus emulator smoke on the debug APK: `content://` and
  `file://` Markdown and `text/plain` opens, Reading mode read-only, Live edit
  switch, folder-menu copy to Vault root, source kept, notice cleared.
- [x] **Desktop `.md` file associations (26.12.2026):** installed Windows NSIS
  and macOS bundles plus Linux desktop entries register `.md`/`.markdown` as
  Markdown documents (`text/markdown`). Desktop CLI accepts positional paths
  and `file://` URIs as well as repeated `--open`; loose files open in tabs or
  a single-file window, and second launches forward them to a matching open
  window or a new single-file window. macOS open-file/open-URL Apple events
  are bridged into the instance request queue. Tests: args 3 (positional/file
  URIs/unknown flags), instance 3 (multi-open request), workspace 6; packaging
  metadata/Info.plist/desktop/Flatpak files updated. Release workflow checks
  associations after install.
- [x] **Stale remembered vaults fixed (26.12.2026):** desktop startup now
  chooses only an existing readable vault folder via `system::usable_vault`
  and removes missing/unreadable workspace records from the list; if none
  remain, Milly opens the empty welcome workspace instead of watching/indexing
  a vanished folder. The shared predicate is used by startup, external API
  headless selection, vault-switch and forget-fallback. Tests: `workspace::tests`
  4 passed (including skip/forget with valid fallback and empty-list cleanup),
  `app::tests::panels::workspaces` 9 passed, full `aquilum-health` green,
  `git diff --check`; no UI or i18n changes.
- [x] **Formatting rules guide in vault_test (26.12.2026):** added
  `vault_test/Notes/Правила форматирования.md` — a Russian quick reference for
  base Markdown, wiki links/embeds, inline tags, callouts and list callouts,
  highlights and colors, image captions/figures/labels, math/Mermaid/Dataview/
  Bases syntax and editor input settings. Linked from `vault_test/README.md`,
  `00 Начало.md`, `Оформление и сноски.md` and `Диаграммы и математика.md`;
  wiki links validated; `docs/COOKBOOK.md` points to keeping it current.
- [x] **vault_test demo vault (26.12.2026):** added `vault_test/` with six
  project notes, standalone/fenced Bases examples (formulas, summaries,
  grouping, filters/sort/limit), optional `bases.kanban` / `bases.cards` /
  `bases.calendar` views, Mermaid Kanban and diagrams, Dataview queries/tasks,
  JSON Canvas, daily notes, templates, Markdown/callout/image examples and
  `.milly/vault.toml`; `README.md` and `00 Начало.md` document the tour and
  catalog plugins. Committed as `b2ed4548`.
- [x] **Milly 0.6.4 Beta published (26.12.2026):** versions `0.6.4`,
  `CHANGELOG.md` `[0.6.4] - 2026-12-26` and `docs/RELEASE-NOTES-0.6.4.md` cover
  the post-0.6.3 security audit, plugin settings placement, vault-switch choice
  dialog, named profiles and `vault_test`. Release-candidate gates passed:
  full workspace tests (3046 passed, 0 failed, 61 ignored; native 1288/49,
  core 978/12, speech 25), clippy new crates, visual regression 86/86, full
  `aquilum-health`, `cargo deny check`, `milly-cli i18n check` and
  `git diff --check`. Tag `v0.6.4` is annotated at `3f068f33`. Run
  `51898302623` (macos-15-intel) failed only on macOS runner acquisition;
  switched to `macos-26-intel` (`841d53d2`) and fresh run `51899897991` is green
  across all jobs including macOS x64/arm64 and manifest (14 packages, 12
  signatures, 13 platform entries including darwin). Published latest release
  with 30 assets: https://github.com/32odin/Milly/releases/tag/v0.6.4. Live
  `latest.json`/`SHA256SUMS.txt` match byte-for-byte, all 30 asset digests match,
  and the ignored live updater signature test passed. Next major scope: 0.7.0
  UX/correctness improvements.
- [x] **Named CLI profiles (26.12.2026):** ADR-0072 adds `--profile <name>` to
  the desktop app and `milly-cli`; data lives in `<app-data>/profiles/<name>`
  (portable `data/profiles/<name>`) with separate instance lock/port,
  `settings.json` (MCP port/token/journal), UI state/search/history, secrets,
  sync and window state. Profile names are validated as one safe folder
  component (Unicode allowed; path separators, reserved Windows device names,
  trailing dot/space and leading/trailing whitespace rejected) and conflict with
  `--data-dir`. `--mcp-stdio` accepts `--profile`/`--data-dir` and reads that
  profile's settings; Codex snippet includes `--profile`. Profile name is
  appended to OS title and Windows menu labels (`Milly (beta)`); no profile
  switcher UI. Docs: README/README.ru, `docs/CLI.md`, `docs/ARCHITECTURE.md`,
  ADR-0072; BACKLOG §11 is now fully done. Tests: `aquilum-core` paths 19
  (profile validation/dir) and MCP stdio endpoint 1; `aquilum-native` args 2,
  windows 5, instance 3 (independent profile locks/ports), MCP snippet 1;
  `milly-cli` 11 (profile parsing/conflict and open arguments). Validation:
  `cargo check -p aquilum-native --tests`, `ui::lint` 5/5, `milly-cli i18n
  check` (2 languages), full `aquilum-health` green, visual regression 86/86
  (no reference changes), `git diff --check`; isolated-APPDATA CLI smoke created
  only `dev.milly.app/profiles/beta` and rejected `--profile ../bad`.
- [x] **Vault switch destination dialog (26.12.2026):** selecting another vault
  in a non-empty desktop window (workspace row, Open folder, cloud vault,
  drag-and-dropped vault folder) now asks **Open in this window** / **Open in a
  new window** via the shared `ChoiceDialog` (Cancel/Esc/backdrop cancel, safe
  Cancel focus, Tab trap, en/ru strings, `CHOICE_DIALOG_WIDTH`). Empty windows
  open the first vault directly; compact layouts and Android stay in the current
  window; a vault already open in another window is focused with an info notice
  instead of duplicated (window directory entries now carry the vault path).
  Cloud vaults create the folder and enable sync only after a choice, including
  for a new window. Covers BACKLOG §11 item 1; item 2 (named profiles) remains
  optional. Tests: `ui::dialog::confirm` choice routing, `app::tests::panels`
  choice/cancel/new window/empty/already-open/picker/drag-drop/compact/Tab,
  pure desktop=false helper test. Validation: `cargo check -p aquilum-native
  --tests`, `ui::lint` 5/5, `milly-cli i18n check` (2 languages), full
  `aquilum-health` green, visual regression 86/86 (no reference changes),
  `git diff --check`.
- [x] **Plugin-owned settings placement (26.12.2026):** Settings navigation now
  lists only application sections (`Section::APP_SECTIONS`) with System last;
  plugin-owned settings never appear as application rows. Settings registered
  by plugins and native built-in plugin pages (`milly.speech` → Dictation,
  `milly.books` → Reader) live on that plugin's page inside the unified
  `Plugins` section (Built-in / Third-party scopes), with the native intro
  card and embedded native blocks for enabled built-ins. Built-in and
  third-party rows show the **Settings** button only when that plugin
  contributes settings; disabled built-ins and plugins without settings show
  no button. Global app settings search skips plugin-owned sections and legacy
  `BuiltinPlugins`; plugin pages keep their own search. Legacy saved
  `dictation`/`reader` selections reopen the owning plugin page when enabled,
  otherwise fall back to Plugins → Built-in list. Removed
  `Action::ShowSection(Section)` and `SettingsDialog.plugin_pages`;
  `Action::PluginOpen(id)` is the single path to plugin pages. Updated
  FigCraft generator/previews (25 previews, new `plugin-dictation-light.png`
  and `plugin-kanban-light.png`/`plugin-kanban-dark.png`, removed
  `plugin-bases-*`), `docs/DESIGN.md` and composer intro strings.
- [x] **Daily notes legacy lookup fix (26.12.2026):** `milly.daily-notes` now
  declares `vault_read` alongside `vault_write`. After M-07 made
  `KernelVault::exists` require `vault_read`, `daily.open` had stopped reusing
  an existing root `YYYY-MM-DD.md` note and created a duplicate in
  `Daily notes/`. Existing regression test passes.
- [x] **Health gate cleanup (26.12.2026):** `core::git::wait_with_timeout`
  spawns pipe readers through `aquilum_core::threads::spawn`, and duplicated
  child cleanup / rollback-state / writable-path blocks were extracted in
  `core/src/git.rs`, `core/src/mcp/mod.rs` and `kernel/src/vault.rs`. Full
  `aquilum-health` passes; core git/mcp and kernel vault tests pass.
- [x] **Milly 0.6.3 Beta published (24.12.2026).** Tag `v0.6.3` is annotated at
  `44cad111`; green Release run `51615860508` (`main` `cfe64152`,
  `ref=v0.6.3`, `skip_macos=true`) built Windows x64/arm64 NSIS + portable ZIP,
  Linux AppImage/deb/rpm/Flatpak/AUR and Android APK, and the manifest verified
  10 packages, 10 signatures, `latest.json` (9 platform entries, no darwin) and
  `SHA256SUMS.txt`. Published as latest release with 24 assets:
  https://github.com/32odin/Milly/releases/tag/v0.6.3. Live feed/checksums match
  the artifact byte-for-byte, all 24 asset digests match, and the ignored live
  updater signature test passed. macOS packages were deferred to the next larger
  slice because all hosted macOS pools cancelled before runner acquisition
  (`actions/runner-images#15291`) and no macOS test hardware is available;
  macOS `0.6.2` remains the current Mac build. `skip_macos` stays `false` by
  default for future full releases.
- [x] **Live self-update smoke 0.6.1 → 0.6.2.** Installed the published
  0.6.1 x64 NSIS build silently into `%LOCALAPPDATA%\Milly` and launched it
  with an isolated APPDATA. The updater fetched the live Milly feed, verified
  the signed installer, handed off through the helper and ran the silent
  installer with `/R`; registry `DisplayVersion` became `0.6.2`, the app
  relaunched with a window, `update-attempt.json` was cleared, window state
  saved on WM_CLOSE, and uninstall `/S` removed the app and registry entry
  while keeping data.
- [x] **Speech/transcription smoke** (0.6.0 follow-up): downloaded the
  Accurate tier (~291.6 MB) into an isolated root and ran the ignored streaming
  session test with a synthetic 16 kHz Russian recording; 11 drafts and two
  final transcripts (including punctuation) passed. Physical microphone capture
  remains hardware-dependent; simulated microphone/echo tests cover the logic.
- [x] **Editor/editor-ui/content extraction series (24.12.2026):** moved the
  remaining pure editor presentation/content helpers into `milly-content`,
  `milly-editor` and `milly-editor-ui` with thin native adapters, ending at
  `2ed85207`. Remaining `milly-editor` widgets/layout and `core/src/sync`
  orchestration are mostly host-bound (`Core`, SQLite, filesystem,
  Masonry/theme). The next structural step is an ADR for `core/src/speech`
  model/plugin contracts before extraction. Do not take features from
  `BACKLOG §9–11`.
- [x] **Speech model/plugin-contract ADR (24.12.2026):**
  `docs/adr/ADR-0068-speech-crate-and-model-contracts.md` defines the leaf
  `milly-speech` crate boundary, host-owned model catalog with injected
  downloader, and unchanged observation-only `SpeechApi` (`API_VERSION` stays
  15).
- [x] **Speech crate extraction (24.12.2026):** moved the engine/audio
  pipeline, model catalog/store and WAV/file transcription into the leaf
  `milly-speech` crate; `aquilum-core::speech` now only wires the TLS/proxy
  downloader and thread spawner/defaults and re-exports primitives; native
  dictation remains host capture/UI. `milly-speech` tests (25 passed, 6 ignored
  model smoke tests in core), workspace check, clippy and health gates passed.
- [x] **Speech smoke after extraction (24.12.2026):** ran the ignored
  Accurate-tier streaming test through the `aquilum-core::speech` adapter with
  the existing isolated model root and `russian-16k.wav`: 1 passed, 11 drafts,
  final Russian transcription with punctuation.
- [x] **Sync tail audit (24.12.2026):** remaining `core/src/sync` files are
  host-bound (`Core`, files gate/history, SQLite records, fs scan/apply,
  remote/cloud wiring). Pure decision/view/scan/status/role/halt/watcher
  primitives already live in `milly-sync`; no clean extraction remains, so the
  architecture extraction phase is closed.
- [x] **Security audit slice 1 (25.12.2026):** M-02 (Lua/plugin command edits
  gated by `vault_write` via fail-closed `EditorQueue`, `milly.hello` declares
  the permission) and M-07 (`exists` requires `vault_read`) are fixed;
  `milly-kernel` 83 passed, `milly-plugin-hello` builds, docs updated.
- [x] **Security audit slice 2 (25.12.2026):** M-01 owner-scoped secrets
  (ADR-0069, API v16): `Host::secrets()`/`ctx.secrets` expose only the running
  plugin's own secret settings; host-only and other packs' secrets are absent
  from commands and `check`. `milly-api`/`milly-kernel` (85 passed),
  `milly-plugin-git`/`milly-plugin-system` and native secret test green.
- [x] **Security audit slice 3 (25.12.2026):** M-03 safe path resolver
  `core::search::paths::resolve_inside` used by `KernelVault` and MCP
  `Vault::any_path`, rejecting symlink/junction escapes and dangling links;
  `.milly` checked canonically. Core MCP vault 8 tests, kernel vault 15 tests
  green.
- [x] **Security audit slice 4 (25.12.2026):** M-04 versioned `VaultApi`
  writes (ADR-0070, API v17): `read_versioned` + hash-checked `write` with
  `write_force`; `milly.bases` uses it, `milly.daily-notes` creates with
  `None`. Kernel 87 tests, bases 40, git 2, native check green.
- [x] **Security audit slices 5–7 (25.12.2026):** M-05 resumable MCP
  rollback (skip already-restored files, persist per-step progress), M-08 Git
  timeouts (15s local / 60s sync), 2 MiB output cap and background
  pull/push with status notices, M-06 rusqlite 0.41.1 /
  libsqlite3-sys 0.39.1, RUSTSEC-2026-0459 removed and sources tightened.
  Core 974 tests, sync 54, git 5, native git panel 2 green.
- [x] **Security audit remaining hardening (25.12.2026):** `manifest.entry`
  is validated inside the pack folder through `resolve_inside`, and a failed
  `set_memory_limit` returns `Error::Activation`; tests
  `a_manifest_entry_cannot_escape_the_pack_folder` and
  `a_pack_cannot_exceed_the_lua_memory_limit` pass (kernel Lua 28 passed).
- [x] **Callback panic hardening (25.12.2026):** command/check/event/plugin
  activation callbacks are wrapped in `catch_unwind`; owner, permissions and
  command registration are restored after a panic. `milly-kernel` 90 passed.
  TOCTOU between `document::atomic` hash check and commit is documented as a
  residual limitation requiring OS-level locking.
- [x] **MCP plugin profile parity (25.12.2026):** `mcp::profile` now lists
  `milly.vim` and `milly.git` as opt-in built-ins (`DEFAULT_OFF`), matching
  `milly-plugin-system`; MCP profile tests pass (5). Security audit series is
  complete. The general checklist (MCP auth/confirmations/journal, vendor
  forks, update signing, licenses) was reviewed without confirmed defects;
  `THIRD_PARTY_NOTICES.md` now covers all vendored crates accurately.
- [x] **Conditional write locking (25.12.2026):** ADR-0071 adds `WriteLock`
  (per-path sidecar lock + exclusive target file lock, 5s timeout) around the
  hash check and `AtomicWriteFile::commit`; all Milly writers serialize and
  cooperative/mandatory OS locks protect the critical section. `files::` 87
  tests pass; residual Unix uncooperative-writer caveat is documented.
- [x] **Command scene-hit arguments (30.12.2026):** API v18 (ADR-0075). Scene
  hits `command:<id>|<arg>` run the command with `Host::command_argument()`;
  Lua sees `ctx.args.value`. The argument is cleared after each run and the
  existing permission/owner path is unchanged. Tests: `milly-api` 27,
  `milly-kernel` `command_context_receives_the_scene_hit_argument`,
  `aquilum-native` `a_scene_command_hit_passes_its_argument_to_the_plugin`.
  Unblocks the `symbols.insert` emoji/custom-favorite update in
  `milly-extras`.
- [ ] **Next product milestone:** choose the next larger feature/version scope
  (for example Chinese localization §9.2 when a translator is available, or
  prepare the next release with macOS packages once test hardware or a healthy
  hosted runner pool is available).
- **Local build note:** use a separate `CARGO_TARGET_DIR` for every temporary
  worktree; sharing one target directory across worktrees can leave stale
  rlibs and confusing compile/test failures.

State at handoff: **Milly 0.7.3 Beta is published** as the latest release at
tag `v0.7.3` (`6dbe593a`) from green Release run `52778755052` with
`skip_macos=true` across Windows x64/arm64, Linux, Android, signing and
manifest: 24 assets (macOS packages deferred while the `macos-26-intel`
hosted runner pool is unavailable); local/live checksums match and the live
updater signature test passed. `main` has the single Mermaid Next pipeline
with semantic parity complete, green Linux Application checks and Visual
regression, and refreshed 0.7.3 docs. Optional Windows manual smoke remains;
the next milestone scope is open.

## Now

- Mermaid syntax compliance kickoff (29.12.2026): added
  `docs/MERMAID-COMPLIANCE.md` with the official v13 family matrix and update
  routine; known unsupported families (`agentflow`, `cynefin`,
  `eventmodeling`, `ishikawa`, `json`/`yaml`, `railroad*`, `swimlane`,
  `treeView`, `usecase`, `venn`, `wardley`) now show a localized explicit
  “not supported yet” card instead of disappearing; added
  `vault_test/Notes/Mermaid — новые семейства.md` with examples for those
  families and linked it from the test-vault README and start note. Tests:
  `ui::editor::embed::mermaid::tests::unsupported_official_families_show_an_explicit_card`.
  Next slices: wrap the current renderer as the Classic engine, then build the
  Next parser/model/layout and grow official fixtures/gallery examples.
- Milly 0.7.0 Beta published (27.12.2026):
  https://github.com/32odin/Milly/releases/tag/v0.7.0 (tag `v0.7.0`
  annotated at `530951c2`, 30 assets, latest). Full workspace tests
  3116/0/61, clippy, visual 86/86, health, i18n; Release run `52052065633`
  green across Windows x64/arm64, macOS x64/arm64, Linux, Android, signing and
  manifest; 14 packages, 12 signatures, 13 platform entries including macOS;
  local and live checksums/digests match and live updater signature test
  passed. Linux Application-checks clipboard/caret failures were fixed on
  30.12.2026.
- Android "Open with" + add-to-vault (26.12.2026): `ACTION_VIEW` for
  Markdown/text documents from file managers copies the `content://`/`file://`
  document to a private cache file and opens it read-only in Reading view with
  an external-document notice; the compact capsule switches to Live/Source or
  offers **Add to vault** for loose notes, opening a searchable folder menu of
  the current vault and copying into the chosen folder (source kept, saved copy
  opened, notice cleared). Desktop loose-note copy/move uses the same in-app
  menu when a vault is open; mobile hides **Move to vault**. `.markdown` is
  accepted by core/content note discovery and wiki links. Verified by targeted
  tests and an x86_64 debug APK emulator smoke (`content://` and `file://`
  `.md`/`.txt`, reading view, edit switch, folder menu transfer).
- Milly 0.6.4 Beta published (26.12.2026):
  https://github.com/32odin/Milly/releases/tag/v0.6.4 (tag at `3f068f33`, 30
  assets, latest). Full workspace tests 3046/0/61, visual 86/86, health, deny,
  i18n; Release run `51899897991` green with macOS x64/arm64 via
  `macos-26-intel`; manifest verified 14 packages, 12 signatures, 13 platforms;
  live feed/checksums/digests match and live updater signature test passed.
  Optional follow-up: Windows debug manual smoke and self-update smoke.
- `vault_test/` demo vault (26.12.2026): 28-file sample vault with project
  metadata, Bases tables/formulas/summaries/groupBy, optional
  Kanban/Cards/Calendar views, Mermaid Kanban, Dataview, Canvas, daily notes,
  templates and Markdown examples; README/`00 Начало.md` tour; YAML/JSON/links
  and CLI search smoke passed. It is a living demo vault: extend/update its
  examples when formatting features, behavior or display rules change (see
  `docs/COOKBOOK.md`).
- Named CLI profiles (26.12.2026):
  `--profile <name>` resolves to `<app-data>/profiles/<name>` (portable
  `data/profiles/<name>`) in the desktop app, `milly-cli` and `--mcp-stdio`;
  validation lives in `aquilum_core::paths::validate_profile`/`profile_dir`, the
  app shows the profile suffix in title/window labels and passes it into MCP
  snippets. All validation gates pass.
- Vault switch destination dialog (26.12.2026):
  `ChoiceDialog` in `ui/dialog/confirm.rs` (cancel + secondary + primary,
  `CHOICE_DIALOG_WIDTH`, safe Cancel focus, layer Enter disabled) asks on a
  non-empty desktop window whether to open a selected vault here or in a new
  window; empty windows, compact/Android and already-open vaults behave as
  specified in BACKLOG §11.1. Tests cover choice/cancel/Esc/new-window, cloud
  folder/sync preparation, picker/drag-and-drop, compact, focus Tab wrap,
  already-open focus notice and desktop=false logic; `ui::lint`, i18n check,
  full `aquilum-health` and visual regression 86/86 pass.
- Milly 0.6.3 Beta published (24.12.2026):
  versions `0.6.3` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
  `aquilum-app/package.json` and `aquilum-app/Cargo.lock`; `CHANGELOG.md`
  `[0.6.3] - 2026-12-24` and `docs/RELEASE-NOTES-0.6.3.md` describe the
  maintenance/polish release. Release-candidate gates are green:
  `cargo test --workspace --locked` (3011 passed, 0 failed, 61 ignored),
  clippy `--no-deps -D warnings` for the new crates, visual regression 86/86,
  full `aquilum-health`, local `cargo deny check`, `milly-cli i18n check` (2
  languages, no missing/extra keys), `git diff --check`. Tag `v0.6.3` is
  annotated at `44cad111`; Release run `51615860508` on `main` `cfe64152` with
  `skip_macos=true` built Windows/Linux/Android and `manifest` passed (10
  packages, 10 signatures, 9 platform entries in `latest.json`, no darwin
  entries). Published latest release:
  https://github.com/32odin/Milly/releases/tag/v0.6.3 with 24 assets. Live
  `latest.json`/`SHA256SUMS.txt` match byte-for-byte, all 24 asset digests match,
  and `updater::tests::verifies_real_release_signature` passed against the live
  feed. macOS packages are deferred to the next larger slice; macOS `0.6.2`
  stays current. Optional follow-up: Windows debug manual smoke for `0.6.3`.
- Post-extraction speech smoke and sync audit (24.12.2026):
  ignored Accurate-tier streaming test passed through `aquilum-core::speech`
  with existing model root (`russian-16k.wav`, 11 drafts, final punctuation);
  `core/src/sync` tail audited and remaining files are host-bound, so
  architecture extraction phase is closed. Next: choose next product
  milestone/release scope.
- Speech crate extraction (24.12.2026):
  `milly-speech` now owns the engine/audio pipeline, model catalog/store,
  WAV decode and file transcription (ADR-0068); `aquilum-core::speech` keeps
  thin TLS/proxy downloader and thread adapters with source-compatible
  wrappers; `native/src/dictation` unchanged as host capture/UI. Health gates
  include the new leaf crate. Tests: `milly-speech` 25 passed; core speech
  smoke 6 ignored; workspace check, CLI ingest test and full health passed.
- Speech crate/model contracts ADR (24.12.2026):
  added `ADR-0068-speech-crate-and-model-contracts.md`; `milly-speech` is
  planned as a leaf crate for engine/pipeline/catalog/store with injected
  downloader/thread policy, while `SpeechApi`/`SpeechEvent` stay
  control/status/observation-only and models stay host-owned. Next slice:
  extract catalog/store/file helpers first.
- Handoff refresh (24.12.2026): `docs/NEXT.md` next tasks/state and
  `docs/ARCHITECTURE.md` extraction status updated after the editor,
  editor-ui and content extraction series; speech ADR is the next structural
  decision, remaining editor widgets/layout and sync orchestration are
  host-bound.
- Media overlay geometry extraction (24.12.2026):
  `milly_editor_ui::media::overlay` now owns `MediaHit`, toolbar
  widths/rects/items, grip, minimum media width and overlay hit priority;
  native `MediaView` keeps only player-control hit mapping and re-exports
  `MediaHit`. Tests: `milly-editor-ui` 29, native `ui::editor::embed` 37;
  clippy `milly-editor-ui` clean.
- Panel geometry extraction (24.12.2026):
  `milly_editor_ui::panel` now owns header padding/height, digit gutter width
  and header button placement; native `embed::panel` keeps token metrics,
  colors and painting. Tests: `milly-editor-ui` panel 3, native
  `ui::editor::embed` 37; clippy `milly-editor-ui` clean.
- Find active-block filtering extraction (24.12.2026):
  `milly_editor::search::select_only` now filters block matches to the
  requested global active index; native `Search::ranges` delegates.
  Tests: `milly-editor` search 6, native widget matching 2; clippy
  `milly-editor` clean.
- Line diff and change derivation extraction (24.12.2026):
  `milly_content::diff` now owns line diff/hunk primitives and core merge
  re-exports them; `milly_editor::change::between` derives narrowed
  line/word changes from text, and native `change::between` only converts
  rope input. Tests: `milly-content` diff 2, `milly-editor` change 11, core
  merge 25; clippy `milly-content`/`milly-editor` clean.
- Blank-line collapse extraction (24.12.2026):
  `milly_editor_ui::layout::{BlankLine, collapses_blank}` owns empty-line
  collapse conditions and caret/selection span checks; native document
  delegates. Tests: `milly-editor-ui` 25, native `ui::editor::document` 53;
  clippy `milly-editor-ui` clean.
- Media image fit extraction (24.12.2026):
  `milly_editor_ui::media::layout::image_rect` now owns cover-fit placement
  and scale math for cropped images; native media painting delegates.
  Tests: `milly-editor-ui` 24, native `ui::editor::embed` 37; clippy
  `milly-editor-ui` clean.
- Prose paste helper extraction (24.12.2026):
  `milly_editor::markdown` now owns `is_bare_url`, `separate_pasted_frontmatter`
  and `overlaps`; native paste keeps only the frontmatter-bounds wrapper and
  editor document mapping. Tests: `milly-editor` paste 4, native clipboard 7;
  clippy `milly-editor` clean.
- Find state extraction (24.12.2026):
  `milly_editor::search` now owns `Status`, `status`, `clamp_active`,
  `visible`, `inside_block` and `step`; native find delegates and re-exports
  `Status`. Tests: `milly-editor` search 5, native widget matching 2; clippy
  `milly-editor` clean.
- Media frame sizing extraction (24.12.2026):
  `milly_editor_ui::media::layout` now owns room calculation, crop-aware
  aspect zoom, explicit width/height, alignment and caption-height math;
  native `MediaView::new` only resolves fetched data and metrics.
  Tests: `milly-editor-ui` 23, native `ui::editor::embed` 37; clippy
  `milly-editor-ui` clean.
- Fence language/body extraction (24.12.2026):
  `milly_content::markdown::fence` now owns `info_language`, `language` and
  `body`; editor `Lang::from_info` and native code embeds delegate to them.
  Tests: `milly-content` fence 5, `milly-editor` highlight 7, native
  `ui::editor::document` 53; clippy `milly-content`/`milly-editor` clean.
- Media crop geometry extraction (24.12.2026):
  `milly_editor_ui::media::crop` now owns `FULL`, crop-rect/handle mapping
  and crop-box drag clamping/rounding; native `MediaView` delegates to it.
  Tests: `milly-editor-ui` 21, native `ui::editor::embed` 37; clippy
  `milly-editor-ui` clean.
- Wiki-link and book-header extraction (24.12.2026):
  `milly_content::wiki` now owns target/anchor/label parts, base/attachment
  checks and markdown-extension stripping; core `search/wiki/target` and
  `search/paths` delegate/re-export it. Book header parsing moved to
  `milly_editor::markdown::book_header`; native embeds call the adapter.
  Tests: `milly-content` wiki 6 (plus content 42 total), core target 1 and
  paths 14, `milly-editor` book 1, native document 53; clippy
  `milly-content`/`milly-editor` clean.
- Editor type scaling extraction (24.12.2026):
  `milly_editor_ui::spacing::TypeTokens` now owns heading-size scaling,
  H1-H3 spacing rounding and list-gap scaling; native `markdown/metrics.rs`
  only supplies design-token values. Tests: `milly-editor-ui` 18, native
  document 54, native `ui::editor::markdown` 10; clippy `milly-editor-ui`
  clean.
- Parley caret geometry extraction (24.12.2026):
  `milly_editor_ui::caret` now owns `hit`, `unit` (word/line/all) and
  `step` (visual/word cursor movement with grapheme boundaries); native
  `ui/editor/caret.rs` only re-exports the adapter. Tests: `milly-editor-ui`
  17 passed (2 new caret tests); native document 54; clippy `milly-editor-ui`
  clean.
- Reveal-block entry extraction (24.12.2026):
  `milly_editor::document::reveal` owns `RevealLines`, `entered_range` and
  `stale_lines` for callouts, fences, setext headings/underlines; native
  layout/cache keeps only `Document` state and cached layout eviction. Tests:
  `milly-editor` reveal 2, native document 54; clippy `milly-editor` clean.
- Suggestion context extraction (24.12.2026): `milly_editor::suggest` now
  owns `slash_offset` and `link_context` (query start, terminator shift and
  close state); native `widget/suggest/context.rs` keeps document/`in_code`
  guards. Tests: `milly-editor` suggest 3, native `app::tests::notes::suggest`
  9; clippy `milly-editor` clean.
- Outline continuation extraction (24.12.2026): `milly_editor::outline`
  now owns `OutlineSource` (shared with renumbering) and `continued` for
  plain/quoted list continuation ownership; native `outline/newline.rs` keeps
  only the cursor/document action. Tests: `milly-editor` outline 9 (new
  continuation test), native lists 8 and numbering 9; clippy `milly-editor`
  clean.
- Ordered-list renumbering extraction (24.12.2026): `milly_editor::outline`
  now owns `NumberingSource` and the `renumber` list-boundary traversal;
  native `widget/outline/numbering.rs` is the document adapter. Tests:
  `milly-editor` outline 8 (new nested/reset/boundary tests), native lists 8,
  numbering 9; clippy `milly-editor` clean.
- Editor reveal/fold placement extraction (24.12.2026):
  `milly_editor_ui::layout` owns run-open checks, beside-edge fold placement,
  cached folded-height lookup, far-run skipping and open block-reveal gating;
  native `document/layout/place.rs` keeps document mutation and embed building.
  Tests: `milly-editor-ui` layout 4, native document 54; clippy
  `milly-editor-ui` clean.
- Editor classification extraction (24.12.2026):
  `milly_editor::document::classify` now owns the document classification loop
  (state stepping, frontmatter meta/rule lines, cache updates and early-stop
  dirty range); native `document/classify.rs` is the loaded-window `Source`
  adapter. Tests: `milly-editor` classify 3, native document 54; clippy
  `milly-editor` clean.
- Corporate proxy support (24.12.2026): `milly-sync::proxy` resolves
  `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` (case-insensitive variants, credentials
  in URL) and honours `NO_PROXY` domains/subdomains/ports/wildcard; loopback is
  always direct. Core/sync agents apply proxy env, while URL-aware callers
  (updater, plugin catalog/GitHub, speech downloads, link titles, remote images)
  use `web_agent_for`/`agent_for` so `NO_PROXY` bypasses per URL and local MCP
  stays unaffected. Tests: `milly-sync` proxy 5, TLS 3; live updater signature
  test passed; clippy `milly-sync` clean.
- Corporate TLS roots (24.12.2026): `milly-sync::tls` now builds one cached
  rustls config from bundled `webpki-roots` plus desktop native OS roots
  (`rustls-native-certs`, including `SSL_CERT_FILE`/`SSL_CERT_DIR`); Android
  stays webpki-only. Core, sync and plugin-system HTTP agents all use it, so
  Ideco/antivirus root certificates work in the app, updater and downloads
  without losing fallback roots. Tests: `milly-sync` 49 (3 TLS), live ignored
  updater signature test passed over the new TLS config; `cargo deny` ok;
  Android tree has no `rustls-native-certs`.
- Editor block spacing extraction (24.12.2026): `milly_editor_ui::spacing`
  now applies heading/list vertical-rhythm rules and first/last-line clamping;
  native keeps token values and font-size scaling. Tests: `milly-editor-ui` 11,
  native document 54; clippy `milly-editor-ui --no-deps` clean.
- Main verification after architecture slices (24.12.2026):
  `cargo test --workspace --locked` passed (`aquilum-core` 1000 passed / 12
  ignored, `aquilum-native` 1278 passed / 49 ignored, `milly-sync` 46 passed,
  all other crates green); full `aquilum-health` passed; extracted files pass
  `rustfmt --check` and `cargo clippy -p milly-editor -p milly-sync --no-deps
  -- -D warnings`.
- Sync scope extraction (24.12.2026): `milly-sync::scope` now owns service
  folder constants, hidden-name checks, `included`/`fingerprint` and progress
  matching; core re-exports constants and keeps the scan walker. Tests:
  `milly-sync` scope 2, core search paths 14, core sync 106 passed (2 ignored).
- Cloud profile extraction (24.12.2026): `milly-sync::cloud` now owns `Cloud`,
  provider keys, local sync folders, account filenames and OAuth client
  selection; core `sync/cloud.rs` keeps network wiring and visibility filter.
  Tests: `milly-sync` cloud 3, core sync clouds 8 and cloud 2.
- Sync status model extraction (24.12.2026): `SyncStatus` plus
  `connected`/`describe`/`failed`/`severity` now live in `milly-sync::status`;
  core keeps vault state settling and re-exports the type. Tests: `milly-sync`
  status 2, core sync status 2 and service 23.
- Editor reveal-run extraction (24.12.2026): `milly_editor::document::runs`
  now owns table/code/image/book-callout reveal-run boundaries and the
  `run_start`/`run_end` helpers; native `document/runs.rs` is the line-source
  adapter. Tests: `milly-editor` runs 2, native document 54.
- Health duplicate cleanup (24.12.2026): sync `allow`/`allow_for` share
  `allow_vault`; editor code/literal detection shares `overlapping_spans`.
  `aquilum-health` `duplicates` passes; sync service 23, editor paste 3, keys 4.
- Sync role protocol extraction (24.12.2026): `milly-sync::role` now owns the
  `.aquilum-main`/`.aquilum-backup` markers, `settle` and `assign`;
  `core/src/sync/role.rs` is a thin re-export adapter. Tests: `milly-sync` 41,
  `aquilum-core` sync clouds 8 and service 23 passed.
- Figure numbering debt closed (24.12.2026): `Document::figure_number` now
  reads the cached `FigureIndex` entry by line offset instead of re-scanning
  blocks with `figure_image`; editor captions, Figures panel, HTML/DOCX
  exports and references share one numbering source. Tests: native document
  embed 10, reveal 9, `milly-editor-ui` 9; `docs/INDEX.md` debt removed.
- Quoted list layout regression (24.12.2026): `milly_editor_ui::frame::base`
  returns zero for quoted frames so list indentation inside blockquotes is
  applied after the quote marker and does not shift the `>` bar. Tests:
  `milly-editor-ui` 9, native `quote_markers_stay_by_their_bars_in_list_items_and_definitions`
  and editor document reveal 9 passed.
- DOCX table cell formatting (24.12.2026): `table_xml` emits cell paragraphs
  through `mark_runs`, so inline emphasis, highlights and code spans render as
  runs instead of literal Markdown markers. Tests: `milly-export` 12 (new table
  formatting test).
- Single-line paste stays verbatim (24.12.2026): the paste path now treats
  `single_line` editors like literal contexts, skipping frontmatter/list reflow
  before flattening, so pasted metadata keeps single spaces between lines.
  Tests: `aquilum-native` new `single_line_paste_does_not_reflow_frontmatter`,
  editor input 16, widget paste 3.
- DOCX inline emphasis (24.12.2026): `mark_runs` parses strong/emphasis/
  strikethrough spans with pulldown-cmark and emits styled DOCX runs, merging
  adjacent equal-style runs; highlights keep their shading. Tests: `milly-export`
  11 (new bold/italic/strike test).
- Literal typing in single-line fields (24.12.2026): pair handling is disabled
  for single-line inputs, so brackets/quotes are not auto-closed, an existing
  closer does not swallow typed input and Backspace removes one character
  instead of a whole pair. Tests: `aquilum-native` new
  `single_line_fields_do_not_auto_pair_or_swallow_closers`, editor input 15,
  highlight 14 and settings SecretField 4 passed.
- DOCX inline code (23.12.2026): `inline_xml` uses shared
  `milly_content::code_ranges` to emit inline code as Consolas runs and remove
  backtick markup; code text stays verbatim. Tests: `milly-export` 10 (new
  inline-code test), `milly-content` 36.
- DOCX tilde code fences (23.12.2026): `document_xml` tracks fences via
  `fence_marker`/`closes_fence`, so `~~~` blocks use the `Code` style and keep
  their text verbatim instead of leaking fence lines into paragraphs. Tests:
  `milly-export` 9 (new tilde fence test).
- Figure references inside inline code (23.12.2026): `FigureIndex::replace_line`
  now skips references covered by inline code spans (matching backtick runs),
  so exports keep `[[#fig:name]]` literal inside inline code. Tests:
  `milly-content` 36 (new inline-code reference test), `milly-export` 8.
- Pasting quoted lists (23.12.2026): `paste_items` strips the owning item's
  quote prefix from pasted lines before `unmarked`, so copying a quoted list
  into a quoted item no longer produces `> - > -` markers. Tests: `milly-editor`
  outline 6 (new quoted paste assertion), native editor lists 8.
- Smart dashes in link labels (23.12.2026): `smart_dash` now uses the narrower
  `in_code` check instead of all `literal_ranges`, so code/math stay untouched
  while `-- ` in a Markdown link label still becomes an em dash. Tests:
  `aquilum-native` widget paste 3 and smart-dash input test passed.
- Double-backtick code suggestions (23.12.2026): slash/link suggestion context
  now checks shared `TextEditor::in_code` in addition to backtick parity, so
  inline code written as ``` ``code`` ``` does not open `[[` note links or `/`
  commands. Tests: `aquilum-native` new
  `no_link_suggestions_in_double_backtick_code`, editor suggest 7, keys 4.
- Formatting shortcuts stay out of code (23.12.2026): `can_format` and
  `toggle_mark` check code blocks/metadata and inline `Kind::Code`/`Kind::Math`
  spans; Ctrl/Cmd+B/I/Shift+S no longer wraps code, formatting menu is hidden
  there, while Ctrl/Cmd+Shift+E can still remove inline-code backticks. Tests:
  `aquilum-native` new `mark_shortcuts_stay_out_of_code`, editor keys 4 and
  highlight 14 passed.
- No link suggestions in frontmatter (23.12.2026): `suggest_context` now returns
  early before the frontmatter boundary, so typing `[[` in YAML metadata does
  not open note suggestions while property key/cover suggestions continue to
  work. Tests: `aquilum-native` new `no_link_suggestions_in_frontmatter` and
  editor suggest suite 6 passed.
- Verbatim paste in code (23.12.2026): the paste path checks `literal_context`
  once and skips both frontmatter reflow and list-item reflow, while
  `paste_link` also skips code/metadata/literals, so pasted code blocks stay
  byte-for-byte intact. Tests: `aquilum-native` new
  `pasted_frontmatter_inside_code_is_not_reflowed`, clipboard 7, widget paste 3.
- Smart URL paste stays out of code (23.12.2026): shared
  `TextEditor::literal_context` detects code blocks, metadata and inline
  literals; `paste_link` now skips them so pasting a bare URL into code inserts
  the plain URL instead of a titled Markdown link. Tests: `aquilum-native`
  new `pasted_url_stays_plain_inside_code`, existing URL paste test, clipboard
  6 and widget paste 3 passed.
- Smart dashes stay out of code (23.12.2026): `smart_dash` now skips code
  blocks, metadata/frontmatter, and inline literal ranges (`literal_ranges`),
  so typing `-- ` in code or inline code leaves hyphens intact while prose still
  receives the em dash. Tests: `aquilum-native` widget paste tests 3 (new code
  test) and `double_hyphen_and_space_become_dash` passed.
- Quoted list block levels (23.12.2026): `blocks::State::frame` now measures
  list indentation after blockquote markers, returns the list level for quoted
  continuations/nested items, hides that indentation in `lead`, and parses
  quoted list items at `frame.marker`. Tab-created nested items and
  Shift+Enter continuations inside `> - item` keep their list level and parent
  instead of resetting the list. Tests: `milly-editor` 107 (new quoted
  continuation/nesting block test), `aquilum-native` editor lists 8, numbering
  9, keys 3 and quotes 3 passed.
- Quoted list continuation Enter (23.12.2026): pressing Enter on a continuation
  line inside a quoted list item (e.g. `>    x` under `> 1. a`) now finds the
  owning item and opens the next quoted item instead of only continuing the
  quote marker. Tests: `aquilum-native` new
  `enter_on_a_continuation_line_inside_a_quote_opens_the_next_item`, numbering
  9 and lists 8 passed.
- Typing lists inside quotes (23.12.2026): `milly_editor::outline::Item` now
  parses a list item after blockquote markers and keeps the quote prefix in its
  indent, numbers and hanging text. Enter continues `> - item` as `> - `,
  ordered items continue their number, empty top-level quoted items become
  `> `, continuation lines detect the post-quote indentation, and Tab/Shift+Tab
  edit indentation after the quote prefix. Tests: `milly-editor` `outline::` 6,
  `aquilum-native` new `enter_and_tab_keep_list_items_inside_quotes` and
  `ui::editor::tests::lists` 8 passed.
- DOCX literal brackets (23.12.2026): `inline_xml` now tracks the start of
  unflushed plain text separately from the scan cursor, so failed image/link
  candidates no longer drop preceding text or opener characters. Wiki links
  (`[[Note]]`), page embeds (`![[Note|Alias]]`) and literal brackets survive
  DOCX export. Tests: `milly-export` 8 (new literal-brackets test).
- DOCX inline images and figure numbering (23.12.2026): DOCX export now only
  numbers an image when its line is a shared `figure_line` figure; inline
  captioned images are embedded without taking a caption number, so following
  figures and the figure list/references no longer shift. Tests: `milly-export`
  7 (new DOCX inline-image test); `docs/IMAGES.md` updated.
- Search after guest idle close (23.12.2026): central `ensure_open` /
  `with_open_index` reopens a missing or idle-closed index as a visible guest
  beside the active vault; used by full-text search, fields filters, analysis
  and wiki-link resolution, not just metadata queries. A loose note's search
  now works after the 5-minute guest idle close without replacing the vault
  index. Tests: `aquilum-core` `search::` 371 passed / 4 ignored (new guest
  test for search reopening; third-workspace test asserts slot ownership),
  `aquilum-native` loose-note 7 and search scope 1 passed.
- Quoted figures (23.12.2026): captioned images inside blockquotes are now
  recognized by `milly_content::figure_line`/`figure_image`, so the editor,
  FigureIndex/Figures panel, HTML/DOCX exports and `[[#fig:name]]` references
  agree; quoted fenced code stays excluded. HTML export preserves the blockquote
  prefix before `<figure>`. Tests: `milly-content` 35 (new quoted-figure/code
  test), `milly-export` 6 (new quoted HTML test), `aquilum-native`
  `ui::editor::document::embed_tests` 10 (new quoted caption number test);
  `docs/IMAGES.md` updated.
- Loose note guest index lifetime (23.12.2026): link/field/Dataview metadata
  queries no longer promote a loose note folder to the active workspace when its
  guest index is missing or closed after idle; they reopen it as a guest beside
  the active vault. `open_guest_visible` marks guest indexes used by the active
  loose-note scope visible, so their scans and watcher edits emit index
  notifications and refresh Search/Backlinks live. Tests: `aquilum-core`
  `search::` 370 passed / 4 ignored (new guest tests: closed guest reopens
  without replacing the active vault and visible guest announces scanned
  index), `aquilum-native` loose-note tests 7 (including live backlinks
  refresh) and search scope test 1.
- Loose note folder watcher (23.12.2026): a loose note opened inside a vault
  session now watches its own folder beside the vault, so external edits in
  that folder refresh backlinks/outgoing and the open note without a manual
  panel request. `App::sync_note_watch` follows the active note scope,
  `release_index` releases both watches, and `WorkspaceWatcher` reference-counts
  shared roots across windows/guests. Tests: `aquilum-core` `files::watcher`
  21 (new shared-root test), `aquilum-native` new
  `a_loose_note_in_a_vault_refreshes_backlinks_when_its_folder_changes_externally`
  plus existing loose-note backlinks and windows tests; `Known notes` updated.
- Figure numbering with page embeds (23.12.2026): `![[note|alias]]` page
  cards are no longer counted as figures by the editor caption counter, the
  Figures panel, HTML export or `[[#fig:name]]` references. `milly_content::figure_image`
  is now the single recognition rule for captioned image lines outside page
  embeds, used by `FigureIndex::scan`, HTML `<figure>` rendering and
  `Document::figure_number`. Tests: `milly-content` 34 (new page-embed/alias
  test), `milly-export` 5 (new HTML page-embed test), `aquilum-native`
  `ui::editor::document::embed_tests` 9 (new caption numbering test);
  `docs/IMAGES.md` and `docs/INDEX.md` updated.
- Multi-window background sync (23.12.2026): cloud sync now keeps every open
  window's enabled vault registered instead of following the focused window.
  `SyncService` holds per-vault scope, memory, due/retry state and generation;
  `wake`/edit notifications mark only the matching vault, the worker rotates
  through the due vaults, and the cloud listener requests only the vault whose
  remote cursor changed. `App::bind_sync` registers the window's vault,
  `release_index` unregisters it on close/switch, `update_sync` updates a
  registered vault even from another window, and Settings/large-file actions
  (`large_for`/`size_for`/`allow_for`/`allow_deletions_for`) stay scoped to the
  current vault. Tests: `aquilum-core` `sync::` 109 passed / 2 ignored (new
  two-vault isolation/edit/disable/unregister test), `aquilum-native`
  `app::tests::windows` 4 (new two-window registration test), cloud-vault
  panel 2 and per-vault sync toggle 1; `docs/BACKLOG.md` §11.3 and
  `docs/adr/ADR-0026-multi-window.md` updated.
- Milly 0.6.2 Beta release prep (23.12.2026): versions bumped to `0.6.2` in
  `aquilum-app/{core,native,android,cli}/Cargo.toml`, `package.json` and
  `Cargo.lock`; `CHANGELOG.md` `[0.6.2] - 2026-12-23` and
  `docs/RELEASE-NOTES-0.6.2.md` prepared. Full release candidate gates are
  green: `cargo test --workspace --locked` (2924 passed, 0 failed, 61
  ignored), clippy `--no-deps -D warnings` for new crates, visual regression
  86/86 (70 refs refreshed after making the desktop toolbar capsule flat so
  scroll damage stays inside the text column), `aquilum-health`, local
  `cargo deny check`, `milly-cli i18n check`, `git diff --check`. Also fixed
  full-gate regressions: speech test helper now enables the dictation button
  explicitly (product default stays hidden), editor render tests take the
  theme test lock, and `clippy-new`/`docs/TESTING.md` pass `--no-deps`.
  Tag `v0.6.2` (annotated) is pushed at `1b509297`. **Milly 0.6.2 Beta is
  published** at https://github.com/32odin/Milly/releases/tag/v0.6.2 (latest,
  30 assets). Run `51295754801` attempts 1-9 were cancelled on `macos-15-intel`
  by GitHub capacity (`actions/runner-images#15291`); the Release workflow now
  targets `macos-26-intel` (`bb06f55c`) and fresh run `51405880012` attempt 2
  (dispatched on `main` with `ref=v0.6.2`) is green across all jobs and
  manifest. Local SHA256SUMS 29/29, draft asset digests 30/30, live
  `latest.json` (13 platform entries, matches artifact) and `SHA256SUMS.txt`
  verified; live signature test passed. Windows debug manual smoke on
  `1b509297` passed (isolated vault/data: interface, scrolling, desktop mode
  capsule, note/context menus and Properties panel; WM_CLOSE exit code 0).
  Development on `main` can continue without moving the `v0.6.2` tag; new
  changes go to the next version.
- Remaining feedback verification (23.12.2026): added
  `app::tests::dialogs::appearance::custom_vault_theme_colors_reach_editor_panels_tabs_and_capsule`
  asserting that a custom vault theme reaches editor canvas, sidebar, tabs,
  panel, capsule, dialog and accent tokens, and inspected the rendered custom
  theme screen; marked the table header check as visually verified from the
  earlier `table-labels-on.png` inspection. `docs/USER-FEEDBACK-2026-12-23.md`
  now marks those checks done (remaining items are future ideas only).
- Injected Unicode input hardening (23.12.2026): `VK_PACKET` text from layout
  switchers such as Caramba/Punto is now delivered straight to the editor as
  plain text with empty modifiers, bypassing global shortcuts and paste
  handling so stale Ctrl/Shift state cannot swallow or reinterpret a retyped
  word. Tests: `host::keyboard::tests` 2 (packet detection and synthesized
  event with cleared modifiers); `docs/USER-FEEDBACK-2026-12-23.md` row 3
  updated.
- Graph reset restores the layout (23.12.2026): **Reset graph settings** now
  forgets the saved node positions for the current graph from the interface
  state and resets the live `GraphView` to the original graph coordinates with
  a fit glide, so resetting also undoes dragged-node layout. Tests:
  `app::tests::graph_reset` 1 (also checks saved/live positions are cleared),
  `interface::tests` 5 (forget positions), `ui::lint` 5,
  `aquilum-health` duplicates 1; docs updated.
- Persistent graph node positions (23.12.2026): dragging a graph node now
  emits `GraphAction::Moved` with the full dragged-position map on pointer up;
  the app merges it into `Interface` window state (`graph_positions`, keyed by
  note path) so positions survive graph refresh, leaving and reopening the
  graph tab, and app restarts. `GraphView::new_restored` applies saved
  positions before the first frame and uses them for hit testing. Tests:
  `ui::graph::tests` 3 (drag publishes moved action, restored positions test),
  `interface::tests` 5 (new persistence/merge test), `app::tests::graph` 6
  (new drag → leave tab → return restores position), `ui::lint` 5,
  `aquilum-health` duplicates 1; docs `DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Daily note day photos (23.12.2026): the note actions menu now offers
  **Insert today's photos** for dated notes in the configured Daily notes
  folder (plus the legacy root daily note when the default folder is active).
  It opens a native multi-select image picker (`native_dialog::pick_files`;
  Android falls back to its single-file picker) and inserts all selected
  images through the existing `insert_media`/attachments flow in one edit,
  ignoring the result if the active note changed. Tests: `app::tests::feed` 8
  (new menu visibility and multi-photo import tests), `milly-i18n` 6,
  `milly-cli` 1, `ui::lint` 5, `aquilum-health` duplicates 1; i18n
  `editor.insertDayPhotos` added (en/ru); `docs/DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Desktop mode capsule (23.12.2026): the desktop note toolbar now shows a
  compact top-right `Capsule` with Live/Source/Reading buttons, a divider and
  the Focus mode icon (modes and focus only, small controls, no text focus
  label outside the capsule and no duplicated formatting shortcuts); the
  compact/touch note page keeps its bottom-centered capsule with formatting
  actions. Active mode and active Focus toggle use `bg_accent_subtle` with
  `icon_accent` so the current mode is unmistakable; the reader toolbar Focus
  toggle is an icon as well. Mode rows were removed from the note actions menu
  (keyboard shortcuts and `Ctrl+E` still work), and `show_source_mode` was
  deleted with the menu branch. The capsule switches between toolbar and bottom
  dock when crossing the compact breakpoint. Tests:
  `app::tests::notes::capsule` 5 (desktop top-right/focus icon, compact
  bottom, resize), `app::tests::focus_mode` 5,
  `ui::widgets::focus_tests::mode_icon_buttons_mark_the_active_state_with_accent_colour`,
  `app::tests::notes::source` 5, `app::tests::notes::reading_view` 3,
  `app::tests::notes` 123, `app::tests::adaptive` 12,
  `app::tests::reader` 28, `ui::lint` 5, `aquilum-health` duplicates 1;
  affected visual references refreshed; `docs/DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Block-list YAML preservation (23.12.2026): adding or removing items in a
  frontmatter block list keeps the indented `key:\n  - item` style instead of
  normalizing it to an inline array, and emptying the list writes `[]`. The
  generic YAML writer now accepts multiline values and replaces/removes the
  whole continuation block without leaving stale item lines. Tests:
  `app::tests::panels::properties` 13 (new block-list edit test),
  `aquilum-core frontmatter` 36 (multiline update/removal), `aquilum-core`
  `search::fields` 30; docs `DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Graph node dragging (23.12.2026): dragging a node moves it in graph
  coordinates without panning the camera, hit-testing follows the dragged
  position (moved nodes are checked before the spatial grid and excluded from
  original-position picks), a plain click still opens the note, empty-space
  drags keep panning, and dragged positions are remembered by note path across
  graph data refreshes; `milly-graph` exports `PICK_SLACK_PIXELS` so the widget
  pick radius matches `Graph::pick`. Tests: `ui::graph::tests` 2 (new node
  drag/click/pan test), `milly-graph` 6, `app::tests::graph` 5, `ui::lint` 5,
  `aquilum-health` duplicates 1; `docs/DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Properties panel nested YAML and compact chips (23.12.2026): indented
  mapping lines are no longer flattened into top-level fields
  (`note_fields` skips them, preventing duplicate rows), and nested mappings /
  block scalars render read-only with `properties.editInSource` instead of
  being rewritten as one-line scalars. Long list chips and keys stay inside
  the compact drawer: `Wrap` clamps each child to the available width and
  `Chip` ellipsizes, with the list add field clamped too. Tests:
  `app::tests::panels::properties` 12 (nested/block read-only preservation +
  compact long chip/key geometry), `aquilum-core` `search::fields::parse` 15
  (nested lines not flattened), `aquilum-core frontmatter` 35, `ui::widgets`
  28, `ui::lint` 5, `aquilum-health` duplicates 1, `milly-i18n` 6,
  `milly-cli i18n` 1; `docs/DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Focus navigator opacity slider removed (23.12.2026): the focus-mode note menu
  no longer shows the **Navigator opacity** slider row (`NoteCommand::FocusOpacity`
  and `editor.focusOpacity` are gone); **Chapter outline** / **Document map**
  toggles stay, and navigators keep the fixed default 60% group opacity
  (persisted `focus_nav_opacity` remains clamped for old profiles). Inline
  menu-slider infrastructure (`ui/menu/slider.rs`, `SliderEntry`,
  `MenuChoice::Slide`) is removed with it. Tests: `app::tests::focus_nav` 4
  (new no-slider/default-opacity test), `ui::menu` 14, `app::tests::notes::menu`
  16, `app::tests::notes::menu_embeds` 2, `milly-i18n` 6, `milly-cli i18n` 1,
  `ui::lint` 5, `aquilum-health` full green; `docs/DESIGN.md` and
  `docs/USER-FEEDBACK-2026-12-23.md` updated.
- Image captions from the context menu (23.12.2026): right-clicking an image
  block adds **Add caption** / **Edit caption** (opens `CaptionDialog` with the
  current caption and hint) and **Remove caption** when a caption exists;
  missing-image/video menus are unchanged. Saving rewrites the image line as
  `![[file.png|caption]]` (or the Markdown equivalent) as one undoable
  `TextEditor::set_media_caption` edit and keeps the source hidden; Esc cancels.
  The caption layout now uses the editor font at 86% size (min 10px), italic,
  muted, centered under the image frame and wrapped to its width; image
  alignment moves image and caption together. Tests:
  `ui::editor::tests::images` 12 (caption rewrite/metrics/remove),
  `app::tests::notes::menu_embeds` 2 (add/edit/remove/Esc flow),
  `ui::dialog` 7 (dialog button mapping), `milly-editor-ui` 6 (spaced wiki
  caption parse), `ui::editor::tests` 151, `ui::lint` 5,
  `aquilum-health` duplicates 1; docs `IMAGES.md`, `DESIGN.md`, `COOKBOOK.md`
  updated; i18n keys added (en/ru).
- Page embeds `![[note]]` (23.12.2026): a whole-line wiki embed now classifies
  as an embed block (`milly_content::is_page_embed`) and renders through the
  media resolver as a framed `embed::page` drawing: clickable accent title
  (opens the note) plus a short excerpt from the body (frontmatter excluded,
  up to six lines/600 chars). The `Embeds` resolver caches page cards with a
  stamp and clears them on `forget_paths` for Markdown changes, so external
  edits refresh the card; unknown or non-note targets keep the source line
  visible. Tests: `ui::editor::document::embed_tests` 8 (new clickable card +
  missing fallback), `app::embeds::book` 3 (new excerpt/frontmatter/invalidate
  test), `milly-editor` 106, `milly-content` 33, `ui::editor::tests` 150,
  `app::tests::notes` 121; `docs/DESIGN.md` updated.
- Compiler warning cleanup (23.12.2026): `aquilum-native` now builds with zero
  crate warnings (only unchanged workspace-manifest and vendored `krilla`
  notes remain): removed dead adapter modules (`plugin_journal.rs`,
  `vault_toml.rs`) and unused imports/re-exports, gated test-only helpers and
  fields (`Interface::load`, `DialogIds::confirm`, `Counter::text`,
  `ReaderView::panel_open`, `PropertyPanel::bindings/add_open/error`,
  `NoteIds::title_slot`, `Chrome.statusbar`, `cover::raster`, `stats`),
  dropped the unused `Segmented::segment/options`, used `fn_addr_eq` for the
  label painter check, removed unreachable `Picked` arms, and marked generated
  token modules `allow(dead_code)` in `build.rs`. Tests: `interface::tests` 4,
  `ui::dialog` 6, `ui::theme::tests` 14, `app::tests::reader::sources` 4,
  `app::tests::panels::properties` 10, `ui::settings::controls` 15,
  `app::tests::notes::display` 4, `app::tests::adaptive` 12, `ui::lint` 5,
  `aquilum-health` duplicates 1; `docs/INDEX.md` updated.
- Caret after image insertion (23.12.2026): inserting a picture on an empty
  paragraph, on a blank line between paragraphs, or at the start/end of a
  plain text line now places the image on its own block and leaves the caret
  on a fresh paragraph below it, so continued typing starts under the image
  instead of becoming part of the image markdown line (which previously turned
  the block into an inline image and produced a tall/garbled caret). Inline
  insertion inside lists, quotes, text and table cells keeps the caret after
  the inserted media; `insert_text` now requests follow-caret so the view
  scrolls to the new position. Tests: `ui::editor::tests::images` 11 (new
  own-line, blank-line-between-paragraphs and plain-line-edge cases),
  `app::tests::notes::page` 14, `ui::editor::tests` 150, `ui::lint` 5;
  `docs/DESIGN.md` updated.
- Formatting flyout beside the context menu (23.12.2026): the editor **Formatting**
  menu now opens as a flyout placed beside the parent context menu (right, or
  left at the edge) while the context menu stays open; choosing a format
  option closes both and focuses the editor, Esc backs out submenu → flyout →
  parent, and outside click closes both. Keyboard navigation for the flyout
  runs through `App::menu_key` without stealing focus from the editor so the
  parent menu is not dismissed by focus loss. Tests:
  `app::tests::notes::menu` 15 (flyout position, Esc layers, outside click,
  existing formatting/highlight tests), `ui::menu` 15, `ui::lint` 5,
  `aquilum-health` duplicates 1; `docs/DESIGN.md` updated.
- Synced folder decor (23.12.2026): folder colors/icons are written to
  `<vault>/.milly/folder-decor.json` (relative paths) and loaded from the vault
  first, with the old app-data store kept as fallback; `.milly/folder-decor.json`
  is classified as a vault config watch event and `App` reloads the open tree
  when it arrives via sync. Tests: `app::tests::folder_colors` 4 (new cross-device
  + live reload test), `ui::file_tree::model::tests` 9, `aquilum-core`
  `files::watcher::classify` vault-config test, `ui::lint` 5, `aquilum-health`
  duplicates 1; `docs/DESIGN.md` updated.
- Heading hierarchy in the editor (23.12.2026): heading size tokens are now
  24/20/18/17/16/15 over 14 relative to the editor size (H2 1.43x, H3 1.29x
  body instead of 1.14x/1.0x), every level strictly decreasing and used by
  `heading_size`; H1-H3 spacing unchanged. Refreshed 12 editor visual references
  (`screen-{dark,light}-{normal,focus,markdown,markdown-end,markdown-caret,after}.png`).
  Tests: `ui::editor::markdown::metrics` 2, `ui::lint` 5; `docs/DESIGN.md`
  updated.
- Arrow navigation over embedded images (23.12.2026): `skip_media` mirrors
  `skip_tables` for Up/Down and page navigation, so arrows cross a rendered
  `![[…]]`/Markdown image block instead of landing/staying on its hidden source
  line; source-revealed image editing (`Fold::Above`) is unchanged. Tests:
  `ui::editor::tests::images` 8 (new `arrow_keys_cross_an_embedded_image_block_without_getting_stuck`),
  `ui::editor::tests::selection` 5, `ui::lint` 5; `docs/DESIGN.md` updated.
- Properties panel row layout fix (23.12.2026): frontmatter rows now use one
  framed card (no nested key-cell frame, unfilled compact value inputs) and the
  add-property form stretches across the panel instead of shrinking to its
  intrinsic width, so submit/cancel no longer overlap the key/value fields in
  the compact drawer. Compact test asserts the add form stays inside the
  drawer and key/value/submit/cancel do not overlap. Tests:
  `app::tests::panels::properties` 10, `ui::lint` 5; visual references
  `panel-properties-{dark,light}.png` refreshed (plus pending shortcut-screen
  refs from the earlier spellcheck/line-gap fixes). `docs/DESIGN.md` updated.
- Shortcut hints hidden on compact file/tab menus (23.12.2026): shared
  `App::shortcut_hints_visible()` now gates the editor menu and the note/tab
  context menus, so Reopen closed tab no longer shows a desktop chord on
  phones/compact layouts while desktop keeps it. Tests: `app::tests::tree_menu`
  6 (new compact file/tab hint test), `app::tests::notes::menu` 14,
  `app::tests::dialogs::tabs` 10, `ui::lint` 5; `docs/DESIGN.md` updated.
- Dictation button hidden by default (23.12.2026): `DictationSettings::default()`
  now starts with `show_button = false`, so enabling the opt-in `milly.speech`
  plugin no longer adds the floating dictation button until the setting is
  turned on. Tests: `aquilum-core settings::dictation` default test, settings
  schema dictation tests.
- Settings navigation order and dead author keys (23.12.2026): **System** is
  now appended after enabled built-in plugin pages, so it stays the bottommost
  Settings row; removed the orphaned `settings.system.author`/`authorHint`
  locale keys (en/ru). Tests: `ui::settings::tests` 2 (new navigation order
  test), `ui::lint` 5, `milly-i18n` 6; `docs/DESIGN.md` updated.
- Line number gutter air (23.12.2026): `--q-editor-line-number-gap` increased
  from 8px to 16px so line numbers no longer crowd the text; the gutter width
  and painted number offset share the same token. Tests:
  `ui::editor::tests::options::line_numbers_shift_the_text_and_paint_the_gutter`.
- Spellcheck floating-underline fix (23.12.2026): red wavy underlines floated
  over rendered tables and their header row because folded/embedded source
  lines (zero-height `Fold::Member`/`Fold::Head` rows) still had layouts and
  were spell-checked at the block origin. `spell_paragraph` now checks only
  visible laid paragraphs (`Fold::None`, no embed, not code); headings stay
  checked and table-cell editing keeps its own editor spellcheck. Reverted the
  mistaken heading skip from `d6798f52`. Tests:
  `ui::editor::tests::options::folded_table_source_lines_do_not_paint_spelling_underlines_over_the_table`,
  `app::tests::notes::spellcheck` 3 (heading still offers corrections),
  `ui::lint` 5; `docs/DESIGN.md` updated.
- Editor context menu cleanup (23.12.2026): removed **Insert book** from the
  caret menu (`EditorCommand::InsertBook` and the `editor.insertBook*` locale
  keys are gone); the caret menu keeps paste/select all/upload image/insert
  table/insert metadata. Tests: `app::tests::notes::menu` 14, `ui::lint` 5,
  `milly-i18n` 6.
- Editor context menu dismissal fix (23.12.2026): context and formatting menus
  keep the editor focused but now dismiss on a pointer down outside them
  (`Menu::holding_dismissible`; `ui/menu/layer.rs` still ignores held scroll so
  scrolling keeps repositioning the menu). `on_editor_menu` clears the editor
  menu state when the layer reports `Dismissed`, and `remove_editor_menu` skips
  an already removed layer. Tests: `app::tests::notes::menu` 15 (new click
  outside editor closes both menus), `ui::menu` 15, `notes::suggest` 9,
  `ui::lint` 5.
- Разбор пользовательских замечаний (23.12.2026): документы
  `Доработать!!!.md` и `идеи на будущее.md` (E:\Syncthing\App\Milly\MillyApp)
  разобраны по коду 0.6.1 и сведены в
  [`USER-FEEDBACK-2026-12-23.md`](USER-FEEDBACK-2026-12-23.md) со статусами,
  оценками и приоритетами для релиза фиксов. Большинство пунктов уже закрыто;
  открытые P1-кандидаты: закрытие ПКМ-меню по клику вне, удаление «Вставить
  книгу» из меню, орфография в заголовках, зазор номеров строк, порядок
  раздела «Система», дефолт `dictation.showButton`. Только документация; код не
  менялся. Проверки: `aquilum-health` 9/9, `ui::lint` 5/5 зелёные.
- Milly 0.6.1 Beta released 23.12.2026:
  https://github.com/32odin/Milly/releases/tag/v0.6.1 (tag at `014f70b9`,
  latest, 30 assets); versions are `0.6.1` in
  `aquilum-app/{core,native,android,cli}/Cargo.toml`, `package.json` and
  `Cargo.lock`, with `CHANGELOG.md` `[0.6.1] - 2026-12-23` and curated
  `docs/RELEASE-NOTES-0.6.1.md`. Release-candidate gates passed: full
  workspace tests, clippy `--no-deps -D warnings` for new crates, visual
  regression 86/86, aquilum-health duplicates, milly-extras validation/tooling
  23, new-file rustfmt and `git diff --check`. Release workflow run
  `51200783250` (attempt 3; attempts 1-2 were cancelled by GitHub before
  acquiring the `macos-15-intel` x64 runner) is green: Windows x64/arm64 NSIS
  + portable ZIP, macOS x64 and cross-built arm64 (x64 DMG launch/Cmd+Q smoke
  passed, arm64 cross-build smoke skipped), Linux
  AppImage/deb/rpm/Flatpak/AUR, Android and manifest. All 12 signatures
  verified locally and in CI; live `/releases/latest` redirects to `v0.6.1`,
  live `latest.json` reports `0.6.1` with 13 platform entries and matches the
  artifact, all 29 checksum lines match asset digests, and
  `updater::tests::verifies_real_release_signature` passed against the live
  x64 installer. CI clean-installed `0.6.1` on Windows (portable isolation,
  close window-state save and uninstall keeping data) and verified the Linux
  `.deb` upgrade `v0.6.0` -> `0.6.1`; Windows debug smoke on `014f70b9`
  rendered the matte UI/editor leading and closed cleanly (exit 0).
  Remaining optional follow-ups: manual speech/transcription smoke with the
  downloaded Accurate model + microphone, and live self-update from
  `0.5.x`/`0.6.0` on Windows/macOS/Android (older binaries still carry the
  old updater and exit bugs, so the first install of 0.6.1 is manual).
- Accessibility finish (23.12.2026): modal layers (`Settings`, `Search`,
  `Files`, `Replace`, `Templates`, `Workspaces`, confirms/info, What's New,
  Extensions, Viewer, `PluginView`, including nested confirms) now trap Tab
  and Shift+Tab among their own focusable descendants, wrapping at both ends;
  transient menus keep their own dismissal. `Segmented` exposes a
  `RadioGroup` with one `RadioButton` child per option (label, toggled state,
  bounds and disabled propagation) instead of only a value. Tests:
  `app::tests::keys` 6 (new modal Tab wrap test), `ui::settings::controls` 15
  (new segmented accessibility test), `app::tests::dialogs` 56, `ui::dialog`
  6.
- Lint whitelist tightened (23.12.2026): removed `ui/plugin_view.rs`,
  `ui/scene_paint.rs`, `ui/player/paint.rs`, `ui/file_tree/ghost.rs`,
  `ui/titlebar/window.rs`, `ui/settings/controls/picker/paint.rs` and
  `ui/icons/logos.rs` from the numeric-paint whitelist after replacing the
  last literal plugin-view card stroke with `size::BORDER_1`; `ui::lint` 5
  and `ui::plugin_view` 10 green.
- Editor leading default fix (22.12.2026): `EditorSettings::default().line_height`
  was still `1.8` and overrode the `1.65` editor token when the app applied its
  profile. The default is now `1.65`, with a core default test and a theme test
  keeping the default profile aligned with `--q-editor-line-height`; the pure
  default font helper is tested directly, and the typography test restores the
  global fonts it changes. Single-line editors now tolerate the half-pixel
  clip rounding when deciding whether selection grips are visible, so title
  grips stay reachable at the new leading. The 14 editor visual references
  plus `compare-editor-*.png` previews are refreshed. Tests: `aquilum-core`
  settings 13, `ui::theme` 15, `app::tests::notes::grips` 5, visual references
  86/86.
- Full-gate fixes (22.12.2026): tab context menus and the file menu now build
  their entries through one `command_menu_entries` helper, so
  `aquilum-health::no_copied_code` stays green; the What's New test checks the
  first changelog bullet instead of a literal `Milly` that the `[Unreleased]`
  section no longer contains. Tests: `ui::whats_new` 2,
  `aquilum-health --test duplicates` 1; clippy `--no-deps -D warnings` on the
  new crates passed. `cargo deny` is not installed in this environment and no
  dependency or lockfile changed since the last green `cargo-deny`.
- Windows self-update handoff fix (22.12.2026): after a 0.5.1 report of the
  update freezing at 100%, `app/update.rs` now saves dictation/notes with
  `persist()` instead of running the full `shutdown()` before handing off,
  and the Windows helper is launched without `ShellExecuteW` for per-user
  installs; its batch waits for the current PID (30 s timeout, then
  `taskkill /PID`) instead of killing every `milly.exe` by image name.
  Tests: `aquilum-native` `updater::` (9 passed, 1 ignored) plus an isolated
  batch-script check with a stub installer. Users on 0.5.x/0.6.0 still have
  the old updater binary and need a manual install once; ship this fix in the
  next build.
- Input field focus ring consistency (22.12.2026): `InputBox` now uses the
  shared 2px `focus_ring` plus its `border_focus` inner stroke like dropdowns
  and sliders; removed the unused `calm_of` helper and redundant `mut` in
  Settings navigation. Visual references unchanged (86/86). Tests:
  `ui::settings::schema` 49, `ui::theme` 15.
- Extras scene token audit (22.12.2026): host scene tokens gained
  `surface-subtle`, `border`, `border-subtle`, `danger`, `success`, `warning`
  and `info`; `surface`/`surface-subtle` now resolve to the subtle panel fill
  instead of the editor background, so milly-extras cards get visible panels
  and chart axes using `border` stop falling back to primary text. Docs
  `docs/PLUGIN-UI.md` updated; tests `ui::plugin_view` 10. milly-extras
  validation: 12 plugins, 8 themes, 5 presets pass.
- Settings and Search card ratios in tokens (22.12.2026): card size ratios
  moved to `--q-settings-width-ratio`, `--q-settings-height-ratio` and
  `--q-search-height-ratio`; tests cover both computed card sizes. Tests:
  `ui::settings::tests` 1, `ui::search::results` 1.
- Dialog accessible descriptions (22.12.2026): `Modal` carries an optional
  accessible description (`Modal::describe`) emitted next to the title;
  `ConfirmDialog` and `InfoDialog` attach their body text automatically.
  Tests: `ui::dialog` 6.
- Color picker preset keys (22.12.2026): keys 1–6 in the focused picker choose
  the matching accent preset (same tokens as the swatch row), with updated
  en/ru accessibility hint and test coverage. Tests:
  `ui::settings::controls::picker` 4.
- Slider focus ring and disabled contract (22.12.2026): settings and menu
  sliders now use the shared 2px `focus_ring` around the track; the settings
  slider ignores pointer/keyboard/access actions while disabled, exposes
  disabled state to accessibility, dims consistently and returns the default
  cursor. Tests: `ui::settings::controls` 14 (new
  `slider_keys_adjust_value_and_disabled_sliders_stay_inert`), `ui::menu` 15.
- Dialog geometry tokens (22.12.2026): `window_card_size` and the modal
  intro scale use `--q-dialog-window-max-width/-height`,
  `--q-dialog-window-{width,height}-ratio`, `--q-dialog-compact-height-ratio`
  and `--q-dialog-scale-shrink` instead of literal ratios and pixel sizes;
  same computed geometry, guarded by a new
  `window_card_size_respects_component_tokens` test. Tests: `ui::dialog` 6,
  `ui::lint` 5.
- Submenu anchoring from menu row metrics (22.12.2026): submenu tops are
  computed by a shared `row_top` helper over rows (panel padding, row height,
  gaps and dividers) instead of an open-coded formula that missed the panel
  padding; the new menu test compares every offset with the laid-out row.
  Tests: `ui::menu` 15.
- Shared floating surface helper (22.12.2026): `theme::apply_floating_surfaces`
  now owns the dialog/menu/capsule/dictation surface contract for calm themes,
  custom vault themes and the high-contrast solid fallback, removing duplicated
  matte assignments between `ui/theme/colors.rs` and `vault_theme.rs`. Tests:
  `ui::theme` 15, `vault_theme` 7.
- Shared file/tab command menu metadata (22.12.2026): removed the duplicate
  `TabCommand` enum; titlebar tab menus now build `MenuCommand::Tab` from
  `FileCommand` labels/groups and resolve disabled/divided/shortcut by command
  lookup instead of magic row index 3. Both file and tab menus construct
  `Entry` builders directly (the parallel-array `command_menu_entries` helper
  is gone). Tests: `app::tests::dialogs::tabs` 10.
- Editor reading typography (22.12.2026): live-preview editor uses softer
  standard ink (`--q-editor-text-opacity` = `--q-opacity-80`, high contrast
  still uses the full contrast token), 1.65 editor line height
  (`--q-editor-line-height`), scaled H1–H3 spacing tokens
  (`--q-editor-heading-{1,2,3}-space-{top,bottom}`: 16/8, 12/6, 8/4 at the
  default font; outer margins drop at the very start/end), and list item
  rhythm: `--q-editor-list-padding-inline-start` 12→16, existing indent token
  24, new `--q-editor-list-item-gap` 4 above/below marker lines. Visual
  references refreshed (86 written, 74 changed). Compare frames:
  `docs/design/previews/design-refresh/compare-editor-*.png`. Tests: `ui::theme`
  15, `ui::editor::document` 51, `ui::editor::tests` 145, `ui::lint` 5, visual
  regression updated 86/86.
- Reopen closed tab availability (22.12.2026): `Tabs::has_reopenable` and
  `App::can_reopen_last_closed_tab` share the same validity rules as the
  reopen loop, so note and non-note tab menus disable **Reopen closed tab**
  when every remembered entry was deleted or its plugin disabled. Tests:
  `app::tests::dialogs::tabs` 10 (no longer silently enabled on stale stacks).
- Menu item accessibility states (22.12.2026): `MenuItem` now reports disabled
  state (and drops the Click action when disabled), checkable/selected state
  via `Toggled`/`Selected`, and shortcut text as the accessible description;
  disabled check/chevron icons use the disabled text token. Tests: `ui::menu`
  14. Docs: `docs/DESIGN.md`.
- Color picker keyboard and tokens (22.12.2026): `ColorPicker` gained the
  shared focus ring, accessible label/hint (`colorPicker.label/hint`, en/ru)
  and hex value, and keyboard control: arrows adjust saturation/brightness
  (Shift = fine step), Shift+Left/Right and Page Up/Down rotate hue, Enter
  applies and Esc closes. Field/swatch/gap/knob/hue geometry moved from Rust
  constants to `--q-color-picker-*` tokens (same pixel values). Tests:
  `ui::settings::controls` 12 (new `keyboard_adjusts_saturation_value_and_hue`),
  `app::tests::dialogs::appearance` 17, `ui::lint` 5, `milly-i18n` 6.
- Segmented control contract (22.12.2026): `Segmented` uses the shared
  `widgets::focus_ring` (2px outside ring instead of a hand-inset accent
  stroke), ignores pointer/keyboard input and hover while disabled, marks
  itself disabled in accessibility, only consumes pointer presses that land on
  a segment, and returns the default cursor when disabled. `ring` is generic
  over `PaintSink`. Tests: `ui::settings::controls` 12 (new
  `segmented_choice_keys_work_and_disabled_controls_stay_inert`). Docs:
  `docs/DESIGN.md`.
- Button state contract (22.12.2026): `TextButton`/`IconButton` expose
  `disabled` and `toggled` state to accessibility (`Toggled::True/False` for
  pressed/mode buttons, disabled nodes drop the Click action), disabled
  controls ignore pointer/keyboard activation through shared `Press` and keys,
  return the default cursor, and `IconButton` (including the white variant)
  dims consistently. `focus_ring`/`paint_glyph` are generic over `PaintSink`.
  Tests: `ui::widgets` 28 (new
  `disabled_buttons_ignore_pointer_keyboard_and_focus`). Docs:
  `docs/DESIGN.md`.
- Searchable menu keyboard sync (22.12.2026): `Menu::Search` now keeps
  displayed rows (`shown`) separate from keyboard-selectable positions
  (`selectable`, skipping disabled rows and sliders); filtering highlights and
  scrolls the first selectable match immediately, Up/Down wraps only over
  selectable rows, and `chosen()` returns the same row that is visibly
  highlighted (no target when only disabled rows match). Tests: `ui::menu` 14
  (new `searchable_menus_skip_disabled_matches_and_highlight_the_chosen_row`).
  Docs: `docs/DESIGN.md`.
- Safe destructive confirmations (22.12.2026): `ConfirmDialog::danger` sets
  `enter_confirms = false` so Enter on the modal layer can never approve a
  deletion/wipe/rollback; `DialogIds` exposes `cancel()`/`confirm()` and every
  host (`app::confirm::{add_confirm_dialog,ask_danger}`, Settings `show_confirm`,
  Workspaces delete) focuses Cancel on open. Enter on Cancel closes safely,
  Enter on the modal layer does nothing, and the explicitly focused Confirm
  button still approves. Tests: `ui::dialog` 5, `app::tests::tree_files` 4
  (new `destructive_confirmation_starts_on_cancel_and_enter_never_deletes`).
  Docs: `docs/DESIGN.md`.
- Typography and air slice (22.12.2026): `TextRole::Title` is now 16px
  semibold (`Scale::Large`), a new `TextRole::Section` (12px semibold
  secondary, `text::section`) drives settings block titles and side-panel
  headings, while labels/descriptions/captions keep 14/14/12 roles. Dialog
  padding/gap tokens are 16/12, window body top padding 16; Settings pages use
  24px outer padding, 20px card/intro padding, aligned block titles and a 6px
  label/description gap. The MCP code-scroll test now finds the first visible
  overflowing code block instead of relying on an old scroll position. Visual
  references refreshed (86 written, 24 changed: panels, history, settings
  shortcuts, normal/markdown screens). Compare frames:
  `docs/design/previews/design-refresh/`. Tests: `ui::widgets::label` 5,
  `ui::dialog` 4, `app::tests::dialogs::settings` 24, `ui::lint` 5, visual
  regression updated 86/86.
- Quiet matte chrome slice (22.12.2026): flat matte Primary/Danger buttons
  (solid fill, token hover `--q-button-primary-hover`/`--q-button-danger-hover`,
  hairline `--q-button-edge`, no gloss gradient; shine tokens removed), softer
  two-layer `--q-elevation-float` and `--q-shadow-action*` tokens. Matte
  opacity tuned to 96% for menus/capsule/dictation; content-heavy dialogs are
  solid again (`--q-dialog-bg` = canvas / dark gray-750) so text never ghosts
  through, including calm and custom vault themes. `ui::lint` no longer needs
  the `ui/widgets/buttons/style.rs` whitelist. Visual references refreshed
  (86 written, 22 changed: buttons, menu, tree menu/toolbar, settings
  shortcuts, phone capsule, hero, empty, no-vault, search footer). Compare
  frames: `docs/design/previews/design-refresh/`. Tests: `ui::lint` 5,
  `ui::theme` 14, `vault_theme` 7, visual regression updated 86/86.
- Matte surfaces and colour-token slice (22.12.2026): floating chrome
  (menus, dialogs, capsule, dictation) now paints through shared matte tokens
  (`--q-matte-opacity` 90%, `--q-menu-bg`, `--q-dialog-bg`, `--q-capsule-bg`,
  `--q-dictation-bg`); calm (`Paper`/`Dusk`) palettes moved into
  `semantic.tokens` as `--q-calm-*` tokens, picker and plugin-view colours
  gained component tokens, and custom/calm themes keep the matte alpha via
  `number::MATTE_OPACITY`. High contrast switches floating surfaces and the
  plugin-view backdrop to opaque solids. New `ui::lint` guard
  `colours_and_alphas_come_from_tokens` forbids raw colour/alpha literals
  outside art/diagram/snapshot whitelists. Tests: `ui::lint` 5, `ui::theme`
  14, `vault_theme` 7, `ui::menu` 13, `ui::dialog` 4,
  `ui::settings::controls` 11, `ui::plugin_view` 10, `ui::widgets` 27,
  `app::tests::dialogs::appearance` 17. Docs: `docs/DESIGN.md`.
- Milly 0.6.0 Beta released 22.12.2026:
  https://github.com/32odin/Milly/releases/tag/v0.6.0 (tag at `c51ade2a`,
  latest, 30 assets). Versions are `0.6.0` in
  `aquilum-app/{core,native,android,cli}/Cargo.toml`, `package.json` and
  `Cargo.lock`; `CHANGELOG.md` `[0.6.0] - 2026-12-22` and curated
  `docs/RELEASE-NOTES-0.6.0.md` are in the tag. Release-candidate gates
  passed: full workspace tests, `aquilum-health`, clippy `--no-deps -D
  warnings` (after `aee9eaff`), `cargo-deny`, `milly-cli i18n check`, extras
  validation/tooling 23, visual regression 86/86 (`1eb8a257`) and
  `git diff --check`. The Release workflow (run `50987824070`) is green:
  Windows x64/arm64 NSIS + portable ZIP, macOS x64 and arm64 (arm64
  cross-built on Intel because GitHub arm64 hosted runners were unavailable;
  arm64 launch smoke skipped), Linux AppImage/deb/rpm/Flatpak/AUR, Android and
  manifest. All 12 signatures verified; live `latest.json` reports `0.6.0`,
  `/releases/latest` redirects to `v0.6.0`, live checksum hashes match, and
  `updater::tests::verifies_real_release_signature` passed against the
  published x64 installer. CI verified the Linux `.deb` upgrade `v0.5.2` ->
  `0.6.0`; Windows clean-installed and checked portable isolation/uninstall.
  Windows debug manual smoke passed (Today tab/search/task hit, tab reopen,
  Git panel/journal, semantic settings/rebuild/search, Vim, Footnotes,
  unlinked mentions, focus mode, settings, Canvas, Bases, CLI, OCR/capture).
  Optional follow-up: speech/transcription manual smoke with the downloaded
  Accurate model and microphone (owner deferred it); live self-update from
  `0.5.2` on Windows/macOS/Android remains optional.
- Reopen closed tab UI slice (22.12.2026): `Ctrl/Cmd+Shift+T` reopens up to
  20 recently closed non-empty tabs in LIFO order. Reopening restores notes,
  graphs, daily feed tabs, plugin tabs and books, replaces an active empty tab,
  focuses an equivalent already-open tab instead of duplicating it, and skips
  files that disappeared or plugins that are disabled. The binding is listed
  in Settings -> Shortcuts (`reopenTab` en/ru) and as **Reopen closed tab** in
  both note-tab and non-note-tab context menus with the live shortcut hint;
  the menu item is disabled when no closed tab is remembered. Docs:
  `docs/UI-ROADMAP.md`. Tests: `milly-keymap` 12, `aquilum-native`
  `tabs::tests` 12 and `app::tests::dialogs::tabs` 10.
- E2 Today plugin tab + API v15 (22.12.2026): API v15 (ADR-0067) adds
  renderable main-area plugin tabs (`milly.tab`, `TabId`/`TabSpec`/`TabNeeds`,
  `TabRenderRequest`, `Host::tabs()`/`TabRegistrar`, `CommandResult::tab`) and
  a host omnibox query (`ctx.query`). Native adds a scrollable embedded scene
  page with a native search field; Enter activates the first actionable hit,
  and tab hits support `open:` (new tab), `task:` (undoable toggle),
  `command:` (existing plugin command) and `refresh`. Plugin tabs close when
  their plugin is disabled and are transient across restarts. External
  `today.panel` 0.2.0 (`milly-extras` `c79f0ba`) registers the Today tab,
  omnibox, ribbon command `today.open`, today card through
  `command:daily.open`, recent notes and open tasks while keeping the fenced
  `today`/`daily` dashboard. Docs: `docs/adr/ADR-0067-plugin-tabs-and-omnibox.md`,
  `docs/PLUGIN-UI.md`, `docs/LUA-PLUGINS.md`. Tests: `milly-api` 27,
  `milly-kernel` 78, `aquilum-native` `app::tests::plugin_tabs` 1 and
  `ui::plugin_view` 10, `ui::lint` 4; extras validation/tooling and local
  kernel smoke of the real pack.
- E6 Git right-sidebar tab (22.12.2026): enabling `milly.git` now adds a
  **Git** tab to the right sidebar (hidden when the plugin is off; no panel
  setting needed). It shows branch/status, clickable changed files, recent
  commits, staged/message hints, and explicit Stage note / Stage all / Commit
  / Pull / Push / Refresh actions that run through the existing Git plugin
  commands, permission and journal; panel `status`/`history` reads are
  journaled too. Empty/non-repository states explain the error; commits
  require staged changes and `git.message`, and loading the tab never mutates
  a repository. Docs: `docs/GIT.md`. Tests: `aquilum-native`
  `panels::git` 2.
- E8 semantic settings (22.12.2026): **Settings -> Data -> Local semantic
  search** manages the optional local model/index: model status with file
  size, `Choose model.json…` through the native file picker, background index
  rebuild/remove with busy state, note/fragment/disk/memory stats and an
  explicit model/index mismatch hint. Actions are disabled without a model,
  vault or while working; results refresh the section and report completion or
  errors. No network is used. Docs: `docs/SEMANTIC.md`. Tests:
  `aquilum-native` `panels::semantic_settings` 2,
  `ui::settings::schema::tests::semantic_settings_show_model_index_and_actions`.
- E8 semantic search UI (22.12.2026): the search popup now has mutually
  exclusive `Semantic` and `Hybrid` toggles alongside normal FTS and `Regex`.
  The worker loads the optional local model/index, resolves semantic chunk
  paths against the index root and current scope, converts 1-based fragment
  lines to UTF-16 reveal offsets so opening a result jumps to the fragment,
  and merges hybrid rows with source labels (`semantic`, `text`,
  `semantic + text`). Empty states explain a missing model, missing index or
  model/index mismatch with the model path and `milly-cli semantic` hints.
  Normal search results are unchanged. Docs: `docs/SEMANTIC.md`. Tests:
  `aquilum-native` `panels::search` 10 (semantic hints/model/index, fragment
  navigation, hybrid merge, mode exclusivity), `app::search::semantic` 1.
- Localization abstraction (21.12.2026): completed BACKLOG §9 slices 1–2
  (ADR-0066). `milly-i18n` now owns `Language`/`Locale` metadata (BCP-47
  tags, native names, `ltr`/`rtl`, plural rule, `NumberFormat`, speech flag,
  `milly_time::Locale`), exact→base→`en` selection, key fallback and
  `audit_locales()`; `is_russian()`/`RUSSIAN` are removed. `milly-time`
  takes `&Locale`; dates, placeholders, number formatting (`trash.rs`,
  mermaid `xychart`), dictation and the settings language dropdown read
  metadata. Added `milly-cli i18n check [--json]`, key-parity/fallback tests,
  data-only new-locale test, and the "How to add a language" recipe (including
  Android `values-<locale>/strings.xml`, font/width checks) in
  `aquilum-app/i18n/README.md` and `docs/COOKBOOK.md`. Docs:
  `docs/adr/ADR-0066-language-locale-metadata.md`, `docs/CLI.md`,
  `docs/ARCHITECTURE.md`, `docs/BACKLOG.md` §9. Tests: `milly-i18n` 6,
  `milly-time` 9, `milly-cli` i18n 1; `aquilum-health` all green; no new
  concrete language added yet.
- E9 OCR and local transcription (21.12.2026): added optional local
  `aquilum-core::ingest` and `milly-cli ingest` pipelines. OCR uses a
  user-supplied glyph-template model pack in `<app-data>/ocr/model.json`
  (no bundled model/network), decodes PNM/PNG/JPEG/WebP/GIF/BMP to grayscale
  in memory, recognizes line/glyph cells with confidence, and builds a
  Markdown note with `title`/`source`/`ocr`/`page` frontmatter and a
  `[p. N](<source#page=N>)` source link. Audio transcription decodes 16-bit
  PCM WAV (mono/stereo, resampled to 16 kHz) in memory and uses the existing
  local Accurate dictation models via `speech::transcribe_wav`, building a
  note with `title`/`source`/`transcribed`/`duration_ms` and a
  `[00:00](<source#t=0>)` link. Missing models give explicit hints; source
  files are untouched; `--out` writes through journaled `create_note` with
  `--yes`. Docs: `docs/INGEST.md`, `docs/CLI.md`. Tests: `aquilum-core`
  ingest 3, `speech::file` 2; `milly-cli` 9. All E slices (E1-E13) are
  implemented, including the E2 Today plugin tab/omnibox (API v15, ADR-0067);
  the localization metadata foundation (BACKLOG §9 slices 1–2) is in place.
- E8 local semantic search (21.12.2026): added optional, network-free
  `aquilum-core::semantic` and `milly-cli semantic` commands. A user-supplied
  JSON model pack (`model.json` in device-local app data) supplies local token
  vectors; it is not bundled and no model is downloaded. The rebuildable
  device-local index chunks Markdown on headings/blank lines with path, line,
  byte range, heading, excerpt and vector, reports document/chunk/vector/file/
  memory bytes, and supports deletion/rebuild and model-hash invalidation.
  Search returns cosine-ranked source fragments; `--hybrid` merges with the
  existing FTS query retaining semantic/lexical flags and boosting overlap.
  Missing model/index errors give explicit hints. Docs: `docs/SEMANTIC.md`,
  `docs/CLI.md`. Tests: `aquilum-core` semantic 4, `milly-cli` 8.
- E6 Git panel (21.12.2026): added API v14 (ADR-0065) with dangerous
  `git` permission and `GitApi` (`status`, `diff`, `history`, `conflicts`,
  `stage`, `stage_all`, `commit`, `pull`, `push`). `aquilum-core::git` runs
  the user's `git` binary with `-C <vault>`, no shell, validated relative
  paths, porcelain/history parsing and a device-local
  `<data>/git-journal.jsonl` audit trail for every call. Built-in optional
  plugin `milly.git` (off by default) registers explicit note-menu commands:
  status scene panel (branch/status/conflicts/recent commits), active-note
  diff/history, stage/stage-all, commit (requires `git.message` setting),
  pull and push. Docs: `docs/GIT.md`, ADR-0065. Tests: `aquilum-core` git,
  `milly-api`, `milly-plugin-system`, `milly-plugin-git`, kernel permission
  and journal test, native Git opt-in scene test.
- E5 Vim mode (21.12.2026): added optional built-in plugin `milly.vim`
  (disabled by default like Speech) and pure modal engine
  `milly-editor::vim` with Normal/Insert/Visual/VisualLine/Command/Search
  modes, counts, hjkl/word/line/document/find/bracket/paragraph motions,
  operators `d/c/y`, text objects, registers, macros (`q`/`@`), `.` repeat,
  undo/redo, literal `/ ? n N` search, `:w/:q/:wq/:q!` and a safe
  `.milly/vimrc` subset (`set tabstop/shiftwidth/expandtab/ignorecase`,
  `noremap`/`nnoremap`/`inoremap`). Native wires the engine into `TextEditor`
  without changing single-line or table-cell inputs and routes `:w/:q` through
  the normal note tab/save path. Docs: `docs/VIM.md`. Tests: `milly-editor`
  vim 4, `aquilum-native` vim mode app test, plugin gating/builtin tests;
  `milly-vim` remains an optional plugin, not a Lua pack or new API.
- E7 FSRS cards (21.12.2026): added API v13 (ADR-0064) with host-handled
  `review:<path>|<again|hard|good|easy|1..4>` and `undo:fsrs` fenced-block
  hits. `aquilum-core::fsrs` implements FSRS-4.5 scheduling with default
  weights, retrievability, difficulty/stability updates, local date
  arithmetic and in-place frontmatter rewrites (`due`, `state`, `stability`,
  `difficulty`, `reps`, `lapses`, `last_review`) while preserving note bodies;
  native records review edits in the shared file-undo journal. External
  `milly-extras` pack `fsrs.panel` (`de66765`) renders `fsrs`/`cards`/`flashcards`
  review queues with deck/tag/search/limit/new-limit/answer/undo directives,
  due/new counters and four grade chips. Cards remain plain Markdown notes
  with frontmatter schedule fields. Tests: `aquilum-core` fsrs 5, `milly-api`
  25, native scene hit + card review app tests, local kernel Lua smoke (queue,
  review/open/undo hits, limits, empty state); extras validation 12 plugins/8
  themes/5 presets, tooling tests 23, deterministic
  `fsrs.panel-0.1.0.millypack`.
- E3 Inbox triage complete (21.12.2026): API v12 (ADR-0063) adds host-handled
  fenced-block triage hits (`move:<path>|<folder>`, `tag:<path>|<tag>`,
  `new:<folder>`, `undo:inbox`) plus `aquilum-core::inbox` validation/tagging
  helpers; native applies them through the file gate/history/watcher and the
  shared file-undo journal, with path/tag checks. External `milly-extras` pack
  `inbox.panel` `0.2.0` (`68f7c64`) renders `inbox`/`triage` lists with dates,
  tags/status/tasks, link hints, capture button, per-row tag/move/archive
  chips and undo. E3 capture also works via E4 `milly://capture`; new capture
  notes open in Inbox with inline rename/editor keyboard input. Tests:
  `aquilum-core` inbox 4, `milly-api` 25, native scene hits + inbox action app
  test, extras `validate.py` 11 plugins/8 themes/5 presets, `test_tooling.py`
  22, deterministic `inbox.panel-0.2.0.millypack`.
- E4 quick capture + browser clipper (21.12.2026): added `milly://capture?...`
  URI capture (core `capture` module parses `url`/`title`/`text` aliases,
  builds Markdown with `title`/`source`/`created` frontmatter and saves unique
  notes into `<vault>/Inbox/` through the file gate). Native accepts the URI as
  a launch argument, forwards it through `instance::Request.capture` to the
  matching running window (or saves on first launch and opens the note), and
  registers the Windows `milly://` handler; Linux/macOS packaging declarations
  updated. Added `docs/CAPTURE.md` and external `milly-extras` Manifest V3
  `browser-extension/` popup (`efc5e49`) that sends the current tab URL, title
  and selected text. Tests: `aquilum-core` capture 3, native args 1, instance
  2, quick capture app 1; extras `validate.py` (10 plugins, 8 themes, 5
  presets, extension checked), `test_tooling.py` 21, `node --check popup.js`.
- E13 CSS snippets (21.12.2026): added limited-scope Obsidian CSS snippets
  (`.milly/snippets/<name>.css`, read-only `.obsidian/snippets/<name>.css`).
  `milly-theme` maps only the supported colour variables (ignoring selectors,
  arbitrary CSS, `var(...)`, `@import`, `url(...)`), lists/loads/merges
  snippets in selection order and recognizes snippet watcher paths;
  `plugin-system` adds `appearance.snippets` and rejects path-like names in
  catalog presets; native layers snippet colours over built-in and custom
  themes, reloads snippets from profile/watcher events, and adds toggle rows
  under Settings -> Appearance -> CSS snippets. Tests: `milly-theme` 10,
  `milly-plugin-system` 58, `aquilum-core` watcher classify 12,
  `aquilum-native` vault_theme 6, appearance 17, extensions 6, `milly-i18n` 2,
  `ui::lint` 4, visual regression 86/86 unchanged. Latest published release
  remains 0.5.2 Beta.
- E13 wikilink diagnostics (21.12.2026): extended external `milly-extras`
  pack `diagnostics.panel` (`a00c044`, version `0.2.0`) with fenced
  `wikilinks`/`linkcheck` blocks that read the active note's `ctx.links` and
  show total/incoming/outgoing/unresolved counts, collapse repeated targets
  with `xN`, sort unresolved outgoing targets first and make resolved rows
  clickable through `open:` hits. Directives: `@title`, `@direction`,
  `@unresolved`, `@filter`/`@only`, `@search`, `@limit`. Validation:
  `validate.py` 10 plugins/8 themes/5 presets, `test_tooling.py` 20,
  deterministic `diagnostics.panel-0.2.0.millypack` and local `milly-kernel`
  Lua smoke for `wikilinks`/`linkcheck` passed. CSS snippets landed in the
  separate E13 slice above.
- E12 companion CLI + agent skill (21.12.2026): added workspace crate
  `milly-cli` (`aquilum-app/cli`, binary `milly-cli`, not in the default GUI
  build) with headless `search`, `append`, `export`, `open` and `plugin list`
  commands plus `docs/CLI.md` and `skills/milly/SKILL.md`. Basic commands run
  directly on `aquilum-core` without a window: search builds/reuses the index
  and prints paths/headings/snippets (`--json` supported); append requires
  explicit `--yes` and uses new core `mcp::invoke_confirmed` (journal,
  proposal/rollback, respects `mcp.allowWrite`; interactive MCP unchanged);
  export renders HTML/DOCX via `milly-export` with frontmatter stripped;
  `open` launches the sibling GUI binary with `--vault`/`--open`; `plugin list`
  reports built-ins and `.milly/plugins` packs with vault profile state.
  Tests: `milly-cli` 7, `aquilum-core` `mcp::` 92, `aquilum-health`
  architecture 2 + dependencies 1; `cargo fmt --check` and `clippy --no-deps`
  clean for `milly-cli`. Latest published release remains 0.5.2 Beta.
- E11 paragraph/sentence focus (21.12.2026): added optional off-by-default
  **Focus on paragraph** / **Focus on sentence** note-menu toggles that dim
  text outside the caret's paragraph or sentence (`FocusScope` in
  `interface.json`, `milly_editor::sentence::around`, editor paint palette at
  32% ink) without editing files or animating. Tests: `milly-editor` 4
  sentence cases, `app::tests::focus_mode` 5, `interface::tests` 4,
  `ui::lint` 4, `milly-i18n` 2, visual regression 86/86 unchanged. Latest
  published release remains 0.5.2 Beta.
- E2 Today panel + API v11 (21.12.2026): core API v11 (ADR-0062, commit
  `0c3dc9b8`) adds local `today` (`YYYY-MM-DD`) and `hour` (`0..23`) to
  `RenderContext`/Lua block contexts and `modified_ms` (Unix epoch ms) to
  `NoteEntry`/`ctx.notes` from filesystem metadata; native computes local time
  once per block render and passes it through `RenderInputs`. Added external
  `milly_extras` pack `today.panel` (commit `a1b6d4b`): `today`/`daily` fence
  with `@title`, `@name`, `@greeting`, `@daily`, `@recent`, `@tasks`; renders
  a local-time greeting/date, clickable today's-note card, recent notes sorted
  by `modified_ms`, and open tasks (today's first) with undoable task hits.
  Tests: `milly-api` 25, `milly-kernel` 75, `milly-plugin-bases` 40,
  `milly-plugin-dataview` 2, `milly-plugin-canvas` 8, `milly-plugin-math` 2,
  `aquilum-native` `app::tests::plugins` 52, `ui::lint` 4; extras
  `validate.py` (10 plugins, 8 themes, 5 presets), `test_tooling.py` 20,
  deterministic pack and local kernel smoke. The fenced dashboard block was
  later completed as the E2 Today plugin tab/omnibox in API v15 (ADR-0067).
  Latest published release remains 0.5.2 Beta.
- E11 path panel (21.12.2026): added the right-panel **Path** tab (`Mode::Path`,
  key `path`) showing persisted navigation history entries with folder/current
  markers; clicking a row opens the note, and back/forward navigation refreshes
  the panel. The tab is off by default and can be enabled in Settings ->
  Interface -> Right sidebar tabs; default snapshots now use the visible tab
  set. Tests: `app::tests::panels::path` 2, `app::tests::panels::` 59,
  `right_panel_tabs` 1, `ui::lint` 4, `milly-i18n` 2, visual regression 86/86
  unchanged. Paragraph/sentence focus landed in the separate E11 slice above.
- E13 extras slice (21.12.2026): added external `milly_extras` pack
  `diagnostics.panel` (`32odin/milly-extras` commit `1dc86a3`): fenced
  `diagnostics`/`duplicates` blocks list duplicate note titles from `ctx.notes`
  with `@title`, `@min`, `@limit`, `@search`/`@query`, `@case`, grouped counts,
  clickable `open:` paths and a clean "Every note title is unique" hint.
  Added `journal`, `study` and `project` vault presets (5 presets total with
  `focus`/`research`). Validation: extras `scripts/validate.py` (9 plugins,
  8 themes, 5 presets), `test_tooling.py` 19, deterministic pack
  `diagnostics.panel-0.1.0.millypack`; local `milly-kernel` Lua smoke covered
  duplicates, case-sensitive mode, filtering and empty state. Latest published
  release remains 0.5.2 Beta.
- Neighbors panel plugin + API v10 (21.12.2026): core API v10 (ADR-0061,
  commit `ca0a9add`) adds `LinkEntry`/`RenderContext.links`,
  `RenderContext.document_path`, `BlockNeeds.links`, Lua block option
  `links`, `ctx.links`/`ctx.document_path`, and `open:<path>` hits in fenced
  blocks (mapped to wiki-note open, with path validation). Native fetches
  `Core::backlinks` and `SearchService::outgoing_links` for the active note
  when a renderer asks for links and maps them through
  `milly_kernel::neighbor_links`; existing block invalidation refreshes after
  link changes. Added external `milly-extras` pack `neighbors.panel` (commit
  `a2c8cc2`): `neighbors`/`neighborhood` fence with `@title`, `@direction`,
  `@role`, `@search`, `@limit`, `@sort`, `@kind`; cards derive
  parent/child/reference roles and source-type chips from frontmatter and open
  resolved neighbors on click. Tests: `milly-api` 25, `milly-kernel` 75,
  `milly-plugin-bases` 40, `milly-plugin-dataview` 2, `aquilum-native`
  `app::tests::plugins` 51, `ui::lint` 4; extras `validate.py` (8 plugins,
  8 themes, 2 presets) and `test_tooling.py` 17; deterministic pack and
  kernel smoke. Latest published release remains 0.5.2 Beta.
- Task panel plugin + API v9 (21.12.2026): core API v9 (ADR-0060, commit
  `656b0e73`) adds `TaskEntry`/`RenderContext.tasks`, `BlockNeeds.tasks`, Lua
  `milly.block` needs (`notes`/`dataview`/`tasks`), `ctx.tasks`/`ctx.dataview`,
  Lua scene `hits`, and clickable `task:<path>|<line>` hits in fenced blocks
  that toggle the source line through the existing undoable task edit. Native
  supplies tasks from the indexed `TASK WITHOUT ID` query (gated by
  `vault_read`) and invalidates block scenes after Markdown changes. Added the
  external `milly_extras` `tasks.panel` pack (`32odin/milly-extras` commit
  `d534670`): a `tasks`/`task` fence with `@title`, `@status`, `@path`,
  `@search`, `@limit`, `@group` and `@sort`, grouped checklist rows, theme
  tokens and clickable checkboxes. Tests: `milly-api` 25, `milly-kernel` 73,
  `milly-plugin-bases` 40, `milly-plugin-dataview` 2, `aquilum-native`
  `app::tests::plugins` 50, `ui::lint` 4; extras `validate.py` (7 plugins,
  8 themes, 2 presets) and `test_tooling.py` 16; deterministic pack and
  kernel smoke. Followed by `neighbors.panel`/API v10 above; latest published
  release remains 0.5.2 Beta.
- Chart blocks plugin (21.12.2026): added the external `milly_extras` Lua pack
  `chart.fence` (`32odin/milly-extras` commit `8c9bdc2`): a `chart` fenced block
  renders bar, line and pie charts from CSV, JSON or simple YAML-like data
  using the neutral Scene API, with `@type`, `@title`, `@height`, `@max` and
  `@unit` directives, theme-friendly tokens and readable hints for invalid
  input. Validation: `milly-extras` `scripts/validate.py`,
  `scripts/test_tooling.py` 15 and deterministic pack; local `milly-kernel`
  Lua smoke rendered all three chart types and error scenes. The following
  Markdown task panel is recorded above.
- S10 complete - minor core polish (21.12.2026): shortcut capture now shows
  the unfinished chord prefix while modifiers are held (`Ctrl + Alt + …` via
  `WindowEvent::ModifiersChanged` -> `App::capture_shortcut_modifiers`, using
  new `milly-keymap::modifiers_label`), reverting to `Press keys…` on release
  and clearing on Escape/completion. Settings -> Editor adds an optional
  **Reading time** switch (default off); when enabled, `~N min read` (200
  words/minute, rounded up) is appended to the same bottom-right counter
  overlay, updates on live edits, and stays hidden with the counter on compact
  screens. `docs/DESIGN.md` and locales updated. Tests: `milly-keymap` 11,
  `aquilum-core text::words::tests` 4, `aquilum-native`
  `app::tests::dialogs::shortcuts` 3, `app::tests::notes::words` 5,
  `app::tests::notes::display` 4, settings editor schema test, `ui::lint` 4,
  full `aquilum-health` green; visual gallery re-rendered with no reference
  changes (reading time defaults off, new setting row below the fold).
- D2 Flatpak and AUR packages (21.12.2026): added the Flatpak manifest with
  `dev.milly.app` desktop entry, AppStream metainfo and icons, plus the AUR
  `milly-bin` template and renderer (`native/packaging/aur`). The Linux release
  job builds and signs `Milly_<version>_amd64.flatpak`, renders
  `dist/aur/PKGBUILD` with real AppImage/desktop/icon/LICENSE SHA-256 sums,
  builds `milly-bin`, `.SRCINFO` and `Milly_<version>_amd64.pkg.tar.zst` in an
  `archlinux:base-devel` container, and signs the package. The manifest job
  requires the Flatpak/AUR artifacts, verifies all signatures and includes
  them in `SHA256SUMS.txt` without changing `latest.json`. README/README.ru and
  `docs/RELEASE.md` updated. Local validation: renderer smoke with a dummy
  AppImage, `bash -n` for the new workflow scripts and PKGBUILD template,
  metainfo XML parse and Flatpak source-path checks; the next Release workflow
  run verifies the full builds. Next: S10 on request.
- D1 portable ZIP for Windows (21.12.2026): `aquilum_core::paths::resolve_data_dir`
  now resolves an explicit `--data-dir`, then portable mode (`milly.portable`
  next to the executable, data in `data/` beside it), then the platform app-data
  directory; the MCP stdio bridge uses the same resolution. Portable processes
  disable the startup registry entry and self-updater. The Windows release job
  packages and signs `Milly_<version>_<arch>-portable.zip` (exe + marker) and
  smoke-tests its launch/data isolation before the installed NSIS smoke;
  `manifest` requires the zips, verifies their signatures and includes them in
  `SHA256SUMS.txt` (not `latest.json`). README/README.ru/RELEASE updated.
  Tests: `aquilum-core paths::` 18 and `aquilum-native` checks; first Release
  workflow run will verify the zip artifacts end-to-end. Next planned:
  D2 Flatpak/AUR (or S10 on request).
- S11 third slice - MCP diff review and rollback (21.12.2026): dangerous MCP
  calls with a textual proposal now attach per-file, per-fragment diffs
  (`McpConfirmationRequest.changes`, built from `history::diff`) to the S3
  confirmation flow. The native window-sized panel (`ui::dialog::diff`, not a
  plugin view) lists changed/new/deleted files, fragment line ranges,
  removed/added lines and accept switches (all on by default). Partial
  acceptance sends only the selected fragment ids
  (`answer_confirmation_fragments`), applies them with hash checks and refuses
  external-edit conflicts; full acceptance still runs the normal merge-safe
  tool path; Esc/backdrop/Cancel denies. Successful confirmed actions store
  hash-checked rollback snapshots in `mcp-journal.json`; Settings -> MCP
  journal rows gain **Roll back** (restores prior content, clears snapshots;
  conflicts refuse). Operations without a textual preview keep the compact
  danger dialog. `docs/DESIGN.md` and locales updated. Tests: `aquilum-core`
  `mcp::` 90, `aquilum-native` `app::tests::mcp` 2, `ui::dialog::diff` 2,
  settings MCP journal test (41), `ui::lint` 4 and full `aquilum-health`
  (architecture 2, crutches 2, dead code 2, dependencies 1, duplicates 1,
  secrets 1) green. S11 complete; S10 stays on demand.
- S11 second slice - semantic MCP operations (21.12.2026): added `add_link`
  (append or insert under a heading, optional alias, keeps the rest of the
  note), `edit_canvas` (addText/addFile/addLink/moveNode/deleteNode/addEdge/
  deleteEdge through the shared `milly-formats` helpers) and `edit_base`
  (`filter`/`view`/`order`/`sort`/`limit`/`clearLimit` on `.base` files or the
  first fenced `base` block). All three are dangerous tools that go through
  the existing journal/confirmation flow and hash-checked `gate` write path;
  Canvas/Bases calls are pre-checked against `.milly/vault.toml` with a
  read-only core mirror of plugin activation and fail without a confirmation
  prompt when the built-in plugin is disabled; headless writes stay denied.
  MCP instructions now point to the semantic tools. Tests: `aquilum-core`
  `mcp::` 83 (new link/Canvas/Bases/confirmation/journal/profile tests). Next
  in S11: per-fragment diff review of pending MCP changes.
- S11 first slice - shared format helpers (21.12.2026): lossless Canvas
  parse/edit helpers and the Bases lossless YAML/fence writer moved into the
  new pure `milly-formats` crate (`write_base_with`/`write_fence_with` accept a
  semantic validator); `milly-plugin-canvas` re-exports the shared helpers,
  `milly-plugin-bases` keeps only the Base semantic-validation adapter,
  `aquilum-core` depends on `milly-formats`, and the architecture boundary
  table/docs include the new crate. Tests: `milly-formats` 17,
  `milly-plugin-bases` 40, `milly-plugin-canvas` 8, `aquilum-health`
  architecture 2. Next in S11: semantic MCP tools (links, Canvas, Bases with
  vault-profile gating), then per-fragment diff review.
- Handoff (21.12.2026, PC switch): all S1 slices, the long-term roadmap and
  the refreshed FigCraft design kit are committed and pushed to `origin/main`;
  the working tree is clean. Final gates are green: full workspace tests,
  `clippy-new`, `cargo deny` (`advisories ok, bans ok, licenses ok, sources
  ok`) and visual regression 86/86. Next slice: S11 was completed in the three
  slices below; S10 stays on demand.
- Planned (21.12.2026): AI-interaction language and visual formats recorded
  in `docs/BACKLOG.md` §10 and `docs/ROADMAP.md` §18.6. One new P2 core slice
  **S11** (semantic MCP operations for headings/frontmatter/links/Canvas/Bases
  plus per-fragment diff review); chart fence and a Markdown task panel stay
  unnamed `milly_extras` candidates, and an explicit "do not add" format list
  is recorded. Docs only; S11 is next.
- S9 complete - source links and quotes panel (21.12.2026): the reader menu
  now inserts ordinary Markdown source links to the current page, chapter
  (`Chapter N` fallback plus the book chapter title) and temporal CFI timestamp
  (`~seconds`); links use `aquilum-reader:book=…&cfi=…`, open the book at that
  place through the existing link handler, and are rewritten by the core
  reference pass when the book or note is renamed. The reader has a toggled
  quotes/sources overlay panel listing the book note's quote callouts and plain
  reader links in document order; clicking a row jumps inside the reader and
  keeps the panel open. Multiple tabs/PDF positions are handled (`pdf:` CFI go),
  and chapter links resolve to the chapter start. `milly.books` manifest is
  `0.2.0`; locales updated for the new menu/panel strings. Tests:
  `milly-reader` 4, `milly-plugin-books` 2, `aquilum-native` `reader::sources`
  3, `aquilum-native` `app::tests::reader` 28 (3 ignored), `aquilum-core`
  `files::references` 6, `plugins_gating` 3, `ui::lint` 4, `milly-i18n` 2 and
  full `aquilum-health` green; no visual references changed.
- S8 complete - Bases v1.1 (21.12.2026): `milly.bases` now parses top-level
  `formulas` (arithmetic, strings, `if`, ISO-date helpers, `formula.*`
  references and filters) and evaluates them in table/list cells, sorting,
  filters, summaries and grouping. `summaries` (`sum`/`avg`/`min`/`max`/`count`)
  can live at the top level or in the view, and `groupBy` accepts a property
  plus direction or a plain property string (formula columns included). Tables
  render accent group headings with per-group summary rows; lists render group
  headings and summary lines; formula cells keep `property:<note>:formula.<name>`
  hits. Parsing errors for formulas, unknown formula references, unsupported
  summaries and invalid groupBy directions render readable error scenes;
  cycles resolve to empty values. Tests: `milly-plugin-bases` 46 (including a
  5000-note formula/group/summary run), `aquilum-native` `app::tests::plugins`
  52, `ui::plugin_view` 9, `ui::settings::schema::tests` 41, `ui::lint` 4,
  `milly-i18n` 2 and full `aquilum-health` green; `docs/BASES.md` updated.
- S7 complete - JSON Canvas editing (21.12.2026): `milly.canvas` gained
  lossless edit helpers (`move_node`, `add_text/file/link_node`, `add/delete
  edge`, `delete_node`, `rename_file_links`) preserving unknown top-level,
  node and edge fields; the canvas view exposes whole-card node selection and
  drag, edge selection and a `+ Text/+ Note/+ Link/Edge/Delete/Undo/Redo`
  toolbar backed by atomic saves to the original `.canvas`, an undo/redo stack
  and drag deltas in scene coordinates (`PluginViewAction::Drag`). Note cards are
  live (frontmatter `tags`/`status` passed via `RenderRequest::notes` and
  refreshed on content events), and note renames update `file` nodes and group
  backgrounds in vault `.canvas` files while preserving unknown fields. The
  plugin remains disableable and the canvas manifest declares `vault_write`.
  Tests: `milly-plugin-canvas` 17, `aquilum-native` `app::tests::plugins` 51,
  `ui::plugin_view` 9, `ui::settings::schema::tests` 41, `ui::lint` 4,
  `milly-i18n` 2 and full `aquilum-health` green; light/dark frames were
  rendered and checked for card, note metadata, edge and toolbar legibility
  with theme tokens (accent selection outline).
- S6 complete - editable Bases (21.12.2026): `milly.bases` adds the built-in
  **list** view alongside table, readable error scenes for malformed YAML and
  invalid filter expressions, lossless YAML editing (`write_base` /
  `write_fence`, `BasePatch`: filter, view type, order, sort, limit/clear) that
  keeps unknown keys, comments, key order and CRLF, and clickable hits: table/
  list cells open the note and switch to the existing **Properties** panel,
  view switch hits rewrite `.base` files in place, and `bases.viewTable` /
  `bases.viewList` commands rewrite the first fenced `base` block in the active
  note. Manifest gains `vault_write` for fenced edits. Tests:
  `milly-plugin-bases` 25, `aquilum-native` `app::tests::plugins` 50,
  `milly-kernel` 69, `milly-plugin-system` 58, `ui::settings::schema::tests` 41,
  `ui::lint` 4, `milly-i18n` 2 and full `aquilum-health` pass; no visual
  references changed.
- S5 complete - JSON Canvas read-only preview (21.12.2026): new built-in
  plugin `milly.canvas` (`aquilum-app/plugins/canvas`) parses JSON Canvas 1.0
  (`text`, `file`, `link`, `group` nodes; edges with sides/ends/labels; colour
  presets 1-6 and `#rgb`/`#rrggbb`/`#rrggbbaa`) and renders a neutral scene
  with groups behind edges/nodes, coordinates, labels and clickable hit
  regions. `.canvas` files open in the plugin view without modifying the file;
  file nodes open vault notes/files, link nodes open URLs, image attachments
  resolve to local previews, broken JSON/canvas validation renders a readable
  error scene in the view, and disabling `milly.canvas` blocks opening. Scene
  hits are now routed by `PluginViewAction::Hit`; presets/locales/settings
  list the new built-in. Tests: `milly-plugin-canvas` 10,
  `aquilum-native` `app::tests::plugins` 47, `app::tests::plugins_gating` 3,
  `ui::plugin_view` 7, `ui::settings::schema::tests` 41, `ui::lint` 4,
  `milly-i18n` 2, `milly-plugin-system` 58 and full `aquilum-health`
  (architecture, crutches, dead code, dependencies, duplicates, secrets)
  pass; no visual references changed.
- S4 complete - safe plugin mode (21.12.2026): new vaults get `safe_mode = true`
  in `.milly/vault.toml`; existing profiles without the key keep the legacy
  behaviour (no reinstall or extra prompts when opening an existing/synced
  vault). Safe mode keeps third-party packs installed but inactive until the
  user enables them and confirms dangerous permissions (`vault_write`,
  `network`, `filesystem`, `microphone`); grants are stored per plugin in
  `[plugins.grants]` in `vault.toml`, travel with the vault and activate packs
  on another device without reinstalling. Settings -> Plugins -> Advanced has
  the **Safe mode** switch and **Plugin journal** block (`plugin-journal.json`
  in app data, newest first, cap 200, atomic, restart-safe); the journal records
  launches, safe-mode denials, failures, grants, installs and enable/disable
  actions. Catalog and GitHub installs fetch/verify the package manifest first
  and show one danger confirmation only when dangerous permissions are
  requested or added (permission-free installs stay one click); confirmed
  installs grant and enable the pack automatically. Presets cannot disable safe
  mode or silently enable third-party packs, and Lua/plugin vault writes to
  `.milly/**` are rejected so a pack cannot enable itself. Tests:
  `milly-plugin-system` 58, `milly-kernel` 69,
  `aquilum-native` `app::tests::plugins` 45, `app::tests::extensions` 6,
  `ui::settings::schema::tests` 41, `ui::lint` 4, `milly-i18n` 2 and full
  `aquilum-health` (architecture, crutches, dead code, dependencies,
  duplicates, secrets) pass; no visual references changed.
- S3 complete - MCP local action journal and confirmations (21.12.2026): every
  MCP tool call is written to `mcp-journal.json` in the app data directory
  (newest first, capped at 200, atomic writes) with tool name, workspace
  context, affected files, time and outcome; the journal survives a restart
  and is listed in Settings -> MCP with status tags and a **Clear journal**
  button. Dangerous calls (`create_note`, `update_note`, `rename_note`,
  `move_note`, `delete_note`, `set_frontmatter`, `restore_version`,
  `name_version`, `restore_note`, `empty_trash`) wait on an explicit
  approve/deny confirmation dialog (also inside open Settings) before touching
  the vault; headless or non-interactive callers are denied, timeouts cancel
  the call, and an external edit made while approval is pending is preserved
  by the hash-checked merge-safe edit path. `mcp.confirmWrites` defaults to
  true and can be switched off explicitly; `mcp.allowWrite` still gates all
  writes. Tests: `aquilum-core` `mcp::` 72 (new journal/confirmation/merge-safe/
  persistence tests), `aquilum-core` `settings::manager` 10,
  `aquilum-native` `ui::settings::schema::tests` 40, `app::tests::dialogs::settings`
  24, `app::tests::mcp` 1, `ui::lint` 4, `milly-i18n` 2 and full
  `aquilum-health` (architecture, crutches, dead code, dependencies,
  duplicates, secrets) pass. No visual references changed (journal and
  confirmation rows appear only when present).
- S2 complete - unlinked mentions in Backlinks (21.12.2026): the existing
  Backlinks panel now lists notes containing the current note's title or
  frontmatter aliases without `[[...]]`, with a dedicated **Unlinked mentions**
  section and a trailing link button. Frontmatter, fenced/inline code, math,
  HTML, Markdown links/images and existing wiki links are excluded; Latin and
  Cyrillic matches are case-insensitive with word boundaries. Clicking a row
  opens the source note at the mention; the button opens that source and
  converts the occurrence to `[[Title]]` or `[[Title|matched]]` as one
  undoable editor edit. Tests: `aquilum-core` `search::wiki` 27,
  `milly-content` 33, `links::panel` 6, `app::tests::panels::links` 10,
  `ui::lint` 4, `milly-i18n` 2 and duplicate-code health pass. No visual
  references changed (unlinked rows only appear when present).
- S1 complete - callout polish and focus audit (21.12.2026): callout panel
  titles are bold with the tone accent (list callout backdrops use the
  `RADIUS_MD` token); focus audit closed the remaining interactive gaps:
  metadata toggle, titlebar tabs and dictation round buttons now accept focus,
  show the shared focus ring and activate with Enter/Space. Typography rules
  from U5 were rechecked with no further changes required. Tests:
  `ui::note::metadata` 1 (new keyboard focus test), `ui::titlebar` 3 (new tab
  keyboard select test), `ui::dictation::round::tests` 1 (new keyboard
  activation test), `ui::editor::markdown` 9, `ui::lint` 4 and duplicate-code
  health pass; visual references unchanged.
- S1 next slice - retryable plugin/theme errors (21.12.2026): broken plugin
  rows in Settings -> Plugins (and the plugin detail overview) keep the error
  reason and gain a **Retry** button (`PluginReload`); the catalog error status
  in Settings and Extensions gains **Retry** (`CatalogRefresh`); Extensions
  marks failed catalog plugin/theme rows with the failed indicator, inline
  reason and keeps their install/apply action available to retry. Tests:
  `ui::settings::schema` 46 (catalog error retry, broken plugin retry, detail
  retry), `app::tests::extensions` 5 (error state keeps footer refresh and row
  action), `ui::lint` 4 and duplicate-code health pass.
- S1 first slice - Footnotes panel (21.12.2026): the right-panel **Footnotes**
  tab lists Markdown footnote definitions (`[^id]: text`, including indented
  continuation lines) outside frontmatter and fenced code, shows `[^id]` in the
  row counter and jumps/flashes the definition on click; editing the note
  refreshes the list. The tab is part of the configurable panel tabs (`footnotes`
  key), with a one-time migration from the previous default tab list
  (`ui.panel_tabs_rev`). Tests: `links::footnotes` 3, `app::tests::panels::footnotes`
  2, `aquilum-core` settings 12 (including old default migration), appearance
  16, settings schema 46, `ui::lint` 4 and duplicate-code health pass. Visual
  references: 86 total, added `panel-footnotes-dark/light`; shell references
  were refreshed for the extra right-panel tab icon.
- Outline heading-level badges (21.12.2026): focus-mode chapter outline and
  the right-panel **Outline** tab now prefix every heading with an `H1`-`H6`
  badge (`text::heading_level` / `heading_level_style`, 12px medium in a fixed
  24px slot) while preserving relative-depth indentation and tree guides.
  `links::Item.level` stores the original heading level, `OutlineHeading` and
  `DocumentItem::heading` carry it, and outline rows rebuild when the heading
  level changes. Tests: `links::outline` 3 (levels preserved), `app::tests::panels::outline`
  4 (row badges and live level refresh), `app::tests::focus_nav` 4; added
  `panel-outline-dark/light` gallery references and refreshed focus refs (84
  images total).
- Focus navigator opacity (20.12.2026): focus-mode outline and document map
  render through one group opacity (`focus_nav_opacity`, default 60%, range
  20-100% in 5% steps) so the note text stays dominant. Focus mode's note menu
  now includes a compact inline **Navigator opacity** slider (`MenuSlider` row
  with `MenuChoice::Slide`) that updates the navigator layer live without
  closing the menu and shows a percentage hint. Preferences persist in
  `interface.json`, values clamp to the range and old profiles get the 60%
  default. Tests: `app::tests::focus_nav` 4 (menu slider pointer + live layer
  opacity + persistence/clamping + old profile defaults), `ui::menu::tests` 13
  (new slider pointer/keyboard/skipped-by-list-navigation test), existing
  `focus_mode` 4/5, `notes::menu` 14, `wide` 5/6, `ui::lint` 4 and
  duplicate-code health pass. Focus visual references were refreshed.
- Focus-mode navigators (20.12.2026): focus mode now fills its free margins
  with two restrained translucent overlays. On the left, a chapter outline
  (`ui::note::focus_nav::OutlineNav`) lists headings with indentation, active
  chapter highlight based on the scroll position, wheel scrolling, and click
  navigation/jump with flash; on the right, a miniature document map renders
  the body as wrapped tiny monospace text and a viewport band (click or drag
  seeks through the note). `FocusNavLayer` uses the shared editor column width
  to keep both navigators outside the text column, hides them in full-width
  mode or narrow margins, and the note menu exposes checked **Chapter outline**
  / **Document map** toggles only in focus mode. Preferences default on and
  persist in `interface.json` (`focus_outline`, `focus_map`); Esc/menu
  behavior and existing focus-mode layout tests remain green. Tests: 3 new
  `app::tests::focus_nav` tests (geometry, outline/minimap navigation, menu
  toggles, persistence), existing `focus_mode` 4/5, `ui::lint` 4/4 and
  duplicate-code health pass. The `screen-dark/light-focus` (and fixture
  normal/after) visual references were refreshed.
- Release 0.5.2 Beta (published 20.12.2026): tag `v0.5.2` points at release
  commit `dabb2763`; Release workflow run `50625334167` is green across
  preflight, Windows x64/arm64, macOS aarch64/x64, Linux, Android and manifest.
  **Milly 0.5.2 Beta** is published at
  https://github.com/32odin/Milly/releases/tag/v0.5.2 (latest, not prerelease)
  with 20 assets (10 packages, 8 `.sig` files, `latest.json`,
  `SHA256SUMS.txt`); live `latest.json` reports `0.5.2`. CI on the release
  commit is green: visual regression 82/82, Docs checks, Dependency & license
  gates and native checks. Release-candidate gates passed locally too: full
  workspace tests (`native` 1139/0/49 ignored, `core` 935/0/12, duplicates
  clean), `clippy-new`, local `cargo-deny` (`advisories ok, bans ok, licenses
  ok, sources ok`), visual regression 82/82 and `rustfmt --check` for new
  files. Also refactored nine duplicate-code health findings and refreshed 20
  visual references after restoring the default Backlinks panel tab.
  Versions are `0.5.2` in `aquilum-app/{core,native,android}/Cargo.toml`,
  `package.json`, `Cargo.lock`; `CHANGELOG.md` has `[0.5.2] - 2026-12-20` and
  `docs/RELEASE-NOTES-0.5.2.md` is attached to the release.
- Spellcheck with suggestions (20.12.2026): notes underline misspelled words
  with a subtle token-coloured wavy line (live preview and source, skipped in
  frontmatter/code/URLs/acronyms) and show up to five corrections at the top
  of the editor context menu; choosing one replaces the word as an undoable
  edit. On Windows the backend uses the native Spell Checking API
  (`ISpellChecker`) with installed ru-RU/en-US dictionaries and script-aware
  suggestions, with per-thread caching; test/deterministic runs use a test
  dictionary so CI visual snapshots stay cross-platform. `editor.spellcheck`
  still toggles both the IME hint and the visual checker; hint text now
  mentions corrections. Tests: 3 spellcheck unit tests (including the real
  Windows English/Russian dictionary test), 2 editor context-menu tests
  (apply correction, disabled), notes::menu 14, `ui::lint` 4 and i18n 2 pass;
  `screen-dark/light-settings-shortcuts.png` refs refreshed after the
  configurable-shortcuts UI. `milly-keymap`, settings schema, appearance and
  core settings tests remain green.
- Configurable shortcuts (20.12.2026): Settings -> Shortcuts rows are now
  clickable capture buttons. The next chord is stored in
  `ui.shortcuts` (`scope/label` -> serialized chord in `milly-keymap`), applied
  through per-thread active overrides so every existing `keymap::command` call
  site follows user bindings, and restored by per-row undo or **Reset
  shortcuts**. Conflicts inside one scope are rejected with a notice, Escape
  cancels capture, labels update in menus/tooltips, and chords persist across
  restarts; old profiles get an empty map. Tests: `milly-keymap` 10 (storage
  roundtrip, capture, overrides, reset, conflicts), `ui::keymap`, settings
  schema 39, core settings 9, `ui::lint` 4, and two dialogs::shortcuts capture/
  reset tests pass; the shortcuts screen visual refs are refreshed.
- 0.5.1 usability fixes (20.12.2026): Appearance lists installed vault
  themes and switching back to a built-in clears the vault profile override;
  custom themes derive panel/tab/dialog/tree tokens from their `bg_accent`.
  Right-sidebar tabs are configurable via `ui.panel_tabs` (canonical order,
  last visible tab protected, hidden current tab falls back to the first
  visible one). Settings System moved to the bottom of navigation, its intro
  keeps only What's new (updates live in the Updates block), and the Aquilum
  author/Telegram row is removed. The wiki/wikixiv analysis plugin defaults
  off. File-tree folders show a folder icon by default and reserve the icon
  slot even with a custom icon. Tests: settings schema 39, appearance 16,
  vault_theme 6, `ui::lint` 4, core settings 8; visual references refreshed.
- Session handoff (20.12.2026): `origin/main` is synced with all post-0.5.0
  slices pushed; CI **Visual regression** and **Docs checks** are green, and
  the localization/icon polish series is complete. Local targeted tests,
  `clippy-new` and `ui::whats_new::tests` (2/2) pass; keep `CHANGELOG.md` on
  the latest real `## [` release section until preparing the next version
  because «What's new» titles that section with the package version. Working
  tree contains only the user's untouched `docs/design/**` changes. Backlog
  §1–8 has no open items. Android install/launch smoke is done on the
  `Medium_Phone_API_37.0` emulator with WHPX (debug x86_64 APK installs,
  cold-launches, creates a note without crashes and shows the adaptive icon),
  and Windows installed-binary migration smoke from `com.dmitriy.aquilum-app`
  to `dev.milly.app` passed in an isolated APPDATA (files/workspaces preserved,
  `search-v2` cache skipped, no crash). Android Gradle builds disable the
  daemon in `aquilum-app/android/gradle.properties` so redirected build
  commands exit cleanly. Update-over-previous smoke also passed: a local 0.4.9
  build in the installed directory fetched and installed the signed Milly
  0.5.0 NSIS package and relaunched as 0.5.0. Only distribution
  signing/notarization remains from the 0.5.0 checklist in
  [`RELEASE.md`](RELEASE.md); release 0.5.1 preparation is tracked below.
- Floating editor capsules (20.12.2026): added the shared
  `ui::widgets::Capsule` pill and `FloatingDock` bottom-center overlay with
  `capsule_*` tokens (subtle shadow, raised surface, 1px ring, padding/gap and
  divider tokens). On compact/touch note pages one restrained capsule floats
  above the bottom edge: Live/Source/Reading mode switcher with active state,
  divider, then Bold, Italic, note-link brackets (`[[]]` with caret inside or
  wrapping the selection) and image upload; the action group hides in Reading
  view and the dock stays pointer-transparent outside the pill. Desktop notes
  keep no capsule; resizing across 600px toggles it. Tests: 4 capsule tests
  (`app::tests::notes::capsule`), editor `insert_note_link` test, 14
  `ui::editor::tests::input`, 4 `ui::lint` and 12 adaptive tests pass; new
  `screen-dark/light-phone-capsule.png` visual references added. `docs/DESIGN.md`
  documents the pattern.
- Future localization extensibility (planned, recorded 20.12.2026 in
  [`BACKLOG.md`](BACKLOG.md) §9): do not add Chinese or another concrete
  language yet. Goal: adding a language is locale JSON + registry metadata,
  not code. Current i18n is binary `ru`/`en` (`is_russian() -> bool`, 1184 keys
  each; `milly-time`, number formatting, templates and dictation take a
  Russian/English flag). Planned slices: (1) generic `Language`/`Locale` type,
  script-aware system detection, exact → base → `en` → key fallback, and
  locale-aware dates/plurals/numbers with `ru`/`en` behavior unchanged;
  (2) key-parity/translation validation tests and "How to add a language"
  recipe; (3) specific languages later as separate data slices, with font and
  layout checks per script. New code comments stay English.
- Compact properties panel (20.12.2026): the right-panel Properties editor
  now renders compact two-column rows with a property icon + raw YAML key on
  the left and the value control on the right. The add form has a predefined
  property-name picker (`tags`, `aliases`, `cssclasses`, `created`, `updated`,
  `type`, `category`, `summary`, `status`, `author`, `source`, `rating`,
  `rating_strength`, `pages`, `read_percent`, cover/book keys) plus manual
  custom-name entry; `tags` render as palette-tinted removable chips,
  `aliases` and other YAML lists as neutral removable chips with an inline
  add-item field. Editing, validation, duplicate/alias checks, frontmatter
  preservation/order and undo remain covered by all 10 properties panel tests;
  `ui::lint` (4/4) passes and the light/dark `panel-properties` visual
  references were refreshed. Not tagged or released yet.
- Unsigned beta distribution policy (20.12.2026): paid Windows Authenticode
  and macOS Developer ID notarization certificates are intentionally deferred
  for this free Markdown editor; beta builds stay unsigned with documented
  bypasses (**More info → Run anyway** on Windows, right-click **Open** or
  `xattr -dr com.apple.quarantine` on macOS). The Release `manifest` job now
  generates and self-checks `SHA256SUMS.txt` for all packages, `.sig` files and
  `latest.json`; `README.md`, `README.ru.md`, `docs/RELEASE-NOTES-0.5.1.md` and
  `docs/RELEASE.md` explain checksum verification and list free/low-cost
  signing options (SignPath Foundation/Certum for OSS, Microsoft Trusted
  Signing, Apple Developer Program) for later. `SHA256SUMS.txt` is also
  attached to the existing `v0.5.1` release (now 20 assets) and the release
  notes were updated there with macOS bypass and checksum steps. Auto-update
  minisign signing is unchanged.
- Release preparation (20.12.2026): **Milly 0.5.1 Beta** is prepared with
  versions `0.5.1` in the package manifests/lock, `CHANGELOG.md`
  `[0.5.1] - 2026-12-20`, and curated GitHub notes in
  `docs/RELEASE-NOTES-0.5.1.md`. Release-candidate gates passed: full
  `cargo test --workspace --locked`, `clippy-new`, `cargo-deny`, and CI
  Visual regression (80/80), Docs checks and Dependency & license gates.
  Tagging `v0.5.1`, running the Release workflow, publishing the GitHub
  Release and smoke-testing the published artifacts are complete: tag
  `v0.5.1` (`5dcd32a9`), Release run `50578825422` green, **Milly 0.5.1 Beta**
  published at https://github.com/32odin/Milly/releases/tag/v0.5.1 with 19
  verified assets; live `latest.json` is 0.5.1 and an installed 0.5.0 build
  auto-updated to 0.5.1. Windows Authenticode and macOS signing/notarization
  still need external certificates.
- Editor input and text rendering (20.12.2026): Windows keys injected as
  Unicode text (`VK_PACKET`, used by Caramba/Punto layout switchers to retype a
  corrected word) keep `KeyEvent::text` instead of dropping the `Unidentified`
  key; verified with a real Caramba auto-switch. Pressing Enter on a heading
  keeps the created blank line expanded while the caret is on it, so the next
  heading moves down and a line can be inserted between headings; moving the
  caret away collapses it again. Dark themes apply 0.25px glyph stem darkening
  to restore antialiased light-text weight without changing advances; dark
  visual references were refreshed (light references unchanged). Targeted
  `typed_key`, heading Enter, caret blank-line layout and paint embolden tests
  pass, along with the page-scroll and editor-menu regressions caught by the
  wider native test run.
- Localization fixes (20.12.2026): untitled notes and folders follow the
  interface language (`Untitled.md` / `Без названия.md`); starter templates
  use localized `Links:` / `Ссылки:` headings and `book` / `книга` tags;
  **Insert book** uses a localized placeholder; the crash dialog uses
  localized title and copied/not-copied restart prompts. Save/read/graph
  errors, core conflict/already-exists file errors, startup/CLI argument
  errors, updater manifest/install errors, Android startup/update/document
  errors, external API errors and PDF export errors also resolve from en/ru
  locale keys. Covered by `file_ops`, tree toolbar, starter, editor menu,
  crash dialog and error-locale tests; Android library cross-check passes.
- Android icon follow-up (20.12.2026): Android 13+ themed icons are supported
  through `mipmap-anydpi-v33/ic_launcher.xml` and the glyph-only
  `drawable/ic_launcher_monochrome.xml` layer; API 26–32 still use the v26
  adaptive icon. Verified with `aapt2` and `gradle assembleDebug`.
- New backlog batch: **first post-0.5.0 remarks (19.12.2026)** — 10 items
  recorded in [`BACKLOG.md`](BACKLOG.md) §8 with priorities:
  **P0** — 8.4 Enter on phone adds no newline;
  **P1** — 8.1 daily notes folder (`Daily notes` by default), 8.2 daily note
  tabs + optional feed, 8.3 no desktop shortcut hints on phone, 8.5 hide mobile
  word/char counter, 8.7 outline jumps to heading, 8.8 note-link suggestions
  only after `[[`, 8.10 dictation plugin off by default;
  **P2** — 8.6 graphical YAML metadata editor in right panel, 8.9 music tabs/
  drums/notes plugin. All 10 items are done: 8.9 lives in `32odin/milly-extras`
  as the external Lua pack `music.blocks` 0.1.0 (pushed, catalog publish runs
  in that repo's workflow). End-of-series gates are green: full workspace
  tests, clippy-new, cargo-deny and visual regression (80/80 after refreshing
  76 references).
- Last slice: **Cross-platform app icon suite** — desktop, macOS, Linux,
  legacy Android fallback, window icon and branding assets now use the same
  simplified sunset-gradient mark as the adaptive icon (gloss, centered white
  glyph, no folded corner). Windows `icon.ico` keeps 7 sizes (16–256), macOS
  `icon.icns` uses the Big Sur 824/1024 padded rounded-square grid and all 11
  PNG chunks, Linux hicolor ships 32/48/64/128/256/512 PNGs (also listed in
  `nfpm.yaml` and cargo-packager metadata), and `milly-app-icon.svg`/README
  logo are refreshed.
- Previous slice: **Android adaptive launcher icon** — Android uses an
  adaptive icon (`mipmap-anydpi-v26/ic_launcher.xml`): a full-bleed sunset
  gradient background and a centered white Milly glyph foreground, so the
  launcher mask fills the whole icon slot instead of wrapping the legacy
  rounded-square PNG in a padded white shape. Resources compiled and linked
  with Android build-tools `aapt2` (minSdk 26, icon resolves to
  `mipmap-anydpi-v26/ic_launcher.xml`).
- Previous slice: **Extensions presets and theme previews** — the catalog schema
  and `milly-extras` now publish an optional `presets` array
  (`presets/<id>/{vault.toml,README.md}`, with `focus` and `research` examples
  and vault TOML validation). The Extensions window downloads theme
  `preview.png` files in the background into the catalog cache and renders
  128x72 rounded thumbnails, and adds a **Presets** section whose **Apply
  profile** action downloads/validates `vault.toml` and replaces the vault
  profile live. Tests: plugin-system (51), extensions (4), schema (46), i18n
  (2), `ui::lint` (4), health duplicates and `milly-extras` validation/tooling
  tests (13) pass.
- Previous slice: **Testable update versions** - the **Release** workflow now
  accepts an optional `version` input (MAJOR.MINOR.PATCH, validated in
  preflight) that patches all package formats, Android `versionName`/
  `versionCode` and `latest.json` for the run without committing changes;
  locally `aquilum-app/scripts/set-version.ps1` updates `core`/`native`/
  `android` `Cargo.toml`, `package.json` and `Cargo.lock`. The runtime
  Settings override was intentionally removed so regular users see no test
  controls. Documented in [`RELEASE.md`](RELEASE.md); workflow YAML validated,
  script verified on a temporary copy, `ui::lint` (4) and health duplicates
  pass.
- Previous slice: **8.9 music blocks plugin** - added `plugins/music.blocks/` to
  `32odin/milly-extras` (commit `e87448b`, pushed to `main`): fenced `tab`
  (tabs with `[Am]` chords and lyrics), `chords` (diagrams with high-fret
  windows and progressions), `drums` (step grid with accents/ghosts and beat
  lines) and `score` (treble/bass staff with durations, rests, bar lines,
  flags, ledger lines and wrapping), all drawn with theme-token `Scene` items
  and auto-scaling. `validate.py`, pack/catalog builds and 11 tooling tests
  pass; rendering was verified in Milly's real Lua host, including bass clef,
  high frets, invalid input and compact 360px width.
- Previous fix: **8.6 graphical YAML metadata editor** — the right panel has a
  `Properties` mode listing frontmatter fields as cards with localized names,
  inferred types and raw keys/aliases (`Book_cover`, `Page_cover`,
  `Путь к файлу`, arbitrary keys); fields can be added, edited and deleted,
  and a missing frontmatter block is created on the first add through
  `aquilum-core::frontmatter::set`, preserving order, comments and unknown
  keys. Edits are undoable in the editor (including creation/removal), refresh
  the hero and follow external changes/tab switches; validation keeps the add
  form draft and Enter submits. en/ru strings, empty state, compact/drawer
  layout and new `panel-properties-{dark,light}` gallery references are in
  place. Eight properties-panel tests, all 52 panel tests, i18n (2), adaptive
  header/tab checks and `ui::lint` (4) pass. Panel-header references were
  refreshed in the end-of-series visual regression pass.
- Previous fix: **8.2 daily notes tabs and feed toggle** — `daily.open` opens each
  daily note in its own regular tab and reuses today's tab; the rail feed button
  toggles the single Feed tab and returns to the previous tab; feed rows open
  daily tabs without closing Feed, session save/restore keeps Feed next to note
  tabs, and disabling the plugin closes/restores away the Feed tab and entry
  point. Feed/session/plugin tests and `ui::lint` pass.
- Previous fix: **8.10 dictation off by default** — `milly.speech` is in the
  per-vault `DEFAULT_OFF` list, so a fresh vault has no dictation commands,
  capsule or settings page until the user opts in; enabling it writes an
  explicit allowlist that preserves the other active built-ins. Plugin, gating,
  dictation, adaptive and profile tests pass.
- Previous fix: **8.5 hide the word counter on phones** — compact note pages no
  longer build the `Counter` overlay even when `editor.show_counter` is on;
  the saved setting still controls desktop notes. Word-counter tests pass.
- Previous fix: **8.3 hide desktop shortcut hints on phones** — editor context
  menus omit shortcut labels when the layout is compact or the platform is
  mobile (`Platform::shortcut_hints`), while desktop keeps them; the shortcut
  visibility is part of the menu cache key. Focused menu, platform and
  `ui::lint` tests pass.
- Previous fix: **8.7 outline clicks jump to headings** — outline rows are now
  interactive (`DocumentItem::heading`), so real mouse/touch clicks and keyboard
  activation emit `ItemAction::Open`; `jump_to` focuses the editor, closes the
  compact drawer, moves the caret, scrolls and flashes the heading. Tests cover
  real clicks in normal, compact/drawer, source and reading modes; panel/focus
  tests (44 + 7) and `ui::lint` (4) pass.
- Previous fix: **8.1 daily notes folder** — `milly.daily-notes` now registers a
  per-vault `daily.folder` setting (default `Daily notes`, normalized nested
  paths, editable on the built-in plugin detail page), creates folders and
  notes under it, falls back to an existing today note in the vault root, and
  the feed reads only the configured folder. Plugin/feed/UI tests, locales,
  `ui::lint` and the targeted native suite pass.
- Previous fix: **8.8 note-link suggestions only after `[[`** — the editor no
  longer opens implicit wiki-link suggestions for ordinary words matching note
  titles; explicit `[[…` completion still inserts `[[…]]`, while frontmatter
  and highlight suggestions are unchanged. Editor and app suggestion tests (14)
  and `ui::lint` (4) pass.
- Previous fix: **8.4 Enter on phone** — Android `ImeView.Connection` commits a
  newline for Enter/Numpad Enter and `performEditorAction` (including while
  composing), and Rust tests cover IME composition before Enter with list
  continuation and line-by-line undo; Android Java compiles and desktop Enter
  tests remain green. On-device smoke is still pending.
- Latest slice: **External extensions repository** (ADR-0059) —
  `32odin/milly-extras` holds the official signed catalog, validated Lua packs,
  curated MIT themes (Minimal, Things, Catppuccin, Gruvbox), presets and the
  release/Pages tooling; `milly-extras` CI publishes `catalog.json` at
  `https://32odin.github.io/milly-extras/catalog.json`. An empty **Catalog
  URL** now falls back to that catalog via `PRODUCTION_CATALOG_URL` /
  `PluginsSettings::effective_catalog_url()`; the Advanced row explains the
  built-in fallback. Docs updated in `PLUGIN-CATALOG.md`, `GITHUB-PLUGINS.md`
  and `VAULT-PROFILE.md`. The pre-launch catalog key was rotated to Ed25519 key
  id `7B35E58BFC4ECADE` (secret configured in `milly-extras` as
  `MILLY_CATALOG_SIGNING_KEY`); Milly 0.5.0 still embeds the old key, so new
  catalog packages need a manual Trusted minisign key override there until the
  next release.
- Catalog refresh feedback: the Available plugins tab now shows catalog
  status/errors (loading, ready, up to date or the fetch error), the Refresh
  catalog button is disabled while a request is running and repeated clicks
  while loading are ignored; schema tests cover both paths.
- Extensions window: `Settings -> Plugins -> Open extension catalog` opens a
  dedicated modal with one-click `Plugins` and `Themes` sections from the
  official catalog (no URL/key/refresh steps for normal users; Advanced keeps
  those controls for operators). The catalog JSON gained an optional `themes`
  array (backward-compatible; `milly-extras` publishes eight MIT themes with
  mode, description and download URLs); installing a theme downloads and
  validates `theme.toml`, saves it under `.milly/themes/<id>/` and switches the
  vault profile theme live. Tests cover opening the window, catalog bindings
  and applying an installed theme.
- Release prep: **Milly 0.5.0 Beta**. Version `0.5.0` is recorded in
  `aquilum-app/{core,native,android}/Cargo.toml`, `aquilum-app/package.json`
  and `aquilum-app/Cargo.lock`; `CHANGELOG.md` now has the `[0.5.0]` section
  with the reference to the prepared curated notes in
  `docs/RELEASE-NOTES-0.5.0.md`. Release gates passed for the prepared commit:
  full workspace tests (including health audit), `clippy-new`, fmt for new
  crates, `cargo deny check` (0.22.3) and visual regression (78 passed,
  0 failed); the release binary builds with `--features installed` and
  migration tests pass (14/14). Tag `v0.5.0` was created and pushed on release
  commit `d815b751`; Release workflow run `50440882432` is fully green across
  Windows x64/arm64, macOS arm64/Intel, Linux, Android and manifest, with all
  package signatures verified (10 packages, 8 `.sig` files) and `latest.json`
  generated. The downloaded `release` artifact was checked (Windows/macOS
  metadata, AGPL copyright and all package files). GitHub Release **Milly
  0.5.0 Beta** is published at
  https://github.com/32odin/Milly/releases/tag/v0.5.0 with all 19 assets; it
  is a normal latest release (not GitHub pre-release) so the updater manifest
  is live at `/releases/latest/download/latest.json`. `docs/RELEASE.md` keeps
  Android device install smoke, previous-build update smoke, installed
  Aquilum migration smoke and Authenticode/notarization open.
- Final gate: full workspace tests (`cargo test --workspace --locked`) and
  `clippy-new` pass; all crates created in this series are `cargo fmt --check`
  clean (`milly-api`/`milly-content`/`milly-export` retain pre-existing fmt
  debt and were not touched). `cargo-deny` is not installed locally; CI
  remains the dependency/license gate.
- Gate fix: `a_secondary_button_shows_a_hand` now scrolls the settings
  content target into view before checking the pointer cursor, so the test no
  longer depends on system-font row heights keeping the author button above
  the fold.
- Last slice: **Attachment path helpers in core** - `normalize_folder`,
  `split_name`, `attachments_dir` and `resolve` moved from
  `native/src/vault_files.rs` into `aquilum-core::files::names` with their
  two tests; native re-exports the public helpers and keeps only
  settings/gate/import wiring. This completes the native unloading series;
  remaining native modules are host/UI/platform adapters. Core naming tests
  (4), native checks and the full health audit pass.
- Previous slice: **File naming helpers in core** - `sanitize_file_name`,
  `title_target` and `rename_target` moved from `native/src/file_ops.rs` into
  `aquilum-core::files::names` with their two tests; native re-exports them
  from `file_ops` so existing callers stay unchanged. Core naming tests (2),
  native file_ops tests (2), native checks and the full health audit pass.
- Previous slice: **State-file persistence in core** - JSON `load` and atomic
  `save` moved from `native/src/state_file.rs` into
  `aquilum-core::state_file`, with tests for round-trip/corrupt files and
  write failures; native keeps `load` re-exported and `save` with the
  `report!` error wrapper. Core state-file tests (2), native navigation
  persistence test (1), native checks and the full health audit pass.
- Previous slice: **History diff presentation in core** - `Change`, `diff` and
  `hunk_lines` moved from `native/src/history/diff.rs` into
  `aquilum-core::history::diff` beside the history changes module, with their
  two tests; native keeps a thin re-export adapter and integration history
  tests. Core diff tests (2), native history tests (4), native checks and the
  full health audit pass.
- Previous slice: **Vault frontmatter helpers in core** - frontmatter keys,
  aliases, `Fields` parsing/setters, templates, page parsing and note bounds
  helpers moved from `native/src/frontmatter` into
  `aquilum-core::frontmatter` beside the analyzer and file modules, with their
  tests; native is a thin re-export adapter. Core frontmatter tests (7), native
  checks and the full health audit pass.
- Previous slice: **Query ranking in core** - `order`/`rank` moved from
  `native/src/rank.rs` into `aquilum-core::text::rank` beside the matcher,
  with its ranking test; native is a thin re-export adapter. Core rank test
  (1) and the full health audit pass.
- Previous slice: **Path helpers in core** - `join`, `relative`, `absolute` and
  `tree_folder` moved from `native/src/paths.rs` into `aquilum-core::paths`
  beside `percent_decode`; `tree_folder` is now available on every platform
  and native keeps a thin re-export adapter (`tree_folder` only on Android).
  Core path tests (3) and the full health audit pass.
- Previous slice: **Frame metrics into `milly-replay`** — `Metrics` (window
  creation, frame timings, live FPS summary, JSON output) moved from
  `native/src/metrics.rs` into `milly-replay::metrics`; the crate gained an
  `installed` feature forwarded from native so live metrics remain compiled
  out in install builds, and native is a thin re-export adapter.
  `milly-replay` fmt/clippy/4 tests (default and `--features installed`),
  native checks and the full health audit pass.
- Previous slice: **Localization crate extraction** — localization runtime
  (`locale`, `LANGUAGES`, `set_language`, `is_russian`, `t`, `t_with`,
  `plural`) and embedded Russian/English locale JSON moved from
  `native/src/i18n.rs` / `native/assets/locales` into the pure `milly-i18n`
  crate (ADR-0058); native is a re-export adapter with the `cfg(test)` theme
  lock helper, and `sys-locale` was removed from native dependencies.
  `milly-i18n` fmt/clippy/2 tests, native keymap translation test and the full
  health audit pass.
- Previous slice: **Contrast/density profiles into `milly-theme`** — `Contrast`
  and `Density` profile keys/parsing, `CONTRASTS`/`DENSITIES` and density
  scale factors moved from `native/src/ui/theme` into `milly-theme` with
  tests; native `contrast.rs`/`density.rs` are re-export adapters, and a
  native test asserts density factors still match the design tokens.
  `milly-theme` fmt/clippy/9 tests, native appearance tests (14) and the full
  health audit pass.
- Previous slice: **Cover selection/rendering helpers into `milly-cover`** —
  `DEFAULT_PATTERN`, `pattern_id` (including `pattern:` and legacy
  `builtin:` resolution), `random_pattern`, `centered`, `base_color` and
  `render_pattern` moved from `native/src/cover/mod.rs` into `milly-cover`,
  with selection tests added to the crate. Native keeps `suggest_patterns`
  ranking, async jobs, brush cache, `Color` conversion and UI; unused native
  adapter imports were cleaned. `milly-cover` fmt/clippy/4 tests, native
  suggestion tests (9) and the full health audit pass.
- Previous slice: **Cover motion into `milly-cover`** — animated cover motion
  (`city`/`dreams`/`tunnel`, city PNG asset, `Target`/`Pixels` and pixel
  `over`/`canvas_order` helpers) moved from `native/src/cover/motion` into
  `milly-cover::motion`; `aquilum_core::recent` was replaced by a
  `Mutex<Option<Tile>>` cache, `image` added to the crate, and native
  `render::{over,in_canvas_order}` now delegate to the shared helpers.
  `milly-cover` fmt/clippy/3 tests, native page-cover tests and the full
  health audit pass.
- Previous slice: **Transfer execution in core** — standalone-note transfer
  execution (`TransferMode`, `TransferReport`, `transfer_note`, copy/move
  ordering and cleanup warnings) moved from `native/src/transfer.rs` into
  `aquilum-core::files::transfer` beside the existing plan; native is now a
  thin adapter forwarding non-fatal cleanup warnings to the notice channel.
  Core transfer tests (11), native transfer tests (4) and the full health
  audit pass.
- Previous slice: **Replay/metrics crate extraction** — measurement summaries
  (`mean`, `percentiles`, `mb`) and deterministic replay scenarios (`Replay`,
  `Kind`, `Step`, frame accumulation and JSON summary) moved from
  `native/src/{stats,replay}.rs` into the dependency-free `milly-replay`
  crate (ADR-0056); native files are thin re-export adapters. `milly-replay`
  fmt, clippy and 3 tests plus the full health audit pass.
- Previous slice: **Motion profile crate extraction** — the pure UI animation
  profile runtime (`Style`, thread-local `apply`/`style`/`on`, `travel`,
  `progress`, `running`, `step`, `eased`, `approach`) moved from
  `native/src/ui/motion.rs` into the dependency-free `milly-motion` crate
  (ADR-0055). The native adapter re-exports it beside `ui::tokens::motion::*`,
  keeps the test-only `set` wrapper and token-constant test; widget/token
  code stays native. `milly-motion` fmt, clippy and 3 tests, native motion and
  appearance tests and the full health audit pass.
- Previous slice: **Plugin update permission diff in plugin-system** — the pure
  added/removed permission diff (`PERMISSION_IDS`, `added_permissions`,
  `removed_permissions`) moved from `native/src/plugin_update.rs` into
  `milly-plugin-system::plugin_update` with unit tests; the native adapter
  keeps only localized permission labels. Plugin-system tests (2), native
  GitHub update test and the full health audit pass.
- Previous slice: **Vault theme crate extraction** — the pure per-vault theme
  model (TOML load/save, path/name rules, Obsidian CSS import), validation
  over supplied light/dark base palettes, and shared `parse_hex`/WCAG
  `contrast` helpers moved into the pure `milly-theme` crate (ADR-0054).
  `native/src/vault_theme.rs` is a thin adapter supplying token-derived bases
  and applying themes to UI tokens; `ui/theme/colors.rs` reuses the shared
  parse/contrast helpers. `milly-theme` fmt, clippy and 7 tests, native
  vault-theme/appearance tests and the full health audit pass.
- Previous slice: **Cover rasterizer into `milly-cover`** — pattern preparation,
  gradient/conic sampling, tiling, cell rendering and scanline rasterization
  moved from `native/src/cover/raster` into `milly-cover::raster`; core thread
  helpers were replaced by up to two scoped `std` workers from
  `available_parallelism`, without `unsafe`/priority lowering. The old
  `cover/css.rs` adapter is gone and `native/src/cover/raster.rs` re-exports
  the rasterizer; jobs, motion, caches and UI stay native. `milly-cover`
  fmt/clippy/2 tests, the native multithreaded cover render test and the full
  health audit pass.
- Previous slice: **Cover CSS crate extraction** — the cover pattern CSS parser
  and model (`calc()`, colors, gradients, backgrounds, rules) plus
  `PATTERN_IDS`, embedded `CSS`/`patterns()` and pattern assets moved from
  `native/src/cover` into the pure dependency-free `milly-cover` crate
  (ADR-0052). `native/src/cover/css.rs` is a re-export adapter; raster,
  motion, jobs and UI stay native. `milly-cover` fmt, clippy and 2 tests,
  native `cover` tests (31 passed) and the full health audit pass.
- Previous slice: **Regex helpers into `milly-editor`** — shared regex
  compilation and replacement edits (`compile`, `edits`, `changed_edits`)
  moved from `native/src/patterns.rs` into `milly-editor::patterns`, reusing
  the crate's existing `regex` dependency; `native/src/patterns.rs` is a thin
  re-export adapter and all call sites stay unchanged. Editor clippy and
  pattern tests (3), native replace tests (4) and the full health audit pass.
- Previous slice: **Reader crate extraction** — book parsing and reading-flow
  primitives (FB2/EPUB/MOBI/AZW opening, DOM, ZIP/PalmDOC/CP1251 decoders,
  EPUB CFI, neutral flow blocks, hyphenation assets and title extraction)
  moved from `native/src/reader` into the pure `milly-reader` crate
  (ADR-0051). `native/src/reader/mod.rs` re-exports it and keeps pages, PDF,
  quotes, sessions and UI; `roxmltree` moved out of native dependencies.
  `milly-reader` fmt, clippy and 4 tests, native `reader` tests (43 passed)
  and the full health audit pass.
- Previous slice: **Secrets crate extraction** — the encrypted app-level secret
  store (versioned authenticated BLAKE3 envelope, named values with rollback,
  atomic persistence and explicit unavailable state) moved from `native` into
  the pure `milly-secrets` crate (ADR-0050); `native/src/secrets.rs` keeps
  only the Windows DPAPI key loading and calls `SecretStore::open_with_key` /
  `unavailable`, while `native` re-exports `SecretStore`, `FILE` and
  `KEY_FILE`. `milly-secrets` fmt, clippy and 3 tests, native `secret` tests
  and the full health audit pass.
- Previous slice: **Keymap crate extraction** — the command table, chord
  matching/labels, layout-independent shortcut keys, pointer helpers and
  gesture constants moved from `native/src/ui/keymap` into the Masonry-facing
  `milly-keymap` crate (ADR-0049) with an `installed` feature forwarded from
  native; `native/src/ui/keymap.rs` is a re-export adapter, the translation
  coverage test stays native, and unused `Platform::is_mac` was removed.
  `milly-keymap` fmt, clippy and 8 tests, native `ui::keymap` test, default and
  `--features installed` checks and the full health audit pass.
- Previous slice: **Time crate extraction** — localized calendar names moved out
  of `core`, and `native`'s date/time formatting and `{{date}}`/`{{time}}`
  template placeholders moved into the pure `milly-time` crate (ADR-0048),
  which depends only on `chrono`. `native/src/{dates,placeholders}.rs` keep
  thin locale adapters passing `i18n::is_russian()`, and `core` re-exports
  `milly_time::calendar`. `milly-time` fmt, clippy and 8 tests, core
  dateformat tests, native slash tests and the full health audit pass.
- Previous slice: **IME crate extraction** — Android IME synchronization state
  (UTF-16/UTF-8 mapping, editor mirror, session message handling and
  editor-neutral edits, plus the test-only keyboard/protocol simulation) moved
  from `native` into the pure dependency-free `milly-ime` crate (ADR-0047);
  `native/src/ime_sync.rs` re-exports it and maps edits to
  `masonry::core::Ime`. `milly-ime` fmt, clippy and 18 tests, the native
  adapter test and the full health audit pass.
- Previous slice: **Fling crate extraction** — touch/touchpad inertia physics
  (pointer trail sampling, velocity fitting, spline fling and Windows glide
  release curves, plus the fling friction/sample-gap constants) moved from
  `native` into the pure dependency-free `milly-fling` crate (ADR-0046);
  `native/src/fling.rs` is a re-export adapter. `milly-fling` fmt, clippy and
  17 tests, native `host::touch` tests and the full health audit pass.
- Previous slice: **Graph crate extraction** — pure note-graph primitives
  (snapshot decoding, graph build, spatial queries, camera motion, node
  metrics, row culling and software raster) moved from `native` into the new
  pure `milly-graph` crate (ADR-0045); `native/src/graph.rs` keeps only the
  `aquilum-core` snapshot bridge and re-exports. Health gates classify and
  scan the crate; `milly-graph` fmt, clippy and tests pass.
- Previous slice: **Calm colour themes** — Appearance now offers «Paper» (warm
  light) and «Dusk» (muted dark) alongside System/Light/Dark/Night in a
  dropdown; both override the key canvas/surface/sidebar/tabs/dialog/panel/
  block/code/table-border tokens while keeping accent recolouring, high
  contrast and explicit light/dark sides, and are covered by theme and
  Appearance-dropdown tests.
- Previous slice: **What's new dialog** — Settings → System now has a What's new
  button that opens a scrollable modal with the latest non-empty section of
  the embedded `CHANGELOG.md`, localized section headings and no deferred
  items; it closes with the Done button, header close or Escape, and keeps the
  changelog content out of runtime file reads.
- Previous slice: **Daily notes feed tab** — a calendar button in the rail (only
  while the Daily notes plugin is enabled) opens a `Feed` tab listing daily
  notes from the current vault root, grouped by date newest-first with
  localized date headings, previews from note bodies, and click-to-open in a
  new tab; there is a Today button, an empty state that creates today's note
  via the plugin command, session persistence (`TabKind::Feed`), and disabling
  the plugin closes feed tabs and hides the rail button. The feed page is
  covered by grouping unit tests and app navigation/plugin-gating tests.
- Previous slice: **Closed table cell parity and workspace health** — closed table
  cells now paint editor indent guides using the same `Smart` setting as the
  open cell editor (fixing the old `a_closed_cell...` damage test), test-only
  helpers in theme/slot are gated under `#[cfg(test)]`, and duplicated caption
  styles, update buttons and plugin list/row builders were extracted into
  shared helpers so `aquilum-health` dead-code/duplicate gates stay green;
  two timing-sensitive tests (reader synced place and loose-note search scope)
  now wait for the disk queue / expected result instead of racing.
- Release check: `cargo build --release -p aquilum-native` passes (3m54s);
  release frame timings at 1000×600 are ~2.65 ms for an ordinary frame,
  ~5.6 ms for settings scrolling (60/60 raster shifts), ~1.9–2.5 ms average
  panel animation (worst ~5.2 ms). The earlier slowdown was the debug build.
- Last slice: **Counter clearance and vault accent hint** — the note word
  counter now reserves the vertical scrollbar width on its right side and a
  test asserts it clears the scrollbar; when a vault profile sets
  `appearance.accent`, Settings → Appearance explains the override with the
  vault color and `vault.toml` path; the accent preset palette is explicitly
  fixed (covered by a test).
- Previous slice: **Unified Plugins section and disabled renderer gating** — Settings
  now has one Plugins section in the general navigation (the old Built-in
  plugins / Third-party groups are gone) with a Built-in / Third-party switch
  inside; the third-party list keeps Available / Advanced, enabled built-in
  settings pages (Dictation, Reader) stay in navigation and legacy saved
  `builtin-plugins` opens the built-in scope. Disabled built-in plugins no
  longer render their fenced Math, Mermaid, Dataview or Bases blocks through
  native fallback paths, and settings search covers built-in plugins under the
  unified section.
- Previous slice: **Table header row and coordinates toggle** — the first table row
  is now visually the header (subtle semantic `editor_table_header_bg` token
  and bold header cell text, including when editing a header cell), and the new
  Settings → Editor → Layout switch "Table row and column labels"
  (`editor.table_coordinates`, on by default) hides row/column strips, their
  layout space and hit areas while also applying live to an open note; print
  layout is unchanged. Tests cover layout geometry, hit testing, document
  relayout and rendered pixels.
- Previous slice: **BM25F and tunable setting explanations** — Analysis method
  switches and the BM25F parameters (`k1`, `k3`, title/text `b`, title weight)
  now have en/ru hints describing what each value does; the accent color field
  explains `#rrggbb`, MCP port explains the local endpoint, and the dictation
  button switch explains what it shows. Hints are part of settings search.
- Previous slice: **Counter avoids the dictation capsule** — the note word/character
  counter lifts above the bottom-right dictation capsule whenever the capsule is
  visible (idle or active), recalculated on dictation state changes and note
  rebuilds; a test asserts the painted counter rect and capsule rect do not
  overlap in both states.
- Previous slice: **Accent swatch and picker sync** — the Appearance colour chip now
  follows typed and live-previewed accent values (`Swatch::set_hex`), the picker
  opens with the current field value instead of the last saved config, and its
  invalid-hex fallback uses the active theme accent instead of hardcoded blue.
  Tests cover typed values, live preview and picker opening.
- Previous slice: **Plugin correctness from the 18.12 backlog** — the third-party
  Available list now excludes every built-in plugin (including hidden
  `milly.core`) and its empty state counts only third-party/catalog entries;
  disabling Speech stops dictation, hides its capsule/shortcut entry points and
  settings search/persisted-section access, and disabling Books closes the
  reader, blocks opening books and hides the hero Read/book controls; hidden
  plugin settings pages are filtered from global settings search and normalized
  to the Built-in plugins page when reopened. Tests cover the gating paths.
- Backlog after the 18.12.2026 manual review: [`BACKLOG.md`](BACKLOG.md) —
  bottom-overlay overlaps (dictation/counter), performance check on release,
  BM25F explanations, stale accent picker/swatch, plugin navigation/filtering/
  real disable gating, table header styling and optional table coordinates,
  plus related defects found during the audit.
- Last slice: **Plugin lists and detail overview** — built-in and available
  plugin rows now use tokenised icon tiles (real icons for the existing
  built-ins, source icons otherwise), non-interactive status chips and red
  error text under the description. The plugin detail page starts with an
  untitled overview card (large tile, name, status chip, description, switch)
  plus a separate Actions row, followed by grouped settings and Details
  (id, source, version, health, permissions); no data or plugin features were
  invented, and the Available/Advanced install path and all settings sections
  remain intact. Editor settings from the previous slice stay unchanged.
  Follow-up: Daily notes feed grouped by dates.
- Previous slice: **Editor display and input options** — Settings -> Editor now
  controls line numbers (painted in the editor gutter with tokens), indent
  guides, the inline title, the bottom-right word + character counter
  (pointer-transparent overlay, frontmatter excluded), YAML properties
  (Visible / Hidden / Source), double line break (off collapses blank lines in
  Markdown preview, on keeps them as paragraph spacing), auto-pair brackets and
  quotes (`==` highlights still work), and spellcheck (system IME hint).
  Settings changes apply live; tests cover schema rows, editor rendering and
  behavior, note page display modes, and live rebuilds. Follow-up: Daily notes
  feed grouped by dates.
- Previous slice: **Settings groups and built-in plugins** — the Settings sidebar
  has three groups (Settings, Built-in plugins, Third-party plugins). Built-in
  plugins opens a localized list of the seven user-facing built-ins with
  search, state tags and switches; enabled plugins with native settings pages
  (Speech → Dictation, Books → Reader) get a gear and a sidebar row under the
  built-in group, while plugins without settings only have a toggle. Hello is
  removed from the runtime/native dependencies, core stays hidden, and the old
  Available/Advanced catalog remains under Third-party plugins.
- Previous slice: **Visual fixes** — app icons are regenerated from the
  branding SVG with transparent rounded corners (PNG/ICO/ICNS), the built-in
  hello plugin no longer shows its demo `Hello plugin / Poke` status-bar view,
  and right-panel mode buttons wrap inside the header instead of being
  half-clipped by the window-controls inset.
- Previous slice: **Available plugins and Advanced tab** — the Plugins section
  now opens on `Available`: one list of installed and catalog plugins with state
  tags (enabled, disabled, error, not installed), search across metadata and
  settings, an inline enable/disable switch per installed row and a Settings
  button; catalog-only rows show Install/Update/Rollback. `Advanced` holds the
  GitHub source, catalog URL, trust/signature settings, developer folder, cache
  and reload controls. Detail pages use `Available / name` breadcrumbs, clean
  setting rows (no owner/key noise; secret note once per group) and a Details
  block for id, source, permissions and health.
- Earlier slice: **Onboarding removed** — the first-run five-step card,
  persisted `OnboardingStep` progress, locale keys, `--q-onboarding-width`
  token and tests were deleted; the new tab always shows the plain empty state
  and old `interface.json` files stay compatible.
- Earlier feature slice: **Reading presets and high-contrast profile** —
  Settings -> Reading starts with a Compact / Balanced / Calm / Custom preset
  dropdown that updates text size, line height and column width while keeping
  the chosen family and weight; Appearance adds a Standard / High contrast
  segmented control stored in `ui.contrast`, which applies stronger text, icon
  and border tokens over light, dark and custom themes via
  `ui::theme::Contrast` and restyles live.
- Earlier feature slice: **Plugin settings subpages** (commit `d572f58a` on
  `main`) — the Plugins hub links to an Installed plugins subpage with search
  across plugin metadata and their settings (naming matched settings); plugin
  detail pages filter and group their settings, and breadcrumbs (`Plugins /
  Installed plugins / name`) follow the trail with compact back navigation.
- Earlier feature slice: **Motion audit** (commit `22beb224` on `main`) —
  menu items/submenus, knowledge-base rows and tabs animate hover/selection
  with `motion::FAST`; dialog lift uses `motion::travel(SPACE_8)`; graph
  fades/camera settle and spinner use motion tokens; `ui::lint` rejects raw
  duration literals and numeric animation timings/distances outside explicit
  timer/gesture/feedback whitelists.
- Earlier feature slice: **Settings section intro cards** (commit `7767cf6c`
  on `main`) — each settings section opens with a short localized description
  and up to two contextual quick actions via `schema::intro` +
  `layout::intro_widget` (open folder, create templates, refresh/reload
  plugins, check updates, export theme, open trash, dictation
  download/cancel); plugin detail pages skip the generic card.
- Earlier feature slice: **Guided empty states and hints** (commit `ee662f54`
  on `main`) — bases, templates and plugins show a shared “What can you do
  here” block with concrete examples via `search::empty_state_guided`; plugin
  settings add `Control::Note` guidance and empty states for the catalog,
  installed plugins, plugin settings and empty search matches.
- Earlier feature slice: **Find a setting command** (commit `a4b5506f` on
  `main`) — `Ctrl/Cmd+,` opens Settings with search focused from anywhere, and
  `Ctrl/Cmd+Shift+,` refocuses/jumps to Settings search (including compact
  detail → list); physical comma works on any layout.
- Earlier feature slice: **settings search, grouped navigation and motion
  profiles** (commit `7342be26` on `main`). Settings search covers every
  section, sections are grouped into four groups, the detail pane/list shows
  live results, and `Reveal` + item-fill motion profiles (`swift` / `balanced`
  / `gentle`) sit over the existing `ui.animations` switch. Product vision is in
  [`VISION.ru.md`](VISION.ru.md).
- Repo housekeeping: local branches were consolidated into `main`; Craft
  Anything artifacts are removed and ignored; app icons (Windows `.ico`, macOS
  `.icns`, Linux/Android PNGs, window icon) use Milly's brand icon instead of
  the old Aquilum icon; agent instructions are consolidated in `AGENTS.md` and
  `docs/DESIGN.md` (duplicate skill wrappers removed).
- Test maintenance: the two settings-dropdown tests (`menu_keys`, `misc`) now
  locate the History retention dropdown through its binding instead of stale
  click coordinates, so they pass with the section intro-card layout.
- Status: plugin platform W7.52–W7.59 and the catalog track are done; UI
  roadmap U1–U14, colored Markdown highlights and visual regression CI are
  complete (78 committed references under `native/testdata/visual`). Working
  tree should be clean; `main` tracks `origin/main`.

## Next in order

1. **Native unloading complete**: pure host-independent logic now lives in
   `aquilum-core`, `milly-*` crates and `aquilum-core::files`/`frontmatter`/
   `history`/`state_file`; remaining native modules are host/UI/platform
   adapters. See [`ARCHITECTURE.md`](ARCHITECTURE.md).
2. **Public 0.5.0 Beta release**: published at
   https://github.com/32odin/Milly/releases/tag/v0.5.0 (tag `v0.5.0`, green
   Release run `50440882432`). Remaining in [`RELEASE.md`](RELEASE.md): Android
   device install smoke, previous-build update smoke, installed Aquilum
   migration smoke and Authenticode/notarization before wider stable
   distribution.
3. **First post-0.5.0 remarks batch**: all 10 items in
   [`BACKLOG.md`](BACKLOG.md) §8 are done, including 8.6 (YAML metadata editor)
   and 8.9 (external `music.blocks` 0.1.0 Lua pack in `32odin/milly-extras`);
   there are no open items in §8.
4. **Test policy**: narrow per-slice checks; full workspace and visual
   regression at session/release gates or in CI. Use
   `just test-slice <crate> <filter>` and `just test-release`.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests or visual regression for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.
