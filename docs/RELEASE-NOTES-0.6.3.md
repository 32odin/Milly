# Milly 0.6.3 Beta

Seventh public beta of Milly, a quiet local-first Markdown workspace for
Windows, Linux and Android. This maintenance build does not include macOS
packages; macOS `0.6.2` remains the current Mac release until the next larger
slice.

**Status:** Public beta - **Version:** `0.6.3` - **Date:** 2026-12-24

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Polish and reliability release:** 0.6.3 is a small maintenance beta that
  collects editor, export, sync and multi-window fixes from the 0.6 line plus
  internal architecture cleanup. There are no new workflows or plugin API
  changes; the existing vault, settings and plugin packs stay compatible.
- **Editor safety around code and quotes:** single-line fields keep typed
  brackets/quotes literal; smart paste and smart dashes stay verbatim in code,
  metadata and inline code; formatting shortcuts skip code; double-backtick
  inline code shields `[[` and `/` from suggestions; quoted list items keep
  their quote prefix through Enter/Tab/continuation and paste.
- **Exports and figures:** DOCX export now renders inline bold/italic/
  strikethrough, highlights, inline code, tilde fences, literal brackets and
  inline images correctly; figure numbering is shared across the editor,
  Figures panel, HTML/DOCX exports and `[[#fig:name]]` references, including
  quoted figures and page embeds.
- **Workspace and sync:** every open window's enabled vault stays registered
  for background sync; search, fields, Dataview and wiki links reopen a closed
  or idle guest index for loose notes; loose-note folders are watched while open.
- **Corporate networks:** HTTP agents honor `HTTP_PROXY`/`HTTPS_PROXY`/
  `ALL_PROXY` (and lowercase variants, including URL credentials) with
  `NO_PROXY` bypasses, and HTTPS trust combines bundled roots with the desktop
  OS certificate store (`SSL_CERT_FILE`/`SSL_CERT_DIR` supported).

## Under the hood

- **Speech crate extraction (ADR-0068):** the local speech engine, audio
  pipeline, model catalog/store and WAV/file transcription moved into the leaf
  `milly-speech` crate. `aquilum-core::speech` keeps the TLS/proxy-aware
  downloader and thread adapter with source-compatible wrappers; the
  observation-only `SpeechApi` contract (`API_VERSION` 15) is unchanged.
- **Editor/editor-ui/content extraction:** pure document classification,
  reveal/figure/search/paste/change helpers, media crop/layout/overlay/panel
  geometry, type scaling and caret hit-testing moved into `milly-content`,
  `milly-editor` and `milly-editor-ui`, leaving thin native adapters.
- Removed the unused native media aspect helper and gave `milly-speech`
  explicit local lints; `aquilum-native` and `milly-speech` build without
  crate/manifest warnings.
- Release-gate stability: the visible guest-index announcement test now polls
  the notifier callback with a bounded timeout instead of racing scan
  completion under parallel load.
- Release-candidate gates for this build passed: `cargo test --workspace
  --locked` (3011 passed, 0 failed, 61 ignored; `aquilum-native` 1274 passed /
  49 ignored, `aquilum-core` 970 passed / 12 ignored, `milly-speech` 25
  passed), `clippy --no-deps -D warnings` for the new crates, visual regression
  86/86, full `aquilum-health`, local `cargo deny check` (`advisories ok,
  bans ok, licenses ok, sources ok`), `milly-cli i18n check` (2 languages, no
  missing/extra keys) and `git diff --check`.
- Windows builds remain deliberately unsigned beta artifacts; updater
  signatures and `SHA256SUMS.txt` verify downloads. macOS packages are deferred
  to the next larger slice while macOS hosted runners are unavailable and
  macOS testing hardware is not available.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.6.3_x64-setup.exe`, `Milly_0.6.3_arm64-setup.exe`,
  or `Milly_0.6.3_<arch>-portable.zip`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.6.3_amd64.AppImage`,
  `Milly_0.6.3_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.6.3_arm64.apk`
- **macOS:** no `0.6.3` package in this maintenance release; macOS `0.6.2`
  remains available at https://github.com/32odin/Milly/releases/tag/v0.6.2 and
  will be updated with the next larger slice.

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly` and lists the
published Windows, Linux and Android targets. Installed 0.6.2 Windows, Linux
and Android builds update through Milly's own feed.

Verify a download against the SHA-256 digests on the release page (and the
attached `SHA256SUMS.txt`): `sha256sum -c SHA256SUMS.txt` on Linux/macOS, or
`Get-FileHash <file> -Algorithm SHA256` in PowerShell on Windows.

## Beta notes

- Windows builds are not Authenticode-signed yet, so SmartScreen may warn;
  choose **More info -> Run anyway** only for installers downloaded from this
  repository.
- OS code signing is intentionally deferred for this free Markdown editor;
  auto-updates are still authenticated by the Milly minisign signature. macOS
  `0.6.2` remains the current Mac build until macOS packages return.
- Existing Aquilum desktop data is migrated automatically on first launch;
  keep a backup of your vault and data directory before testing a beta.
- Please report issues with the platform, version, steps to reproduce and,
  when possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
