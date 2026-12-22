# Milly 0.6.0 Beta

Fourth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta - **Version:** `0.6.0` - **Date:** 2026-12-22

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Today tab and plugin tabs (API v15):** plugins can now register full
  main-area tabs with an optional native omnibox. The `today.panel` 0.2.0 pack
  opens a **Today** dashboard with greeting/date, searchable notes, today's
  note card (through the existing Daily notes command), recent files and open
  tasks. Tabs close with their plugin and stay out of the way until enabled.
- **Optional local semantic search:** search popup gains **Semantic** and
  **Hybrid** modes over a device-local index built from a user-supplied model
  file. Settings -> Data -> Local semantic search manages the model, rebuilds
  or removes the index, shows stats and explains missing/mismatched models.
  Nothing is bundled, downloaded or sent to a server.
- **OCR and audio transcription:** `milly-cli ingest` turns images (with a
  user-supplied glyph template model) and 16-bit WAV audio (using local
  dictation models) into Markdown notes with source/page or timecode links.
  Missing models produce explicit hints; source files are never modified.
- **Companion CLI and agent skill:** `milly-cli` adds headless search, confirmed
  journaled append, HTML/DOCX export, opening a GUI note, plugin listing,
  semantic search, ingestion and `i18n check`. `milly://capture?...` plus the
  browser extension turns a page or selection into an `Inbox/` note.
- **Extensible notes and knowledge:** editable Bases with a list view,
  formulas, summaries and grouping; JSON Canvas preview/editing with live note
  cards; reader source links and quotes panel; unlinked mentions in Backlinks
  with **Convert to link**; CSS snippets from `.milly/snippets` or read-only
  `.obsidian/snippets`.
- **Safer automation:** MCP calls are journaled, dangerous calls ask before
  changing files, diffs can be reviewed per fragment and rolled back, and new
  vaults default to plugin safe mode with explicit permission grants. Settings
  retries failed plugins and catalog errors without crashing.
- **Optional power tools:** Vim mode (off by default), a local Git capability
  and right-sidebar Git tab (off by default, audited commands), plus focus-mode
  chapter outline/minimap, paragraph/sentence focus, footnotes tab and
  `Ctrl/Cmd+Shift+T` to reopen closed tabs.
- **More ways to install:** Windows portable ZIP keeps settings/data beside the
  executable, and Linux releases add a Flatpak bundle and an Arch AUR package
  build alongside AppImage, deb and rpm.

## Editor and workspace

- Focus-mode chapter outline shows H1-H6 badges and a document minimap; both
  share one opacity slider and stay out of the editor column.
- Optional paragraph/sentence focus dims text outside the current scope
  without editing files.
- Footnote definitions get their own right-sidebar tab and jump-to-source
  navigation.
- Callouts, focus rings and narrow context menus received a UI audit pass.
- **Reopen closed tab** (`Ctrl/Cmd+Shift+T`) restores up to 20 recently closed
  notes, graphs, feed tabs, plugin tabs and books, skips deleted files/disabled
  plugins, and is available from note and non-note tab context menus.
- Optional reading time appears beside the word/character counter; shortcut
  capture shows pending chords.

## Plugins and extensibility

- API v15 adds `milly.tab`, `TabId`/`TabSpec`/`TabNeeds`, `CommandResult::tab`
  and `ctx.query`; plugin-tab hits support `open:`, `task:`, `command:` and
  `refresh`.
- The plugin API has grown through v9-v15 with task blocks, neighbor links,
  local clock/mtime, inbox triage hits, FSRS review hits, Git capability and
  plugin tabs. Older manifests keep loading.
- Built-in optional plugins include `milly.vim`, `milly.git` (right-sidebar
  **Git** tab) and `milly.books` (reader source links/quotes); `milly-extras`
  publishes matching Bases views, task/neighbors/diagnostics/FSRS/today panels,
  blocks and presets.
- Safe mode, permission confirmations, the local plugin journal and update
  permission diffs make third-party packs more transparent.

## Under the hood

- New pure crates/helpers include `milly-i18n` language/locale metadata and
  fallback, `aquilum-core::semantic`, `aquilum-core::ingest`,
  `aquilum-core::git`, `milly-editor::vim`, the companion CLI crate and shared
  lossless formats helpers.
- `scripts/set-version.ps1` now updates `milly-cli` along with the app crates;
  release artifacts carry Milly `0.6.0` metadata and updater signatures.
- Release gates for this candidate: full workspace tests, `aquilum-health`,
  clippy `--no-deps -D warnings`, `cargo-deny`, `milly-cli i18n check`,
  `milly-extras` validation/tooling (23 tests) and visual regression 86/86.
- Windows/macOS builds remain deliberately unsigned beta artifacts; updater
  signatures and `SHA256SUMS.txt` verify downloads.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.6.0_x64-setup.exe`, `Milly_0.6.0_arm64-setup.exe`,
  or `Milly_0.6.0_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.6.0_aarch64.dmg` or `Milly_0.6.0_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.6.0_amd64.AppImage`,
  `Milly_0.6.0_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.6.0_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.5.2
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
- Optional semantic search and OCR require user-supplied local model files;
  no model is bundled or downloaded, and missing models are explained in the
  UI/CLI.
- New vaults default to plugin safe mode; enable third-party packs and review
  dangerous permissions explicitly. `milly.vim`, `milly.git` and
  `milly.speech` are opt-in.
- Existing Aquilum desktop data is migrated automatically on first launch;
  keep a backup of your vault and data directory before testing a beta.
- Please report issues with the platform, version, steps to reproduce and,
  when possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
