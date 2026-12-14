# Milly architecture (working map)

Milly is a fork of Aquilum reworked toward a modular core and a plugin platform.
This document records the intended boundaries and the current reality; ADRs hold
the decisions.

## Intended layers

```text
plugins/*  ──►  api  ◄──  kernel  ◄──  editor  ◄──  native
   │                         │
   └──────── only `api` ─────┘
```

- `api` — stable plugin contract (`Host`, commands, views, bases, documents,
  speech, editor, scene, manifest).
- `kernel` — headless registries: manifests, commands, events, settings, views,
  base views, renderers, documents, speech, Lua packs.
- `editor` — markdown document model and editor-facing logic (target crate; today
  much of it still lives in `native/src/ui/editor`).
- `native` — Masonry/vello UI, OS integration, file pickers, jobs.
- `core` — upstream Aquilum engine (files, search, history, merge, sync, MCP).
- `plugins/*` — compile-time plugins; must depend on `api` only (own renderer
  engine is allowed).

## Current reality / debt

- `content` (`milly-content`) is the first extracted pure crate: image syntax,
  captions, labels, parameters and `FigureIndex` numbering/references. Editor and
  export now share it.
- `native/src` is still a monolith: UI, editor, reader, settings, exports,
  catalog, themes. ~90k lines, 940 files.
- `Host` owns `HashMap<WindowId, WindowHost>` plus one shared `Core`/`EventHub`
  and a multi-root watcher: desktop windows each show one vault (ADR-0026). Every
  per-window piece (App, render root, renderer, input/IME, window state, plugin
  host, appearance) lives on `WindowHost`; the process exits with the last window.
- `milly-export` now owns pure HTML/DOCX: markdown rendering, figure captions,
  local image embedding, OOXML tables/links/images. Native `export.rs` only keeps
  file pickers, background jobs, splash/retry and PDF layout.
- Figure numbering: `milly-content::FigureIndex` scans source (skipping fenced
  code) and resolves labels. HTML/DOCX replace `[[#fig:name]]` before rendering;
  the editor caches the same index in `Document` and paints rule-aware inline
  reference boxes. HTML/DOCX also append the `entries()` figure list. The editor
  still numbers captions for layout through `Document::figure_number`; keep the
  two scans aligned when the image syntax changes.
- Plugin lifecycle now has one builder (`native/src/plugins.rs::build_runtime`:
  built-ins + vault packs + activation + lock check). `App::install_plugins` only
  swaps the result; catalog/profile reload still call the same builder.
- `Subscription` is opaque and not cancelled; vault reload rebuilds the host.
- Commands/views/settings/base kinds are stringly typed in the public fields and
  manifests; specs expose typed-id accessors, and the kernel registries key by
  `CommandId`/`ViewId`/`SettingKey`/`BaseViewKind`.
- `RenderRequest` and `BaseViewRequest` expose `context()` and accessors
  (`width()`, `notes()`, …); the kernel and built-in plugins use them. The fields
  still duplicate context until the API-versioned removal.

## Invariants

- No mass moves; no vendor patches; add new crates alongside old code.
- Plugins never get Masonry widgets or raw coordinates; hits are structured.
- Host services are optional; a missing capability returns `None`/clear error.
- AGPL-3.0-only; `API_VERSION` only with an ADR.
- New code comments are English.

## Refactor strategy

Strangler fig: create a new crate, move one vertical slice, keep a thin adapter in
`native`, run targeted tests, repeat. Do not reformat upstream code.

Suggested order:

1. `milly-content`: markdown/image/figure model and numbering.
2. `milly-export`: HTML/DOCX rendering, fixtures.
3. `milly-plugin-system`: built-ins/vault/catalog/lock lifecycle.
4. `milly-editor`: document/editor logic (large; last).
