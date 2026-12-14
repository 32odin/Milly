# ADR-0019: Editor range edit

**Status:** Accepted
**Date:** 2026-12-14

## Context

ADR-0014 added `EditorApi::insert_text`, which replaces the current selection. A
plugin that owns partial or streaming text (e.g. dictation) needs to replace a
known range, not just the selection.

## Decision

Add `EditorApi::replace_range(range: Range<usize>, text: &str)`.

- Offsets are UTF-8 byte positions; the host clamps them to the note length, so a
  stale or out-of-range value cannot panic the editor.
- Edits are queued and applied after the command returns, in queue order (like
  `insert_text`). The kernel's `EditorQueue` now stores `TextEdit` values
  (`Insert` or `Replace`) so order is preserved.
- Each applied range edit is undoable through the editor's normal history.

## Consequences

- A plugin can replace a range it owns; deciding who owns the partial text
  (native preview vs plugin) is deferred to the speech capsule work (ADR-0020).
- Additive change: `API_VERSION` stays `0`.

## Related

- ADR-0014 (editor API), ADR-0018 (speech events), ADR-0020 (view slots) — next.
