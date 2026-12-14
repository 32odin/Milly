# ADR-0018: Speech events (observation only)

**Status:** Accepted
**Date:** 2026-12-14

## Context

`SpeechApi` (ADR-0017) let a plugin control dictation (toggle/pause/resume) and
read state, but not observe recognised text. Streaming partial/final results need
a stable contract before the UI (capsule) and the editor-range API land.

## Decision

Add a read-only event stream to `SpeechApi`:

- `SpeechEvent { text, is_final }` — one dictation update.
- `SpeechHandler = Box<dyn FnMut(&SpeechEvent) + Send>`.
- `SpeechApi::subscribe(handler) -> Subscription` — observation only.

The host (the native dictation pipeline) emits each `Update::Draft` /
`Update::Final` to subscribers; the plugin must not insert text, because the host
still applies the dictation to the editor. Inserting from a handler would
duplicate the text.

Delivery is synchronous on the host thread that emits, like `EventBus`. The
kernel keeps subscribers on a separate lock from the control state, so a handler
may call `active()` / `source()` without a deadlock.

## Consequences

- The speech plugin observes partial/final results and reports counts via a new
  `speech.stats` command; it never writes text, which demonstrates "sees events,
  no duplicate insertion".
- Streaming UI (the capsule) and plugin-owned partial text are deferred to
  ADR-0020 (view slots) and ADR-0019 (editor range edit).
- Additive change: `API_VERSION` stays `0`.

## Related

- ADR-0014 (editor API), ADR-0017 (speech controls).
- ADR-0019 (editor range edit), ADR-0020 (view slots) — next slices.
