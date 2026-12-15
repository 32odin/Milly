# ADR-0039: Regex in the in-note find bar

**Статус:** Принято
**Дата:** 15 декабря 2026
**Автор:** Пользователь + агент

## Контекст

The in-note find bar (`Ctrl+F`) uses a literal, case-insensitive matcher. Search
and Replace in folder now share regex mode, but the editor find bar still lacks
the toggle and capture-group replacement. Editor highlights need regex ranges
inside visible paragraphs and table cells, and the find counter needs a clear
invalid-pattern state.

## Решение

- The find bar has a `Regex` toggle beside the match counter. It uses the same
  compiled defaults as the other dialogs: case-insensitive, multiline, inline
  flags override the defaults.
- Regex matches drive the existing counter, stepping and highlighting. The
  find state keeps the compiled pattern so overlay ranges use the same engine.
- Replace active and Replace all expand capture groups (`$1`, `${name}`, `$$`)
  in one editor undo step.
- An invalid pattern clears matches and shows a short regex-error label in the
  counter.
- Regex compilation and match replacement helpers move to the shared
  `patterns` module used by search, folder replacement and the editor.

## Границы

- No changes to folder replacement or the vault search dialog beyond sharing the
  regex helpers.
- The find match list stays capped like the literal find (`FIND.limit`); Replace
  all uses all matches from the current text.
- No changes to the search API, MCP or `.gitignore` handling.

## Последствия

The three regex surfaces now share one default and one capture-expansion path.
The in-note bar stays small while keeping stepping, highlighting and undo
behavior consistent with literal find.

## Связанные документы

- [ADR-0037](ADR-0037-regex-search.md) — regex search mode and defaults.
- [ADR-0038](ADR-0038-regex-replace.md) — regex replacement in folder.
