# How Bases work in Milly (v1.1)

This is the reference for the current `milly.bases` plugin (ADR-0010/0011) and
the baseline that ADR-0023 extends with plugin-provided views.

## Where a base can live

- A standalone `<name>.base` file in the vault. The file tree opens it as a
  plugin view (not a text tab); switching the view type rewrites the YAML in
  place while preserving comments, unknown keys and field order.
- A fenced block in a note:

````md
```base
filters: 'file.hasTag("book")'
formulas:
  value: price * quantity
properties:
  file.name: {}
  author: {}
  rating: {}
  formula.value: {}
views:
  - type: table
    order: [file.name, author, rating, formula.value]
    sort:
      - property: rating
        direction: desc
    limit: 20
```
````

Both forms contain the same YAML document and are rendered by the same plugin.

## What the YAML means

```yaml
filters: 'file.hasTag("book") and rating >= 4'
formulas:
  value: price * quantity
  label: 'if(rating >= 4, "good", "low")'
properties:
  file.name: {}
  author: {}
  rating: {}
  formula.value: {}
views:
  - type: table
    order: [file.name, author, rating, formula.value]
    sort:
      - property: formula.value
        direction: desc
    groupBy:
      property: rating
      direction: ASC
    summaries:
      rating: Average
      formula.value: Sum
    limit: 20
```

- `filters` is either an expression string, an array (implicit AND) or an object
  with `and` / `or` / `not`. Supported predicates include `file.hasTag`,
  `file.inFolder`, `file.hasLink`, comparisons, `contains`, `startsWith` and
  `endsWith`, plus formulas (`formula.value > 10`).
- `formulas` maps a formula name to a string expression. Formula columns are
  addressed as `formula.<name>` in `order`, `sort`, `summaries`, `groupBy` and
  filters. Formulas may reference note fields (`price` or `note.price`), file
  helpers (`file.name`, `file.path`, `file.folder`, `file.tags`) and other
  formulas (`formula.<name>`). Syntax errors and unknown `formula.<name>`
  references are reported as readable error scenes; reference cycles resolve
  to an empty value instead of hanging.
- `views` is a list. Milly selects the first view: `table` (or no `type`) is
  the built-in table, `list` is the built-in list of notes with their property
  values, and any other `type` is dispatched to a plugin-provided base view.
- `order` is the explicit column order. Without it, `properties` keys are used;
  without both, `file.name` comes first and every frontmatter key found in the
  filtered notes follows.
- `sort` accepts `property` strings or `{ property, direction }` objects;
  `direction` is `asc` (default) or `desc`. Sorting works on formula columns.
- `groupBy` is placed in the view and accepts either
  `{ property, direction }` (`asc` default, `desc` supported) or a plain
  property name string. Groups are ordered by value; rows inside each group keep
  the view's `sort` order, and blank/missing keys form a `No value` group that
  stays last.
- `summaries` maps a column to a summary name. It is accepted at the top level
  or inside the first view; a view-level entry overrides the top-level entry
  for the same column. Supported names (case-insensitive): `sum`, `avg` /
  `average` / `mean`, `min`, `max`, `count`. Unknown summaries fail with a
  clear error.
- `limit` trims the rows after filtering and sorting (before grouping).
- Values come from the shared note index (`NoteEntry` / `NoteField`):
  text, number, boolean and list fields, plus `file.name`, path helpers and
  evaluated formulas.

## Formula expressions

Formulas and filters share one expression language:

- Logic and comparisons: `and`, `or`, `not`, `=`, `==`, `!=`, `>`, `>=`, `<`,
  `<=`, parentheses.
- Arithmetic: `+`, `-`, `*`, `/`, `%`, unary minus and parentheses. Division
  or remainder by zero resolves to an empty value. `+` also concatenates
  strings and shifts ISO dates by a number of days; subtracting two ISO dates
  returns the number of days between them.
- Strings and lists: `lower` / `lowercase`, `upper` / `uppercase`, `trim`,
  `replace`, `concat`, `join`, `length` / `len`, `slice`, `contains`,
  `startsWith`, `endsWith`, `number`, `string`.
- Conditionals: `if(condition, then, else)` (the unused branch is not
  evaluated).
- Dates: `date("YYYY-MM-DD")`, `date(year, month, day)`, `today()`, `now()`,
  `format(date, pattern)`, `year`, `month`, `day`. Dates are ISO
  `YYYY-MM-DD` values; `format` accepts `YYYY`/`yyyy`, `MM`/`M`, `DD`/`dd`/`D`/`d`
  tokens (`format(date, "YYYY/MM/DD")`), and date comparisons/sorting work in
  chronological order.

## How it is rendered

- The plugin receives the notes of the active scope through
  `RenderRequest::notes`; this requires the `vault_read` permission in the
  manifest.
- It returns a neutral `Scene`, painted by the host; the plugin never touches
  Masonry/vello.
- Text is measured through `RenderRequest::measure`, and colours come from the
  active theme tokens, so a base follows light/dark/night and the accent
  colour. Built-in table/list layouts fit `RenderRequest::width`: column widths
  share the available width, headers/cells/summaries ellipsize by measured
  text width with `…`, and list cards/headings wrap within the same width so
  narrow compact screens do not force the host to shrink the whole scene.
  The `Table` / `List` switcher pill height follows the measured label line
  and centers its text vertically.
- Table group headings use the `accent` token and span all columns; a plain
  property group shows `property: value (count)`, while a `formula.*` group
  omits the internal formula key and shows `value (count)`. Summary
  rows are rendered at the bottom of each group (or at the bottom of an
  ungrouped table) with labels such as `Sum: 15`, `Avg: 4`, `Min: 3`,
  `Max: 5`, `Count: 3`. `count` counts non-empty values; numeric summaries use
  numeric values, `min`/`max` fall back to text/date order, and missing numeric
  values display `—`. List view shows group headings and summary lines too.
- A malformed YAML document, malformed view shape, invalid filter/formula
  expression, unsupported summary or invalid `groupBy` renders a readable error
  scene (`Invalid YAML: …`, `Invalid formula …`, etc.) instead of crashing the
  note or silently losing the block.
- Table and list rows expose hit regions: clicking a note/cell opens that note
  and switches the right panel to the existing **Properties** panel, where
  frontmatter values are edited through the usual mechanism. Formula cells use
  the same `property:<note>:formula.<name>` hit.
- The bottom **Table / List** switcher rewrites a standalone `.base` file; the
  commands `Bases: switch the base block to table view` and `Bases: switch the
  base block to list view` rewrite the first fenced `base` block in the active
  note. Both paths preserve unknown keys, comments, key order and line endings.

## Lossless YAML editing

`milly_plugin_bases::write_base` and `write_fence` apply a `BasePatch`
(`filter`, `view`, `order`, `sort`, `limit`, `clear_limit`) with targeted
line edits rather than re-serializing the whole document. A default patch
round-trips an existing Obsidian `.base` byte-for-byte; edits only touch the
requested known keys and keep unknown keys/comments (including inline
comments) intact. Formula expressions and YAML structure are validated after
an edit, so a write cannot leave an unreadable document behind.

## Plugin view types (v1)

`views[].type` is not limited to `table`. A plugin can register a base view:

```yaml
views:
  - type: hello
```

- The built-in `milly.bases` plugin parses the YAML and dispatches the selected
  type through `BaseViewRegistrar` / `BaseViewLookup`.
- A plugin view receives the raw YAML, notes, width, font size, text measure and
  the active plugin ids, and returns a neutral `Scene`.
- `table` (or no `type`) stays the built-in fallback.
- An unknown type draws an explicit "Base view `x` is not available" notice.
- `plugins/hello` registers a tiny `hello` view as a working example.

## Dependencies (v1)

A base may declare plugins it needs:

```yaml
requires:
  - milly.dataview
  - id: milly.calendar
    version: ">=0.2,<0.3"
```

The renderer checks `requires` against the plugins active in the current vault
and their manifest versions (ADR-0041). If a plugin is missing, has an
incompatible version, or the constraint is invalid, it draws an explicit
"Base requires …" notice instead of a table that might look different from the
author's intent. Supported constraints are comma-separated comparators (`>=`,
`>`, `<=`, `<`, `=`, `==`, `^`, `~`), a bare exact version, or `*`; missing
version components are zero (`0.2` equals `0.2.0`). A vault's
`.milly/plugins.lock` reports drift against the active `(id, version)` pairs.

## Current limits

- The built-in renderers are table and list. Cards, kanban, calendars,
  timelines and maps must arrive as plugin view types; only the small `hello`
  demo exists.
- Formulas cover the core arithmetic/string/ISO-date subset listed above, not
  the complete Obsidian formula function set (regex, `file.content`, link
  helpers and list transforms are not implemented yet).
- Per-view property formatting (`displayName`, column widths) and inline cell
  editors are not implemented yet; cells open the Properties panel.
- Editing `.base` metadata is limited to the first view's
  type/order/sort/limit and the top-level filter through `BasePatch`;
  formulas/summaries/groupBy are parsed and rendered but edited by hand in
  YAML.

## Uniform output across devices

For the same result on every device, the following must match:

1. the `.base` YAML,
2. the active `milly.bases`/view plugin version (pinned in `.milly/plugins.lock`),
3. the vault theme (`.milly/vault.toml` or a custom vault theme),
4. the font used for table measurement (bundled base font by default).

If a required plugin or version is missing, ADR-0023 requires an explicit
message instead of silently rendering a different table.

## Related

- [ADR-0023](adr/ADR-0023-base-views.md) — base view plugins and dependencies.
- [ADR-0022](adr/ADR-0022-vault-profile.md) — per-vault theme/plugin profile.
- [ADR-0010](adr/ADR-0010-vault-query-and-bases.md) and
  [ADR-0011](adr/ADR-0011-typed-properties-dataview-base.md) — data and types.
