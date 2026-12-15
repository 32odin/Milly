# ADR-0036: Inline tags in the Tags panel

**Статус:** Принято
**Дата:** 15 декабря 2026
**Автор:** Пользователь + агент

## Контекст

ADR-0015 added the Tags panel with frontmatter tags only. Inline `#tags` were
left out because their scanner lived inside the editor UI and was not shared.
The tag menu also matched notes through the same frontmatter-only helper.

## Решение

- Add a shared scanner in `milly-content::tags`. It returns byte ranges of
  inline tags, requires whitespace (or the start of the text) before `#`, and
  accepts Unicode letters, digits, `_`, `-` and `/`. Code blocks, inline code,
  math, links, images, raw HTML markup and Obsidian `%%` comments are skipped.
- The editor reuses this scanner instead of keeping a private copy.
- `links::tags::of` merges frontmatter and inline tags and deduplicates them
  case-insensitively per note. The Tags panel reads note bodies and continues
  counting distinct notes; the first encountered spelling stays visible.
- `links::tags::matches` uses the same merged set, so clicking a tag opens the
  same notes whether the tag came from frontmatter or the body.
- YAML frontmatter is stripped from the note body before inline scanning.

## Границы

- Inline tags are not added to the search index, Dataview fields or tag pages.
- The panel still scans when opened or refreshed; a per-file cache is later.
- Unsaved body edits become visible in the panel after the note is saved.
- No `api/` contract or `API_VERSION` changes.

## Последствия

The Tags panel and the tag menu now agree on inline tags, and the editor and
panel share one syntax instead of drifting apart.

## Связанные документы

- [ADR-0015](ADR-0015-tags-panel.md) — базовое решение Tags panel.
