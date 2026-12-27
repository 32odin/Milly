# Milly 0.7.1 Beta

Tenth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android. This is an intermediate testing build for
the 0.7 UX line: it collects the editor/reading feedback pass, discoverability
and feedback work, mobile polish, reader fixes and paste improvements so they
can be tried in real use before the final 0.8.0 consolidation.

**Status:** Public beta - **Version:** `0.7.1` - **Date:** 2026-12-28

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Editor and Reading polish:** clicking a heading in Reading view no longer
  reveals `#`; ordered lists renumber from the head; double line separation is
  on by default in the editor and always collapsed in Reading; line numbers sit
  closer to the left edge in muted ink; inline code is weightier with a
  stronger backdrop; long notes scroll 75% of the viewport past the last line;
  and the focus document map shows rendered blocks instead of raw text.
- **Compact tables, images and attachments:** table columns use natural widths
  with narrow columns for check marks, rows grow from the line height with
  tighter padding and keep measured heights while resizing; inserted images
  use `![[img.png]]` with Obsidian caption/width/alignment forms; image and
  video attachments preview inside the app; middle-click and tab-strip
  double-click open new tabs; open notes get a subtle dot in trees, search
  results and quick-open.
- **Browser report paste:** copying a rendered agent report from a browser now
  becomes structured Markdown with headings, lists, tables, code fences and
  inline markup instead of flat text, so the document outline works too. The
  Windows clipboard reader accepts UTF-8 and UTF-16 `HTML Format` packets and
  recovers from stale fragment offsets.
- **Discoverability and feedback:** the command palette (`Ctrl/Cmd+Shift+P`)
  lists app and plugin commands, formatting marks, editor actions and settings
  jumps with live shortcut hints; `Ctrl/Cmd+/` opens a searchable shortcut
  cheat sheet; file actions show queued Undo notices bound to the file journal;
  replace-in-folder reports its count; saves show a **Saving:** caption; held
  and away save failures name the note.
- **Syncthing conflict handling:** `*.sync-conflict-*` copies are marked in the
  file tree, announced with **Open**, and open with a warning banner offering
  **Open original**, **Make main** and **Delete copy** with journal-backed undo.
- **Settings and mobile:** the settings sidebar is grouped into Settings,
  Built-in plugins and Third-party plugins; desktop Settings is a floating
  movable window while compact remains full-screen; the Reading section is
  removed in favour of editor typography; book progress and font settings live
  in the Books plugin; compact note chrome and bottom capsule hide on downward
  scroll and return on upward scroll; Reading hides the mobile keyboard and
  moves search into the capsule; callouts scale cleanly and narrow Mermaid
  LR/RL diagrams re-layout vertically.
- **Reader and vault workflows:** flow books gain a **Contents** panel; the
  reader keeps its place after renaming the book or its note; loose `.md`
  notes choose their vault destination through the in-app folder structure;
  the word counter sits on a readable backing plate instead of overlapping
  text; and `vault_test` now documents the opt-in Git and Vim plugins with an
  example `.milly/vimrc`.

## Fixes

- **Reader progress after rename:** moving the book updates the saved-progress
  key, so the renamed note receives pages/read percent and reopening restores
  the place.
- **Loose-note transfer:** a single-file window no longer treats the note's
  folder as a vault or opens OS folder pickers; it offers known vaults and
  their folder structure, with a guidance notice when no vault exists.
- **Mermaid fill labels in dark themes:** packet/treemap/gantt/class labels use
  the dedicated light-on-fill brush so a light custom accent no longer flips
  them dark; video play badges use fixed white controls ink.
- **Browser paste and palette:** fixed HTML wrapper rejection and ARIA/GitHub
  code-language handling; command-palette ranking now prefers exact words over
  longer prefix matches.
- **Visual review baseline:** gallery snapshots now advance one animation frame
  so settings/search/workspace/dialog captures show the real modal, workspace
  paths are deterministic, and all visual references were refreshed.

## Under the hood

- New UX documentation: `docs/UX-AUDIT.md`, `docs/UX-ROADMAP.md`,
  `docs/DESIGN.md` updated for the calm token/control system, and
  `docs/SYNCTHING.md` for conflict handling.
- `vault_test` includes Git/Vim guides (`.milly/vimrc` demo) and an emoji
  example; editor color emoji rendering is covered by a pixel regression test.
- Release-candidate gates for this build passed: `cargo test --workspace
  --locked` (3202 passed, 0 failed, 61 ignored; `aquilum-native` 1395 passed /
  49 ignored, `aquilum-core` 1007 passed / 12 ignored), clippy for new crates,
  full `aquilum-health`, `milly-cli i18n check` (2 languages, clean),
  `ui::lint` 5, visual regression 86/86 and `git diff --check`.
- Windows and macOS builds remain deliberately unsigned beta artifacts;
  updater signatures and `SHA256SUMS.txt` verify downloads.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.7.1_x64-setup.exe`,
  `Milly_0.7.1_arm64-setup.exe`, or `Milly_0.7.1_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.7.1_aarch64.dmg` or `Milly_0.7.1_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.7.1_amd64.AppImage`,
  `Milly_0.7.1_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.7.1_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.7.0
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
- Menu rework and plugin manuals/help tabs are not in this build yet - they
  remain queued for the next slice after testing feedback.
- Please report issues with the platform, version, steps to reproduce and,
  when possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
