# Milly 0.6.1 Beta

Fifth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android.

**Status:** Public beta - **Version:** `0.6.1` - **Date:** 2026-12-23

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **Quiet, matte interface refresh:** menus, the editor capsule and dictation
  use one matte surface contract, while content-heavy dialogs stay solid for
  readability. Action buttons are flat and matte, floating shadows are quieter,
  and calm/custom vault themes and high contrast inherit the same rules.
- **Editor reading rhythm fixed:** the 1.65 line height is now actually applied
  by the default app profile instead of being overridden by 1.8. Standard
  editor ink is softer (80% opacity, full contrast in high contrast), H1-H3
  spacing breathes less aggressively, and lists get a wider start indent with
  a small item gap.
- **Clearer hierarchy and air:** shared title/section/label/description/caption
  roles, roomier dialogs and settings pages, consistent headers and card
  sizing, and aligned trailing controls across inputs, dropdowns, switches,
  segmented controls and color picking.
- **Accessibility and keyboard finish:** modal dialogs and overlays trap
  Tab/Shift+Tab inside the dialog, segmented controls expose real radio-button
  children, dialogs describe their body to assistive technology, menu items
  expose disabled/checked/shortcut state, and the color picker is fully
  keyboard-operable (including preset keys 1-6).
- **Plugins and themes follow the active theme:** plugin scene tokens gained
  subtle panels, borders and semantic status colours, so milly-extras cards
  and chart axes no longer fall back to plain text colour. The chart palette
  keeps readable contrast in both light and dark themes.
- **Two Windows stability fixes:** cached spell-check COM objects are released
  on the UI thread during shutdown, and the self-update handoff no longer
  blocks shutdown, prompts for elevation on per-user installs or kills every
  `milly.exe`; handoff stages are logged for diagnosis.

## Interface and editor

- Reduced-motion-safe hover/selection states, shared focus ring for text
  fields, sliders, buttons, switches, dropdowns, chips, tabs and color
  picker; disabled and toggled states are explicit and inert.
- Destructive confirmations open with focus on Cancel and never confirm from a
  stray Enter on the modal layer.
- Searchable menus keep the keyboard highlight in sync with visible filtered
  rows; submenus anchor from shared row metrics.
- Reopen closed tab stays disabled when no valid closed tab remains.
- Selection grips on single-line titles stay reachable at the new leading.
- Dialog headers, cards, geometry and settings/search card ratios come from
  shared helpers and tokens.

## Plugins and extras

- Scene tokens now include `surface-subtle`, `border`, `border-subtle`,
  `danger`, `success`, `warning` and `info`; `surface` maps to the subtle
  panel fill and `background` remains the editor surface.
- The milly-extras chart palette uses eight hue-distinct tones with at least
  3:1 contrast on both light and dark editor backgrounds, guarded by tooling
  tests.
- milly-extras themes validate cleanly against the 20-token schema and
  contrast checks; all card panels and chart axes inherit the active theme.

## Under the hood

- Shared `theme::apply_floating_surfaces` owns the matte/solid/high-contrast
  surface contract for built-in, calm, custom vault and high-contrast themes.
- One `command_menu_entries` builder drives file and tab context menus.
- `ui::lint` was tightened: general UI modules (plugin view, scene paint,
  player paint, file-tree ghost, window chrome, picker paint, brand logos)
  are no longer on the numeric-paint whitelist.
- Release-candidate gates for this build: full workspace tests
  (`cargo test --workspace --locked`), clippy `--no-deps -D warnings` for the
  new crates, visual regression 86/86, aquilum-health duplicate check,
  milly-extras validation (12 plugins, 8 themes, 5 presets) and tooling tests
  (23), plus `rustfmt --check` on new files.
- Windows/macOS builds remain deliberately unsigned beta artifacts; updater
  signatures and `SHA256SUMS.txt` verify downloads.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.6.1_x64-setup.exe`, `Milly_0.6.1_arm64-setup.exe`,
  or `Milly_0.6.1_<arch>-portable.zip`
- **macOS 12+:** `Milly_0.6.1_aarch64.dmg` or `Milly_0.6.1_x64.dmg`
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.6.1_amd64.AppImage`,
  `Milly_0.6.1_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.6.1_arm64.apk`

Release artifacts are signed for the Milly updater with the Milly minisign
key; `latest.json` points only at `github.com/32odin/Milly`. Installed 0.6.0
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
- Users on 0.5.x/0.6.0 builds keep the older updater binary until they install
  this build once manually.
- Please report issues with the platform, version, steps to reproduce and,
  when possible, a minimal vault: https://github.com/32odin/Milly/issues

Full details: [CHANGELOG.md](../CHANGELOG.md).
