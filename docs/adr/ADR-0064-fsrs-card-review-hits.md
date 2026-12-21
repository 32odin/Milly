# ADR-0064: FSRS card review hits (API v13)

**Status:** Implemented
**Date:** 2026-12-21

## Context

E7 (`FSRS` cards from Markdown) needs flashcards that stay ordinary Markdown
notes, a review queue with daily limits and statistics, and a way for a
fenced block to record a grade (`Again`/`Hard`/`Good`/`Easy`) without granting
Lua packs arbitrary file write access. API v12 hits covered Inbox triage
(`move:`, `tag:`, `new:`, `undo:inbox`) but not scheduling metadata.

## Decision

- `API_VERSION` becomes **13**. Older manifests (`api_version <= 13`) keep
  loading.
- `aquilum-core::fsrs` owns the pure scheduler and note update:
  - FSRS-4.5 default weights with retrievability, initial/next difficulty,
    recall/forget stability, target retention 0.9, interval clamp `1..=3650`
    days and local `YYYY-MM-DD` date arithmetic;
  - card metadata lives in normal frontmatter fields: `fsrs: true` (or
    `card`/`type: card`/`deck`), `deck`, `front`, `back`, `due`, `state`,
    `stability`, `difficulty`, `reps`, `lapses`, `last_review`;
  - `schedule(card, rating, today)` returns the next `Card`;
    `review_document(text, rating, today)` rewrites only the scheduling fields
    in place, preserving body text, comments and other fields.
- Fenced-block hit ids gain `review:<vault-relative-path>|<again|hard|good|easy|1..4>`;
  `undo:fsrs` (plus `undo:files`) reuses the shared file-undo action.
- Native maps the hit to editor request `CardReview`, reads the card (active
  editor text or disk), computes the schedule for local today, replaces the
  note through `change_note`/the file gate, records a `Replaced` undo step and
  invalidates block scenes. Invalid ratings/paths and non-card notes are
  rejected with a notice.
- The external `milly-extras` pack `fsrs.panel` (`fsrs`/`cards`/`flashcards`
  fences) renders the due queue, deck/tag/search/limit/new-limit/answer/undo
  directives, daily reviewed count and grade chips; it needs only
  `vault_read`. Review history/cache stays in each card's Markdown frontmatter
  (portable, no external database or network).

## Consequences

- Flashcards remain plain `.md` files that sync with the vault; schedule
  fields are readable/editable by users and testable without extra storage.
- Lua pack renders due cards using `ctx.notes` and `ctx.today`; clicking a
  grade updates the card through the host and the existing undo journal.
- Review logging/statistics beyond today's count and card fields can build on
  the same frontmatter contract later without a new storage API.

## Related

- ADR-0060 (task blocks and scene hits, API v9)
- ADR-0062 (local clock and note mtime, API v11)
- ADR-0063 (Inbox triage block actions, API v12)
- `docs/ROADMAP.md` §18.3 (E7), `docs/LUA-PLUGINS.md`, `docs/PLUGIN-UI.md`
- `milly-extras/plugins/fsrs.panel/README.md`
