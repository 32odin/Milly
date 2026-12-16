# ADR-0043: Cancellable subscriptions (API v8)

**Status:** Implemented
**Date:** 2026-12-16

## Context

Every plugin registrar returned an opaque `Subscription(u64)` token, but kernel
registries did not store the token next to their entries. The token was plain
data with no drop hook, so keeping or dropping it had no effect and a plugin
could not release a command, event handler, setting, view, renderer, base view
or speech observer without rebuilding the whole host. ADR-0025 explicitly left
a cancellable `Subscription` as a follow-up.

## Decision

- Keep `Subscription` as an opaque `Clone + Copy` token (no drop hook). Tokens
  are scoped to the registrar that issued them.
- Add a default method to every subscription-returning registrar trait:
  `fn cancel(&mut self, subscription: Subscription) -> bool { false }`.
  Defaults keep third-party host implementations and existing plugins source
  compatible.
- Kernel registries now store the issued token with each registration and
  implement `cancel`, removing exactly the matching entry and returning `true`
  only on the first successful cancellation:
  - commands remove the keyed command entry;
  - events remove a handler or action subscription (taking/restoring action
    handlers preserves their tokens);
  - settings remove the spec, value and validation error and its saved value;
  - views remove a view or a view-hit handler;
  - base views remove the view type;
  - block renderers remove the language entry;
  - speech removes the observer.
- Re-registering a keyed registration (command id, setting key, view id,
  renderer language, base view kind) issues a new token; the old token no
  longer cancels the replacement.
- `API_VERSION` bumps to 8 for the additive trait methods. Older manifests keep
  loading because `Manifest::check` accepts `api_version <= API_VERSION`.

## Consequences

- Plugins and host code can cancel individual registrations and register
  temporary commands/views/renderers.
- Each registry owns its token table; cross-registrar cancellation returns false.
- Lua registration contexts are unchanged; host tests cover cancellation per
  registry.

## Related

- ADR-0025 (render context and typed ids)
- ADR-0042 (render context wrapper, API v7)
