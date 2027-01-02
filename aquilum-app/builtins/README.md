# milly-builtins

Compile-time built-in plugin registry for Milly.

- Owns the manifests and small in-process plugins (`milly.core`, `milly.daily-notes`, `milly.vim`).
- Aggregates the feature-gated built-in plugin crates; disable a feature to leave a plugin out of
  the registry and lock/profile listings.
- No UI, Masonry or native host dependencies: the native adapter supplies the text measure and
  re-exports the registry entry points.
