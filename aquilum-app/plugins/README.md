# Plugins

Compile-time Milly plugins live here. Each crate depends on **`milly-api` only**
and is registered once in `native/src/app/init.rs`.

## Add a plugin

1. Copy `plugins/hello` to `plugins/<name>` and rename the package and ids.
2. Keep the manifest in `MANIFEST` and expose `pub fn manifest()`.
3. Implement `milly_api::Plugin::activate`: register commands via
   `host.commands()`, read/write notes via `host.vault()`, subscribe to events via
   `host.events()`, register settings via `host.settings()`, register fenced
   block renderers via `host.renderers()`, insert text via `host.editor()`,
   toggle dictation via `host.speech()` (`microphone` permission), inspect the
   active note/book via `host.documents()`, and add declarative UI via
   `host.views()` (ADR-0020/0021).
4. A command may return `CommandResult::scene(Scene)`; the host renders it in a
   plugin view (rects, paths, text, groups with transform/clip).
5. A renderer registered for language `demo` draws every ` ```demo ` fence in a
   note: `renderers.register_block("demo".into(), Arc::new(|request| {
   Some(Scene::new()) }))`. The scene is scaled to the available width.
6. Query-style renderers ask for notes: `register_block_with(language,
   BlockNeeds { notes: true, .. }, render)` requires `vault_read` in the manifest;
   the notes arrive in `RenderRequest::notes` (Bases uses this). For Dataview
   set `BlockNeeds { dataview: true, .. }` and read `RenderRequest::dataview`;
   task panels set `BlockNeeds { tasks: true, .. }` and read
   `RenderRequest::tasks` (ADR-0060); neighbor panels set
   `BlockNeeds { links: true, .. }` and read `RenderRequest::links` and
   `RenderRequest::document_path` (ADR-0061). Renderers also receive local
   `today`/`hour` and note `modified_ms` (ADR-0062).
7. Add the crate to `[workspace].members` in `aquilum-app/Cargo.toml`.
8. Register it in `native/src/plugins.rs`:

```rust
plugin_registry
    .register(milly_plugin_<name>::manifest(), Box::new(milly_plugin_<name>::Plugin))
    .expect("plugin");
```

Rules:

- License is **AGPL-3.0-only**; add a `Signed-off-by` line to commits (DCO).
- Do not depend on `native`, `core`, Masonry/vello or other UI crates from a
  plugin crate. A UI plugin may depend on its own rendering engine (Math uses
  `ratex-*`); the default template stays `milly-api` only. Built-in plugins are
  compiled into the app; external/catalog plugins are Lua packs in
  `milly-extras`.
- `Scene` text is span-based; `host.measure_text` gives text metrics without
  exposing fonts. Math-like content may return `SceneItem::Glyphs` with font
  bytes, ids and positions.
- Commands return `CommandResult`: `open` (vault-relative note), `message`, or
  `scene` (a neutral display list rendered by the host).
- Declare every host capability in `[permissions]`: `vault_read` for `read`,
  `vault_write` for `write`/`create_note`, `microphone` for dictation. They apply
  only while your command runs; a missing flag is a clear error.
- The manifest `api_version` must equal `milly_api::API_VERSION`.

Health gates discover plugin crates automatically (`plugins/*/src`).
