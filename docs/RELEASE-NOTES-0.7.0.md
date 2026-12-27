# Milly 0.7.0 Beta

Ninth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta - **Version:** `0.7.0` - **Date:** 2026-12-27

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Rich export that matches the editor:** HTML and DOCX exports now render
  fenced `math` blocks, `$$` display math, inline `$...$` formulas and
  `mermaid` diagrams instead of raw code or text. HTML embeds vector SVG;
  DOCX embeds proportionally sized PNGs. Mermaid uses the export theme palette,
  formulas inherit the editor font size and foreground color, and broken
  formulas or diagrams fall back to their source. HTML/DOCX typography, max
  width, card radius, headings, code, captions and tables follow the active
  theme tokens and `milly_export::Metrics` from editor settings.
- **Native diagrams and a calmer editor:** Mermaid is drawn only by the
  built-in native renderer with one theme-adaptive style (typography, spacing,
  radii, arrowheads, accent colors) and chain-label parsing fixes; the old
  `milly.mermaid` plugin toggle is gone (ADR-0074). Display math uses the
  native math renderer on a shared card. Code blocks, callouts, math, Mermaid,
  tables and plugin scenes share the same card chrome, with subtle header
  bands, rounded blockquotes, token-driven Bases/Dataview tables and Canvas
  chrome.
- **Reader paper card and progress:** flow books are framed in a rounded
  paper surface with a hairline border and soft shadow fitted to the visible
  text columns; PDF pages keep their own paper. A thin top progress bar follows
  the reading fraction across paginated and scrolled modes.
- **Open Markdown files from the OS:** Windows and macOS packages and Linux
  desktop entries register `.md`/`.markdown` associations. Desktop launches
  accept file paths and `file://` URLs, open loose notes in tabs or a
  single-file window, and forward files from a second launch to the right
  window. Android accepts `ACTION_VIEW` for Markdown/text documents, opens
  them read-only in Reading view with a notice, and offers **Add to vault**
  with a searchable folder menu.
- **Quieter graph and media chrome:** graph edges stay readable at fit zoom and
  focused nodes get a soft accent halo; images/video posters get a subtle
  hairline frame, pending video placeholders use theme surfaces and play badges
  use scrim tokens; unchecked task checkboxes gain a hairline outline.

## Fixes and hardening

- **Safe offline export:** HTML export renders through pulldown-cmark events,
  escapes raw user HTML, filters unsafe link schemes, confines embedded images
  to the note folder/vault and keeps the restrictive offline CSP; DOCX uses
  the same image/link rules. `milly-cli export --allow-external-images` is an
  explicit opt-in.
- **Review hardening:** bounded EPUB unpacking and streamed, signature-verified
  update downloads; platform-protected cloud and MCP tokens in `milly-secrets`
  (ADR-0073); SQLite-backed MCP journal with owner locks and durable pending
  entries; release signing isolated from build jobs; pinned CI actions and
  Rust toolchain; move-to-vault attachment preview before any copy/delete;
  hash-checked saves under write locks, unsaved-window protection before update
  handoff, bound MCP approvals and safer multi-page/batch edits.
- **Stale remembered vaults:** startup skips and forgets missing or unreadable
  remembered vault folders instead of opening an erroring workspace.
- **Table editing polish:** row/column hover bands stay off while a table cell
  editor is open, and card outlines use tight stroke bounds so resizing a row
  repaints from the table top down instead of bleeding above it.
- **Windows uninstaller cleanup:** the bundled NSIS template fixes the
  uninstall association loop so removing Milly also deletes the
  `Milly Markdown Document` class and `.md`/`.markdown` registrations.

## Under the hood

- New ADRs: **ADR-0073** (platform token storage) and **ADR-0074** (native
  Mermaid without a plugin).
- `milly-export` gained a `rich` module (RaTeX math to SVG, Mermaid SVG, resvg
  rasterization for DOCX) plus `Metrics` and styled HTML/DOCX entry points while
  keeping the older APIs on defaults; Mermaid export maps `Colors` to the
  renderer theme.
- Shared embed card/panel helpers and `embed/math/style.rs`; reader paper card
  reuses the existing `READER_PROGRESS_HEIGHT` token; stale `milly-plugin-mermaid`
  entries were removed from CI and local clippy recipes.
- Release-candidate gates for this build passed: `cargo test --workspace
  --locked` (3116 passed, 0 failed, 61 ignored; `aquilum-native` 1319 passed /
  49 ignored, `aquilum-core` 1001 passed / 12 ignored, `milly-speech` 25
  passed), clippy `--no-deps -D warnings` for the new crates, visual regression
  86/86, full `aquilum-health`, `milly-plugin-bases` 41, `milly-cli i18n check`
  (2 languages, no missing/extra keys) and `git diff --check`.
- Windows and macOS builds remain deliberately unsigned beta artifacts;
  updater signatures and `SHA256SUMS.txt` verify downloads.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.7.0_x64-setup.exe`, `Milly_0.7.0_arm64-setup.exe`,
  or `Milly_0.7.0_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.7.0_aarch64.dmg` or `Milly_0.7.0_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.7.0_amd64.AppImage`,
  `Milly_0.7.0_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.7.0_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.6.4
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
