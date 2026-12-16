# How Bases work in Milly (v1)

This is the reference for the current `milly.bases` plugin (ADR-0010/0011) and
the baseline that ADR-0023 extends with plugin-provided views.

## Where a base can live

- A standalone `<name>.base` file in the vault. The file tree opens it as a
  read-only plugin view, not as a text tab.
- A fenced block in a note:

````md
```base
filters: 'file.hasTag("book")'
views:
  - type: table
    order: [file.name, author, rating]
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
properties:
  file.name: {}
  author: {}
  rating: {}
views:
  - type: table
    order: [file.name, author, rating]
    sort:
      - property: rating
        direction: desc
    limit: 20
```

- `filters` is either an expression string, an array (implicit AND) or an object
  with `and` / `or` / `not`. Supported predicates include `file.hasTag`,
  `file.inFolder`, `file.hasLink`, comparisons, `contains`, `startsWith` and
  `endsWith`.
- `views` is a list. v1 selects the first view whose `type` is absent or
  `table`.
- `order` is the explicit column order. Without it, `properties` keys are used;
  without both, `file.name` comes first and every frontmatter key found in the
  filtered notes follows.
- `sort` accepts `property` strings or `{ property, direction }` objects;
  `direction` is `asc` (default) or `desc`.
- `limit` trims the rows after filtering and sorting.
- Values come from the shared note index (`NoteEntry` / `NoteField`):
  text, number, boolean and list fields, plus `file.name` and path helpers.

## How it is rendered

- The plugin receives the notes of the active scope through
  `RenderRequest::notes`; this requires the `vault_read` permission in the
  manifest.
- It returns a neutral `Scene` table. The host paints it; the plugin never
  touches Masonry/vello.
- Text is measured through `RenderRequest::measure`, and colours come from the
  active theme tokens, so a base follows light/dark/night and the accent colour.
- A malformed YAML document or an invalid filter leaves the source visible
  instead of crashing the note.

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

- The built-in renderer is still table only. Cards, kanban, calendars, timelines
  and maps must arrive as plugin view types; only the small `hello` demo exists.
- No formulas, summaries, grouping or per-view property formatting yet.
- `.base` files are read-only; Milly does not write Obsidian's Bases format.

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
