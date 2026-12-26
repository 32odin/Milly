# Milly 0.6.4 Beta

Eighth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta - **Version:** `0.6.4` - **Date:** 2026-12-26

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Security and correctness release:** 0.6.4 lands the 25.12 security audit
  hardening: owner-scoped plugin secrets (API v16, ADR-0069), versioned vault
  writes with optimistic concurrency (API v17, ADR-0070), canonical path
  resolution for vault/MCP paths, Lua pack/memory/callback hardening, resumable
  MCP rollback, Git timeouts/background operations, updated SQLite dependencies
  and locked conditional file replacement (ADR-0071).
- **Settings moved to plugin pages:** Settings navigation now lists only
  application sections, with System last. Settings contributed by plugins and
  native built-in pages (Dictation, Reader) live on the owning plugin's page
  under **Plugins → Built-in / Third-party**, with that plugin's intro, own
  search and Details block. Plugins without settings no longer show a Settings
  button; legacy saved Dictation/Reader selections reopen the plugin page.
- **Choose where a vault opens:** selecting another vault in a non-empty
  desktop window (workspace row, Open folder, cloud vault or dragged folder)
  asks **Open in this window** or **Open in a new window** through a safe
  Cancel-focused choice dialog. Empty windows, compact layouts and Android open
  in place; a vault already open in another window is focused with an info
  notice instead of duplicated. Cloud folders and sync are created only after
  a choice.
- **Named profiles:** `milly --profile <name>` (also in `milly-cli` and
  `--mcp-stdio`) keeps independent app data in
  `<app-data>/profiles/<name>` — own instance lock/port, settings, vault list,
  secrets, caches, sync records, MCP port/journal and window state. Stable and
  beta profiles can run side by side; the profile name appears in the window
  title and Windows menu, and Codex MCP snippets include `--profile`.
- **Test vault included:** `vault_test/` is a ready-to-open demo vault with
  examples of Bases tables, formulas, summaries and grouping; optional
  `bases.kanban` / `bases.cards` / `bases.calendar` views; Mermaid Kanban and
  diagrams; Dataview queries and tasks; JSON Canvas; daily notes; templates;
  Markdown, callouts, footnotes and images. See `vault_test/README.md` and
  `00 Начало.md`.

## Fixes and polishing

- **Daily notes:** `milly.daily-notes` declares `vault_read`, so
  `daily.open` reuses an existing root `YYYY-MM-DD.md` note again instead of
  creating a duplicate.
- **Plugin sandbox:** `vault_write` gates command edits, `vault_read` gates
  `KernelVault::exists`, symlink/junction escapes are rejected, `manifest.entry`
  is validated inside the pack and panicking callbacks restore host state.
- **MCP and Git:** MCP rollback resumes after partial progress; Git commands
  have timeouts and a 2 MiB output cap; GUI pull/push run in the background.
- **Release gates:** health-gate cleanup in `core/src/git.rs`,
  `core/src/mcp/mod.rs` and `kernel/src/vault.rs`; the visible guest-index test
  uses bounded polling for stability.

## Under the hood

- New ADRs: **ADR-0069** (owner-scoped secrets), **ADR-0070** (versioned vault
  writes), **ADR-0071** (conditional write locking), **ADR-0072** (named CLI
  profiles).
- New component token `CHOICE_DIALOG_WIDTH`; shared `ChoiceDialog`/`ChoiceIds`
  in the dialog module; window directory entries carry the vault path for
  focus-existing-window checks.
- `milly-cli` and the desktop app resolve profiles through one validated
  `<app-data>/profiles/<name>` helper; `--mcp-stdio` reads the selected
  profile's MCP port/token.
- Release-candidate gates for this build passed: `cargo test --workspace
  --locked` (3046 passed, 0 failed, 61 ignored; `aquilum-native` 1288 passed /
  49 ignored, `aquilum-core` 978 passed / 12 ignored, `milly-speech` 25
  passed), clippy `--no-deps -D warnings` for the new crates, visual regression
  86/86, full `aquilum-health`, local `cargo deny check` (`advisories ok, bans
  ok, licenses ok, sources ok`), `milly-cli i18n check` (2 languages, no
  missing/extra keys) and `git diff --check`.
- Windows and macOS builds remain deliberately unsigned beta artifacts;
  updater signatures and `SHA256SUMS.txt` verify downloads.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.6.4_x64-setup.exe`, `Milly_0.6.4_arm64-setup.exe`,
  or `Milly_0.6.4_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.6.4_aarch64.dmg` or `Milly_0.6.4_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.6.4_amd64.AppImage`,
  `Milly_0.6.4_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.6.4_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.6.3
builds update through Milly's own feed.

Verify a download against the SHA-256 digests on the release page (and the
attached `SHA256SUMS.txt`): `sha256sum -c SHA256SUMS.txt` on Linux/macOS, or
`Get-FileHash <file> -Algorithm SHA256` in PowerShell on Windows.

## Beta notes

- Windows builds are not Authenticode-signed yet, so SmartScreen may warn;
  choose **More info -> Run anyway** only for installers downloaded from this
  repository.
- macOS builds are not notarized yet. If Gatekeeper blocks launch, right-click
  `Milly.app` and choose **Open**, or run
  `xattr -dr com.apple.quarantine /Applications/Milly.app` for a build
  downloaded from this repository.
- OS code signing is intentionally deferred for this free Markdown editor;
  auto-updates are still authenticated by the Milly minisign signature.
- Existing Aquilum desktop data is migrated automatically on first launch;
  keep a backup of your vault and data directory before testing a beta.
- Please report issues with the platform, version, steps to reproduce and,
  when possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
