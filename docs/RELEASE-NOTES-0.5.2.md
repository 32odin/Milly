# Milly 0.5.2 Beta

Third public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta - **Version:** `0.5.2` - **Date:** 2026-12-20

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Spellcheck with corrections:** misspelled words are underlined; right-click
  a word to pick one of up to five replacement suggestions, applied as an
  undoable edit. On Windows this uses the system Spell Checking API with
  installed Russian and English dictionaries.
- **Your own shortcuts:** `Settings -> Shortcuts` now records a new key chord
  for any command, rejects duplicates inside the same scope, shows a reset
  control on customized rows and offers **Reset shortcuts** for everything.
- **Cleaner right sidebar:** choose which panel tabs are visible in
  `Settings -> Interface`; the last visible tab stays protected and hidden
  tabs disappear from the panel header.
- **Complete vault themes:** custom themes from `milly-extras` are listed in
  the Appearance theme dropdown, recolour the whole interface from their
  accent (panels, dialogs, tabs, tree and icons), and switching back to a
  built-in theme cleanly clears the vault override.
- **Compact Properties panel:** YAML properties use compact two-column rows
  with a preset key picker, removable tag/alias chips and inline add fields.
- **Phone editor capsule:** compact/touch notes get one restrained floating
  bottom pill with Live/Source/Reading switching and quick Bold, Italic,
  note-link and image actions.

## Fixes

- Windows text injected by layout switchers such as Caramba/Punto no longer
  loses symbols while typing.
- Enter on a heading creates a visible blank line between headings instead of
  jumping over the next one.
- Folders in the file tree show a folder icon by default.
- Settings cleanup: **System** is at the bottom of settings, **Check for
  updates** no longer appears twice and the Aquilum author/Telegram row is
  gone. Wikipedia/Wikixiv lookup is off by default.
- Dark themes use subtle glyph stem darkening so light text stays legible and
  evenly weighted.

## Under the hood

- Release workflow generates and self-checks `SHA256SUMS.txt` for every
  package, signature and `latest.json`; beta builds remain unsigned on Windows
  and macOS with documented bypasses and are verified via checksums plus the
  Milly minisign updater signature.
- `ui.shortcuts` persists shortcut overrides; `ui.panel_tabs` persists visible
  sidebar tabs.
- Documented the future localization-extensibility plan (generic locale,
  fallback chain, key-parity tests); no new language is included in this
  release.
- Visual regression references were refreshed for the updated screens and the
  new floating phone capsule.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.5.2_x64-setup.exe` or `Milly_0.5.2_arm64-setup.exe`
- **macOS 12+:** `Milly_0.5.2_aarch64.dmg` or `Milly_0.5.2_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm` or `Milly_0.5.2_amd64.AppImage`
- **Android 8+:** `Milly_0.5.2_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.5.1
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
- Spellchecking currently uses native system dictionaries on Windows; the
  checker is inactive on platforms without a native backend yet.
- Existing Aquilum desktop data is migrated automatically on first launch; keep
  a backup of your vault and data directory before testing a beta.
- Please report issues with the platform, version, steps to reproduce and, when
  possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
