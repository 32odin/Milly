# Mermaid semantic audit

Wave 0a of the Mermaid Next stabilization: a meaning-first audit of every
family already handled by Next against the official documentation
(`mermaid.ai/open-source/syntax/**`, v13.0.0, checked 2026-12-30). The
reference for behaviour is the mermaid.ai documentation, not the Classic
renderer.

The audit looks for cases where a diagram renders cleanly but changes the
meaning: wrong endpoints/order/markers, lost values, wrong grouping, dropped
constructs, or syntax misread as a label/node. Each fixed finding has a
regression test in `milly-mermaid` and/or `milly-export`.

## Status by family

| Family | Audit result | Fixed in this pass | Open semantic gaps |
| --- | --- | --- | --- |
| GitGraph (Wave 2) | audited on arrival | Header LR/TB/BT orientations; frontmatter config main branch name/order, showBranches, showCommitLabel, parallelCommits, rotateCommitLabel; branches get appearance order, unordered branches precede ordered ones by value with main first unless mainBranchOrder changes it; commit/merge id/tag/type, merge two-parent links, cherry-pick requires existing source on another branch/current head and validates merge-parent id when needed, tagging by source id and dashed parent link; marks normal/reverse/highlight/merge/cherry; rotateCommitLabel parsed but labels render horizontally |
| Sankey (Wave 2) | audited on arrival | CSV rows keep quoted commas/doubled quotes and skip non-positive/self/3-column-invalid links; node flow is max(in,out) and band thickness is link flow at shared scale; default justify alignment forces sinks to last column, left/right/center use column depth; showValues omits flow numbers; linkColor honors source/target/gradient or maps hex/rgb/common named colors to token hues; labelStyle outlined adds backed labels and positions them by layer side; nodeColors map to token hues; cycles and zero flows stay finite |
| Gantt (Wave 2) | audited on arrival | `dateFormat` supports YYYY/YY/MM/M/DD/D/Q/HH/H/hh/h/mm/m/ss/s/S/SS/SSS/A and common literals; tasks parse active/done/crit/milestone/vert tags, optional id, explicit date or `after` multi-ref starts, explicit date/duration/`until` ends, sequential default starts from previous task end; durations ms/s/m/h/d/w/M/y (months=30d, years=365d approximation); `excludes weekends` (with `weekend friday`), named weekdays and specific dates extend working-day durations and shade bands; `tickInterval`/`weekday` and `axisFormat` drive ticks, `displayMode: compact` reuses lanes, milestones sit at span midpoint and vert markers do not take rows; today marker line not yet rendered |
| XY Chart (Wave 2) | audited on arrival | `xychart`/`xychart-beta` with optional `horizontal`/config orientation; title/titleVisibility, categorical or numeric-range x-axis, explicit or auto y-axis with nice ticks; bar/line series accept optional quoted names for legends, bar point labels ignored, line per-point quoted labels placed above points (vertical) or right of them (horizontal); grouped bars with emphasis, line area for first line, axis titles/labels/ticks/lines toggles and config sizes, `plotColorPalette` mapped to semantic token hues; `labelRotation` parsed but not yet applied; title uses the shared Milly heading recipe |
| Kanban (Wave 2) | audited on arrival | Columns and tasks accept `id[Title]`, bare `[Title]` and plain titles with stable fallback ids; indentation assigns tasks to columns; task `@{...}` metadata parses quoted/unquoted comma-separated pairs keeping ticket/assigned/priority and extra keys; priority `Very High`/`High`/`Low`/`Very Low` maps to 0–3 lit bars with danger for very high and warning otherwise; `ticketBaseUrl` stored from frontmatter config; long tasks wrap inside fixed columns |
| Pie (Wave 2) | audited on arrival | Slices stay in source order and run clockwise from 12 o'clock; positive values only (non-positive skipped, first duplicate label wins); percentage labels round to whole numbers and slices under 1% stay in the legend but are not drawn; `showData` adds raw values to the legend; `textPosition` 0..1 moves labels radially; `donutHole` 0..0.9 cuts a ring; `highlightSlice` pulls and outlines the matching slice; legend positions top/bottom/left/right/center supported |
| Requirement (Wave 1) | audited on arrival | All SysML requirement types and elements parse their id/text/risk/verifymethod/type/docRef fields; both `source - type -> dest` and reversed `dest <- type - source` become source→dest edges labelled `<type>`; quoted names/values, direction, classDef/class/`:::`/direct style hues and default class ordering preserved; risk field colour reflects low/medium/high |
| User Journey (Wave 1) | audited on arrival | Sections group following tasks into colored bands; tasks parse `name: score: actors`, scores clamp to 1–5 with invalid fallback 3, actor lists dedupe to a first-appearance legend with stable hues; high scores sit at the top of the 5→1 guide scale with success/warning/danger mood faces; all tasks/actors/guides rendered in native and SVG with shared tokens |
| Treemap (Wave 1) | audited on arrival | Quoted parent/leaf hierarchy by indentation/tabs; parent values sum descendant leaves; leaves and branches honour `:::class` and `classDef` fill/stroke mapped to token hues (direct class overrides default root hue); squarified areas proportional to values; `valueFormat` supports thousands separators, `$`, fixed decimals and percent; `showValues` hides values; padding/diagramPadding/borderWidth/font sizes/nodeWidth/nodeHeight config honored |
| Radar (Wave 1) | audited on arrival | Multiple axis/curve lines and comma-separated entries; positional and axis-keyed values resolve per axis id; curve labels/ids preserved; min/max scaling; ticks; graticule defaults to circle per docs (polygon opt-in), showLegend default true with token legend row; width/height/margins/axis label factor/tension config honored; rounded closed curve paths via shared path helper |
| Quadrant Chart (Wave 1) | audited on arrival | Axis low/high semantics preserved (`x-axis low --> high`, `y-axis bottom --> top`); quadrant-1..4 map to top-right/top-left/bottom-left/bottom-right; points clamp to 0..1 with y up; direct styles override class styles and hex colors map to semantic token hues; chart size/padding/radius/right-axis config honored; labels wrap and avoid overlap inside the plot |
| Packet (Wave 1) | audited on arrival | Explicit ranges and `+count` auto ranges keep bit positions; fields split at `bitsPerRow` with actual sub-ranges and shared hues; `showBits` default true; `bitOrder: descending` mirrors each row (incomplete rows padded left) with mirrored absolute bit labels; title/config parsed |
| Timeline (Wave 1) | audited on arrival | Periods keep event order and explicit `section` grouping; multiple events and continuation lines attach to the current period, `<br>` breaks preserved, LR/TD directions, sections drive shared tones and section chips/legend, `disableMulticolor` collapses to one scheme | None found |
| Flowchart / Graph | audited | Minimum link lengths from the official table (`--->`, `---->`, `===>`, `-..->`, `-.-`), pipe/inline labels after long links, tight circle/cross markers (`A---oB`, `A---xB`), `~~~` invisible links no longer draw, edge IDs no longer create bogus nodes (`A e1@--> B`, `e1@{ step: 1 }`), ellipse `(-text-)` / `{ shape: ellipse }`, `#quot;`/`#9829;` entity codes, circle/cross markers at link start | Extended named shape catalog beyond the core set falls back to rectangle; extra-dash min length is parsed but not enforced in ranking; subgraph direction, styles/classes/linkStyle and Markdown label formatting are not painted yet |
| Swimlanes | audited | Inherits the Flowchart link/shape fixes; verified first-lane ownership, empty-lane retention and duplicate-lane cleanup | Same Flowchart gaps remain |
| TreeView | audited | `filenameIcons` / `extensionIcons` / `defaultIconPack` resolve into item icons (`none` hides, explicit `icon()` overrides); verified indentation, box-drawing depth, annotations in any order and comments | Icon names are kept in the model but paint uses the generic icon badge (no icon-pack registry); layout-only config (`rowIndent`, `lineThickness`) is ignored |
| Use Case | audited | Multiline Markdown labels and multiline `@{…}` metadata are parsed as one statement; JSON tables apply last-value-wins with first source position and decode surrogate pairs; circle/cross markers at relationship start | Markdown markers render literally in plain labels; actor `awesome`/`icon` variants use simplified glyphs; style/class paint is not applied |
| Ishikawa | audited | None needed | None found in documented syntax |
| Venn | audited | None needed | None found in documented syntax |
| Wardley | audited | None needed for the audited constructs | Documented trend indicators (`Component -.- (x, y)`) are not parsed/rendered yet |
| Cynefin | audited | None needed | None found; `seed` is visually irrelevant because layout is deterministic |
| Railroad | audited | None needed | None found in documented EBNF/ABNF/PEG/IR syntax |
| Agentflow | audited | None needed | Non-visual metadata keys (`labelType`, `algorithm`, diagnostics) are preserved as metadata only |
| Event Modeling | audited | Inline/data-block fields split quote- and bracket-aware, preserving commas and nested `{…}` values; verified namespaces, swimlanes, reset breaks, explicit `->>` refs and out-of-order frame numbers | `layout: swimlane` frontmatter is parsed but the alternate swimlane-column layout is not implemented yet |
| JSON & YAML | audited | YAML literal/folded block scalars (`|`/`>`), JSON duplicate keys last-wins/first position, surrogate pairs, quoted paths `["key with spaces"]` for fold/style/class and commit order of root fold statements before JSON | YAML tags (`!!str`, `!custom`) and complex `?` keys are not rejected with an explicit syntax error; anchors/aliases are not resolved |

## Regression anchors

- `aquilum-app/mermaid/src/lib.rs`: parser/model tests for all fixed semantic
  cases above (links, edge IDs, ellipse/entities, Use Case multiline/JSON,
  TreeView icon config, YAML/JSON scalar/duplicate/paths, Event Modeling data).
- `aquilum-app/export/src/rich.rs`:
  `next_mermaid_svg_keeps_flowchart_link_and_shape_semantics` checks SVG
  ellipse, long-link label, `o--o` markers and absence of an invisible link
  path.
- `docs/MERMAID-COMPLIANCE.md` keeps the family matrix and syntax coverage;
  this file tracks the meaning parity work during the Next stabilization.
