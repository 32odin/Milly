# Mermaid syntax compliance

Milly aims to accept and render the documented Mermaid syntax faithfully while
keeping its own visual presentation (theme, typography, spacing and layout in
the Milly style). This file is the working inventory for that goal.

## Target and sources

- Target documentation: **mermaid.ai/open-source v13.0.0** (checked
  2026-12-29), including the newer diagram families listed in the official
  sidebar.
- Official syntax pages: `https://mermaid.ai/open-source/syntax/` and the
  Agentflow overview at `https://mermaid.ai/open-source/agentflow/`.
- Syntax source of truth for each family is the corresponding page; when a
  page changes, update its examples here and in the gallery before changing the
  renderer.
- Vendor code is not patched (see `AGENTS.md`). Syntax adapters live in
  `aquilum-app/native/src/ui/editor/embed/mermaid/**`; export must consume the
  same normalized model as the editor.

## Family matrix

Status legend: **yes** = rendered natively through the shared parser/model/layout
and Next painter with a gallery example and tests; unknown or invalid syntax
stays a plain code block. Classic was removed on 2026-12-30, so every family
below uses the same Next pipeline in the editor and in export.

| Family | Official syntax | Milly status | Notes / tests |
| --- | --- | --- | --- |
| Flowchart / Graph | `flowchart.html` | yes | shared `milly-mermaid` parser/model/layout + native Next painter and SVG/export; minimum link lengths enforced as rank spans, Markdown-string label formatting, `classDef`/`class`/`style` node/subgraph hues and `linkStyle` edge line overrides, documented named shape catalog (text/triangle plus core-shape aliases), isolated subgraph `direction` reflow with external-link inheritance; gallery and corpus tests |
| Sequence | `sequenceDiagram.html` | yes | `sequenceDiagram`/`sequenceDiagram-v2` parser/model/layout/SVG: autonumber start/step, participant/actor declarations and aliases, implicit participants, participant boxes (color/title), solid/dotted arrow/open/cross messages with activation signs, explicit activate/deactivate, left/right/over notes, nested loop/alt/opt/par/critical/break/rect frames with dividers, titles/accessibility; shared sequence layout with message-aware column spacing, wrapped labels, frame tabs, activation bars, numbered badges and self-loops; native Next and export share layout |
| Class | `classDiagram.html` | yes | `classDiagram`/`classDiagram-v2` parser into shared graph: direction, class blocks/stereotypes, attribute/method sections, generics, inline/inferred classes, relation markers (`<|--`/`--|>`/`*--`/`o--`/`-->`/`..>`/`<--`/dotted/bidirectional), multiplicities with labels, classDef/cssClass/style token hues, titles; metadata-sized class cards and shared edges; native Next and export share layout; composition `*` draws a dedicated filled diamond marker |
| State | `stateDiagram.html` | yes | `stateDiagram`/`stateDiagram-v2` parser/model over shared graph groups/edges: directions, state description/alias forms, nested composite `state X { ... }` groups, scope-local start/end pseudostates, choice/fork/join indicators, labelled transitions, attached left/right/over notes (invisible anchor edges), classDef/class/style token hues, titles; custom pseudostate/note/state sizing and native Next/SVG painters; shared layout and connector routing |
| Entity Relationship | `entityRelationshipDiagram.html` | yes | `erDiagram` parser into shared graph: entities/attribute blocks with type/name/PK-FK keys and quoted comments, inline entities, identifying/non-identifying relations, quoted labels and crow's-foot cardinality tokens stored as edge metadata; metadata-driven entity cards (aligned type + attribute/key columns) and per-endpoint crow's-foot markers in native Next and export |
| Mindmap | `mindmap.html` | yes | `mindmap`/`mindmap-beta` parser/model/layout/SVG: indentation hierarchy, square/rounded/circle/bang/cloud/hexagon/default shapes, `<br>`/markdown-string labels, `::icon(...)`/`:::classes` (inline and following line), built-in icon-glyph registry (cloud/lock/mail/calendar and pack aliases), classDef/class token hues, nested `config.mindmap` (`colorBy` branch/depth, `padding`, `maxNodeWidth`); shared tidy tree layout with depth columns, wrapped lines, branch/depth hues and curved edges; native Next and export share the layout |
| Pie Chart | `pie.html` | yes | `pie` parser/model/layout/SVG: title, `showData`, ordered positive slices (first duplicate wins, non-positive skipped), `textPosition`, `donutHole`, `legendPosition` (top/bottom/left/right/center), `highlightSlice`, token-hued clockwise slices with rounded percentage labels (under 1% hidden), donut total and positioned legends; native Next and export share the layout |
| Gantt | `gantt.html` | yes | `gantt` parser/model/layout/SVG: frontmatter compact mode, title, dateFormat/axisFormat, tickInterval/weekday, excludes (weekends, named weekdays, specific dates) with working-day duration arithmetic and weekend config, sections, task ids, active/done/crit/milestone tags, explicit/after/sequential starts, date/duration/until ends, milestones, vertical markers; shared layout computes adaptive ticks/grid, excluded bands, compact lanes, colored bars/progress rings, diamonds, marker pills and the today line (`todayMarker off`/`false` disables); native Next and export share the layout |
| User Journey | `userJourney.html` | yes | `journey` parser/model/layout/SVG: title, sections as colored bands, tasks with clamped 1–5 scores and comma-separated actor lists, mood faces (success/warning/danger), score guides 5→1, stems, axis arrow and actor legend; native Next and export share the layout |
| Quadrant Chart | `quadrantChart.html` | yes | `quadrantChart` parser/model/layout/SVG: title, x/y axis low/high labels, quadrant-1..4 text, clamped `[x,y]` points, direct/class point styles mapped to token hues and radii/strokes, `chartWidth`/`chartHeight`/`quadrantPadding`/`pointRadius`/`yAxisPosition` config; native Next and export consume the shared layout |
| Radar | `radar.html` | yes | `radar`/`radar-beta` parser/model/layout/SVG: multiple axis/curve lines, positional and key-value curve values, min/max/ticks/graticule circle (default) or polygon, showLegend, rounded curves via shared closed-path helper, width/height/margins/axisLabelFactor/curveTension config; native Next and export consume the shared layout |
| Sankey | `sankey.html` | yes | `sankey`/`sankey-beta` parser/model/layout/SVG: CSV quoting/doubled-quote/comma labels, positive finite flow validation (self/zero/negative skipped), nested `config.sankey` (`showValues`, width/height, `linkColor` source/target/gradient/CSS hex/rgb/named mapped to token hues, `nodeAlignment` justify/center/left/right, `labelStyle` legacy/outlined, `nodeWidth`/`nodePadding`, `nodeColors` token hues); shared layout columns/sinks, barycenter passes, proportional nodes, stacked curved bands and reserved labels; native Next and export share the layout |
| Packet | `packet.html` | yes | `packet`/`packet-beta` parser/model/layout/SVG: explicit `start-end`/single-bit ranges, `+count` auto ranges, title, `bitsPerRow`, `showBits` and `bitOrder: descending` mirroring with per-row bit labels; native Next and export consume the shared layout |
| Treemap | `treemap.html` | yes | `treemap`/`treemap-beta` parser/model/layout/SVG: quoted parent/leaf hierarchy by indentation/tabs, `:::class` and `classDef` fill/stroke mapped to token hues, parent value summation, squarified layout proportional to values, class hue overrides, `padding`/`diagramPadding`/`showValues`/`valueFormat` (`,`/`$`/decimal/percent patterns)/`borderWidth`/font sizes/`nodeWidth`/`nodeHeight` config; shared native Next and export layout |
| Requirement | `requirementDiagram.html` | yes | `requirementDiagram` parser/model into shared graph nodes/edges: all SysML requirement types and elements, id/text/risk/verifymethod/type/docRef fields, `test_entity - satisfies -> req` and reversed `<-` relations, direction, classDef/class/::: /direct-style hues mapped to tokens, risk-coloured field, tokenized card nodes and shared graph layout/SVG |
| C4 | `c4.html` | yes | `C4Context`/`C4Container`/`C4Component`/`C4Dynamic`/`C4Deployment` parser into shared graph: Person/System/Container/Component (+Db/Queue/_Ext) stereotypes/name/tech/description, nested boundaries/deployment nodes, Rel/BiRel/Rel_Back/RelIndex with tech labels, UpdateElementStyle colors mapped to token hues, title/accessibility; metadata-sized C4 cards, hue roles, nested frames and shared edges in native Next and export; `UpdateRelStyle` applies text/line hues and label offsets, and `UpdateLayoutConfig` applies C4 grid rows for shapes/boundaries |
| Architecture | `architecture.html` | yes | `architecture`/`architecture-beta` parser/model/layout/SVG: groups/services with vector icons, labels, `in` parents/nesting, junctions, side-anchored edges (`:L/:R/:T/:B`) with `{group}` anchors and arrowheads at either end, `align row/column` directives parsed, title/accessibility; shared side-guided grid layout applies `align row`/`align column` directives before sizing, builds nested group frames with non-member push-out and routes orthogonal edges; native Next and export share the layout |
| Block | `block.html` | yes | `block`/`block-beta` parser/model/layout/SVG: explicit `columns`, `:span` cells, leaf shapes/aliases, `space`, nested `block:id[...]` groups with inner columns and inline nested tokens/end lines, left/right/up/down block arrows, `-->`/`==>`/`---`/`-.->` labeled links (dashed strokes supported), `classDef`/`class`/`style` token hue overrides, title; shared grid layout with nested group frames, fitted circle/diamond nodes and routed connectors; native Next and export share the layout |
| Kanban | `kanban.html` | yes | `kanban` parser/model/layout/SVG: id/bracket columns and cards, bare `[Title]` fallback ids, indentation nesting, `@{...}` ticket/assigned/priority metadata and extra keys, `ticketBaseUrl` config, wrapped task text, token-hued columns/headers/counts/cards/tag chips/priority bars; native Next and export share the layout |
| Timeline | `timeline.html` | yes | `timeline` parser/model/layout/SVG: directions LR/TD, title, sections with hue schemes, multiple events/continuation lines, `<br>` breaks and `disableMulticolor` config; native Next and export consume the shared timeline layout |
| GitGraph | `gitgraph.html` | yes | `gitGraph` parser/model/layout/SVG: LR/TB/BT orientations, frontmatter `config.gitGraph` (`showBranches`, `showCommitLabel`, `mainBranchName`, `mainBranchOrder`, `parallelCommits`, `rotateCommitLabel`), title, branch order, checkout/switch, commit id/tag/type (NORMAL/REVERSE/HIGHLIGHT), merge id/tag/type with parent links, cherry-pick id/parent validation with source tag and dashed links; shared layout orders branch lanes, renders branch labels/guides, curved/straight edges, commit marks/labels/tag chips across orientations; `rotateCommitLabel` rotates commit labels -45° by default (horizontal when false) with reserved layout space; native Next and export share the layout |
| XY Chart | `xyChart.html` | yes | `xychart`/`xychart-beta` parser/model/layout/SVG: vertical/horizontal orientation, title/showTitle, categorical or numeric-range x-axis, ranged or auto y-axis, named/unnamed bar and line series with per-point line labels and bar data labels, nested `config.xyChart`/`xAxis`/`yAxis` size, legend, axis and data-label options, `plotColorPalette` mapped to token hues; shared layout computes nice ticks, grid/axes/ticks, grouped bars, line points/areas, axis titles and legends; native Next and export share the layout |
| ZenUML | `zenuml.html` | yes | `zenuml`/`zenuml-beta` parser translating `@Actor`/annotations, `@Starter`, method/assignment calls, returns, direct arrows, loops/conditions/try frames and groups into the shared Sequence model; renders through shared Sequence layout and native Next/SVG painters |
| Agentflow | `agentflow.html`, `/agentflow/` | yes | `agentflow`/`agentflow-beta`; nested `flow…end` containers, `global` scope, collapsed containers, connectors, domain shape aliases (task/tool/input/decision/refdoc/action), sequence/reference/failure edges, YAML-ish `@{…}` single/multi-line metadata with prototype-key stripping, `label`/`labelType` Markdown vs literal label parsing, title/accessibility/config spacing; gallery and official fixture |
| Cynefin | `cynefin.html` | yes | `cynefin`/`cynefin-beta`; fixed Complex/Complicated/Clear/Chaotic/Confusion domains, item badges with confusion 3+overflow cap, labelled transitions (self-loops ignored), domain descriptions/practice subtitles, wavy/cliff boundaries, config size/padding/amplitude; gallery and official fixture |
| Event Modeling | `eventmodeling.html` | yes | `eventmodeling`/`eventmodeling-beta`; compact/relaxed `tf`/`timeframe`, `rf`/`resetframe`, UI/processor/command/readmodel/event kinds, namespace swimlanes, inline/data-block fields and `[[refs]]`, inferred timeline relations with reset breaks and explicit `->>` links, data blocks and accessibility/title, `layout: swimlane` frontmatter (shared time-order frame columns, rotated vertical lane headers, orthogonal inter-lane edges); gallery and official fixtures |
| Ishikawa | `ishikawa.html` | yes | `ishikawa`/`ishikawa-beta`; event/cause indentation tree, alternating fishbone bones, nested causes, SVG/native export; gallery and official fixture |
| JSON & YAML Beta | `json.html` | yes | `json`/`json-beta`/`yaml`/`yaml-beta`; strict JSON and indented YAML mappings/sequences/flow values, YAML anchors/aliases and `<<` merges, syntax rejection of YAML tags and complex `?` keys, nested key-value cards with linked child records, `direction`, path `@{ view: collapsed/expanded }`, `json.collapseDepth`, `classDef`/`class`/`style` token hues, title/comments; gallery and official fixture |
| Railroad | `railroad.html` | yes | `railroad-ebnf`/`railroad-abnf`/`railroad-peg`/`railroad` (+ `-beta` aliases); EBNF W3C/ISO, ABNF, PEG and IR primitives; title/accessibility/comments, sequences/choices/optional/repetition/bounded repeats/predicates/special sequences; terminal/nonterminal/special boxes, branches, loops and start/end markers; gallery and official fixture |
| Swimlanes | `swimlanes.html` | yes | `swimlane`/`swimlane-beta`; Next lane layout with TB/BT/LR/RL directions (default TB), nested boxes, accessibility, first-lane rule; gallery and official fixture |
| TreeView | `treeView.html` | yes | `treeView`/`treeView-beta`; indentation and box-drawing, annotations (`icon`, `:::`/`highlight`, `##` description), `showIcons`, built-in icon-glyph registry (cloud/lock/mail/calendar and pack aliases), `rowIndent`/`lineThickness` layout config, tree layout/connectors, gallery and official fixture |
| Use Case | `usecase.html` | yes | `usecase`/`usecase-beta`; actors/variants/business/stereotypes (normal stick, hollow outlined, awesome silhouette, icon frame with built-in glyph or frame-only external fallback), use cases, system boundaries/package tabs, notes, JSON tables, associations/include/extend/generalization, Markdown-string label formatting and multiline labels, `classDef`/`class`/`style` fill/stroke token hues on nodes and boundaries; gallery and official fixture |
| Venn | `venn.html` | yes | `venn`/`venn-beta`; sets/labels/sizes, nested `text` nodes, 2–3+ set overlaps, union region label placement, style parsing; gallery and official fixture |
| Wardley | `wardley.html` | yes | `wardley`/`wardley-beta`; anchors/components, visibility/evolution map, decorators/inertia, pipelines, dependency/flow links, evolution arrows, `-.- (x, y)` trend indicators, notes, numbered annotations, accelerators/deaccelerators, custom stages/size; gallery and official fixture |

Cross-family features such as Embedded Diagrams and Grid Layout are tracked
separately from individual diagram families once the shared parser/model layer
exists.

## Examples and tests

- `vault_test/Notes/Галерея Mermaid.md` — visual gallery for every currently
  supported family; `every_mermaid_block_in_the_gallery_draws_a_clean_diagram`
  and `the_gallery_covers_every_supported_mermaid_family` guard it.
- `vault_test/Notes/Mermaid — новые семейства.md` — historical pointer note:
  every official family from the list has a shared Next implementation and an
  example in the main gallery (Swimlanes, TreeView, Use Case, Ishikawa, Venn,
  Wardley, Cynefin, Railroad, Agentflow, Event Modeling, JSON and YAML now live
  in the main gallery too).
- `aquilum-app/native/testdata/mermaid-official.md` — 40 official-style
  fixtures covering every supported family (C4 has Context, Container,
  Component, Dynamic and Deployment). Each block records its family, source page
  and `%% expect:` labels;
  `official_mermaid_fixtures_render_expected_composition` asserts real-font
  labels and shape paths for every fixture, and the Next test covers every
  Flowchart/Swimlanes/TreeView/Use Case/Ishikawa/Venn/Wardley/Cynefin/
  Railroad/Agentflow/Event Modeling/JSON/YAML/Timeline/Packet/Quadrant/Radar/
  Treemap/User Journey/Requirement/Pie/Kanban/XY Chart/Gantt/Sankey/GitGraph/
  Block/Architecture/C4/Mindmap/Class/State/Entity Relationship/Sequence/
  ZenUML official fixture.
- `aquilum-app/native/testdata/mermaid-cases.md` and `mermaid-figma.md` —
  regression corpus for parsing/layout edge cases.
- Unit tests live beside each renderer in
  `aquilum-app/native/src/ui/editor/embed/mermaid/**` and in
  `aquilum-app/export` for exported SVG/DOCX.
- Visual snapshots: the ignored `mermaid_snapshots` utility
  (`app/tests/snapshots.rs`) renders the gallery and regression corpus through
  the single Next engine into PNGs:

  ```bash
  AQ_OUT=../screenshots/mermaid-compare \
    cargo test -p aquilum-native --lib mermaid_snapshots -- --ignored --nocapture
  ```

  `AQ_ONLY` selects snapshot numbers (comma-separated) and `AQ_WIDTH` overrides
  the window width. Screenshots stay local (git-ignored) and should be
  regenerated after visual Mermaid changes. The old Classic/Next comparison
  utility was removed together with the Classic backend.

## Update routine

When Mermaid publishes new syntax or a new family:

1. Compare the official sidebar/pages with the matrix above.
2. Add or update an example in `testdata/mermaid-official.md` with `%% family:`
   / `%% expect:` metadata and in the gallery or new-families note first.
3. Add a focused failing test for the new construct or family.
4. Implement or extend the adapter in the native renderer and, when the
   diagram is exported, in `milly-export`.
5. Run `cargo test -p aquilum-native --lib ui::editor::embed::mermaid`, the
   real-font/gallery checks, `cargo test -p milly-export`, `milly-cli i18n
   check`, and visual regression for changed reference screens.
6. Record the new target documentation version and date at the top of this
   file.

## Engine architecture (Next only)

Every Mermaid family now runs through one pipeline: `milly-mermaid` parses the
source into a neutral `Scene`, shared layout code computes geometry, SVG/export
consumes the same layout and theme, and the native Next painter draws on the
Milly Canvas with shared tokens. The former Classic backend, the Classic/Next
setting, the fallback card, the unused legacy renderers/helpers and the
Classic/Next comparison utility were removed on 2026-12-30. Settings → Mermaid
now contains only the appearance presets; an old `mermaidEngine` config key is
ignored on load. Unknown or invalid syntax stays a plain code block, and
narrow screens still rewrite horizontal Flowchart LR/RL directions to TD.

## Next stabilization audit

- **Direct coverage guardrail:** `next_engine_directly_handles_every_parsed_gallery_official_and_corpus_block`
  runs `milly-mermaid` parse and the native Next renderer over every gallery,
  official fixture and regression-corpus block. Every parsed block must render
  directly; blocks that do not parse must stay plain code blocks. The corpus
  keeps more than 50 parsed blocks and fewer than 20 intentionally
  invalid/unsupported blocks.
- **Export parity guardrail:** `next_mermaid_svg_covers_every_migrated_gallery_and_official_block`
  checks that every parsed gallery/official block also exports a valid SVG from
  the shared model, not only hand-picked examples. `milly-export` no longer
  depends on the legacy renderer and always uses the shared model.
- **Family coverage:** Next owns Flowchart/Graph, Swimlanes, TreeView, Use
  Case, Ishikawa, Venn, Wardley, Cynefin, Railroad, Agentflow, Event Modeling,
  JSON/YAML, Timeline, Packet, Quadrant, Radar, Treemap, User Journey,
  Requirement, Pie, Kanban, XY Chart, Gantt, Sankey, GitGraph, Block,
  Architecture, C4, Mindmap, Class, State, Entity Relationship, Sequence and
  ZenUML. Every family is migrated to Next end-to-end.
- **Model consolidation (Wave 0b):** family-specific payloads live in
  `Scene::model: Option<FamilyModel>` and `Layout::model: Option<FamilyLayout>`
  so each family adds one enum variant; parser/layout/SVG/native dispatch
  matches the enum and shared flowchart-like scenes stay `model: None`.
- **Semantic audit (Wave 0a):** [`MERMAID-SEMANTICS.md`](MERMAID-SEMANTICS.md)
  tracks the meaning-first audit of all families against mermaid.ai, including
  fixed semantic bugs with regression tests. No open visual semantic gaps
  remain: the built-in glyph registry resolves pack prefixes, style suffixes
  and semantic name segments (unknown names use the same graceful fallback as
  Mermaid without a registered pack), and Agentflow non-visual metadata is
  preserved for consumers like Mermaid; see
  [`MERMAID-SEMANTICS.md`](MERMAID-SEMANTICS.md).

## Source-line inspector (2027-01-02)

Flowchart/Graph (and swimlanes sharing the same parser), Sequence, Kanban,
Mindmap, Class, State, ER, Requirement, C4, Usecase, Packet, Quadrant, Radar,
Timeline, Journey, Treemap, Architecture, GitGraph, Gantt, EventModeling,
Sankey, Venn, Fishbone, Cynefin, Pie, Wardley, Block, TreeView, Railroad,
XYChart, Data, Agentflow and ZenUML now keep a `milly_mermaid::SourceMap`.

- **Flowchart/Graph/Swimlanes:** node declarations/first mentions, edge lines
  in scene order, and subgraph opening/closing lines.
- **Sequence:** participant declaration/first mention lines by id, message
  lines (aligned with layout messages, including label hit boxes), note lines,
  box lines, frame lines with clickable divider tabs, and activation bars whose
  activating and deactivating lines both map to the bar.
- **Kanban:** column lines and per-column card lines.
- **Mindmap:** node lines in document order and parent-child edge lines in
  child order.
- **Class:** class declaration/first mention lines, relation lines, and member
  lines (members highlight their owning class).
- **State:** state declaration/first mention lines, transition lines, note
  lines and composite-state opening/closing lines.
- **ER:** entity declaration/first mention lines, relationship lines, and
  attribute lines (attributes highlight their owning entity).
- **Requirement:** requirement/element block declaration lines, field lines
  (fields highlight their owning block) and relation lines.
- **C4:** element lines, boundary opening/closing lines and relationship lines.
- **Usecase:** actor/declaration/note lines, system-boundary opening/closing
  lines and relation lines (multi-line logical lines map to their first line).
- **Packet:** field definition lines (each rendered cell maps through its field
  index).
- **Quadrant:** data point lines.
- **Radar:** curve definition lines.
- **Timeline:** section lines and period/event card lines.
- **Journey:** section lines and step card lines.
- **Treemap:** item lines (each rendered cell maps through its item index).
- **Architecture:** group and service/junction declaration lines and routed
  edge lines.
- **GitGraph:** commit/merge/cherry-pick lines, plus branch creation lines.
- **Gantt:** section lines, task bar lines and vertical marker lines.
- **EventModeling:** frame lines (rendered cards map through `frame_index`).
- **Sankey:** node first-mention lines and link lines (links keep their model
  index through layout reordering). Cycle links are excluded from longest-path
  layering after a DFS back-edge pass, so mutual links no longer collapse into
  one column; adjacent ribbons get a hairline inset so same-colour bands stay
  visually distinct.
- **Venn:** set/circle lines by id and each label/text item line in layout
  order.
- **Fishbone (Ishikawa):** event line and cause-tree row lines in preorder.
- **Cynefin:** item lines in domain layout order (confusion overflow maps its
  "+N more" row to the last hidden line) and transition lines.
- **Pie:** slice lines; wedge polygons use the shared `SourceShape::Poly`
  highlight (including donut holes) and accurate point-in-polygon hit testing.
- **Wardley:** anchor/component node lines (pipeline children map through the
  parent node line) and link lines.
- **Block:** leaf/group declaration lines (all tokens on the same source line
  share it) and link lines.
- **TreeView:** row lines in layout order (both indentation and box-drawing
  forms).
- **Railroad:** rule first lines, mapped to each rendered rule box (or rule
  label when a rule has no boxes).
- **XYChart:** bar/line series lines, mapped through each rendered bar/line's
  model series index.
- **Data:** every rendered card and row maps through its JSON/YAML path (keys
  and array indices); inline/anchor copies fall back to the nearest ancestor
  line.
- **Agentflow:** flow/connector/node declaration and first-mention lines,
  metadata-only updates, and edge lines (kept aligned when collapsed groups
  remap and dedupe edges).
- **ZenUML:** script lines translated through the synthetic sequence model:
  participant, message/result and frame start/divider lines.
- **Caret -> diagram:** while a Mermaid fence is open for editing and the
  caret is on a body line, the unframed preview under the source highlights
  every element owned by that line with a soft `bg_accent_subtle` fill and
  `border_accent_subtle` hairline. Chains create one region per edge on the
  same line.
- **Diagram -> source:** hovering a painted element shows a tooltip with the
  Mermaid-local line number and source text and highlights the corresponding
  diagram element with `selection_bg`, a `border_accent` hairline and a
  `border_focus_ring` halo (all colours, radii, widths and hit tolerances come
  from `ui::tokens`); clicking moves the caret to that source line and opens
  the fence if it was folded. Nodes/cards/notes win over edges and groups;
  edges use a `GAP_LG` polyline tolerance and round caps/joins.
- **Settings:** Settings → Mermaid → "Highlight source on hover"
  (`editor.mermaidHoverHighlight`, default on) enables/disables the diagram
  hover highlight, tooltip and pointer hand; clicking a diagram element still
  jumps to its source line. The caret → diagram active-line highlight stays on.
- **Constraints:** highlight is paint-time only (cached `Drawing` geometry is
  rebuilt only when the source or width changes); print/export passes no active
  line; unsupported constructs simply have no regions.
