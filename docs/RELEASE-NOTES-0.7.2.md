# Milly 0.7.2 Beta

Eleventh public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android. This follow-up to 0.7.1 closes the remaining
0.7.1 testing remarks and substantially improves Mermaid diagrams before the
0.8.0 consolidation.

**Status:** Public beta - **Version:** `0.7.2` - **Date:** 2026-12-29

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Mermaid overhaul:** one centered semibold title for every diagram family
  (including frontmatter/top-level titles); User journey now shows the actor
  legend, section bands, task cards, score faces and axis; State starts center
  correctly; Sequence draws participant boxes, nested activation bars and
  nested frames; ER gains real crow's-foot markers and type/attribute tables;
  Quadrant keeps labels inside the chart; Radar rounds bends; Sankey handles
  cycles/zero flows and spreads cleanly; Architecture uses vector icons and
  keeps cloud/non-member nodes outside groups; Block supports labelled/nested
  blocks and real directional arrows. The test-vault gallery gained regression
  examples and automated real-font bounds checks.
- **Editor and navigation:** note actions include **Show in vault** (opens the
  sidebar, clears hiding filters, expands parents, selects and focuses the
  row) separately from **Show the file in its folder**; line numbers moved into
  the page margin; open-note dots are larger with a soft halo.
- **Attachments and embeds:** links to files in `attachments/` and `Files/`
  open the real attachment (in-app viewer where supported, otherwise the OS
  handler) instead of creating a note; embedded `![[Note]]` cards render lists,
  headings and tasks with clickable inner links and no longer flicker in live
  mode.
- **Math and settings:** disabling Math now turns off both block and inline
  formulas consistently; the Settings plugin gear stays left of an unmoving
  toggle.
- **Earlier 0.7.x polish included:** per-vault themes (two vault windows stay
  independent), compact/mobile scroll hides the titlebar/toolbar/capsule while
  desktop keeps chrome, compact Properties tags and adaptive Bases, readable
  What's new text with rejoined changelog paragraphs, reflowed `vault_test`
  prose, smooth header-wide Settings dragging, and shortened `README.ru.md`
  with fresh screenshots.

## Under the hood

- Release-candidate gates passed on 2026-12-29: `cargo test --workspace
  --locked -- --test-threads=8` (3241 passed, 0 failed, 61 ignored;
  `aquilum-native` 1431 passed / 49 ignored, `aquilum-core` 1008 passed / 12
  ignored), clippy for new crates with `-D warnings`, `aquilum-health` suites,
  `milly-cli i18n check` (2 languages, clean), `ui::lint` 5, visual regression
  88/88 after refreshing the What's new dark/light references for the 0.7.2
  changelog, and `git diff --check`. `cargo deny` is not installed locally; the Deny workflow
  runs on push (dependency set unchanged).
- Mermaid self-checks now include real-font label bounds for representative
  families and every gallery block, plus geometry/overlap checks over the
  existing corpus. `docs/COOKBOOK.md` documents the renderer workflow.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.7.2_x64-setup.exe`,
  `Milly_0.7.2_arm64-setup.exe`, or `Milly_0.7.2_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.7.2_aarch64.dmg` or `Milly_0.7.2_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.7.2_amd64.AppImage`,
  `Milly_0.7.2_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.7.2_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`.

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
