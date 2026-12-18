# Milly 0.5.0 Beta

**Suggested GitHub title:** `Milly 0.5.0 Beta`

**Suggested GitHub description:** First public beta of Milly, a quiet
local-first Markdown workspace for Windows, macOS, Linux and Android.

**Status:** Public beta / pre-release · **Version:** `0.5.0` · **Date:** 2026-12-18

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Native editor and workspace:** live preview, source and reading modes,
  tables, tasks, callouts, footnotes, math, Mermaid, inline `#tags`, YAML
  properties, regex find/replace, multi-select tabs, multi-window sessions and
  quick open (`Ctrl+P`).
- **Knowledge tools:** full-text search, backlinks, wiki links, knowledge
  graph, note history with restore/revert, trash with restore and conflict
  copies for competing edits.
- **Books and dictation:** EPUB, MOBI, AZW3 and FB2 library with a two-column
  reader and saved positions; local Speech-to Dictation controls.
- **Plugins:** headless plugin kernel and API v8 with cancellable
  subscriptions, built-in Bases, Dataview, Mermaid, Math, Speech, Books and
  Hello plugins, installable `.millypack` packages, catalog/GitHub updates and
  permission-diff confirmation.
- **Appearance:** light, dark, night and calm colour themes, custom vault
  themes, high-contrast and density profiles, motion profiles, reading layout
  and Russian/English localization.
- **Export and integration:** PDF, HTML and DOCX export, local attachments,
  cover patterns, optional local MCP server and Dropbox/Yandex sync.
- **Milly identity:** own GitHub Releases update feed and minisign key,
  `dev.milly.app` data directory, Milly desktop/Android branding, and automatic
  migration from `com.dmitriy.aquilum-app` (and older `quantum`) data when the
  new directory is empty.

## Under the hood

Pure host-independent logic moved out of `native` into small crates
(`milly-graph`, `milly-fling`, `milly-ime`, `milly-time`, `milly-keymap`,
`milly-secrets`, `milly-reader`, `milly-cover`, `milly-theme`, `milly-motion`,
`milly-replay`, `milly-i18n`) and `aquilum-core` modules (`paths`,
`frontmatter`, `history::diff`, `state_file`, `files::names`, `text::rank`).
`native` keeps thin adapters, while `aquilum-health` guards architecture,
dependencies, dead code, duplicate blocks and secrets.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.5.0_x64-setup.exe` or `Milly_0.5.0_arm64-setup.exe`
- **macOS 12+:** `Milly_0.5.0_aarch64.dmg` or `Milly_0.5.0_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm` or `Milly_0.5.0_amd64.AppImage`
- **Android 8+:** `Milly_0.5.0_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign key;
`latest.json` points only at `github.com/32odin/Milly`.

## Beta notes

- The Windows installer is not code-signed yet, so SmartScreen may warn; choose
  **More info → Run anyway** only for builds downloaded from this repository.
- macOS signing/notarization is planned for wider public distribution; expect
  Gatekeeper prompts on beta builds.
- Existing Aquilum desktop data is migrated automatically on first launch; keep
  a backup of your vault and data directory before testing a beta.
- Please report issues with the platform, version, steps to reproduce and, when
  possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
