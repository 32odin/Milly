# ADR-0021: Documents and the reader

**Status:** Accepted (v0 contract; native bridge and `books` plugin done)
**Date:** 2026-12-14

## Context

The native reader already opens EPUB/FB2/MOBI/AZW3/PDF and tracks reading
progress. Plugins had no way to tell what the reader shows or to ask the host to
open another document. Giving plugins the book parser or the `ReaderView` would
couple them to `native` and let them navigate behind the app's back.

## Decision (v0)

- `Host::documents() -> Option<&mut dyn DocumentApi>`.
- `DocumentInfo { path, title, format, pages, position }` describes the active
  tab, whether it is a note or a book. `path` is scope-relative with `/`
  separators; `format` is a lowercase extension; `position` is `0..=1`.
- `DocumentApi::active()` returns the current document.
- `DocumentApi::open(path)` queues a scope-relative document. The host resolves
  it after the command returns and ignores a missing path instead of failing the
  command.
- The kernel owns a `DocumentQueue`: it stores the active info and drains open
  requests. The native layer publishes the active tab before a command runs and
  applies queued opens through the normal `open_at` path afterwards.
- Reader state reports its progress fraction, so `position` follows the visible
  page even before the delayed position save.
- `plugins/books` is a normal compile-time plugin: `books.info` reports the
  active note/book, and `books.formats` lists the formats the native reader
  supports. It never parses a book or touches the reader.

## Deferred

- Document events (`Opened`, `Progress`, `Closed`) and subscriptions.
- Registering custom document formats/renderers from a plugin.
- Highlights/annotations, bookmarks inside a book, and a document outline API.
- Reader slots (`NoteHeader`/`Panel`) for plugin views and the speech capsule
  moving onto `Overlay` (the native capsule already covers the visual UX).

## Consequences

- Additive contract; `API_VERSION` stays `0`.
- The book parser and pagination remain native, so the hard engine is kept and
  plugins cannot corrupt reader state.
- A plugin can open a document only through the host, which keeps tab history,
  workspace switching and progress saving in one place.

## Related

- ADR-0013 (speech and books as plugins), ADR-0020 (view slots).
