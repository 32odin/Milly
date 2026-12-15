# ADR-0037: Regex search in the vault search dialog

**Статус:** Принято
**Дата:** 15 декабря 2026
**Автор:** Пользователь + агент

## Контекст

The vault search dialog (`Ctrl+O`) uses the Tantivy index and a word-query
grammar. The index does not support arbitrary regular expressions, and adding
them to the query language would change the search contract for every client.
Regex search needs different semantics: matching raw note text, reporting
matches that may be punctuation or markup, and returning an offset inside the
note.

## Решение

- The search field has a `Regex` toggle. The off state keeps the existing
  Tantivy search.
- In regex mode the app scans Markdown files in the current search scope in a
  background worker instead of using the index. It searches saved note text
  after YAML frontmatter, including Markdown syntax and code blocks.
- Matching is case-insensitive and multiline by default; inline regex flags such
  as `(?-i)` and `(?s)` override the defaults.
- Results are limited to 50, sorted by title and path, and carry a snippet and
  the UTF-16 offset of the first match. Opening a result reveals that offset.
- An invalid pattern is reported as a query error and shown as a dedicated
  error state in the dialog.
- The regex scan is independent of index status and can run while the index is
  still building.

## Границы

- No regex replacement in the folder replace dialog and no regex in the in-note
  find bar.
- No changes to the Tantivy schema, MCP search results or `api/`.
- The scan reads saved files; unsaved editor text is not included.

## Последствия

Regex mode is slower than the indexed search on large vaults, but it can be
cancelled and debounced without blocking the UI. A future content cache can
reuse the same scan path without changing the dialog contract.

## Связанные документы

- [ADR-0001](ADR-0001-architecture.md) — native search UI depends on core models
  and file helpers.

## Обновление (15 декабря 2026)

Regex replacement in the folder replace dialog is added by
[ADR-0038](ADR-0038-regex-replace.md). The boundary above about replacement is
historical for the search feature. In-note find regex is added by
[ADR-0039](ADR-0039-regex-find.md).
