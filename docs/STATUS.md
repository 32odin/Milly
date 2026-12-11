# Milly — current status & continuation point

> Living document. Update it whenever you stop, so development can resume from any
> machine (home / office) without losing the thread.

## Where we are

- **Slice:** W1 (single file) — in progress.
- Everything is pushed to `32odin/Milly:main`. Run `git log -1` for the latest commit.

## Done

- **Phase 0:** rebrand to Milly, AGPL-3.0-only, `NOTICE`/`AUTHORS`/`CHANGELOG`, logo,
  app id `dev.milly.app`.
- **W0:** license gate `cargo-deny` (`deny.toml`, `.github/workflows/deny.yml`).
- Cleanup: removed `aquilum-app/native/probes` and stale `scripts/`; docs images moved to
  `docs/assets/{branding,screenshots}`.
- `Workspace.root` is now `enum Root { Empty, Vault, SingleFile }`; `Workspace::open`
  accepts an `open_file` argument to open a standalone `.md` without a vault.
- `native/src/transfer.rs`: transfer a note + its used attachments into a vault
  (`TransferMode::{Move, Copy}`, path-link rewrite). Covered by unit tests.

## Next steps (in order)

1. Wire `transfer_note` to a UI command: "Transfer to vault…" (pick target folder +
   Move/Copy choice).
2. **Source mode** (Live ↔ Source toggle, `Ctrl+E`) plus a Reading view.
3. "Open file…" command (dialog) so a loose `.md` can be opened without `--open`.

## How to continue (from any machine)

```bash
git clone https://github.com/32odin/Milly.git   # or: git pull
cd Milly/aquilum-app
cargo check
cargo test -p aquilum-native
```

Prerequisites: Rust (stable, MSVC toolchain), Visual Studio Build Tools (C++),
Git. See `DEVELOPMENT.md`.

## Conventions

- New code comments: **English**. Do not translate the existing Russian comments.
- "No mass moves", "no vendor patches" — see `AGENTS.md` and `docs/adr/ADR-0001-architecture.md`.
- The full plan lives in `docs/ROADMAP.md`.

## Known notes

- Test `wiki::the_editor_marks_only_links…` occasionally fails on the `wait_until(3000)`
  timeout under load (flaky, not a regression).
- Git: `origin` = the fork, `upstream` = Aquilum. Editing `.github/workflows` needs a
  token with the `workflow` scope.
