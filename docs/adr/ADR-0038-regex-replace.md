# ADR-0038: Regex replacement in Replace in folder

**Статус:** Принято
**Дата:** 15 декабря 2026
**Автор:** Пользователь + агент

## Контекст

Replace in folder (`Ctrl+H`) already previews literal, case-insensitive matches
and rewrites them atomically through the file gate. The vault search now has a
regex mode (ADR-0037), so users expect the same syntax in replacement.
Replacement also needs capture groups and must preserve the existing undo
behavior for the open note.

## Решение

- The Replace in folder find field has a `Regex` toggle. It uses the same
  compiled pattern defaults as vault search: case-insensitive and multiline,
  with inline flags taking precedence.
- Preview counts regex matches per note. An invalid pattern clears the preview
  and shows the dedicated invalid-regex state.
- The replacement field expands Rust regex capture syntax (`$1`, `${name}` and
  `$$` for a literal dollar sign) through the match captures.
- Non-active notes are rewritten through the file gate with the original text
  journaled for undo. The open note is rewritten through the editor as one
  undo step, matching the literal replace flow.
- Matches whose expanded replacement is identical to the matched text are not
  emitted as edits.

## Границы

- No regex in the in-note find bar (`Ctrl+F`) and no changes to the search API
  or MCP results.
- The open note uses its current editor content, exactly like literal
  replacement; other notes use their file text.
- `.gitignore` filtering is still not part of folder replacement.

## Последствия

The search and replace dialogs now share one regex compilation path and one set
of flags. A user can preview, replace with groups and undo the result through
the existing editor/file history.

## Связанные документы

- [ADR-0037](ADR-0037-regex-search.md) — regex search mode and pattern defaults.

## Обновление (15 декабря 2026)

Regex in the in-note find bar is added by [ADR-0039](ADR-0039-regex-find.md);
the boundary about in-note regex is historical for this feature.
