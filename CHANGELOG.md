# Changelog

All notable changes to the **Milly** fork (derived from Aquilum upstream) are
documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Changed

- **Plugin settings page cleanup:** plugin detail pages keep the parent scope
  heading and a compact back arrow instead of repeating the plugin name in
  breadcrumbs and the dialog title, the settings header uses small icon
  actions and 14px medium labels, the overview card stays compact, and the
  plugin settings search lives in its own card.

## [0.7.3] - 2026-12-30

Milly 0.7.3 Beta completes the Mermaid Next overhaul: every official Mermaid
family renders through one shared model/layout with native and SVG painters,
global appearance controls, semantic parity fixes and built-in icon/label
support; plugin scene command hits now pass arguments through API v18; Linux
application checks and visual regression are green.

### Added

- **Plugin API v18 - scene command hit arguments:** scene hits
  `command:<id>|<arg>` run the command with `Host::command_argument()`
  (Lua `ctx.args.value`); the argument is cleared after each run and the
  existing permission/owner path is unchanged (ADR-0075).
- **Mermaid Flowchart subgraph direction:** `direction TB/BT/LR/RL` inside
  isolated top-level subgraphs now reflows their nodes/edges/groups in the
  requested orientation, while subgraphs with node links outside inherit the
  parent direction; layout/SVG/native tests and docs updated.
- **Mermaid built-in icon glyph registry:** common TreeView/Mindmap icon
  pack/name families now resolve to distinct vector glyphs in SVG/native
  (folder/file, code/languages, book/markdown, image, data, config/package,
  user, git, terminal, star) with a generic fallback for unknown names;
  tests/docs updated.
- **Mermaid Use Case actor glyphs:** normal/hollow/awesome/icon actor
  variants now paint distinct vector glyphs in SVG/native (outlined hollow
  body, filled awesome silhouette, frame-only icon fallback); official fixture
  and tests/docs updated.
- **Mermaid Block inline groups:** `block:id[...]` group headers can now
  include nested child tokens on the same line (with same-line or following
  `end`), extending parser/layout/SVG/export tests and docs.
- **Mermaid Flowchart named shapes:** documented shape aliases (documents,
  storage/bucket, windows, delays, forks, cards, people, comments, etc.) map
  to shared core shapes, with dedicated text-block and triangle SVG/native
  rendering; tests/docs updated.
- **Mermaid Flowchart style/linkStyle paint:** `classDef`/`class`/`style`
  resolve fill/stroke token hues for Flowchart nodes and subgraphs with
  default/multi-class/direct precedence, and `linkStyle default`/edge-index
  directives override edge line hues in SVG/native; tests/docs updated.
- **Mermaid Flowchart Markdown labels:** Markdown strings clean `*`/`**`
  markers and `<br>` line breaks in Flowchart node and edge labels while
  plain/unquoted labels remain literal; tests and official fixture/docs
  updated.
- **Mermaid JSON/YAML YAML semantics:** YAML tags and complex `?` mapping
  keys now fail as syntax errors, while `&` anchors, `*` aliases and `<<`
  merges resolve in block and inline values; parser/export tests and docs
  updated.
- **Mermaid Flowchart minimum link lengths:** extra dashes/equals/dots in
  solid, thick and dotted links (including labeled closing sequences) now
  reserve additional rank spans in shared layout; parser/layout/native tests
  and docs updated.
- **Mermaid TreeView layout config:** `treeView.rowIndent` and
  `treeView.lineThickness` now drive per-depth offsets, spine geometry and
  SVG/native connector widths; parser/layout/SVG/native/export tests/docs
  updated.
- **Mermaid Use Case Markdown labels:** Mermaid Markdown strings now clean
  `*`/`**` markers and `<br>` breaks across actor, use case, boundary,
  relationship and note labels while plain/unquoted labels remain literal;
  tests and official fixture/docs updated.
- **Mermaid Use Case style/class paint:** `classDef`/`class`/`style`
  declarations now resolve fill/stroke colors to shared token hues (default
  class, multi-class definitions/assignments and direct overrides) for actors,
  use cases, JSON tables and system boundaries in SVG/native; tests/docs
  updated.
- **Mermaid Event Modeling swimlane layout:** `layout: swimlane` in top-level
  or `config:` YAML frontmatter packs frames into shared time-order columns
  with vertical rotated lane headers and orthogonal inter-lane edges in shared
  layout/SVG/native; official fixture and tests/docs updated.
- **Mermaid Block dotted links:** `-.->` links parse with dashed metadata and
  render as dashed connectors in SVG/native with labels and arrowheads;
  tests/docs updated.
- **Mermaid Wardley trend indicators:** `Component -.- (x, y)` now parses
  standard `(evolution, visibility)` coordinates and draws a dashed
  success-colored arrow to the predicted position in shared layout/SVG/native;
  tests/docs updated.
- **Mermaid Class composition marker:** `*` relation ends now parse as a
  dedicated `End::Diamond` and render as a filled diamond in SVG/native
  instead of sharing the cross marker; tests/docs updated.
- **Mermaid C4 style and layout directives:** `UpdateRelStyle` applies
  text/line token hues and label offsets (named or positional) in shared
  layout/SVG/native, and `UpdateLayoutConfig` switches C4 to statement-order
  grid rows honoring `c4ShapeInRow`/`c4BoundaryInRow`; tests/docs updated.
- **Mermaid Architecture alignment:** `align row`/`align column` directives
  now place services in a shared row or column before grid sizing, using the
  nearest free cell on collision; layout/tests/docs updated.
- **Mermaid GitGraph rotated commit labels:** `rotateCommitLabel` now rotates
  commit labels -45° by default across LR/TB/BT orientations (and keeps them
  horizontal when false), with rotated layout extents and SVG/native painting;
  branch and tag labels stay horizontal. Parser/layout/SVG/native/export tests
  updated.
- **Mermaid Gantt today marker:** draws the today line across the chart when
  the current date falls inside the task range, with `todayMarker off`/`false`
  support and an injectable layout `Options.now` for deterministic tests;
  parser/layout/SVG/native/export tests updated.
- **Mermaid XY Chart label rotation:** `xAxis`/`yAxis` `labelRotation` now
  rotates axis labels in shared layout, native Canvas (`Item::RotatedText`)
  and SVG export, with rotated bounding boxes and reserved layout space;
  parser/layout/SVG/native/export tests updated.
- **Mermaid Next ZenUML:** `zenuml`/`zenuml-beta` translate `@Actor`/other
  annotations, `@Starter`, method/assignment calls, `return`/`@return`, direct
  `from->to` messages, nested calls, `if/else`/`while`/`for/loop`/`opt`/`par`/
  `try`/`catch`/`critical` frames, groups and titles into the shared Sequence
  model, reusing its layout and native Next/SVG painters with shared tokens.
  Gallery, official fixture, parser/layout/SVG/export tests, comparison case
  and docs included; Classic keeps its legacy ZenUML renderer.
- **Mermaid Next Sequence:** `sequenceDiagram`/`sequenceDiagram-v2` parse
  autonumber start/step, participant/actor declarations with aliases,
  implicit participants, participant boxes with color/title grouping, solid/
  dotted arrow/open/cross messages with target activation signs, explicit
  activate/deactivate, left/right/over notes, nested loop/alt/opt/par/critical/
  break/rect frames with else/and/option dividers, titles and accessibility;
  shared sequence layout computes participant columns with message-aware
  spacing, wrapped head/message/note text, frame tabs/dividers, activation
  bars, note anchoring, numbered badges and self-message loops; native Next
  and SVG/export share the layout with shared tokens. Gallery, official
  fixture, parser/layout/SVG/export tests, comparison case and docs included;
  Classic keeps its legacy Sequence renderer.
- **Mermaid Next Entity Relationship:** `erDiagram` parses entities with
  attribute blocks (type, name, PK/FK keys, quoted comments), inline entities,
  identifying/non-identifying relations, quoted labels and crow's-foot
  cardinality tokens stored as edge metadata; shared graph layout sizes
  metadata-driven entity cards (type column + attribute/key column) and native
  Next/SVG paint entity cards and per-endpoint crow's-foot cardinality markers
  alongside shared edges. Gallery, official fixture, parser/layout/SVG/export
  tests, comparison case and docs included; Classic keeps its legacy ER
  renderer.
- **Mermaid Next State:** `stateDiagram`/`stateDiagram-v2` parse directions,
  states with descriptions/aliases, nested composite `state X { ... }` groups,
  scope-local start/end pseudostates, choice/fork/join pseudostates, labelled
  transitions, single- and multi-line left/right/over notes as attached note
  nodes, classDef/class/style token hues and titles; shared graph layout sizes
  pseudostates/notes/states, routes composite-group edges, keeps invisible
  note links hidden, and native Next/SVG custom painters render state cards,
  start/end rings, choice diamonds, fork/join bars and warning notes. Gallery,
  official fixture, parser/layout/SVG/export tests, comparison case and docs
  included; Classic keeps its legacy State renderer.
- **Mermaid Next Class:** `classDiagram`/`classDiagram-v2` parse directions,
  class blocks with stereotype annotations, attribute/method sections,
  generics (`~T~` → `<T>`), inline `Class : member` members, implicit classes,
  relation operators (`<|--`, `--|>`, `*--`, `o--`, `-->`, `..>`, `<--`, dotted
  and bidirectional forms), multiplicities combined with relation labels,
  `classDef`/`cssClass`/`style` token hue overrides and titles; shared graph
  layout sizes metadata-driven class cards with native Next and SVG painters
  for stereotypes/name/sections and shared edges. Gallery, official fixture,
  parser/layout/SVG/export tests, comparison case and docs included; Classic
  keeps its legacy Class renderer.
- **Mermaid Next Mindmap:** `mindmap`/`mindmap-beta` parse indentation
  hierarchy, square/rounded/circle/bang/cloud/hexagon/default shapes,
  `<br>`/markdown-string labels, `::icon(...)` and `:::classes` (inline or
  following line), `classDef`/`class` token hue overrides and nested
  frontmatter `config.mindmap` (`colorBy` branch/depth, `padding`,
  `maxNodeWidth`); shared tidy tree layout assigns depth columns, branch/depth
  hues, wrapped label lines and curved edges, painted by native Next and
  SVG/export with shared tokens. Gallery, official fixture, parser/layout/SVG/
  export tests, comparison case and docs included; Classic keeps its legacy
  Mindmap renderer.
- **Mermaid Next C4:** `C4Context`/`C4Container`/`C4Component`/`C4Dynamic`/
  `C4Deployment` parse all Person/System/Container/Component (+Db/Queue/_Ext)
  elements with stereotypes, names, tech and descriptions, nested boundary/
  deployment nodes, Rel/BiRel/Rel_Back/RelIndex relations with tech labels,
  UpdateElementStyle hex colors mapped to token hues and titles/accessibility;
  elements flow through the shared Next graph layout with metadata-driven
  cards, tokenized hue mapping per element/external kind, nested frames and
  shared edges; native Next and SVG/export share the layout. Gallery, official
  fixtures, parser/layout/SVG/export tests, comparison case and docs included;
  Classic keeps its legacy C4 renderer. Documented gap: UpdateRelStyle offsets
  and UpdateLayoutConfig layout hints are parsed but not applied.
- **Mermaid Next Architecture:** `architecture`/`architecture-beta` parse
  groups/services with icons, labels, `in` parents and nesting, junctions,
  side-anchored edges (`:L/:R/:T/:B`) with `{group}` anchors and arrowheads on
  either end, `align row/column` directives, titles and accessibility metadata;
  shared layout places nodes on side-guided grid cells, computes nested group
  frames and non-member push-out, routes orthogonal side ports through the
  shared connector API, and paints tokenized cards, junctions, group frames
  and vector icon badges in native Next and SVG/export. Gallery, official
  fixture, parser/layout/SVG/export tests, comparison case and docs included;
  Classic keeps its legacy Architecture renderer. Documented gap: align
  directives are parsed but layout uses grid flow/collision semantics.
- **Mermaid Next Block:** `block`/`block-beta` parse explicit `columns`,
  span suffixes, leaf shapes/aliases, `space` cells, nested `block:id[...]`
  groups with inner columns, left/right/up/down block arrows, `-->`/`==>`/`---`
  links with labels, `classDef`/`class`/`style` token hue overrides and titles;
  shared grid layout computes column/row geometry, spanned cells, nested group
  frames, fitted circle/diamond nodes, arrow label shifts and orthogonal
  connector paths routed through the shared connector API; native Next and
  SVG/export share the layout with shared tokens. Gallery, official fixture,
  parser/layout/SVG/export tests, comparison case and docs included; Classic
  keeps its legacy Block renderer.
- **Mermaid Next GitGraph:** `gitGraph` parses LR/TB/BT orientations,
  frontmatter `config.gitGraph` (`showBranches`, `showCommitLabel`,
  `mainBranchName`, `mainBranchOrder`, `parallelCommits`,
  `rotateCommitLabel`) and title, branches with `order`, checkout/switch,
  commit id/tag/type (NORMAL/REVERSE/HIGHLIGHT), merge id/tag/type with parent
  links and cherry-pick id/parent validation with source tag and dashed
  parent links; shared layout renders ordered branch lanes, branch labels
  and guide lines, curved/straight commit edges, normal/reverse/highlight/
  merge/cherry marks, commit labels and tag chips across orientations; native
  Next and SVG/export share the layout with shared tokens. Gallery, official
  fixture, parser/layout/SVG/export tests, comparison case and docs included;
  Classic keeps its legacy GitGraph renderer. Documented gap: rotateCommitLabel
  parsed but commit labels render horizontally in both engines.
- **Mermaid Next Sankey:** `sankey`/`sankey-beta` parse CSV rows with quotes,
  doubled quotes, commas in labels, comments/empty lines and positive finite
  values (self/zero/negative/3-column violations skipped), plus nested
  `config.sankey` options (`showValues`, width/height, `linkColor`
  source/target/gradient/CSS hex/rgb/named mapped to token hues,
  `nodeAlignment` justify/center/left/right, `labelStyle` legacy/outlined,
  `nodeWidth`/`nodePadding`, `nodeColors` mapped to token hues); shared layout
  layers columns/sinks with barycenter passes, proportional node heights,
  stacked curved bands, alignment modes, reserved outlined/legacy labels and
  cycle/zero-flow safety; native Next and SVG/export share the layout with
  shared tokens. Gallery, official fixture, parser/layout/SVG/export tests,
  comparison case and docs included; Classic keeps its legacy Sankey renderer.
- **Mermaid Next Gantt:** `gantt` parses frontmatter compact mode, title,
  dateFormat/axisFormat, tickInterval/weekday, excludes (weekends, weekdays,
  specific dates) with weekend layout, sections, task ids, statuses
  (active/done/crit/milestone), explicit/after/sequential starts, date/
  duration/until ends, weekend-excluding working-day arithmetic, milestones and
  vertical markers; shared layout renders adaptive tick/grid scales, excluded
  bands, section headers, token-hued task bars/progress, status rings, diamond
  milestones, compact lanes and marker pills; native Next and SVG/export share
  the layout with shared tokens. Gallery, official fixture, parser/layout/SVG/
  export tests, comparison case and docs included; Classic keeps its legacy
  Gantt renderer. Documented gap: today line is not drawn.
- **Mermaid Next XY Chart:** `xychart`/`xychart-beta` parse vertical and
  horizontal orientation, title, categorical/numeric x-axis and ranged/auto
  y-axis, named/unnamed bar and line series (including per-point line labels
  and bar data labels), quoted lists, and nested `config.xyChart`/axis/theme
  palette config (sizes, `showTitle`, `showLegend`, axis labels/titles/ticks/
  lines, `showDataLabel(OutsideBar)`, `plotColorPalette` mapped to token hues);
  shared layout computes nice ticks, grid/axes, grouped bars, line points/area
  and legends, painted by native Next and SVG/export with shared tokens.
  Gallery, official fixture, parser/layout/SVG/export tests, comparison case
  and docs included; Classic keeps its legacy XY Chart renderer.
- **Mermaid Next Kanban:** `kanban` parses id/bracket columns and cards,
  indentation nesting, `@{...}` metadata (`ticket`, `assigned`, `priority`,
  extra keys), fallback ids for bare items and flattened `ticketBaseUrl` config
  into `Kanban`/`FamilyModel::Kanban`; layout wraps long task text, sizes cards
  with chips and priority bars, and native Next/SVG paint tokenized columns,
  headers, counts, sheets, tag chips and priority bars. Gallery, official
  fixture, parser/layout/SVG/export tests, comparison case and docs included;
  Classic keeps its legacy Kanban renderer.
- **Mermaid Next Pie:** `pie` parses title, `showData`, quoted positive
  slices (first duplicate wins, non-positive values skipped), flattened
  frontmatter config (`textPosition`, `donutHole`, `legendPosition`,
  `highlightSlice`) into `Pie`/`FamilyModel::Pie`; layout renders clockwise
  slices with token hues, whole-number percentage labels (slices under 1%
  hidden), donut hole and total, pulled highlighted slices, top/bottom/left/
  right/center legends with optional raw values; native Next and SVG/export
  share the layout with shared tokens. Gallery, official fixture, parser/
  layout/SVG/export tests, comparison case and docs included; Classic keeps
  its legacy Pie renderer.
- **Mermaid Next Requirement:** `requirementDiagram` now parses all SysML
  requirement/element types, metadata fields, quoted values, directions,
  forward/reversed typed relationships and class/style hues through
  `milly-mermaid` into the shared graph model; layout sizes tokenized
  requirement cards and native Next/SVG paint kind chips, names, aligned field
  columns and risk-coloured values. Gallery, official fixture, parser/layout/
  SVG/export tests, comparison case and docs included; Classic keeps its
  legacy Requirement renderer.
- **Mermaid Next User Journey:** `journey` now parses title, section bands,
  task names, clamped 1–5 scores and comma-separated actor lists through
  `milly-mermaid`; layout renders colored section bands, wrapped task cards
  with actor dots, 5→1 score guides, stems, axis arrow, mood faces and actor
  legend, shared by native Next and SVG/export with shared tokens. Gallery,
  official fixture, parser/layout/SVG/export tests, comparison case and docs
  included; Classic keeps its legacy Journey renderer.
- **Mermaid Next Treemap:** `treemap`/`treemap-beta` now parse indented/tab
  hierarchies, parent value summation, classDef/class styles mapped to shared
  token hues and treemap config (padding, diagramPadding, showValues,
  valueFormat, borderWidth, font/node sizes) through `milly-mermaid`; layout
  renders squarified nested cells with parent headers and fitted value/name
  labels, shared by native Next and SVG/export with shared tokens. Gallery,
  official fixture, parser/layout/SVG/export tests, comparison case and docs
  included; Classic keeps its legacy Treemap renderer.
- **Mermaid Next Radar:** `radar`/`radar-beta` now parse multiple axis and
  curve lines, positional/key-value values, min/max/ticks, circle-default or
  polygon graticule, showLegend and chart config through `milly-mermaid`;
  layout renders graticule rings, wrapped axis labels, rounded closed curve
  paths via the shared path helper and legend rows, shared by native Next and
  SVG/export with shared tokens. Gallery, official fixture, parser/layout/SVG/
  export tests, comparison case and docs included; Classic keeps its legacy
  Radar renderer.
- **Mermaid Next Quadrant Chart:** `quadrantChart` now parses axes,
  quadrant labels, clamped points, direct/class point styles (mapped to token
  hues/radii/strokes) and chart config through `milly-mermaid`; layout draws
  four hue cells, wrapped axis/quadrant labels and collision-aware point
  labels, shared by native Next and SVG/export with shared tokens. Gallery,
  official fixture, parser/layout/SVG/export tests, comparison case and docs
  included; Classic keeps its legacy Quadrant renderer.
- **Mermaid Next Packet:** `packet`/`packet-beta` now parse explicit and
  `+count` bit ranges, title and `bitsPerRow`/`showBits`/`bitOrder` config
  through `milly-mermaid`; layout splits fields across rows with true
  sub-ranges, mirrors rows and per-row bit labels for descending order, and
  native Next/SVG export share the layout with shared tokens. Gallery,
  official fixture, parser/layout/SVG/export tests, comparison case and docs
  included; Classic keeps its legacy Packet renderer.
- **Mermaid Next Timeline:** `timeline` now parses title, sections, periods
  with multiple events/continuation lines, `<br>` breaks, LR/TD directions and
  `disableMulticolor` config through `milly-mermaid`; the shared layout draws
  alternating period cards on a tone-gradient axis with section chips and
  native Next/SVG export share it with shared style tokens. Gallery, official
  fixture, real-font and export tests, comparison case and docs included;
  Classic keeps its legacy Timeline renderer.
- **Mermaid Next stabilization audit:** native and export tests now walk every
  gallery, official fixture and regression-corpus block; every family parsed by
  `milly-mermaid` must render through the Next adapter and export a Next SVG
  directly (catching silent Classic fallbacks), while Classic-only families
  must stay on the fallback path. Docs track the remaining default-engine
  checks.
- **Mermaid Next Event Modeling:** `eventmodeling`/`eventmodeling-beta` now
  parse compact/relaxed time and reset frames, entity kinds, namespaces,
  inline/referenced data blocks and inferred/explicit timeline relations into
  lane/column layouts with tokenized frame cards and smooth gradient links;
  native Next and SVG/export share the layout. Gallery, official fixture,
  real-font tests, comparison screenshot and docs included; Classic keeps the
  fallback card.
- **Mermaid Next JSON & YAML:** `json`/`json-beta` and `yaml`/`yaml-beta` now
  parse strict JSON and indented YAML structures into nested key-value cards
  with linked child records, collapsed/expanded paths, collapse depth and
  class/style token hues; native Next and SVG/export draw tokenized cards/rows
  and smooth gradient links. Gallery, official fixtures, real-font tests,
  comparison screenshots and docs included; Classic keeps the fallback card.
  All official Mermaid families now have a Next implementation.
- **Mermaid appearance settings:** Settings → Mermaid now has a shared
  Appearance group with six global keys: connector lines (`Плавные` default /
  straight), shadows, connector line width (thin/normal/bold), density
  (compact/normal/spacious), gradients, and corner roundness
  (minimal/normal/soft). Settings persist with backward-compatible defaults,
  rebuild the note immediately and propagate to HTML/DOCX/CLI export.
- **Shared connector layer:** `milly-mermaid` owns `Appearance` and
  `connector_path` (straight polyline or quadratic-rounded corners); native
  Next/Agentflow, Classic native arrows and SVG/export consume the same model.
  Routed edges now render smooth with tokenized hue gradients by default, line
  width scales connectors/arrowheads only (node borders stay `BORDER`), shadows
  are centrally toggleable (Kanban, Agentflow, other Canvas shadows), density
  scales layout gaps/padding, and corner scale applies to node/container/chip
  radii. Future families must use the shared connector API.
- **Mermaid compliance inventory:** `docs/MERMAID-COMPLIANCE.md` tracks every
  diagram family from the official mermaid.ai syntax list against Milly's
  renderers, with a recurring update routine; `vault_test/Notes/Mermaid -
  новые семейства.md` keeps examples for families that are not rendered yet.
- **Mermaid Next Agentflow:** `agentflow`/`agentflow-beta` now parse nested
  `flow … end` containers, `global` scopes, collapsed containers with edge
  rewriting, connectors, task/tool/input/decision/refdoc/action shape aliases,
  sequence/reference/failure edges and single/multi-line `@{…}` metadata with
  prototype-key stripping. Next paints tokenized semantic node/edge colours,
  document/connector/collapsed shapes, theme shadows, dashed reference lines,
  red failure crosses and label chips; layout routes edges to containers and
  separates overlapping bidirectional edges. SVG/export shares the same
  layout and theme colors. Gallery, official fixture, real-font/theme tests
  and comparison screenshot with a mermaid.ai reference link are included;
  Classic keeps the fallback card. Bidirectional edges (sequence + failure)
  now attach to distinct node boundary ports so arrowheads and failure crosses
  never overpaint each other. Cycle-aware ranking keeps branches on the same
  rank, sibling containers no longer overlap, top-level free nodes stay outside
  container frames, group-to-group edges pick horizontal/vertical routing, and
  Agentflow edge strokes use tokenized hue gradients between connected
  nodes/groups with semantic chips and Danger reserved for the failure cross.
- **Mermaid Next Railroad:** `railroad-ebnf`, `railroad-abnf`, `railroad-peg`
  and `railroad` IR primitives (plus `-beta` aliases) now parse into a neutral
  railroad model with title/accessibility/comment support, W3C/ISO EBNF
  operators, ABNF bounded repetitions and numeric terminals, PEG predicates and
  any-character rules, and IR constructor calls. Next draws rule labels,
  start/end dots, terminal/nonterminal/special boxes, branch trunks, skip and
  repeat loops with arrows and repeat badges; SVG/export shares the same layout
  and theme tokens. Gallery, official fixture, real-font tests, comparison
  screenshot with a mermaid.ai reference link are included; Classic keeps the
  fallback card.

### Changed

- **Mermaid final cutover (Next only):** removed the Classic Mermaid backend,
  the `mermaid/engine.rs` switch, the unused legacy native renderers/helpers,
  the Classic/Next setting and `mermaid_engine` editor config field, the
  `mermaid_next` export option and legacy `mermaid-rs-renderer` SVG fallback,
  and the Classic/Next comparison utility. The editor, HTML/DOCX export and CLI
  now always use the shared `milly-mermaid` model/layout with native Next/SVG
  painters; `milly-export` no longer depends on `mermaid-rs-renderer`. Legacy
  configs with `mermaidEngine` are ignored, Settings → Mermaid keeps only
  appearance controls, unknown syntax stays a plain code block, and narrow
  Flowchart screens still rewrite LR/RL to TD. Tests, gallery/official
  fixtures, snapshots utility and docs updated for the single engine.
- **Mermaid Next model consolidation (Wave 0b):** `milly-mermaid` `Scene` and
  `Layout` now store family-specific payloads in one
  `Option<FamilyModel>` / `Option<FamilyLayout>` enum instead of eight
  parallel optional fields; parser, layout, SVG, native Next and export
  dispatch/tests updated with no visual change. Upcoming Wave 1 families add
  one enum variant per slice.

### Fixed

- **Mermaid Next semantic audit (Wave 0a):** added
  `docs/MERMAID-SEMANTICS.md` and fixed meaning bugs against mermaid.ai:
  Flowchart long links (`--->`, `---->`, `===>`, `-..->`, `-.-`), tight
  circle/cross markers (`A---oB`, `A---xB`), invisible `~~~` links no longer
  drawn, edge IDs no longer create bogus nodes, ellipse `(-text-)` and
  `#quot;`/`#9829;` entity codes; shared link-start circle/cross markers in
  native Next and SVG; Use Case multiline labels/metadata and JSON table
  duplicate-key/surrogate semantics; TreeView filename/extension/default icon
  config; Event Modeling quote-aware inline data; YAML block scalars, JSON
  duplicate keys/unicode and quoted data paths for fold/style/class.
- **Mermaid Next JSON/YAML card headers:** native Next now paints data card
  header labels (`$`, child keys) with the shared `ON_FILL` ink so text stays
  readable on the saturated `Look::Head` gradient in light and dark themes,
  matching other Mermaid fill headers; a regression test pins the brush.
- **Unsupported Mermaid families:** known official families without a native
  renderer (`agentflow`, `cynefin`, `eventmodeling`, `ishikawa`, `json`/`yaml`,
  `railroad*`, `swimlane`, `treeView`, `usecase`, `venn`, `wardley`) now show
  an explicit localized "not supported yet" card instead of disappearing into
  plain source. Unknown or incomplete syntax still stays an ordinary code block.
- **Mermaid Next Cynefin:** `cynefin`/`cynefin-beta` now parse fixed
  Complex/Complicated/Clear/Chaotic/Confusion domains, item badges with the
  confusion 3+overflow cap, labelled transitions (self-loops ignored),
  configurable size/padding/descriptions/boundary amplitude and accessibility
  metadata. Next draws the tokenized quadrant framework, description/practice
  subtitles, wavy ordered/unordered boundary, danger cliff zigzag and
  collision-aware transition labels; SVG/export shares the layout. Gallery,
  official fixture, real-font tests and comparison screenshot with a
  mermaid.ai reference link are included; Classic keeps the fallback card.
- **Mermaid Next Cynefin visual hierarchy:** quadrants now leave a clean
  corridor for the wavy boundary and cliff, boundaries paint behind the
  Confusion ellipse with theme Edge/Danger strokes, transitions share one
  theme Accent color, and SVG/export domain colors come from the active
  theme palette instead of fixed defaults.
- **Mermaid Next common style/token pass:** arrow side ratios, thick link
  width, endpoint marker radius, Wardley marker/annotation/force sizes and
  tree tokens now live in the shared Mermaid `style` module instead of local
  numbers. Next nodes and Use Case ellipses/rectangles use explicit `Ink` hue
  borders like Classic and expose shape `details()` (subroutine/double-circle/
  cylinder lines); Wardley maps gained horizontal visibility grid lines, an
  anchor ring and matching SVG grid/ring details. Comparison screenshots
  regenerated.
- **Mermaid Next Wardley:** `wardley`/`wardley-beta` now parse visibility/
  evolution maps with anchors/components, decorators, pipelines, dependency and
  flow links, evolution arrows, notes, annotations, forces and custom stage
  headers. Next draws the tokenized map grid, shapes, arrows and labels from
  the shared layout; SVG/export consumes the same model. Gallery, official
  fixture, real-font tests and comparison screenshot with a mermaid.ai
  reference link are included; Classic keeps the fallback card.
- **Mermaid Next Venn:** `venn`/`venn-beta` now parse sets with labels, sizes
  and nested `text` nodes, unions of two or more sets, and style statements.
  Layout draws overlapping circles (1/2/3/many sets) and places set/union
  labels inside their respective exclusive/intersection regions; native Next
  and SVG/export share the layout with token colors. Gallery, official fixture,
  real-font tests and comparison screenshot with a mermaid.ai reference link
  are included; Classic keeps the fallback card.
- **Mermaid Next Ishikawa:** `ishikawa`/`ishikawa-beta` now parse the event and
  indented category/cause tree into a fishbone model. Next lays out a spine
  with alternating top/bottom bones, nested cause rows and an event head, and
  both native render and SVG/export use the shared layout with token colors.
  Gallery, official fixture, real-font tests and a comparison screenshot with a
  mermaid.ai reference link are included; Classic keeps the fallback card.
- **Mermaid Next Use Case:** `usecase`/`usecase-beta` now parse actors
  (normal/hollow/awesome/icon, business and stereotypes), use cases
  (ellipse/rectangle, quoted labels), system boundaries with package tabs,
  notes, ordered JSON tables, associations with circle/cross endpoints,
  `include`/`extend` and generalization triangles. Next paints tokenized actor
  glyphs, boundaries, notes and tables; SVG/export shares the layout, and the
  gallery, official fixture, real-font tests and comparison screenshots cover
  it with a mermaid.ai reference link. Classic keeps the fallback card.
- **Mermaid Next TreeView:** `treeView`/`treeView-beta` now parse indentation
  and standard/heavy box-drawing trees into neutral rows with quoted labels,
  directory bold/accent styling, `##` descriptions, `icon(...)`/`icon(none)`,
  `:::highlight`, and frontmatter `showIcons` config. Next paints connectors,
  file/folder/icon badges and highlight rows from theme tokens, SVG/export
  consumes the same tree layout, and the gallery, official fixture and
  Classic/Next comparison screenshots cover it (reference links point to
  mermaid.ai). Classic remains default with the fallback card.
- **Mermaid Next swimlane bands:** Next draws swimlanes as neutral
  `SurfaceSubtle` bands with a bordered header divider and readable `TEXT`
  titles instead of hue-tinted dashed group frames, while flowchart groups
  keep their hue bounds. The SVG export mirrors the lane header, and the
  Classic/Next comparison case shows a full TB escalation flow with Customer,
  Support and Engineering columns.
- **Mermaid Next theme tokens:** Next Flowchart/Swimlane edges now use the
  same hue-ink gradient and `Tip` arrowhead tokens as Classic, edge labels use
  hue chips, group frames use bound-hue tokens, and layout spacing/minimum
  widths come from the shared Mermaid size tokens instead of local hardcoded
  gaps (so arrows are colored and long enough). The Next layout defaults and
  export/editor parity follow the same dimensions.
- **Mermaid Next visual comparison and routing:** the ignored
  `mermaid_engine_compare` test renders the same notes with the Classic and Next
  engines into side-by-side PNG pairs and an HTML index under the local
  `screenshots/` folder. Skip-rank edges in Next Flowchart now route around
  intermediate nodes so their labels no longer cover node labels.
- **Mermaid Next Swimlanes:** `swimlane`/`swimlane-beta` now parse through the
  shared Next model with accessibility metadata, first-lane ownership,
  duplicate-lane cleanup and nested plain boxes, then lay out as LR/TB lane
  bands. Native Next and HTML/DOCX/CLI export draw lanes, labels and handoffs;
  the gallery and official fixtures cover Swimlanes. Classic keeps its
  fallback card and stays the default until Next becomes the default.
- **Mermaid Next Flowchart end-to-end:** `milly-mermaid` now lays out parsed
  Flowchart scenes (ranks, groups, edge routing, labels) and renders SVG;
  native Next paints Flowchart on the Milly Canvas, and Flowchart export uses
  the same Next SVG. Settings → Mermaid exposes the engine selector with
  **Classic** as the default and **Next (preview)** for Flowchart; Next falls
  back to Classic for unmigrated families. The editor, HTML/DOCX export and CLI
  export honor the selected engine.
- **Mermaid Next parser foundation:** new pure `milly-mermaid` crate parses
  flowcharts/graphs into a neutral scene (frontmatter/title, directives,
  shapes/labels, metadata, chained and ampersand edges, nested subgraphs,
  classes/styles) without Masonry or theme dependencies.
- **Mermaid engine seam:** the current renderer is preserved as the Classic
  backend behind an internal `Engine` (`Classic` default, `Next` placeholder)
  and unified `render`; no user-facing switch is added until Next renders a
  real family.
- **Mermaid official fixture audit:** `testdata/mermaid-official.md` adds 27
  official-style examples for all 23 supported families (five C4 variants)
  with expected-label metadata, and the fixture test verifies real-font labels
  and shapes. The gallery gains Flowchart subgraph and C4 component/dynamic/
  deployment examples; the compliance matrix records the fixture source.
- **Nested Architecture groups:** parent group frames now wrap child group
  frames with their title padding, so nested group titles no longer overlap on
  the same line. The Mermaid gallery adds C4Container, pie showData, horizontal
  xychart, gitGraph TB, nested Architecture, State choice/fork/join notes,
  Sequence boxes/conditions, class annotations, Block vertical arrows and
  requirement/ZenUML branches, with a real-font gallery label-overlap test.

### Security

- **Linux D-Bus advisory RUSTSEC-2026-0741:** updated `zbus` to `5.19.2`,
  `zbus_macros` to `5.19.2`, `zvariant` to `5.15.2` and `zvariant_utils` to
  `4.2.1` to fix the untrusted-data memory/panic advisory in `zvariant`;
  no direct dependencies were added.

## [0.7.2] - 2026-12-29

Milly 0.7.2 Beta is a follow-up beta for the 0.7 UX line. It closes the
remaining 0.7.1 remarks: per-vault themes, compact/mobile chrome, richer
Properties/Bases and note embeds, attachment links, Math gating, line numbers,
settings polish, and a broad Mermaid rendering overhaul with a real-font
quality gate and an expanded test-vault gallery.

### Added

- **Show in vault:** note actions now offer a separate **Show in vault**
  command next to **Show the file in its folder**. It opens the left sidebar
  (including compact drawer and focus mode), clears a hiding filter, expands
  parents, selects the current note row and focuses it for keyboard navigation.
- **Interactive note embeds:** whole-line `![[Note]]` cards render headings,
  bullet/task lists and internal links as readable lines; links inside the
  embedded excerpt navigate to their targets. Non-media note embeds resolve
  synchronously so the live editor no longer flickers between a pending media
  probe and the card.
- **Mermaid gallery and quality checks:** `vault_test/Notes/Галерея Mermaid.md`
  gained regression examples (Sequence boxes/activations, long Quadrant labels,
  labelled Block groups/arrows, Architecture icons, larger Sankey flows), and
  automated tests require every supported family to have an example and every
  gallery block to render cleanly with real-font label bounds inside its card.
  `docs/COOKBOOK.md` documents the Mermaid workflow.

### Fixed

- **Mermaid diagrams:** all families share one centered semibold heading with
  equal padding and accept frontmatter or top-level titles; User journey draws
  actor legends, section bands, task cards, axis and smiley score markers;
  State starts center over their targets (including inside composite frames);
  Sequence draws `box` groups, nested activation bars and attaches arrows to
  active bars while keeping nested frame backgrounds visible; ER draws real
  crow's-foot cardinalities and type/attribute table columns; Quadrant wraps
  cell labels, keeps point labels inside the chart, nudges collisions and
  stacks left axis captions vertically; Radar rounds both fill and stroke;
  Sankey allocates flow-scaled bands without outflow inflation, handles cycles
  and zero flows, and spreads nodes vertically; Architecture uses vector icon
  badges instead of emoji, parses `in` outside labels and keeps non-members out
  of group frames; Block supports labelled/nested blocks, real directional
  block arrows, spaces and skips style/direction directives; Journey wraps and
  ellipsizes long tasks and caps actor dots on narrow cards.
- **Open-note indicator:** the file-tree and search-result dot is slightly
  larger with a soft accent halo shared through `ui::widgets::open_dot`.
- **Plugin settings rows:** switch rows place extra action buttons before the
  switch, so a plugin's settings gear stays left of the toggle and toggling no
  longer moves the switch.
- **Line numbers:** moved into the page margin so they sit around the middle
  between the pane edge and the text column instead of touching the document.
- **Math plugin gating:** disabling Math turns off inline formulas as well as
  fenced blocks and shows raw delimiters; plugin changes rebuild the embed
  resolver so already-open notes update immediately.
- **Attachment links:** bare names and relative Markdown links to files in
  `attachments/` and `Files/` resolve to the existing file before any note is
  created; images/videos/books use Milly handlers and other files open with the
  OS handler.

- **Floating Settings drag:** dragging the desktop Settings window now uses
  window-relative pointer coordinates (no feedback loop/lag from the grip
  moving under the pointer), the whole header is draggable instead of only the
  move handle, and the card can be pulled partially past the workspace edges
  while keeping its header reachable.
- **Wrapped lines in What's new and the test vault:** the changelog reader now
  rejoins soft-wrapped paragraphs and list continuations (while preserving
  blank lines, headings, lists, quotes, tables, fenced code and explicit hard
  breaks), so the What's new dialog no longer breaks sentences at changelog
  line wraps. The `vault_test` guides were reflowed to one paragraph/item per
  source line, removing accidental mid-sentence line breaks in notes.
- **What's new text on dark theme:** the read-only Markdown editor in the
  What's new dialog now uses the shared `FIELD` content class, so its body text,
  headings, lists and links follow the active theme's readable text color
  instead of Masonry's default dark ink on the dark dialog surface. Added a
  pixel contrast test for dark/light themes and dark/light visual references.
- **Compact property tags and dense property rows:** the Properties panel no
  longer stretches the tag area: property chips are 20px (`PROPERTY_CHIP_*`),
  add/edit fields are dense 24px (`PROPERTY_FIELD_*`) and list rows use
  `PROPERTY_ROW_PADDING`. The add-tag/add-item field sizes itself to its
  localized hint instead of clipping inside a fixed 6rem box, long chips and
  values ellipsize, and compact/mobile no longer promotes the field to 40px.
- **Bases on narrow/compact screens:** built-in table columns now share
  `RenderRequest::width` and ellipsize headers, cells, group rows and summaries
  by measured pixel width instead of a fixed character count; list cards and
  headings fit the available width instead of a 240px minimum. The **Table /
  List** switch pill centers its label vertically and matches its hit region.
  Scene bounds use real measured text metrics, avoiding unnecessary whole-scene
  downscaling.

### Changed

- **Compact/mobile scroll chrome:** scrolling a note down on compact or touch
  layouts now hides the app titlebar together with the note toolbar and the
  bottom capsule, restoring them on upward scroll, at the top, or on mode/tab
  changes. Desktop keeps its top navigation bars visible while scrolling.
- **Per-vault themes:** choosing any theme in a vault window, including the
  built-in `system`/`light`/`dark`/`night`/`paper`/`dusk` presets, now saves it
  in that vault's `.milly/vault.toml` (`appearance.theme`) and never rewrites
  the shared `ui.theme` fallback. Vaults restore their own last theme when
  switching or reopening, and two vault windows open at once keep their own
  themes instead of recolouring each other on focus.

### Removed

- **Starter-theme export:** removed the `Starter theme` / `Export starter theme`
  row and its `ExportTheme` action from Appearance settings; custom themes are
  still authored in `.milly/themes/<name>/theme.toml` or installed from the
  Extensions catalog.

## [0.7.1] - 2026-12-28

Milly 0.7.1 Beta is an intermediate testing release for the 0.7 UX line. It
brings the editor/reading feedback pass, command palette and shortcut cheat
sheet, reversible file-action notices, Syncthing conflict handling, the
floating settings rework, mobile chrome polish, reader contents and rename
fixes, browser-page paste structure, and a refreshed visual review baseline.
The unfinished menu/plugin-manual work remains scheduled after this build.

### Added

- **Undo notices for file actions:** moving notes/folders to trash, moving in
  the tree or into a wrapped folder, renaming, duplicating, dissolving folders
  and moving from the inbox now show a queued notice with an Undo button.
  Undo waits for queued disk work and is ignored for stale/failed actions so it
  never reverts an earlier change; Ctrl/Cmd+Z and file-menu Undo also clear the
  notice. Replace-in-folder reports the replaced file count through the same
  channel and offers Undo when only non-active files changed.
- **Command palette:** `Ctrl/Cmd+Shift+P` (or **Command palette** in the note
  actions menu) opens a searchable lookup dialog listing app global commands
  and active plugin commands with their current shortcut hints; typing filters
  by command name, category or shortcut, Enter/click runs the command, and
  plugin availability is respected. While editing a note the palette also
  lists formatting marks (Bold, Italic, Strikethrough, Inline code, Highlight),
  editor actions (Upload image, Insert table, Insert frontmatter and Undo/Redo
  when available) and jumps directly to settings sections and enabled
  built-in plugin pages.
- **Keyboard shortcut cheat sheet:** `Ctrl/Cmd+/` (or **Keyboard shortcuts** in
  the command palette) opens a searchable read-only overlay grouped like
  Settings -> Shortcuts and built from the live keymap overrides; filter by
  action, group or key combination, navigate rows with the arrow keys, and
  close with Esc.
- **Keyboard context menus and tree navigation:** file tree rows accept focus
  (with a visible focus ring), Up/Down move focus and selection through visible
  rows, Enter/Space open a note or toggle a folder while keeping focus, and the
  Menu key or Shift+F10 opens the row context menu. Tree rows, tabs and vault
  rows expose `ShowContextMenu` to screen readers; the editor and note title
  open the edit menu at the caret/selection from the Menu key or Shift+F10.
- **Touch-sized rows and compact lookup hints:** on touch platforms menu
  rows, file-tree rows, document/outline/backlink rows and item rows promote
  to at least 40px through the shared control fit while desktop keeps 28/32px;
  compact and touch command palette rows plus search/files/replace/templates
  lookup footers hide desktop key chords and keycaps.
- **Book reader contents:** flow books add **Contents** to the book actions
  menu; the right-hand panel lists chapters by heading (or `Chapter N`) and
  jumps to the chosen chapter. PDFs keep the action hidden and the whole
  reader stays behind the Books plugin gate.
- **Reading view task affordances:** reading view no longer shows a pointer
  cursor over task checkboxes or implies they can be edited; live preview keeps
  toggling tasks as before.
- **Reduced-motion wheel scrolling:** line-delta wheel scrolling now jumps
  straight to its clamped target when `ui.animations` is off instead of
  gliding through intermediate frames.
- **Readable muted text and contrast guard:** descriptions, list counts,
  workspace details, shortcut hints, placeholders, feed/search help and muted
  chips now use `text_tertiary` instead of the low-contrast `text_muted` token.
  Resolved themes nudge semantic accent/link/danger/success/warning text
  (>=4.5:1) and icons (>=3:1) toward black/white when needed on canvas,
  surfaces, dialogs and their subtle tints; typography scale growth across
  12–32 UI font sizes is locked by tests.
- **Syncthing conflict copies:** `*.sync-conflict-YYYYMMDD-HHMMSS-XXXXXXX.*`
  files are detected as conflict copies of their original note. The file tree
  marks them with a warning icon, existing/new copies raise a queued notice
  with **Open**, and opening a conflicted note shows a warning banner with
  **Open original** (new tab for comparison), **Make main** (writes the copy
  content into the original, moves the copy to trash, one undo step) and
  **Delete copy** (moves the copy to trash). Both resolution actions raise an
  undo notice bound to the file journal; failed writes restore the copy.
- **Attachment previews in the app:** clicking an image or video attachment in
  the file tree or following a wiki attachment link opens the in-app viewer;
  Escape/Back closes it, while non-media files still fall back to the OS.
- **Middle-click and tab-strip new tabs:** middle-clicking a note in the tree,
  search cards or quick-open opens it in a new tab; double-clicking an empty
  area of the top tab strip opens a new tab.
- **Open-note indicators:** notes that already have a tab show a subtle dot in
  the file tree, search results and quick-open dialog.
- **Obsidian image embeds:** inserting/dropping/pasting images writes
  `![[img.png]]`, adding `|width` only when the image is wider than the column;
  Obsidian caption/resize/align forms parse in any token order.
- **Spellcheck exception dictionary:** Editor settings gains a user word list
  stored in `editor.spellcheckExceptions`, matched case-insensitively and
  applied live.
- **Rendered focus document map:** focus mode's minimap now draws rendered
  heading/paragraph/list/task/quote/callout/code/table/image/formula/diagram
  blocks instead of raw Markdown text.
- **HTML-to-Markdown tables and images:** pasted HTML tables become Markdown
  tables (inline cell markup preserved) and `<img>` becomes Markdown images.

### Fixed

- **Word counter legibility:** the bottom-right word and character counter now
  paints a subtle opaque surface plate with a hairline border, so note text
  underneath no longer shows through the caption. The plate stays clear of the
  vertical scrollbar and moves with the lift reserved for the dictation
  capsule.
- **Browser page paste keeps the report structure:** pasting a copied browser
  page (an agent report with headings, lists, tables, code fences and inline
  markup) now becomes Markdown instead of flat plain text. The Windows
  clipboard reader handles both UTF-8 and UTF-16 `HTML Format` packets and
  tolerates missing or stale fragment offsets, the converter no longer rejects
  a page wrapped in a `white-space: pre` container (only monospace code-copy
  wrappers stay plain), and headings via `role="heading"`/`aria-level`, block
  content inside table cells, `data-language` and GitHub highlight wrappers are
  preserved, so the document outline sees the pasted headings.
- **Command palette ranking:** an exact word match (`setting`) now ranks ahead
  of a longer word with the same prefix (`settings`), keeping the command
  palette lookup consistent with its test contract.
- **Reader progress after renaming the book or its note:** the open reader now
  updates its saved-progress key when the book file moves, so closing and
  reopening restores the place from the renamed file instead of falling back
  to a stale key or old path, and the renamed note keeps its pages/read
  percent. The reader widget also recalculates its settled layout after
  transient notice bars change the available height, keeping the saved CFI
  aligned with the visible layout. Contents-panel state is now readable in
  non-test builds after opening the reader menu.
- **Loose-note transfer destination:** saving a separately opened `.md` into
  a vault now shows the vault's own folder structure inside the app — the
  current vault's folder menu, or for a single-file window the known vaults
  (vault chooser when several, then its folder structure). The loose note's
  folder is no longer treated as a vault or registered as a workspace, OS
  folder pickers are not opened, and with no known vault the app asks to open
  or create one first.
- **Mermaid fill labels in dark theme:** packet, treemap, gantt bar
  percentages and class headers now use a dedicated light-on-fill brush
  (`ON_FILL`) instead of `text_on_accent`. A light custom accent no longer
  flips their labels to dark/black on the dark solid fills; labels on real
  accent pills/tabs keep `text_on_accent`. The video play badge on its dark
  scrim now uses the fixed white video-controls text token for the same reason.

### Changed

- **Visual review gallery:** snapshot captures advance one animation frame so
  modal dialogs (settings, search, workspaces, confirmations) appear in the
  reviewed frame instead of only their background; the delete-confirmation
  reference now uses the danger confirm button matching the real dialog.
  Workspace dialog references use deterministic example paths, and all visual
  references were refreshed after the 0.7.x UX changes (86/86 compare pass).
- **Test vault plugin guides:** `vault_test` now documents the optional Git
  and Vim plugins (`Notes/Плагин Git.md`, `Notes/Vim режим.md`), includes an
  example `.milly/vimrc`, links both from `00 Начало.md`/README, and shows a
  color emoji example in the formatting guide. Editor color emoji rendering
  is locked by a regression test with the symbols from copied agent reports.
- **Named background save errors:** failed saves of held tabs and notes
  receiving dictation while another note is open now raise a queued error
  notice prefixed with the note name; the unsaved report uses the same prefix.
- **Mode switcher clarity:** the compact note top bar now shows the current
  mode (Live preview / Source mode / Reading view) and updates on every mode
  switch; mode-button tooltips include their desktop shortcuts.
- **Save status:** the note bar shows a muted **Saving…** caption while an edit
  is pending or its background write is queued, then clears it once the write
  completes; it stays hidden in focus/compact layouts and while the save-error
  banner is visible.
- **In-note find:** opening find with a selected single-line snippet prefills
  the query, searches immediately and selects the field text so typing
  replaces it; multi-line selections stay untouched. Esc closes the find bar
  from the replace field and its buttons too, and Shift+Enter in the replace
  field jumps to the previous match.
- **Reading view fixes:** clicking a heading no longer reveals `#`; Reading
  uses editor typography/width and hides the mobile keyboard; the old Reading
  settings section is removed and legacy saved `reading` opens Editor.
- **Ordered lists:** deleting the first numbered item restarts the list at 1.
- **Double line break:** defaults on in the editor and always off in Reading.
- **Editor polish:** line numbers align left and use muted ink; inline code is
  medium-weight with a stronger background token; notes scroll 75% of the
  viewport past the last line.
- **Tables:** column widths are natural/dynamic, short `✓`/`✗` columns stay
  compact, rows grow from the line height with tighter cell padding and row
  resizing preserves current measured heights.
- **Mobile chrome:** compact/touch note pages hide the top strip and bottom
  capsule on downward scroll and restore them on upward scroll; search moved
  into the capsule next to the mode switch without the extra ellipsis; callouts
  scale cleanly at smaller font sizes/line heights; narrow non-print Mermaid
  LR/RL diagrams re-layout vertically as TD.
- **Figures panel and numbering:** the Figures panel tab is off by default
  (profile migration `panel_tabs_rev` 3); automatic figure numbering is removed
  end to end — captions and `[[#fig:name]]` references show plain caption text
  in the editor, PDF, HTML and DOCX, no figure list is appended, and panel rows
  have no counters.
- **Graphs:** dragging a node pulls connected neighbours with a decaying
  elastic influence; dragged nodes render from live positions instead of the
  baked original rows so they no longer clip at invisible top/bottom bands.
- **Settings layout:** the left menu is grouped into Settings, Built-in
  plugins and Third-party plugins (enabled plugins with settings get direct
  pages). Desktop Settings is a floating non-dimming window moved by a header
  grip; compact/mobile remains full-screen. UI section leads with the shared
  font selector; book progress lives in the Books plugin and its note progress
  indicator is plugin-gated; numeric fields commit on Enter/focus loss; the
  motion thumb keeps advancing under gentle motion; starter-theme export is
  moved out of the section header quick action.

## [0.7.0] - 2026-12-27

Milly 0.7.0 Beta is the UX and visual-polish release for the 0.7 line. It
adds rich HTML/DOCX export for formulas and Mermaid, OS "Open with" support on
desktop and Android, native-only theme-aware Mermaid diagrams and math cards,
token-driven export typography, a paper-card reader with reading progress, and
a broad pass over tables, callouts, code blocks, graphs, media and plugin
surfaces. It also lands the post-0.6.4 review hardening for safe offline
export, bounded book/update unpacking, platform-protected tokens, durable MCP
journal writes and attachment transfer confirmation.

### Added

- **Rich HTML/DOCX export for formulas and Mermaid:** fenced `math` blocks,
  `$$` display blocks, inline `$...$` math and `mermaid` diagrams are now
  rendered in exports instead of staying raw code/text. HTML embeds crisp
  vector SVG; DOCX rasterizes the same SVG to embedded PNG with proportional
  sizing. Mermaid uses the export theme palette (surface, text, borders, lines
  and sequence/pie accents), and formulas inherit the editor font size and text
  color. Broken formulas/diagrams fall back to their source code. Covered by
  coverage for HTML, DOCX and CLI export.
- **Desktop `.md` file associations:** installed Windows and macOS packages
  and Linux desktop entries now register `.md` and `.markdown` as Markdown
  documents, so Milly is offered in the system "Open with" list. Desktop
  launches accept positional file paths and `file://` URLs (repeated `--open`
  still works), open one or more loose notes in tabs or a single-file window
  scoped to their folder, and forward files from a second launch to a matching
  open window or a new single-file window. macOS open-file/open-URL Apple
  events use the same request queue; Linux desktop entries advertise
  `text/markdown`/`text/plain` and `%U`.
- **Android "Open with" and add-to-vault:** Milly accepts `ACTION_VIEW` for
  Markdown and text documents from Android file managers (`content://` and
  `file://`, `text/markdown`, `text/x-markdown`, `text/plain`). The document is
  copied into a private cache file and opens read-only in Reading view with a
  notice; the compact capsule switches to Live or Source for editing. Loose
  external notes expose an **Add to vault** capsule action that lists the
  current vault root and visible subfolders in a searchable menu, copies the
  note into the chosen folder, opens the saved copy, keeps the cached source and
  dismisses the external-document notice. Desktop loose-note copy/move uses the
  same in-app folder menu when a vault is open, and mobile hides **Move to
  vault**. `.markdown` files are now recognized as Markdown notes by core/content
  discovery and wiki-link extension stripping.

### Changed

- **Reader paper card and progress:** flow books now sit on a rounded paper
  surface (`bg_surface`, `border_subtle` hairline and `elevation_md` shadow)
  sized from the visible text columns, while PDF pages keep their own paper.
  A thin top progress bar (`READER_PROGRESS_HEIGHT`, `bg_surface_subtle` track
  and `bg_accent` fill) follows the shared reader fraction across pages and
  scrolled mode.
- **Bases notice chrome:** Bases error/empty notices no longer paint a nested
  accent-outlined card inside the shared embed card; they rely on one clean
  outer card and keep their readable message/hint layout.
- **Graph focus halo:** hovered and highlighted graph nodes now draw a soft
  accent halo behind the node, scaled by the highlight falloff, so the focused
  node reads clearly without changing drag or hit behavior.
- **Task checkbox outline:** unchecked task checkboxes now draw a hairline
  `border_default` ring inside the box, so they stay legible on light and dark
  surfaces; checked boxes keep the accent fill.
- **Graph edge clarity:** graph links now keep a slightly thicker minimum
  stroke and higher minimum coverage at fit zoom, so connections stay readable
  in both themes without overpowering nodes.
- **Media frame polish:** images and video posters now get a hairline
  `border_subtle` outline inside their rounded frame, pending video
  placeholders use the theme surface token instead of black, and the play
  badge uses `bg_scrim`/`text_on_accent` tokens.
- **Export metrics follow editor typography:** added `milly_export::Metrics`
  (`font_size`, `line_height`, `max_width`, `radius`) used by `html_styled` /
  `docx_styled`: HTML CSS variables and DOCX body/heading/code/caption/table
  sizes plus line spacing derive from it. Native fills metrics from
  `editor_font_settings()` and the shared card radius; CLI/default values keep
  the previous light profile. Added a metric propagation test.
- **Token-driven export styles (HTML + DOCX):** the shared `milly_export::Colors`
  palette now carries the active `Theme` semantic tokens (`heading`, `muted`,
  `subtle`, `surface`, `surface_strong`, `surface_stripe`, `code_bg`,
  `quote_border`) in addition to base/highlight colors, composited over the
  canvas for opaque Word hex values. HTML CSS consumes those tokens directly
  (no derived `color-mix`) while keeping readable typography, rounded
  code/table/image/blockquote cards, zebra rows, captions and offline CSP.
  Word exports use the same palette for headings, shaded code, inline code,
  Quote/Caption styles and table header/stripe/border colors, plus Calibri
  defaults and page/cell margins. Added theme-token assertions for both
  exporters.
- **Dataview list polish:** Dataview `LIST` and `TASK` cards now separate rows
  with soft `Tone::Grid` dividers matching the table grid, with a regression
  test for both shapes.
- **Complete Mermaid gallery:** `vault_test/Notes/Галерея Mermaid.md` now covers
  the remaining diagram kinds too: timeline, gitGraph, xychart, treemap,
  block-beta, requirementDiagram, C4 and ZenUML.
- **Canvas plugin polish:** neutral Canvas node frames, group outlines, edges
  and error dialog borders now use host theme tokens instead of fixed gray/red
  literals, and the edit toolbar renders as soft rounded pills matching the
  Bases view switch. Added token assertions to the Canvas scene tests and fixed
  the Bases active-view pill geometry so it renders as a compact pill.
- **Card header bands:** panels with a header (fenced code blocks and typed
  callouts) now paint a subtle `bg_surface_subtle` header band clipped to the
  shared card radius, keeping the hairline divider, icon and copy button on top.
- **Rounded quote blocks:** plain Markdown blockquotes, including nested and
  in-list quotes, now sit on a subtle rounded theme surface with the accent
  bar, matching the rhythm of typed callout cards.
- **Bases plugin polish:** Bases tables now use host surface and border tokens
  for the header, alternating note rows, group/summary rows and subtle grid
  instead of fixed gray alpha fills; list cards use a subtle border, and the
  Table/List switch draws an active pill. Added token assertions to the Bases
  plugin tests.
- **Table cards and plugin-scene chrome:** Markdown tables now sit in the
  shared embed card (one radius, surface and border), with a softer grid,
  header fill, alternating row stripes, hovered row/column/cell highlights and
  matching column/row header highlights. Dataview tables share the same header
  and stripe tones with subtler dividers. Plugin-rendered blocks (`base`, Lua,
  music and other scene renderers) now use the same padded card frame as math,
  Mermaid and code. Table fill/outline parity tests extended `ui::editor`.
- **Theme-adaptive math cards and shared embed chrome:** display math blocks
  now use the native math renderer while `milly.math` still gates whether they
  draw, and share `embed/card.rs` with Mermaid and code panels: one radius,
  surface/border and optional dark glow, plus `embed/math/style.rs` for math
  proportions and padding. Block formulas are centered in a padded card that
  follows the active theme and editor font size, shrink to a safe minimum and
  then scroll horizontally; print fits them to the page. Inline formulas keep
  inheriting the editor text palette. Added math card-fill and outline tests
  and a wide formula example in `vault_test`.

### Fixed

- **Windows uninstaller file-association cleanup:** bundled the
  cargo-packager 0.11.8 NSIS template with the uninstall loop fixed to iterate
  `association.extensions` (instead of the nonexistent `ext`), so uninstalling
  Milly removes the `Milly Markdown Document` class and `.md`/`.markdown`
  registrations instead of leaving them behind.
- **Table hover and card damage:** row/column hover highlights stay off while
  a table cell editor is open, so cell content renders identically to its
  closed state without a hover band under the caret; shared embed card
  outlines use tight stroke bounds so resizing a table row repaints from the
  table top down instead of bleeding above it.
- **Mermaid chain labels and demo gallery:** added a flowchart source
  normalizer in `embed/mermaid/flowchart.rs` before the bundled parser so
  chained links with pipe or inline-text labels (`A -->|one| B --> C`,
  `A -- one --> B -. two .-> C`), dotted/thick/bidirectional chains, `&`
  groups, classes, quoted labels and subgraphs keep every node, edge and
  label. Regression tests scan `mermaid-cases.md`, `markdown-test.md` and
  `mermaid-figma.md` for swallowed link syntax. Added
  `vault_test/Notes/Галерея Mermaid.md` with all main diagram kinds and linked
  it from the vault map, README and formatting guide.
- **Theme-adaptive global Mermaid style:** added `mermaid/style.rs` as the single
  source for diagram typography, spacing, corner radii, node padding, connector
  thickness, arrowhead sizes and dash pattern. Diagram scale follows the
  editor font size within safe bounds, while node padding/width and rounding
  are unified across shapes. `tone::level` now reads the active `theme::current`
  palette instead of the base light/dark palette, so accent and custom vault
  themes recolor diagram nodes and edges; `Shade` gradients and line/area
  alphas were softened for more balanced light/dark contrast.
- **Native-only Mermaid diagrams:** Mermaid fenced blocks are now always drawn
  by the built-in native renderer with Milly theme palette, shapes, arrowheads,
  scroll and print layout. The default `milly.mermaid` Rust/SVG plugin was
  removed from built-ins, settings, icons, locales, CLI plugin list, workspace
  and dependencies, so the plugin hub no longer offers a confusing toggle and
  diagrams cannot switch to the limited SVG adapter. Legacy vault profiles
  mentioning `milly.mermaid` keep opening and rendering natively. ADR-0074
  records the decision.
- **Bounded book unpacking and streamed updates (M13):** EPUB ZIP entries now
  enforce a 64 MiB entry limit and 256 MiB cumulative unpacking budget, validate
  local/central headers, reject oversized or mismatched declared sizes, check
  CRC and use fallible allocation with bounded reads instead of trusting the
  declared length. Update downloads stream into a `update-payload.part` temp
  file with the 512 MiB limit (declared and actual bytes checked), verify the
  minisign signature from disk (streaming pre-hashed verification) before
  atomically renaming it to the ready payload, and clean the payload on
  failures, cancellation and handoff; apply copies/unpacks from the verified
  file instead of holding it in memory.
- **Safe offline HTML/DOCX export (M11):** HTML export now renders through
  pulldown-cmark events instead of string post-processing: user raw HTML is
  escaped, links are filtered to safe schemes while unsafe `javascript:`/
  `data:`/protocol-relative links keep only their text, images are resolved only
  inside the note folder/vault by canonical path (symlinks escaping it are
  skipped unless explicitly allowed) and embedded as data URIs; a restrictive
  CSP and no-referrer meta keep the standalone document offline. DOCX uses the
  same safe image resolution and link filtering. `ExportOptions` adds an
  explicit `allow_external_images` opt-in exposed as
  `milly-cli export --allow-external-images`; remote URLs are never fetched.
- **Move-to-vault attachment preview (H2):** moving a loose note into a vault
  now builds the transfer plan first and shows a confirmation dialog listing
  the source note, every attachment that will be moved, and shared attachments
  that stay in the source folder. Nothing is copied or deleted until the user
  confirms; preview errors keep the source untouched and show the existing
  retry dialog. Frontmatter still treats only explicit file fields as
  attachments, and escaping paths or notes are never moved.
- **Pinned CI actions and tool versions (L5):** all GitHub Actions in
  `.github/workflows/` are pinned to full commit SHAs with version comments;
  Rust is installed explicitly as `1.100.1` (matching `rust-toolchain.toml`)
  instead of the moving `stable` branch, `cargo-deny-action` pins
  `rust-version` to `1.100.1`, and `cargo-ndk` is pinned to `4.1.2`. Rust
  jobs log `rustc -Vv`, `cargo -V`, installed cargo tools and tool versions;
  `docs/RELEASE.md` documents the pin list and update cadence.
- **Platform-protected cloud and MCP tokens (M8):** OAuth access/refresh tokens
  and the MCP token are no longer written as plain JSON. `milly-secrets` now
  owns the platform key backends (Windows DPAPI, macOS Keychain, Linux Secret
  Service with a restricted `0600` fallback) and seals `settings`/MCP/cloud
  token files with the same app-level key. Legacy plaintext `dropbox.json`/
  `yandex.json` and `settings.json` MCP tokens migrate on open and are removed
  from plaintext files; the MCP stdio bridge reads the sealed token; cloud
  reconnects keep the app-level key outside cloud folders. MCP rollback
  snapshots expire after 7 days and are capped at 8 MiB per entry and 16 MiB
  total. ADR-0073 documents the design; docs note diagnostic archives must
  exclude private token/key files.
- **Release signing isolation (H10):** Release workflow builds run without
  signing secrets and upload unsigned packages; signing moved to dedicated
  `sign-desktop`/`sign-android` jobs in the `release-signing` environment,
  which only download artifacts and never execute project code. The manual ref
  is restricted to `main` or `vMAJOR.MINOR.PATCH` tags, resolved once to a
  commit SHA and built with `--locked`; Android build jobs produce an unsigned
  APK, and the signing job applies the release key, verifies the certificate
  digest and signs the updater package. Release docs describe the required
  environment protection.
- **MCP journal ownership and durable writes (M6):** the MCP journal now lives
  in `mcp-journal.sqlite3` with SQLite transactions and `AUTOINCREMENT` IDs, so
  concurrent GUI/CLI instances share entries without id collisions or lost
  updates. Each instance holds an owner lock; pending confirmations from a live
  process stay pending, while entries from crashed runs are marked failed on
  open. Legacy `mcp-journal.json` entries migrate once automatically. Dangerous
  writes require a durable pending journal entry before modifying files, and
  journal write failures are returned instead of only printed.
- **Cross-review hardening, batch 4 (M9, M11, M14–M16):** Yandex listing
  treats premature empty pages as errors and download re-checks file revision;
  HTML/DOCX export confines embedded images to the vault/note folder, escapes
  raw user HTML, strips unsafe `href` schemes and avoids embedding remote
  images; search full scans keep existing entries when a walk is incomplete
  and incremental sync only forgets confirmed missing files; second launches
  wait for the running instance port, require an acknowledgement and report
  delivery failure; Git output readers are bounded by the command deadline;
  manual workflow inputs are passed through quoted environment variables.
- **Cross-review hardening, batch 3 (M7, M10, M12, M13, M17–M22, M20, L1–L2,
  L6–L7):** damaged settings/secrets are backed up/kept read-only instead of
  being silently replaced; sync rejects escaping remote paths and symlinked
  local parents; Yandex pagination/downloads detect truncation and version
  changes; CLI export resolves notes safely, never overwrites the source, and
  requires `--force` for existing output; reader ZIP entries and update
  downloads have memory/size limits; updater versions follow SemVer; release
  builds resolve one commit SHA, use `--locked`, verify every expected
  signature and platform entry, and clean only their own update attempt;
  Android `versionCode` validates numeric components 0–99; CI paths cover the
  whole app; architecture checks resolve renamed/inherited dependencies;
  unused `ratex-parser` patch and stale metadata versions are gone.
- **Cross-review data-safety fixes, batch 2 (H3, H4, H6, H7, H9, H11, M5):**
  editor saves always pass the expected content hash under the write lock
  (timestamps no longer bypass conflict detection) and reload compares content
  instead of trusting equal stamps. Modified notes stay alive after leaving a
  tab until a save is confirmed, retry on failure, show an error, and block
  window/process closing while unsaved. Cross-vault MCP attachment comparisons
  hash full contents and fail on read errors. Canvas rename updates skip
  symlinks, bound canonical traversal, verify the target root and write with a
  base hash; Canvas undo/redo changes stacks only after successful writes, and
  Base view writes also check the read hash. Missing/unreadable remembered
  vaults are skipped without deleting their records/UI state (explicit removal
  remains available). Ready desktop updates save every open window before
  handoff and abort the install if any window remains unsaved.
- **Cross-review data-safety fixes (H1, H2, H5, H8, M1–M4):** note transfer
  now reserves distinct destination names for same-named attachments, creates
  copies without overwriting, verifies copied sizes, cleans up partial copies
  before deleting originals, keeps shared attachments for other notes, treats
  only explicit frontmatter file fields as attachments (`Путь к файлу`,
  `Book_cover`, `Page_cover`), rejects existing attachments outside the
  canonical note folder, rewrites only parsed reference ranges (including
  numbered bare references) and surfaces cleanup warnings as a notice. MCP
  full approvals are bound to the previewed
  target, version and base hash (append/prepend stay merge-safe); partial
  hashes come from the diffed bytes; CRLF previews use normalized offsets with
  the original bytes hash; multi-page splices carry ranges across page
  boundaries; batch moves reject duplicate targets and unreadable dependency
  scans before moving anything. Malformed/unreadable `vault.toml` now falls
  back to safe mode instead of legacy unrestricted plugin defaults.
- **Stale remembered vaults:** launching on a machine whose remembered vault
  path no longer exists (or is unreadable) no longer opens that missing folder
  with watcher/index errors. Startup now picks only an existing readable vault
  through `system::usable_vault`, removes missing/unreadable workspace records
  from the list, and falls back to the next valid vault or the empty welcome
  workspace. The same predicate is used by the external API, vault-switch and
  forget-fallback selection.

## [0.6.4] - 2026-12-26

Milly 0.6.4 Beta is the next numbered build of the 0.6 line. It collects the
25.12 security audit hardening, puts plugin-owned settings on plugin pages,
adds a vault-switch destination choice and named CLI profiles, and adds a
self-contained `vault_test` demo vault. macOS packages return in this release.

### Added

- **Named CLI profiles:** `--profile <name>` on the desktop app, `milly-cli`
  and `--mcp-stdio` stores independent app data in
  `<app-data>/profiles/<name>` (portable `data/profiles/<name>`): separate
  instance lock/port, settings, vault list, secrets, caches, sync records, MCP
  port/journal and window state. Names are validated as one safe folder
  component and `--profile` conflicts with `--data-dir`. The profile name is
  shown in the title and Windows menu (`Milly (beta)`), and Codex MCP snippets
  pass `--profile` (ADR-0072).
- **Vault-switch destination dialog:** choosing another vault from the list,
  Open folder, cloud vaults or a dropped folder in a non-empty desktop window
  asks **Open in this window** / **Open in a new window** through the shared
  `ChoiceDialog` (Cancel/Esc/backdrop cancel, safe Cancel focus, Tab trap).
  Empty windows, compact layouts and Android open in place; a vault already
  open in another window is focused with an info notice instead of duplicated.
  Cloud folders and sync are prepared only after a choice.
- **`vault_test/` demo vault:** a ready-to-open sample vault with project
  metadata, Bases tables/formulas/summaries/groupBy, optional Kanban/Cards/
  Calendar view examples, Mermaid Kanban and diagrams, Dataview queries/tasks,
  JSON Canvas, daily notes, templates, Markdown/callout examples and an image
  attachment. `vault_test/README.md` and `00 Начало.md` explain the tour and
  which optional catalog plugins (`bases.kanban`, `bases.cards`,
  `bases.calendar`) unlock the plugin-provided Bases views.

### Changed

- **Plugin-owned settings placement:** Settings navigation lists only
  application sections, with System last. Settings registered by plugins and
  native built-in pages (Dictation, Reader) live on the owning plugin's page
  inside Plugins (Built-in / Third-party), including a plugin's own intro,
  settings search and Details block. Settings buttons appear only on plugins
  that contribute settings; legacy saved dictation/reader selections reopen
  the owning plugin page or fall back to the Built-in list. Plugin-owned
  sections are skipped by application-wide settings search; FigCraft previews
  and `docs/DESIGN.md` updated.
- **Versioned vault writes (API v17, ADR-0070):** `VaultApi` gained
  `read_versioned` and hash-checked `write` with an explicit `write_force`;
  `milly.bases` uses optimistic concurrency and stale plugin writes are
  rejected instead of overwriting fresh external edits.
- **Owner-scoped plugin secrets (API v16, ADR-0069):** `ctx.secrets` and
  `Host::secrets()` expose only the running plugin's own secret settings;
  other packs' and host-only secrets are unavailable to Lua commands and
  checks.
- **Conditional write locking (ADR-0071):** per-path sidecar locks and
  exclusive target-file locks around hash checks and atomic commits serialize
  all Milly writers and close the hash-check/commit TOCTOU window.
- **Toolchain and dependency hygiene:** `rusqlite` 0.41.1 /
  `libsqlite3-sys` 0.39.1 remove RUSTSEC-2026-0459; advisory exceptions are
  dated and sources are restricted to crates.io plus the pinned Xilem repos;
  `THIRD_PARTY_NOTICES.md` covers all vendored crates.

### Fixed

- **Daily notes permission lookup:** `milly.daily-notes` declares `vault_read`
  alongside `vault_write`, so `daily.open` reuses an existing root
  `YYYY-MM-DD.md` note again instead of creating a duplicate in `Daily notes/`
  after `KernelVault::exists` became permission-gated.
- **Plugin sandbox hardening:** plugin command edits require `vault_write`
  (`EditorQueue` fails closed), `KernelVault::exists` requires `vault_read`,
  vault/MCP paths are resolved canonically so symlink/junction escapes and
  dangling links are rejected, Lua pack entry paths are validated inside the
  pack, memory-limit failures surface as activation errors, and callbacks that
  panic restore host owner/permissions/commands.
- **MCP and Git reliability:** MCP rollback resumes after partial progress by
  skipping already-restored files and persisting each step; Git commands are
  bounded by timeouts and a 2 MiB output cap, and GUI pull/push run in the
  background with status notices.
- **Release/health gates:** the shared `core::git` pipe readers go through
  `aquilum_core::threads::spawn`, duplicate blocks in `git.rs`, `mcp/mod.rs`
  and `kernel/vault.rs` were extracted, and the visible guest-index test polls
  its notifier with a bounded timeout.

## [0.6.3] - 2026-12-24

Milly 0.6.3 Beta is a maintenance and polish release for the 0.6 line. It
collects editor, export and sync reliability fixes, corporate proxy/TLS support
and the completed internal architecture extraction (speech engine in
`milly-speech`, editor/editor-ui/content helpers) without adding new workflows.

### Changed

- **Compiler and manifest hygiene:** removed the unused native media aspect
  helper and gave `milly-speech` explicit local lints (FFI `unsafe` allowance),
  so `aquilum-native` and `milly-speech` build without crate/manifest warnings.
- **Speech crate extraction:** the local speech engine, audio pipeline,
  model catalog/store and WAV/file transcription moved into the leaf
  `milly-speech` crate (ADR-0068); `aquilum-core::speech` keeps the
  TLS/proxy-aware downloader and thread spawner/defaults with source-compatible
  wrappers, and the existing observation-only `SpeechApi` contract is
  unchanged.
- **Media overlay geometry and hit-testing:** `MediaHit`, media toolbar
  button widths/rects, grip, minimum media width and overlay hit priority
  moved into `milly-editor-ui::media::overlay`; native `MediaView` keeps only
  player-control hit mapping and re-exports `MediaHit`.
- **Panel header and gutter geometry:** panel header padding/height, digit
  gutter width and header button placement moved into `milly-editor-ui::panel`;
  native `embed::panel` keeps only token metrics, colors and painting.
- **Find active-block filtering:** `milly-editor::search::select_only` now
  filters a block's matches down to the requested global active index; native
  `Search::ranges` delegates.
- **Line diff and editor change derivation:** pure line-diff/hunk primitives
  moved into `milly-content::diff` with core merge re-exports; narrow
  line/word editor change derivation moved into `milly-editor::change`, so
  native `change::between` only converts rope input.
- **Blank-line collapse rule:** empty-line collapse conditions and
  caret/selection span checks moved into `milly-editor-ui::layout`
  (`BlankLine`, `collapses_blank`); native document passes its line state.
- **Media image fit:** cover-fit placement and scale math for cropped images
  moved into `milly-editor-ui::media::layout::image_rect`; native media
  painting keeps only the brush adapter.
- **Prose paste helpers:** bare-URL detection, pasted frontmatter
  blank-line separation and line-local span overlap checks moved into
  `milly-editor::markdown::paste`; native paste wraps frontmatter bounds
  detection and re-exports `is_bare_url`.
- **Find state helpers:** status counters, active-index clamping, visible
  match filtering, block-relative active indexing and cyclic stepping moved
  into `milly-editor::search`; native find delegates and re-exports `Status`.
- **Media frame sizing:** image/video room, crop-aware aspect, explicit
  width/height, alignment and caption-height math moved into
  `milly-editor-ui::media::layout`; native `MediaView::new` only resolves
  fetched data and design-token metrics.
- **Fence language and body helpers:** fence info/language token parsing and
  fenced-body extraction moved into `milly-content::markdown::fence`; editor
  highlighting and native code embeds use the shared helpers.
- **Media crop geometry:** crop rect/handle mapping and crop-box drag
  clamping/rounding moved into `milly-editor-ui::media::crop`; native
  `MediaView` delegates and re-exports `FULL`.
- **Wiki-link and book-header parsing:** pure wiki-link target parts
  (`Target`, `split`, base/attachment checks, markdown-extension stripping)
  moved into `milly-content::wiki` and core re-exports them; book callout
  header parsing moved into `milly-editor::markdown::book_header`.
- **Editor type scaling:** heading-size scaling, H1-H3 spacing rounding and
  list-gap scaling moved into `milly-editor-ui::spacing::TypeTokens`; native
  keeps only the design-token values.
- **Parley caret geometry:** point hit-testing, word/sentence/all unit ranges
  and grapheme-aware caret stepping moved into `milly-editor-ui::caret`;
  native `ui/editor/caret.rs` is a thin re-export adapter.
- **Reveal-block entry tracking:** selection-to-reveal-block spans and stale
  line bookkeeping for callouts, fences, setext headings and underlines moved
  into `milly-editor::document::reveal`; native layout keeps cached-layout
  eviction and document state.
- **Suggestion context parsing:** slash-command boundaries and wiki-link
  `[[query` context parsing moved into `milly-editor::suggest`; native widget
  code keeps document/`in_code` checks and suggestion presentation.
- **Outline continuation lookup:** finding the owning list item for plain and
  quoted continuation lines moved into `milly-editor::outline::continued`;
  native newline handling keeps only the cursor/document action.
- **Ordered-list renumbering traversal:** the list boundary walk and per-level
  renumbering pass moved into `milly-editor::outline` (`NumberingSource` +
  `renumber`); native `widget/outline/numbering.rs` is the document adapter.
- **Editor reveal/fold placement rules:** open-run selection/source checks,
  beside-edge fold placement, cached folded-height lookup, far-run skipping and
  open block-reveal gating moved into `milly-editor-ui::layout`; native layout
  keeps the document mutation and embed building.
- **Editor classification pass extraction:** the document line-classification
  loop (state stepping, frontmatter meta/rule lines, cache updates and
  early-stop dirty-range tracking) moved into
  `milly-editor::document::classify`; native keeps the loaded-window line source
  and invalidation callback.
- **Corporate HTTP proxy support:** Milly's HTTP agents now read
  `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` (and lowercase variants) from the
  environment, including credentials in the proxy URL. `NO_PROXY` bypasses
  exact hosts, domains, subdomains, ports and `*`; loopback and local MCP
  traffic stay direct. URL-aware requests (updater, plugin catalog/GitHub,
  speech downloads, image/link fetching) pick the bypass per URL.
- **Corporate TLS roots:** Milly's HTTPS agents now combine the bundled
  `webpki-roots` with the desktop OS trust store (and `SSL_CERT_FILE` /
  `SSL_CERT_DIR`) through one shared `milly-sync::tls` configuration. Corporate
  and antivirus root certificates are trusted automatically on Windows, macOS
  and Linux while the bundled roots remain as fallback; Android keeps the
  bundled roots only.
- **Editor block spacing extraction:** heading/list block vertical padding
  rules moved into `milly-editor-ui::spacing`; native keeps only design-token
  values and font-size scaling.
- **Sync scope extraction:** vault service-folder constants (`trash`,
  `aquilum`, `quantum`, `history`, `progress`), hidden-name rules and the
  trash/history/progress inclusion and fingerprint rules moved into
  `milly-sync::scope`; core keeps the filesystem walker and settings adapter.
- **Cloud profile extraction:** cloud keys, local sync folders, account
  filenames and OAuth client selection moved into `milly-sync::cloud`; core
  keeps the network wiring and hidden-vault visibility filtering.
- **Sync status model extraction:** `SyncStatus`, its connection/description
  helpers and severity order moved into `milly-sync::status`; core keeps the
  state machine and re-exports the status type.
- **Editor reveal-run extraction:** multi-line reveal-run resolution for
  tables, drawn code blocks, images, book callouts and plugin fences moved from
  the native document into `milly-editor::document::runs`, with the native
  document implementing the line source adapter.
- **Sync role protocol extraction:** cloud main/backup role markers,
  `settle` and `assign` moved from `aquilum-core::sync` into `milly-sync::role`,
  leaving a thin re-export adapter in core.
- **Duplicate cleanup:** shared `allow_vault` in sync service and
  `overlapping_spans` in the editor widget removed the duplicate blocks reported
  by `aquilum-health`.

### Fixed

- **Multi-window background sync:** every open window's enabled vault stays
  registered for cloud sync with its own scope, retry window and queue instead
  of the focused window replacing the previous vault. Edits request only the
  affected vault, focusing another window no longer unbinds the first, and
  closing or switching one window unregisters only that vault. Settings and
  large-file state remain scoped to the current vault.
- **Single-line input typing:** search, rename and other single-line text
  fields no longer auto-insert closing brackets/quotes, skip existing closers
  or delete matching pairs on Backspace; typed characters stay literal.
- **Single-line paste:** pasting frontmatter-like text into a single-line field
  no longer inserts an extra blank-line space before flattening.
- **Editor figure numbering source:** editor captions now read their number
  directly from the cached `FigureIndex` entry instead of maintaining a second
  block-by-block figure scan, closing the last figure-numbering debt.
- **Quoted list bars:** list indentation inside blockquotes no longer shifts
  the quote bar horizontally; `Frame` layout keeps quote bars aligned at the
  left while item indentation applies after the quote marker.
- **DOCX table formatting:** table cells now render inline bold/italic/
  strikethrough, highlights and inline code through the same run pipeline as
  paragraphs instead of exposing raw Markdown markers.
- **DOCX inline emphasis:** bold, italic and strikethrough Markdown is exported
  as real DOCX run properties (`w:b`, `w:i`, `w:strike`) instead of literal
  markers, and adjacent equal-style runs are merged.
- **DOCX inline code:** backtick inline code in DOCX is rendered as a
  monospace run with backticks removed instead of leaking raw markup.
- **DOCX tilde fences:** DOCX export recognises `~~~` code fences just like
  backtick fences, keeps code verbatim, and no longer leaks fence markers into
  the document.
- **Figure references in inline code:** `[[#fig:name]]` inside single- or
  multi-backtick inline code is left literal in HTML/DOCX exports instead of
  being replaced with a figure number.
- **Pasting quoted lists:** pasting lines copied from a quoted list into a
  quoted list item now strips the matching quote prefix before applying list
  reflow, avoiding duplicated `> - > -` markers.
- **Double-backtick inline code suggestions:** typing `[[` or `/` inside
  inline code written with double or longer backtick fences no longer opens
  note-link or slash-command suggestions.
- **Formatting shortcuts in code:** Ctrl/Cmd+B/I/Shift+S and the formatting
  context menu no longer wrap selected text inside code blocks or inline code;
  removing existing inline-code markup with Ctrl/Cmd+Shift+E still works.
- **Frontmatter suggestions:** typing `[[` in frontmatter/YAML no longer opens
  note-link suggestions; property key/cover suggestions stay unchanged.
- **Smart paste in code:** pasting a bare URL or frontmatter-like text inside a
  code block, metadata or inline code now inserts it verbatim—no Markdown link
  wrapping and no inserted blank line after a pasted `---` fence. Prose paste
  keeps titled links and frontmatter separation.
- **Smart dashes in code:** typing `-- ` inside a code block, frontmatter,
  inline code or math no longer replaces the hyphens with an em dash; prose,
  including link labels, still gets the typographic dash as before.
- **Quoted list layout:** blockquote-prefixed list items now keep their list
  levels, nested children and indented continuation text when parsing and
  rendering, so typing Tab/continuation inside `> - item` no longer resets the
  list or shows raw indentation.
- **Typing lists inside quotes:** Enter, Tab, Shift+Tab, continuation lines and
  ordered numbering now keep a list item's blockquote prefix (`> - item` →
  `> - `, `> \t- item`) instead of breaking the quote/list syntax. Enter on an
  empty quoted item exits the list but stays in the quote (`> `); Enter on a
  continuation line inside a quoted item opens the next item with the quote
  prefix.
- **DOCX literal brackets:** DOCX text no longer loses the text before a
  bracket or an invalid image/link opener; wiki links (`[[Note]]`), page embeds
  (`![[Note|Alias]]`) and literal brackets are preserved as written.
- **DOCX inline images and figure numbers:** inline captioned images no longer
  take a figure number or shift the numbering of standalone figures in DOCX
  exports; only lines recognized by the shared `figure_line` rule are numbered.
- **Quoted figures:** captioned images inside blockquotes now count as figures
  consistently in the editor, Figures panel, HTML/DOCX exports and
  `[[#fig:name]]` references; quoted fenced code is still excluded. Fixes
  duplicate editor caption numbers after a quoted image.
- **Search after guest idle close:** full-text search, fields filters, analysis
  and wiki-link resolution now reopen a missing or idle-closed guest index
  beside the active vault instead of failing or returning idle results, so a
  loose note's search keeps working after the 5-minute guest idle close.
- **Loose note guest index lifetime:** link, field and Dataview queries now
  reopen a closed or missing guest index instead of promoting the loose note's
  folder to the active workspace and replacing the vault index. Guest indexes
  used by the visible note scope announce their scans and edits, so Search and
  Backlinks refresh live.
- **Loose note folder watching:** a loose note opened inside a vault session
  now watches its own folder alongside the vault, so external edits in sibling
  notes refresh backlinks and the open note live instead of waiting for the
  next panel request. Shared watched roots are reference-counted across
  windows and loose folders.
- **Figure numbering with page embeds:** `![[note|alias]]` page cards are no
  longer counted as numbered figures by the editor, Figures panel, HTML/DOCX
  exports or `[[#fig:name]]` references. Figure recognition is shared through
  `milly_content::figure_image`, so a page embed before a real captioned image
  no longer shifts its number.

## [0.6.2] - 2026-12-23

Milly 0.6.2 Beta is a feedback-driven fix release for the 0.6 line. It lands
the 23.12.2026 review batch and follow-up polish across the editor, metadata
panel, desktop mode capsule, graph and daily notes, and hardens Windows input
from layout switchers.

### Added

- **Desktop mode capsule:** the desktop note toolbar now has a compact
  top-right capsule with Live/Source/Reading mode buttons, a divider and the
  Focus mode icon; the current mode and active focus toggle use an accent
  tint/icon, and the compact/touch page keeps its bottom capsule with editing
  actions and its floating shadow. The toolbar capsule renders flat so its
  shadow paint insets cannot leak into editor scroll damage. Mode rows are no
  longer duplicated in the note actions menu.
- **Image captions:** right-clicking an image opens **Add/Edit caption** and
  **Remove caption**; captions are saved as `![[file.png|caption]]` (or the
  Markdown equivalent), render centered under the image in muted italic text,
  wrap to the image width and keep figure numbering.
- **Page embeds:** whole-line `![[note]]` embeds render as clickable page cards
  with a title and short body excerpt, cached and invalidated when the target
  changes; unresolved or non-note targets remain source text.
- **Daily note photos:** dated daily notes now offer **Insert today's photos**
  in the note actions menu; a native multi-select image picker (single-file
  fallback on Android) imports all chosen photos as attachments in one edit.
- **Graph interaction:** nodes can be dragged without panning the camera, a
  click still opens the note, dragged positions persist by note path in window
  state across graph refreshes/restarts, and **Reset graph settings** clears
  saved positions and fits the default layout again.
- **Custom theme verification:** added a regression test covering custom vault
  theme tokens across editor, sidebar, tabs, panel, capsule, dialog and accent.

### Changed

- **Editor typography and navigation:** heading sizes now decrease strictly
  (24/20/18/17/16/15 over 14), line-number gutter spacing is 16px, embedded
  media blocks are skipped by arrow/page navigation, and inserting an image on
  a plain line/blank edge gives it its own block with the caret on a fresh
  paragraph below.
- **Properties panel:** rows use one framed card with unfilled compact inputs,
  the add form stretches across the panel without overlapping controls, long
  chips/keys wrap or ellipsize inside the compact drawer, nested YAML mappings
  and block scalars are read-only with an edit-in-source hint, and block lists
  keep their indented style when items are edited.
- **Focus navigators:** removed the opacity slider from the focus-mode note
  menu; navigators keep the fixed 60% default (old profiles remain clamped).
- **Settings and compact chrome:** System stays last below built-in plugin
  pages, dead author/Telegram locale keys were removed, dictation starts with
  its button hidden, and compact file/tab/editor menus hide desktop shortcut
  hints.

### Fixed

- **Editor menus and spellcheck:** context and formatting menus close on an
  outside click; formatting opens as a flyout beside the context menu with
  layered Esc; folded/embedded source lines no longer draw spellcheck
  underlines over tables while headings stay checked; **Insert book** was
  removed from the caret menu.
- **Caret and images:** editing after an inline image no longer extends hidden
  Markdown source; image captions and media blocks keep the caret and
  navigation predictable.
- **Windows input hardening:** injected Unicode from Caramba/Punto-style layout
  switchers (`VK_PACKET`) is delivered straight to the editor as plain text
  with cleared modifiers, bypassing shortcuts/paste so retyped words are not
  swallowed or reinterpreted.
- **Folder decor sync:** folder colors/icons are stored in
  `<vault>/.milly/folder-decor.json`, loaded from the vault first and reloaded
  when the watcher sees the file change.
- **Compiler health:** `aquilum-native` builds with zero crate warnings and
  `aquilum-health` duplicate/architecture checks stay green.

## [0.6.1] - 2026-12-23

Milly 0.6.1 Beta is a focused polish release for the 0.6 line: a quieter matte
design system, corrected editor reading rhythm, stronger keyboard and
assistive-technology coverage, better plugin scene theming and two Windows
stability fixes.

### Added

- **Matte design-system tokens:** shared `--q-matte-opacity`, matte menu,
  capsule and dictation surfaces, flat action buttons with token hover/edge
  colours, quieter two-layer floating elevation, dialog geometry and
  settings/search card-ratio tokens, plus a shared `theme::apply_floating_surfaces`
  contract for calm and custom vault themes and high-contrast opacity.
- **Accessibility and keyboard:** modal layers (dialogs, lookups, confirmations,
  What's New, extensions, viewer and plugin view, including nested confirms)
  trap Tab/Shift+Tab inside their own focusable descendants; `Segmented`
  exposes a `RadioGroup` with per-option `RadioButton` children; dialogs expose
  accessible descriptions; menu items report disabled/checkable/selected state
  and shortcuts; color picker supports keyboard hue/saturation/brightness and
  preset keys 1-6; slider, button, switch, dropdown, input and picker focus and
  disabled contracts are aligned on the shared focus ring.
- **Plugin scene tokens:** host scene tokens gained `surface-subtle`, `border`,
  `border-subtle`, `danger`, `success`, `warning` and `info`; `surface` now
  resolves to the subtle panel fill instead of the editor background, so
  milly-extras cards and chart axes follow the active theme. The milly-extras
  chart palette now keeps at least 3:1 contrast on both light and dark editor
  backgrounds.
- **Unified UI metadata:** file and tab context menus share `FileCommand`
  labels/groups/disabled/shortcut metadata through one entry builder; dialog
  headers, cards, geometry and submenu anchoring use shared helpers/metrics.

### Changed

- **Editor typography:** live-preview text uses softer standard ink
  (`--q-editor-text-opacity` 80%, full contrast in the high-contrast profile),
  a 1.65 default line height that is now actually applied by the default app
  profile, scaled H1-H3 spacing (16/8, 12/6, 8/4 at default font), wider list
  start indent and a small list-item gap.
- **Interface hierarchy and air:** stronger typography roles (title, section,
  label, description, caption, error), roomier dialog/settings padding and
  spacing, compact chip/tag rhythm, consistent dialog/settings headers and
  layout-aware card sizing.

### Fixed

- **Windows exit hang after spellcheck:** cached out-of-process Windows
  spell-checker COM objects are now released on the UI thread during normal
  shutdown instead of from a thread-local destructor inside `ExitProcess`,
  where proxy cleanup could block in `CoWaitForMultipleHandles` and leave a
  zombie Milly process with a live window. `desktop_main` also releases the
  backend before `std::process::exit` as a fallback.
- **Windows self-update handoff:** the app no longer runs the full core
  shutdown on the UI thread while applying an update, starts the hidden
  update helper without a shell/UAC prompt for per-user installs, and waits
  for the specific updating process instead of killing every `milly.exe`.
  Notes and dictation state are still saved before the installer runs, and
  each handoff stage is appended to `<data>/update-handoff.log` for diagnosis.
- **Safer destructive confirmations:** danger dialogs focus Cancel and never
  confirm from Enter on the modal layer; menu keyboard selection stays in sync
  with search; Reopen closed tab is disabled when no closed tab is available.
- **Editor/input details:** input boxes use the shared focus ring; single-line
  title selection grips tolerate half-pixel clip rounding; default editor line
  height matches the token instead of overriding it with 1.8.
- **Design-token guard:** `ui::lint` now covers plugin view, scene paint,
  player paint, file-tree ghost, window chrome, picker paint and brand logos
  instead of keeping general UI modules on the numeric-paint whitelist.

## [0.6.0] - 2026-12-22

Milly 0.6.0 Beta is the largest update since the fork. It adds plugin API v15
with main-area plugin tabs and an omnibox, optional local semantic search and
OCR/transcription, a companion CLI and quick capture, expandable Bases and
Canvas workflows, safer MCP and plugin permissions, editor focus/Vim tools and
a refreshed release pipeline with portable, Flatpak and AUR packages.

### Added

- **Plugin tabs and omnibox (API v15):** `milly.tab` registers renderable
  main-area tabs; commands can return `{ tab = "id" }`; the host renders a
  scrollable embedded scene with a native search field, `Enter` activation of
  the first actionable hit and tab hits `open:`, `task:`, `command:` and
  `refresh`. Plugin tabs close with their plugin and remain transient.
  `milly-extras` `today.panel` 0.2.0 opens a **Today** dashboard tab with the
  existing `daily.open` command.
- **Plugin platform:** safe mode for new vaults with explicit permission
  confirmations and grants, a local plugin launch/permission journal, update
  permission diffs and previews, retry actions for failed plugins/catalog
  entries, and API v9-v15 capabilities: task blocks and scene hits, neighbor
  links/open hits, local clock and note modification time, inbox triage hits,
  FSRS review hits, Git capability/permission and plugin tabs.
- **Optional built-in extras:** `milly.vim` (disabled by default) provides
  modal Vim editing with motions, text objects, registers, macros, `.` repeat,
  search, `:w/:q` and a safe `.milly/vimrc` subset; `milly.git` (disabled by
  default, dangerous `git` permission) runs audited local Git commands and
  adds a right-sidebar **Git** tab; compatible `milly-extras` packs add
  bases cards/kanban/calendar, task/neighbors/diagnostics/FSRS/today panels,
  callout/music/chart blocks and presets.
- **Local semantic search:** optional, network-free local model/index support
  in `aquilum-core::semantic` and `milly-cli semantic`; search popup
  `Semantic`/`Hybrid` modes with fragment navigation and explicit
  missing-model/index/mismatch hints; Settings -> Data -> Local semantic
  search manages the model file, background index rebuild/remove and stats.
  Models are user-supplied and never bundled or downloaded.
- **OCR and local transcription:** optional local `aquilum-core::ingest` and
  `milly-cli ingest` pipelines. OCR uses a user-supplied glyph-template model
  and writes Markdown notes with source/page links; WAV transcription reuses
  the local dictation models and writes source/timecode links. Missing models
  give explicit hints and source files stay untouched.
- **Companion CLI and quick capture:** `milly-cli` adds headless `search`,
  confirmed journaled `append`, HTML/DOCX `export`, GUI `open`, `plugin list`,
  `semantic`, `ingest` and `i18n check`, with the agent skill under
  `skills/milly/`. `milly://capture?...` creates `Inbox/` notes with
  title/source/created metadata; Windows/Linux/macOS registration helpers and
  the Manifest V3 browser extension live in `milly-extras`.
- **Editor and navigation:** focus-mode chapter outline with heading level
  badges, document minimap and shared opacity control; optional paragraph and
  sentence focus; optional reading time in the counter; **Footnotes** tab in
  the right sidebar; callout polish and focus/Hover audit fixes; pending
  shortcut-chord hints while recording shortcuts; **Reopen closed tab**
  (`Ctrl/Cmd+Shift+T`, up to 20 closed tabs, also in note/non-note tab context
  menus).
- **Bases:** built-in editable **list** view, clear YAML/filter error scenes,
  lossless rewriting of `.base` files and fenced blocks (unknown keys,
  comments and field order preserved), view/cell hits, two switch-view
  commands, and Bases v1.1 `formulas`, `summaries` and `groupBy` with readable
  error scenes for invalid expressions.
- **JSON Canvas:** read-only preview in the plugin view for text, file, link
  and group nodes, edges with sides/labels/arrows, colours, coordinates and
  local image attachments; editing adds move/create/delete for nodes and
  edges, toolbar actions, drag/selection, undo/redo, atomic saves and live
  note cards with rename updates.
- **Reader and backlinks:** reader source links and quotes panel with page,
  chapter and timestamp links that survive renames; unlinked mentions in
  Backlinks with whole-word Latin/Cyrillic matching and an undoable
  **Convert to link** action.
- **MCP safety:** local `mcp-journal.json` with Settings -> MCP entries and
  clear control; **Ask before changes** (`mcp.confirmWrites`, on by default)
  gates dangerous calls with approve/deny dialogs, per-fragment diff review and
  rollback, plus semantic link/canvas/base operations.
- **CSS snippets:** limited-scope `.milly/snippets/*.css` and read-only
  `.obsidian/snippets/*.css` with `appearance.snippets` in `vault.toml`,
  Settings -> Appearance switches and live reload.
- **Localization foundation:** `milly-i18n` owns `Language`/`Locale` metadata
  (BCP-47 tags, direction, plural rule, number format, speech flag and
  `milly_time::Locale`), exact/base/English fallback, key fallback and
  `audit_locales()`; `milly-cli i18n check [--json]`; `milly-time` takes
  `&Locale`; the add-a-language recipe includes Android resources. English and
  Russian output stays compatible and no new concrete language is added yet.
- **Distribution:** Windows portable ZIP with a local `data` folder beside
  `milly.exe` (startup/updater disabled), Linux Flatpak bundle and Arch AUR
  `milly-bin` package build, all signed and covered by `SHA256SUMS.txt` in CI.

### Changed

- Plugin API evolves through v15 while older manifests keep loading; the only
  new plugin permission is the dangerous `git` capability.
- New vaults default to plugin safe mode; third-party packs stay inactive until
  explicitly enabled and dangerous permissions are granted. Catalog/GitHub
  installs ask once when new dangerous permissions appear.
- MCP writes and destructive operations require explicit confirmation by
  default and are journaled; direct invocation remains available only through
  the existing headless confirmation path.
- `milly.speech`, `milly.vim` and `milly.git` are opt-in (disabled by default);
  `milly.books` metadata is `0.2.0`.
- `scripts/set-version.ps1` now bumps `milly-cli` together with the app crates.
- Release notes/README and plugin catalog docs describe the new optional
  features, API v15 and the rebuilt distribution formats.

### Fixed

- Callout blocks, focus rings and tab/focus audit leftovers were polished;
  narrow context menus and duplicate/dead code health findings were cleaned up.
- Vim engine clippy errors and an unused plugin-policy lifetime were fixed so
  the release clippy gate is clean.
- Visual regression references were refreshed for the changed settings
  shortcuts and updated panels; visual regression passes 86/86.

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
