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

Status legend: **yes** = rendered natively with a gallery example and tests;
**Next preview** = rendered by the Next engine with a gallery example and tests,
while Classic keeps the explicit fallback card until Next becomes the default;
**no** = known family from the official list, currently shows an explicit
“not supported yet” card instead of being silently dropped.

| Family | Official syntax | Milly status | Notes / tests |
| --- | --- | --- | --- |
| Flowchart / Graph | `flowchart.html` | yes | `flowchart.rs` normalizer + layout; gallery and corpus tests |
| Sequence | `sequenceDiagram.html` | Next preview | `sequenceDiagram`/`sequenceDiagram-v2` parser/model/layout/SVG: autonumber start/step, participant/actor declarations and aliases, implicit participants, participant boxes (color/title), solid/dotted arrow/open/cross messages with activation signs, explicit activate/deactivate, left/right/over notes, nested loop/alt/opt/par/critical/break/rect frames with dividers, titles/accessibility; shared sequence layout with message-aware column spacing, wrapped labels, frame tabs, activation bars, numbered badges and self-loops; native Next and export share layout; Classic keeps its legacy Sequence renderer |
| Class | `classDiagram.html` | Next preview | `classDiagram`/`classDiagram-v2` parser into shared graph: direction, class blocks/stereotypes, attribute/method sections, generics, inline/inferred classes, relation markers (`<|--`/`--|>`/`*--`/`o--`/`-->`/`..>`/`<--`/dotted/bidirectional), multiplicities with labels, classDef/cssClass/style token hues, titles; metadata-sized class cards and shared edges; native Next and export share layout; Classic keeps its legacy Class renderer; composition marker approximated as cross until dedicated diamond marker |
| State | `stateDiagram.html` | Next preview | `stateDiagram`/`stateDiagram-v2` parser/model over shared graph groups/edges: directions, state description/alias forms, nested composite `state X { ... }` groups, scope-local start/end pseudostates, choice/fork/join indicators, labelled transitions, attached left/right/over notes (invisible anchor edges), classDef/class/style token hues, titles; custom pseudostate/note/state sizing and native Next/SVG painters; shared layout and connector routing; Classic keeps its legacy State renderer |
| Entity Relationship | `entityRelationshipDiagram.html` | Next preview | `erDiagram` parser into shared graph: entities/attribute blocks with type/name/PK-FK keys and quoted comments, inline entities, identifying/non-identifying relations, quoted labels and crow's-foot cardinality tokens stored as edge metadata; metadata-driven entity cards (aligned type + attribute/key columns) and per-endpoint crow's-foot markers in native Next and export; Classic keeps its legacy ER renderer |
| Mindmap | `mindmap.html` | Next preview | `mindmap`/`mindmap-beta` parser/model/layout/SVG: indentation hierarchy, square/rounded/circle/bang/cloud/hexagon/default shapes, `<br>`/markdown-string labels, `::icon(...)`/`:::classes` (inline and following line), classDef/class token hues, nested `config.mindmap` (`colorBy` branch/depth, `padding`, `maxNodeWidth`); shared tidy tree layout with depth columns, wrapped lines, branch/depth hues and curved edges; native Next and export share the layout; Classic keeps its legacy Mindmap renderer |
| Pie Chart | `pie.html` | Next preview | `pie` parser/model/layout/SVG: title, `showData`, ordered positive slices (first duplicate wins, non-positive skipped), `textPosition`, `donutHole`, `legendPosition` (top/bottom/left/right/center), `highlightSlice`, token-hued clockwise slices with rounded percentage labels (under 1% hidden), donut total and positioned legends; native Next and export share the layout; Classic keeps its legacy Pie renderer |
| Gantt | `gantt.html` | Next preview | `gantt` parser/model/layout/SVG: frontmatter compact mode, title, dateFormat/axisFormat, tickInterval/weekday, excludes (weekends, named weekdays, specific dates) with working-day duration arithmetic and weekend config, sections, task ids, active/done/crit/milestone tags, explicit/after/sequential starts, date/duration/until ends, milestones, vertical markers; shared layout computes adaptive ticks/grid, excluded bands, compact lanes, colored bars/progress rings, diamonds and marker pills; native Next and export share the layout; Classic keeps its legacy Gantt renderer; today line not yet drawn |
| User Journey | `userJourney.html` | Next preview | `journey` parser/model/layout/SVG: title, sections as colored bands, tasks with clamped 1–5 scores and comma-separated actor lists, mood faces (success/warning/danger), score guides 5→1, stems, axis arrow and actor legend; native Next and export share the layout; Classic keeps its legacy Journey renderer |
| Quadrant Chart | `quadrantChart.html` | Next preview | `quadrantChart` parser/model/layout/SVG: title, x/y axis low/high labels, quadrant-1..4 text, clamped `[x,y]` points, direct/class point styles mapped to token hues and radii/strokes, `chartWidth`/`chartHeight`/`quadrantPadding`/`pointRadius`/`yAxisPosition` config; native Next and export consume the shared layout; Classic keeps its legacy Quadrant renderer |
| Radar | `radar.html` | Next preview | `radar`/`radar-beta` parser/model/layout/SVG: multiple axis/curve lines, positional and key-value curve values, min/max/ticks/graticule circle (default) or polygon, showLegend, rounded curves via shared closed-path helper, width/height/margins/axisLabelFactor/curveTension config; native Next and export consume the shared layout; Classic keeps its legacy Radar renderer |
| Sankey | `sankey.html` | Next preview | `sankey`/`sankey-beta` parser/model/layout/SVG: CSV quoting/doubled-quote/comma labels, positive finite flow validation (self/zero/negative skipped), nested `config.sankey` (`showValues`, width/height, `linkColor` source/target/gradient/CSS hex/rgb/named mapped to token hues, `nodeAlignment` justify/center/left/right, `labelStyle` legacy/outlined, `nodeWidth`/`nodePadding`, `nodeColors` token hues); shared layout columns/sinks, barycenter passes, proportional nodes, stacked curved bands and reserved labels; native Next and export share the layout; Classic keeps its legacy Sankey renderer |
| Packet | `packet.html` | Next preview | `packet`/`packet-beta` parser/model/layout/SVG: explicit `start-end`/single-bit ranges, `+count` auto ranges, title, `bitsPerRow`, `showBits` and `bitOrder: descending` mirroring with per-row bit labels; native Next and export consume the shared layout; Classic keeps its legacy Packet renderer |
| Treemap | `treemap.html` | Next preview | `treemap`/`treemap-beta` parser/model/layout/SVG: quoted parent/leaf hierarchy by indentation/tabs, `:::class` and `classDef` fill/stroke mapped to token hues, parent value summation, squarified layout proportional to values, class hue overrides, `padding`/`diagramPadding`/`showValues`/`valueFormat` (`,`/`$`/decimal/percent patterns)/`borderWidth`/font sizes/`nodeWidth`/`nodeHeight` config; shared native Next and export layout; Classic keeps its legacy Treemap renderer |
| Requirement | `requirementDiagram.html` | Next preview | `requirementDiagram` parser/model into shared graph nodes/edges: all SysML requirement types and elements, id/text/risk/verifymethod/type/docRef fields, `test_entity - satisfies -> req` and reversed `<-` relations, direction, classDef/class/::: /direct-style hues mapped to tokens, risk-coloured field, tokenized card nodes and shared graph layout/SVG; Classic keeps its legacy Requirement renderer |
| C4 | `c4.html` | Next preview | `C4Context`/`C4Container`/`C4Component`/`C4Dynamic`/`C4Deployment` parser into shared graph: Person/System/Container/Component (+Db/Queue/_Ext) stereotypes/name/tech/description, nested boundaries/deployment nodes, Rel/BiRel/Rel_Back/RelIndex with tech labels, UpdateElementStyle colors mapped to token hues, title/accessibility; metadata-sized C4 cards, hue roles, nested frames and shared edges in native Next and export; Classic keeps its legacy C4 renderer; UpdateRelStyle/UpdateLayoutConfig hints parsed but not applied |
| Architecture | `architecture.html` | Next preview | `architecture`/`architecture-beta` parser/model/layout/SVG: groups/services with vector icons, labels, `in` parents/nesting, junctions, side-anchored edges (`:L/:R/:T/:B`) with `{group}` anchors and arrowheads at either end, `align row/column` directives parsed, title/accessibility; shared side-guided grid layout, nested group frames and non-member push-out, orthogonal routed edges; native Next and export share the layout; Classic keeps its legacy Architecture renderer; align directives not used by layout |
| Block | `block.html` | Next preview | `block`/`block-beta` parser/model/layout/SVG: explicit `columns`, `:span` cells, leaf shapes/aliases, `space`, nested `block:id[...]` groups with inner columns, left/right/up/down block arrows, `-->`/`==>`/`---` labeled links, `classDef`/`class`/`style` token hue overrides, title; shared grid layout with nested group frames, fitted circle/diamond nodes and routed connectors; native Next and export share the layout; Classic keeps its legacy Block renderer |
| Kanban | `kanban.html` | Next preview | `kanban` parser/model/layout/SVG: id/bracket columns and cards, bare `[Title]` fallback ids, indentation nesting, `@{...}` ticket/assigned/priority metadata and extra keys, `ticketBaseUrl` config, wrapped task text, token-hued columns/headers/counts/cards/tag chips/priority bars; native Next and export share the layout; Classic keeps its legacy Kanban renderer |
| Timeline | `timeline.html` | Next preview | `timeline` parser/model/layout/SVG: directions LR/TD, title, sections with hue schemes, multiple events/continuation lines, `<br>` breaks and `disableMulticolor` config; native Next and export consume the shared timeline layout; Classic keeps its own legacy Timeline renderer |
| GitGraph | `gitgraph.html` | Next preview | `gitGraph` parser/model/layout/SVG: LR/TB/BT orientations, frontmatter `config.gitGraph` (`showBranches`, `showCommitLabel`, `mainBranchName`, `mainBranchOrder`, `parallelCommits`, `rotateCommitLabel`), title, branch order, checkout/switch, commit id/tag/type (NORMAL/REVERSE/HIGHLIGHT), merge id/tag/type with parent links, cherry-pick id/parent validation with source tag and dashed links; shared layout orders branch lanes, renders branch labels/guides, curved/straight edges, commit marks/labels/tag chips across orientations; native Next and export share the layout; Classic keeps its legacy GitGraph renderer; rotateCommitLabel parsed but labels render horizontally |
| XY Chart | `xyChart.html` | Next preview | `xychart`/`xychart-beta` parser/model/layout/SVG: vertical/horizontal orientation, title/showTitle, categorical or numeric-range x-axis, ranged or auto y-axis, named/unnamed bar and line series with per-point line labels and bar data labels, nested `config.xyChart`/`xAxis`/`yAxis` size, legend, axis and data-label options, `plotColorPalette` mapped to token hues; shared layout computes nice ticks, grid/axes/ticks, grouped bars, line points/areas, axis titles and legends; native Next and export share the layout; Classic keeps its legacy XY Chart renderer |
| ZenUML | `zenuml.html` | Next preview | `zenuml`/`zenuml-beta` parser translating `@Actor`/annotations, `@Starter`, method/assignment calls, returns, direct arrows, loops/conditions/try frames and groups into the shared Sequence model; renders through shared Sequence layout and native Next/SVG painters; Classic keeps its legacy ZenUML renderer |
| Agentflow | `agentflow.html`, `/agentflow/` | Next preview | `agentflow`/`agentflow-beta`; nested `flow…end` containers, `global` scope, collapsed containers, connectors, domain shape aliases (task/tool/input/decision/refdoc/action), sequence/reference/failure edges, YAML-ish `@{…}` single/multi-line metadata with prototype-key stripping, title/accessibility/config spacing; gallery and official fixture; Classic fallback card |
| Cynefin | `cynefin.html` | Next preview | `cynefin`/`cynefin-beta`; fixed Complex/Complicated/Clear/Chaotic/Confusion domains, item badges with confusion 3+overflow cap, labelled transitions (self-loops ignored), domain descriptions/practice subtitles, wavy/cliff boundaries, config size/padding/amplitude; gallery and official fixture; Classic fallback card |
| Event Modeling | `eventmodeling.html` | Next preview | `eventmodeling`/`eventmodeling-beta`; compact/relaxed `tf`/`timeframe`, `rf`/`resetframe`, UI/processor/command/readmodel/event kinds, namespace swimlanes, inline/data-block fields and `[[refs]]`, inferred timeline relations with reset breaks and explicit `->>` links, data blocks and accessibility/title; gallery and official fixture; Classic fallback card |
| Ishikawa | `ishikawa.html` | Next preview | `ishikawa`/`ishikawa-beta`; event/cause indentation tree, alternating fishbone bones, nested causes, SVG/native export; gallery and official fixture; Classic fallback card |
| JSON & YAML Beta | `json.html` | Next preview | `json`/`json-beta`/`yaml`/`yaml-beta`; strict JSON and indented YAML mappings/sequences/flow values, nested key-value cards with linked child records, `direction`, path `@{ view: collapsed/expanded }`, `json.collapseDepth`, `classDef`/`class`/`style` token hues, title/comments; gallery and official fixture; Classic fallback card |
| Railroad | `railroad.html` | Next preview | `railroad-ebnf`/`railroad-abnf`/`railroad-peg`/`railroad` (+ `-beta` aliases); EBNF W3C/ISO, ABNF, PEG and IR primitives; title/accessibility/comments, sequences/choices/optional/repetition/bounded repeats/predicates/special sequences; terminal/nonterminal/special boxes, branches, loops and start/end markers; gallery and official fixture; Classic fallback card |
| Swimlanes | `swimlanes.html` | Next preview | `swimlane`/`swimlane-beta`; Next lane layout, nested boxes, accessibility, first-lane rule; gallery and official fixture; Classic fallback card |
| TreeView | `treeView.html` | Next preview | `treeView`/`treeView-beta`; indentation and box-drawing, annotations (`icon`, `:::`/`highlight`, `##` description), `showIcons`, tree layout/connectors, gallery and official fixture; Classic fallback card |
| Use Case | `usecase.html` | Next preview | `usecase`/`usecase-beta`; actors/variants/business/stereotypes, use cases, system boundaries/package tabs, notes, JSON tables, associations/include/extend/generalization; gallery and official fixture; Classic fallback card |
| Venn | `venn.html` | Next preview | `venn`/`venn-beta`; sets/labels/sizes, nested `text` nodes, 2–3+ set overlaps, union region label placement, style parsing; gallery and official fixture; Classic fallback card |
| Wardley | `wardley.html` | Next preview | `wardley`/`wardley-beta`; anchors/components, visibility/evolution map, decorators/inertia, pipelines, dependency/flow links, evolution arrows, notes, numbered annotations, accelerators/deaccelerators, custom stages/size; gallery and official fixture; Classic fallback card |

Cross-family features such as Embedded Diagrams and Grid Layout are tracked
separately from individual diagram families once the shared parser/model layer
exists.

## Examples and tests

- `vault_test/Notes/Галерея Mermaid.md` — visual gallery for every currently
  supported family; `every_mermaid_block_in_the_gallery_draws_a_clean_diagram`
  and `the_gallery_covers_every_supported_mermaid_family` guard it.
- `vault_test/Notes/Mermaid — новые семейства.md` — historical pointer note:
  every official family from the list now has a Next implementation and an
  example in the main gallery (Swimlanes, TreeView, Use Case, Ishikawa, Venn,
  Wardley, Cynefin, Railroad, Agentflow, Event Modeling, JSON and YAML moved
  to the Next-preview gallery).
- `aquilum-app/native/testdata/mermaid-official.md` — 40 official-style
  fixtures covering all 23 supported families (C4 has Context, Container,
  Component, Dynamic and Deployment) plus the Next-preview Swimlanes, TreeView,
  Use Case, Ishikawa, Venn, Wardley, Cynefin, Railroad, Agentflow, Event
  Modeling, JSON, YAML, Timeline, Packet, Quadrant, Radar, Treemap, User
  Journey and Requirement families. Each block records its family, source page
  and `%% expect:` labels;
  `official_mermaid_fixtures_render_expected_composition` asserts real-font
  labels and shape paths for every fixture, and the Next test covers its
  migrated Flowchart/Swimlanes/TreeView/Use Case/Ishikawa/Venn/Wardley/Cynefin/
  Railroad/Agentflow/Event Modeling/JSON/YAML/Timeline/Packet/Quadrant/Radar/
  Treemap/User Journey/Requirement/Pie/Kanban/XY Chart/Gantt/Sankey/GitGraph/
  Block/Architecture/C4/Mindmap/Class/State/Entity Relationship/Sequence/
  ZenUML fixtures.
- `aquilum-app/native/testdata/mermaid-cases.md` and `mermaid-figma.md` —
  regression corpus for parsing/layout edge cases.
- Unit tests live beside each renderer in
  `aquilum-app/native/src/ui/editor/embed/mermaid/**` and in
  `aquilum-app/export` for exported SVG/DOCX.
- Visual Classic/Next comparison: the ignored
  `mermaid_engine_compare` utility (`app/tests/snapshots.rs`) renders the same
  notes with both engines and writes side-by-side PNGs plus an `index.html`:

  ```bash
  AQ_OUT=../screenshots/mermaid-compare \
    cargo test -p aquilum-native --lib mermaid_engine_compare -- --ignored --nocapture
  ```

  `AQ_ONLY=flowchart-decision,swimlane-handoffs,treeview-project,usecase-ordering,ishikawa-photo,venn-teams,wardley-tea,cynefin-incident,railroad-ebnf,agentflow-review,agentflow-coffee,event-modeling-flow,json-manifest,yaml-deploy,timeline-history,packet-bits,quadrant-campaigns,radar-restaurant,treemap-products,journey-working-day,requirement-sync,pie-work-split,kanban-board,xychart-sales,gantt-release,sankey-notes,gitgraph-flow,block-pipeline,architecture-cloud,c4-banking,mindmap-milly,class-shapes,state-lifecycle,er-notes,sequence-checkout,zenuml-save`
  selects cases,
  and `AQ_WIDTH`/`AQ_HEIGHT` override the window size. Each case links its
  official syntax page on mermaid.ai so the source/visual reference can be
  checked side by side. Screenshots stay local (git-ignored) and should be
  regenerated after visual Next changes.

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

## Direction: Classic and Next engines

The current renderer stays available as the **Classic** engine while a new
pure parser/model/layout layer is built beside it as **Next**. The pure
`milly-mermaid` crate now contains the first flowchart/graph parser, neutral
`Scene` model (frontmatter, titles, directives, nodes, shapes, edge chains and
labels, nested groups, classes, styles and `@{...}` metadata), layered layout
with group frames/routes/labels and SVG output. The native Next adapter paints
Flowchart and Swimlanes scenes on the shared Canvas, and HTML/DOCX export
consumes the same Next SVG for migrated families; other families still use
Classic until migrated. The boundary lives in `mermaid/engine.rs`
(`Engine::Classic` default, `Engine::Next` preview with Classic fallback,
unified `render`); Classic renders through `mermaid/classic.rs` unchanged. The
editor and HTML/DOCX export/CLI use the same selected engine and the same Next
model/scene. The engine selector lives in the built-in Settings → Mermaid
section, not in two competing plugins, with Classic as the default; Next falls
back to Classic for families that are not migrated yet, and Classic shows the
fallback card for Next-preview families such as Swimlanes. Next paints edges
and arrowheads from the same hue-ink/tip tokens as Classic, uses hue chips for
edge labels and bound-hue flowchart subgraph frames, draws swimlane bands as
neutral surface bands with a header divider, and shares the Mermaid spacing
tokens for node paddings, gaps and minimum widths; no hardcoded diagram colors.
Classic stays the default until Next passes the full gallery, official-example
fixtures and visual review.

## Next stabilization audit

The default-engine decision is tracked here while Next is stabilized:

- **Direct coverage guardrail:** `next_engine_directly_handles_every_migrated_gallery_official_and_corpus_block`
  runs `milly-mermaid` parse and the native Next adapter over every gallery,
  official fixture and regression-corpus block. Every block parsed by
  `milly_mermaid` must render through `next::render` directly (no silent
  Classic fallback), while Classic-only families must stay unclaimed by Next.
  Current corpus: 65+ Next-migrated blocks (including Wave 1 families) and
  20+ Classic-only/fallback blocks.
- **Export parity guardrail:** `next_mermaid_svg_covers_every_migrated_gallery_and_official_block`
  checks that every migrated gallery/official block also exports a valid Next
  SVG from the shared model, not only the hand-picked examples.
- **Family coverage:** Next owns Flowchart/Graph, Swimlanes, TreeView, Use
  Case, Ishikawa, Venn, Wardley, Cynefin, Railroad, Agentflow, Event Modeling,
  JSON/YAML, Timeline, Packet, Quadrant, Radar, Treemap, User Journey,
  Requirement, Pie, Kanban, XY Chart, Gantt, Sankey, GitGraph, Block and
  Architecture, C4, Mindmap, Class, State, Entity Relationship, Sequence and
  ZenUML (Waves 1–5) now have Next parsers and renderers; every family is
  migrated to Next end-to-end. Classic remains the default engine only until
  the final cutover removes the Classic setting/backend.
- **Model consolidation (Wave 0b):** family-specific payloads now live in
  `Scene::model: Option<FamilyModel>` and `Layout::model: Option<FamilyLayout>`
  instead of eight parallel optional fields, so the remaining 22 families add
  one enum variant each; parser/layout/SVG/native dispatch matches the enum and
  shared flowchart-like scenes stay `model: None`.
- **Semantic audit (Wave 0a):** [`MERMAID-SEMANTICS.md`](MERMAID-SEMANTICS.md)
  tracks the meaning-first audit of all 12 Next families against mermaid.ai,
  including fixed semantic bugs with regression tests and remaining open gaps.
- **Open checks before flipping the default:** full dark/light comparison
  review for every migrated family via `mermaid_engine_compare`, confirmation
  of the Classic-only fallback policy, then the settings default/i18n/test
  switch.
