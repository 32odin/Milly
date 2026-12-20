# Milly 0.5.1 Beta

Second public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta — **Version:** `0.5.1` — **Date:** 2026-12-20

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Extensions window:** `Settings -> Plugins -> Open extension catalog` lists
  plugins, themes and vault-profile presets from the official Milly catalog,
  with one-click installs and live theme/profile application.
- **Presets and previews:** apply a catalog `vault.toml` profile directly, and
  browse themes with cached 128x72 preview thumbnails.
- **Properties editor:** the right panel edits YAML frontmatter as localized
  field cards with undo/redo, preserving comments, order and unknown keys.
- **Daily notes:** configurable folder (default `Daily notes`), separate note
  tabs, and a togglable grouped Feed tab.
- **New app icons:** a refreshed Milly mark across Windows, macOS (Big Sur
  grid), Linux and the window, plus a full-bleed Android adaptive icon with an
  Android 13+ monochrome themed layer.
- **Localization:** untitled names, starter templates, book insertion, crash
  dialog and user-facing error messages now follow the English/Russian
  interface language.

## Phone fixes

- Android Enter/Numpad Enter and editor actions insert a newline.
- Desktop shortcut hints and the word/character counter are hidden on phones.
- Outline taps jump to the heading and close the compact drawer.
- Note-link suggestions only appear after typing `[[`.
- Dictation (`milly.speech`) is opt-in by default.

## Under the hood

- Official `milly-extras` catalog is the default catalog source; the catalog
  trust key is rotated to `7B35E58BFC4ECADE` for this release.
- Release workflow accepts an optional `version` input and
  `aquilum-app/scripts/set-version.ps1` updates local package versions for
  update testing without exposing such controls in regular Settings.
- Shared health helpers keep the duplicate-code audit green; visual regression
  references refreshed for updated panels and headers.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.5.1_x64-setup.exe` or `Milly_0.5.1_arm64-setup.exe`
- **macOS 12+:** `Milly_0.5.1_aarch64.dmg` or `Milly_0.5.1_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm` or `Milly_0.5.1_amd64.AppImage`
- **Android 8+:** `Milly_0.5.1_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.5.0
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
- Existing Aquilum desktop data is migrated automatically on first launch; keep
  a backup of your vault and data directory before testing a beta.
- Please report issues with the platform, version, steps to reproduce and, when
  possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
