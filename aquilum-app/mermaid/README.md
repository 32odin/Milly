# milly-mermaid

Pure Mermaid syntax/model layer for Milly's single Mermaid engine (Next). No
Masonry, theme or platform dependencies: native UI and export consume the same
normalized scene. The former Classic backend was removed on 30.12.2026.

## Invariants

- Parsers only build the neutral model; layout and painting stay outside.
- Family-specific payloads live in a single `Scene::model: Option<FamilyModel>`
  enum (`Tree`, `Fishbone`, `Venn`, `Wardley`, `Cynefin`, `Railroad`, `Data`,
  `EventModeling`, and future chart variants), mirrored by
  `Layout::model: Option<FamilyLayout>`. Flowchart-like families use the shared
  `nodes/edges/groups` fields with `model: None`; new families add one enum
  variant instead of another optional field on `Scene`/`Layout`.
- Connector geometry and appearance live in `connector.rs`: `Appearance`
  (smooth/straight, shadows, line scale, density, gradients, corner scale) and
  `connector_path` (shared straight/smooth path ops). Every existing and future
  family must draw connectors through this shared path/token layer rather than
  raw family-local polylines.
- Frontmatter, `title`, `%%` comments, `%%{...}%%` directives and basic
  `@{...}` node metadata are accepted before diagram statements.
- Unknown syntax is reported as a parse miss or stored as an explicit statement,
  never silently turned into a fake node.
- `flowchart` / `graph` is the first family with parser, neutral `Scene`,
  layered `layout` and `svg` output; native and export adapters consume the
  same model.
- `swimlane` / `swimlane-beta` shares the flowchart grammar but lays top-level
  subgraphs out as LR/TB lane bands; first-lane ownership and duplicate-lane
  cleanup live in the parser, nested subgraphs stay plain inside the lane.
- `treeView` / `treeView-beta` parses indentation or box-drawing trees into
  neutral `TreeItem` rows (quoted labels, directories, `##` descriptions,
  `icon(...)`, `:::highlight`, `showIcons`, `rowIndent`/`lineThickness`
  config) with a row layout, connector links and SVG output; common icon
  pack/name families resolve through the built-in glyph registry.
- `usecase` / `usecase-beta` parses actors (normal/hollow/awesome/icon,
  business, stereotypes), use cases (ellipse/rectangle), system boundaries
  (package tabs), notes, JSON tables and UML relations (associations,
  include/extend, generalization) into the neutral scene with layout/SVG
  output; `classDef`/`class`/`style` fill/stroke hues apply to nodes and
  boundaries, Markdown-string labels clean `*`/`**` markers while plain labels
  stay literal, and actor variants use distinct vector glyphs (icon frame
  fallback when no icon pack is available).
- `zenuml`/`zenuml-beta` translate ZenUML calls, annotations, frames and
  returns into the shared Sequence model and reuse sequence layout/painters.
- `sequenceDiagram`/`sequenceDiagram-v2` parse participants/actors, boxes,
  autonumber, messages/activations, notes and nested frames into a shared
  sequence model/layout with column spacing, lifelines, bars and tabs.
- `erDiagram` parses entities, attribute type/name/key rows, quoted comments,
  identifying/dotted relationships and crow's-foot cardinality metadata for
  shared graph edge markers and entity cards.
- `stateDiagram`/`stateDiagram-v2` parse nested composites, start/end/choice/
  fork/join pseudostates, transitions and attached notes into shared graph
  groups/edges with custom state/note rendering metadata.
- `classDiagram`/`classDiagram-v2` parse class blocks, stereotypes,
  attributes/methods, generics, implicit classes, relation markers and
  multiplicities, class/styles into shared graph metadata cards.
- `mindmap`/`mindmap-beta` parse indentation trees, shapes, icons, classes and
  colorBy/padding/width config; tidy tree layout assigns branch/depth hues,
  wrapped lines and curved edges.
- `C4*` diagrams parse elements/boundaries/relations/styles into the shared
  graph model with metadata-driven C4 cards, stereo/type/description rows and
  token hue roles; relations reuse shared edges/labels.
- `architecture`/`architecture-beta` parse groups/services/icons, `in`
  parents, junctions, side-anchored edges with group modifiers/arrows and
  align directives; grid layout builds nested frames and vector icon cards.
- `block`/`block-beta` parse columns, spans, spaces, nested groups, block
  arrows, labeled links and class/style token hues; grid layout computes
  spanned cells, nested frames and routed connector paths.
- `gitGraph` parses LR/TB/BT orientations, frontmatter gitGraph config
  (branch/label visibility, main branch name/order, parallel commits) and
  commit/branch/checkout/merge/cherry-pick commands with ids, tags, types,
  branch order and parent validation; layout orders branches, lays lanes,
  curves parent links, commit marks, labels and tag chips.
- `sankey`/`sankey-beta` parse CSV flows (quotes, doubled quotes, commas),
  nested `config.sankey` options (showValues, dimensions, linkColor,
  nodeAlignment, labelStyle, nodeWidth/Padding, nodeColors→token hues) and
  lay out layered proportional nodes/bands with barycenter ordering.
- `gantt` parses date/time formats, tickInterval/weekday, excludes/weekend
  rules with working-day arithmetic, sections, task statuses/ids, explicit/
  after/sequential/until scheduling, milestones and vertical markers; layout
  builds adaptive ticks, excluded bands, rows, bars/progress and marker pills.
- `xychart`/`xychart-beta` parse orientation, title, x/y axes, named bar/line
  series with per-point line labels and bar data labels, plus nested
  `config.xyChart` axis/palette options; layout computes ticks, grid, bars,
  line points/areas and legends.
- `kanban` parses id/bracket columns and cards, indentation nesting, `@{...}`
  ticket/assigned/priority metadata and `ticketBaseUrl` into
  `Kanban`/`FamilyModel::Kanban`; layout wraps task text and places header
  count chips, tag chips and priority bars.
- `pie` parses title/showData and quoted positive slices with flattened
  `textPosition`/`donutHole`/`legendPosition`/`highlightSlice` config into
  `Pie`/`FamilyModel::Pie`; layout draws token-hued clockwise slices, percentage
  labels, donut total, pulled highlight and positioned legends.
- `requirementDiagram` parses SysML requirement/element blocks, fields,
  directions, typed relations and class/style token hues into shared graph
  nodes/edges with metadata-driven requirement cards (`<kind>`, name, aligned
  id/text/risk/verifymethod/type/docRef fields).
- `journey` parses sections, tasks with clamped 1–5 scores and comma-separated
  actors; layout draws colored section bands, wrapped task cards with actor
  dots, score guides 5→1, stems, axis arrow, mood faces and actor legend.
- `treemap` / `treemap-beta` parses quoted indentation/tab hierarchies with
  parent summation, `:::class`/`classDef` token hues and treemap config
  (padding, diagramPadding, showValues, valueFormat, border/font/node sizes);
  layout squarifies nested cells with parent headers and fitted labels.
- `radar` / `radar-beta` parses multiple axis/curve definitions, positional and
  axis-keyed values, min/max/ticks, circle/polygon graticule, legend and chart
  config; layout draws graticule rings, wrapped axis labels, rounded closed
  curve areas (`rounded_closed_path`) and legend rows.
- `quadrantChart` parses x/y low-high axes, quadrant-1..4 labels, points
  clamped to 0..1 with direct/class styles mapped to token hues and
  radius/stroke values, and chart size/padding/axis-position config; layout
  renders quadrant cells, wrapped labels and collision-aware point labels.
- `packet` / `packet-beta` parses explicit/single/`+count` bit ranges, title,
  `bitsPerRow`, `showBits` and `bitOrder: descending` into `Packet`; layout
  splits fields at row boundaries, mirrors rows/labels for descending order
  and paints hue cells with fitted names/ranges and SVG output.
- `timeline` parses LR/TD timelines with title, sections (shared hue schemes,
  `disableMulticolor`), periods with multiple events/continuation lines and
  `<br>` breaks into a neutral model; layout renders alternating period cards
  on a gradient axis with section chips and SVG output.
- `ishikawa` / `ishikawa-beta` parses the event and indented cause tree into
  `Fishbone`, lays out a fishbone spine with alternating category bones and
  nested cause rows, and renders SVG output.
- `venn` / `venn-beta` parses sets (labels, `:size`, nested `text` nodes) and
  unions of two or more sets into a neutral model; layout places overlapping
  circles and searches exclusive/intersection regions for labels inside them.
- `wardley` / `wardley-beta` parses maps (anchors/components, visibility-evolution
  coordinates, decorators, label offsets, pipelines, dependency/flow links,
  evolution arrows, notes, annotations/forces) into a neutral map model with
  grid/layout and SVG output.
- `cynefin` / `cynefin-beta` parses the five fixed domains, quoted item
  badges (confusion caps at 3 + `+N more`), labelled transitions and config
  (size/padding/descriptions/boundary amplitude) into a neutral framework with
  quadrant layout, wavy/cliff boundaries and SVG output.
- `railroad-ebnf` / `railroad-abnf` / `railroad-peg` / `railroad` (and `-beta`
  aliases) parse grammar rules into `RailroadExpr` trees (terminals,
  nonterminals, special sequences, sequence/choice, optional, repetition,
  bounded repeats, difference and predicates) with rule layout, styles and SVG
  output.
- `agentflow` / `agentflow-beta` parses flow containers, `global` scopes,
  collapsed containers, connectors, shape aliases, sequence/reference/failure
  edges and YAML-ish `@{…}` metadata into the shared scene model with
  group-endpoint routing and SVG output.
- `eventmodeling` / `eventmodeling-beta` parses timeline/reset frames,
  entity kinds, namespaces, data blocks and inferred/explicit links into lane
  cards and gradient SVG links; `layout: swimlane` packs frames into shared
  columns with rotated lane headers and orthogonal inter-lane edges.
- `json` / `yaml` (`-beta` aliases) parse structural documents into nested
  key-value cards with linked child records, collapsed paths, class/style
  hues and SVG output; YAML resolves anchors/aliases and rejects tags/complex
  keys.
- New families are added here one slice at a time and inherit the shared
  appearance presets (`smooth` connectors default, gradients on, shadows,
  thickness, density and corner scales).
