# Vendored crates

Milly keeps a small set of pre-existing forks under
`aquilum-app/native/vendor/` because upstream revisions and dependency lines
(parley/skrifa, vello, Android windowing) do not align with the pinned desktop
stack. They are build inputs, not project code.

## Rules

- Do not edit files under `aquilum-app/native/vendor/**` or update a fork
  version "just in case"; adapt at the `api`/`editor` boundary instead. The
  original rule is in [`AGENTS.md`](../AGENTS.md) and
  [`docs/adr/ADR-0001-architecture.md`](adr/ADR-0001-architecture.md).
- Every directory in `aquilum-app/native/vendor/` must be listed in the table
  below and in the allowlist in `aquilum-app/health/tests/vendor.rs`.
- Adding or removing a vendored directory requires an ADR and an explicit
  update of this document, the allowlist, and the dependency manifest.
- The health test also verifies that every `vendor/<name>` path referenced
  from the workspace and native manifests is allowlisted and documented.

## Allowlist

| Directory | Upstream / revision | Version | License | Why vendored and consumed by |
| --- | --- | --- | --- | --- |
| `masonry_core` | linebender/xilem `271a27a6d4a930f7878d404f9014e3c50a3a9b88` | 0.4.0 | Apache-2.0 | Local compatibility fork on the pinned xilem branch (parley 0.12, current imaging); patched via `[patch]` in the workspace manifest and used by `native`. |
| `masonry` | linebender/xilem `271a27a6d4a930f7878d404f9014e3c50a3a9b88` | 0.4.0 | Apache-2.0 | Companion fork to `masonry_core` (widget layer, parley 0.12); patched via `[patch]` and used by `native`. |
| `krilla` | LaurenzV/krilla | 0.8.2 | MIT OR Apache-2.0 | Fork adapted to skrifa 0.44 / the parley line; patched via `[patch.crates-io]` for PDF output. |
| `subsetter` | typst/subsetter | 0.2.6 | MIT OR Apache-2.0 | Fork adapted to skrifa 0.44 for PDF font subsetting; patched via `[patch.crates-io]`. |
| `winit-android` | rust-windowing/winit | 0.31.0-beta.3 | Apache-2.0 | Android window/activity fork matching the pinned winit beta; patched via `[patch.crates-io]`. |
| `vello_cpu` | linebender/vello | 0.3.0 | Apache-2.0 OR MIT | Local CPU renderer fork with Milly trace hooks; path dependency of `native` and `hayro`. |
| `glifo` | linebender/vello | 0.4.0 | Apache-2.0 OR MIT | Local glyph/outline fork for the pinned vello line; path dependency of `native` and `vello_cpu`. |
| `hayro` | LaurenzV/hayro | 0.9.0 | Apache-2.0 OR MIT | Local PDF interpreter fork wired to the local `vello_cpu`; path dependency of `native`. |
| `mermaid-rs-renderer` | 1jehuang/mermaid-rs-renderer | 0.3.1 | MIT | Fork carrying diagram extensions and Milly font/output fixes; path dependency of `native`. |
| `aq_trace` | in-repo Aquilum helper | 0.1.0 | AGPL-3.0-only | Small Chrome-trace writer shared by `native`, `masonry_core` and `vello_cpu`. |
| `ratex-parser` | erweixin/RaTeX | 0.1.14 | MIT | Local string-interning fork kept in the vendor allowlist; the workspace currently resolves `ratex-parser` 0.1.14 from crates.io. |
