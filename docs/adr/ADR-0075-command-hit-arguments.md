# ADR-0075: Command arguments from plugin scene hits (API v18)

**Status:** Implemented
**Date:** 2026-12-30

## Context

Plugin scenes can emit `command:<id>` hits, but a command id is fixed at
registration time. Plugins that offer many values (a symbols/emoji grid,
parameterized actions) had no way to pass which value the user clicked. The
workaround was registering one command per value, which floods the command
palette and manifest and still cannot accept arbitrary user-provided text.

## Decision

- `API_VERSION` becomes **18**. Older manifests still load.
- A scene hit may carry one argument after the command id:
  `command:<id>|<argument>`, for example `command:symbols.insert|😀`.
  Without `|` the command gets no argument, so existing hits keep working.
- `Host::command_argument() -> Option<&str>` exposes the argument while the
  command availability check and callback run. In Lua, `ctx.args.value` holds
  the string (or `nil` when there was no argument). The argument is cleared
  after the command completes, including failed availability checks and
  panics, so it never leaks into a later invocation.
- Native plugin views (modal views and plugin tabs) split `command:<id>|<arg>`
  and run the command through the existing permission/owner/feedback path.
  `insert`/`replace` results still require `vault_write`.
- The argument is plain UTF-8 text from the plugin's own scene; the hit does
  not grant extra permissions and still resolves only registered commands.

## Consequences

- A plugin can render an arbitrary catalogue (special symbols, emoji, custom
  user favorites) and use one `insert` command matching on `ctx.args.value`.
- Existing commands and Rust plugins compile unchanged because the new `Host`
  method has a default returning `None`.
- `CommandRun`/`CommandCheck` signatures stay unchanged; the host carries the
  argument out-of-band. Rust plugins that need it can read
  `host.command_argument()`.

## Related

- [ADR-0067](ADR-0067-plugin-tabs-and-omnibox.md) - plugin tabs and hits.
- `aquilum-app/api/src/lib.rs`, `aquilum-app/kernel/src/{lib,lua}.rs`,
  `aquilum-app/native/src/app/plugins.rs`,
  `docs/LUA-PLUGINS.md`, `docs/PLUGIN-UI.md`.
