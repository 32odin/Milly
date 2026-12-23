# Milly 0.6.2 Beta

Sixth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta - **Version:** `0.6.2` - **Date:** 2026-12-23

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Feedback fixes landed:** this release collects the 23.12.2026 review batch:
  editor menu and spellcheck fixes, clearer heading hierarchy, roomier
  properties rows with safe nested YAML handling, the desktop mode capsule,
  image captions, page embeds, graph dragging and daily-note photo insertion.
- **Desktop mode capsule:** the note toolbar now shows a compact top-right
  Live/Source/Reading capsule with a Focus mode icon. The active mode and focus
  toggle are highlighted with the theme accent; compact/touch keeps its
  bottom-centered editing capsule with its floating shadow. The toolbar
  capsule sits flat so scrolling never repaints outside the text column. Mode
  rows no longer duplicate the capsule in the note actions menu.
- **Images and embeds:** right-click an image to add, edit or remove a centered
  italic caption; `![[note]]` embeds render as clickable page cards with a
  short excerpt; image insertion keeps the caret on a fresh paragraph below.
- **Metadata safety:** nested YAML mappings and block scalars are shown
  read-only with an edit-in-source hint instead of being flattened by the
  one-line writer; block lists keep their indented formatting when edited.
- **Graph:** drag nodes without moving the camera, positions persist by note
  path across refreshes and restarts, and **Reset graph settings** restores the
  default layout.
- **Daily notes:** **Insert today's photos** in the note actions menu opens a
  multi-select picker and imports the chosen photos as note attachments.
- **Windows layout switchers:** injected Unicode text (`VK_PACKET`) from
  Caramba/Punto-style switchers now bypasses shortcut/paste handling and uses
  cleared modifiers, so retyped words are not lost or turned into commands.

## Editor and interface

- Context and formatting menus close on an outside click; formatting opens as
  a flyout beside the menu and Esc backs out one layer at a time.
- Heading sizes are strictly ordered (24/20/18/17/16/15 over 14); line-number
  gutter spacing is 16px.
- Spellcheck skips folded/embedded source lines (no underlines over tables)
  while headings remain checked.
- Arrow/PageUp/PageDown skip embedded media blocks instead of getting stuck on
  an image; **Insert book** was removed from the caret menu.
- Compact/touch file, tab and editor menus hide desktop shortcut hints.
- The focus-mode note menu no longer shows the navigator opacity slider;
  navigators keep the fixed 60% default.
- Properties rows use a single framed card, unfilled compact inputs, a
  full-width add form, and wrapped/ellipsized chips and keys in the compact
  drawer.
- **System** stays last in Settings below enabled plugin pages; dead
  author/Telegram locale keys were removed.
- The dictation button starts hidden by default.

## Workspace and files

- Folder colors and icons live in `<vault>/.milly/folder-decor.json` and are
  reloaded when the file changes, so synced layouts follow across devices.
- Daily notes stay in the configured folder (default `Daily notes`) and the
  **Insert today's photos** action only appears for dated daily notes.
- Graph node positions are saved in the window interface state and restored
  before the first frame; resetting graph settings clears them and refits.

## Under the hood

- `aquilum-native` builds with zero crate warnings; `aquilum-health`
  architecture/duplicate checks stay green.
- Added regression coverage for custom vault theme tokens across editor,
  sidebar, tabs, panel, capsule, dialog and accent, plus injected Unicode
  packet handling and graph position persistence/reset.
- Release-candidate gates for this build passed: `cargo test --workspace
  --locked` (2924 passed, 0 failed, 61 ignored), clippy `--no-deps -D warnings`
  for the new crates, visual regression 86/86, `aquilum-health`, local
  `cargo deny check`, `milly-cli i18n check` and `git diff --check`.
- Windows/macOS builds remain deliberately unsigned beta artifacts; updater
  signatures and `SHA256SUMS.txt` verify downloads.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.6.2_x64-setup.exe`, `Milly_0.6.2_arm64-setup.exe`,
  or `Milly_0.6.2_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.6.2_aarch64.dmg` or `Milly_0.6.2_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.6.2_amd64.AppImage`,
  `Milly_0.6.2_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.6.2_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.6.1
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
