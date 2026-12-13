# Plugins

Compile-time Milly plugins live here. Each crate depends on **`milly-api` only**
and is registered once in `native/src/plugins.rs`.

## Add a plugin

1. Copy `plugins/hello` to `plugins/<name>` and rename the package and ids.
2. Keep the manifest in `MANIFEST` and expose `pub fn manifest()`.
3. Implement `milly_api::Plugin::activate`: register commands via
   `host.commands()`, read/write notes via `host.vault()`.
4. Add the crate to `[workspace].members` in `aquilum-app/Cargo.toml`.
5. Register it in `native/src/plugins.rs`:

```rust
plugin_registry
    .register(milly_plugin_<name>::manifest(), Box::new(milly_plugin_<name>::Plugin))
    .expect("plugin");
```

Rules:

- License is **AGPL-3.0-only**; add a `Signed-off-by` line to commits (DCO).
- Do not depend on `native`, `core`, Masonry/vello or other UI crates from a
  plugin crate.
- Commands return `CommandResult`: `open` (vault-relative note) or `message`.
- The manifest `api_version` must equal `milly_api::API_VERSION`.

Health gates discover plugin crates automatically (`plugins/*/src`).
