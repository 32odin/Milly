# Milly 0.7.3 Beta

Twelfth public beta of Milly, a quiet local-first Markdown workspace for
Windows, macOS, Linux and Android. This release completes the Mermaid Next
overhaul so every official Mermaid family renders through one shared engine,
adds global Mermaid appearance controls and semantic parity fixes, and makes
the Linux CI suite green.

**Status:** Public beta - **Version:** `0.7.3` - **Date:** 2026-12-30

Milly is a fork of Aquilum focused on a calm, native Markdown workspace.
Notes stay ordinary `.md` files on disk: no account, no proprietary format and
no WebView. The desktop interface is native Rust on Masonry, winit and
`vello_cpu`.

## Highlights

- **One Mermaid engine for every family:** Classic has been removed; the
  editor, HTML/DOCX/CLI export and tests all run through the shared
  `milly-mermaid` parser/model/layout + native Next/SVG painters. Covered
  families include Flowchart/Graph, Swimlanes, Sequence, Class, State, Entity
  Relationship, Mindmap, Pie, Gantt, User Journey, Quadrant, Radar, Sankey,
  Packet, Treemap, Requirement, Timeline, GitGraph, XY Chart, Kanban,
  Architecture, C4, Block, ZenUML, Ishikawa, Venn, Wardley, Cynefin, Railroad,
  Agentflow, Event Modeling, JSON and YAML. Unknown syntax stays a plain code
  block and narrow Flowchart screens still flip LR/RL to TD.
- **macOS packages deferred:** the first 0.7.3 packaging run could not acquire
  the `macos-26-intel` hosted runner, so the release was packaged with
  `skip_macos=true`; Windows, Linux and Android artifacts are complete and
  macOS remains on `0.7.2` until the runner pool is healthy.
- **Mermaid appearance settings:** Settings -> Mermaid now has shared
  appearance controls for connector style (`rounded`/`straight`), shadows,
  connector width, density, gradients and corner roundness. They persist with
  backwards-compatible defaults, rebuild the open note immediately and reach
  HTML/DOCX/CLI export; old `mermaidEngine` configs are ignored.
- **Mermaid semantic parity:** dedicated fixes for Flowchart long links,
  tight circle/cross markers, invisible links, edge IDs, named shapes,
  Markdown labels, styles/classes/linkStyle and subgraph directions; XY Chart
  label rotation; Gantt today marker and calendars; GitGraph rotated commit
  labels; Architecture align directives and vector icons; C4 relation style
  and layout directives; Class composition diamonds, Mindmap shapes and icons,
  Sankey flow/color edge cases, Radar curves, Quadrant bounds, Packet bit
  order, Timeline sections, Treemap formats, User Journey legends, Sequence
  boxes/frames/activations, ER attribute cards/crow's feet, State composites,
  Swimlanes first-lane rules and all four directions, Use Case actor variants,
  Markdown labels/styles and built-in icon glyphs, TreeView row indent/line
  thickness/icons, Block nested groups/dotted arrows, Wardley trend arrows,
  Event Modeling frames/swimlanes, JSON/YAML anchors/merges/error handling,
  Railroad grammars, Cynefin hierarchy, Venn overlaps, Ishikawa fishbones,
  Agentflow containers/collapsed flows/labels, and real-font gallery bounds
  checks.
- **Built-in icon glyphs and labels:** the shared registry resolves common
  Iconify/Font Awesome names, pack prefixes, style suffixes and semantic name
  segments (folder/file, code, book, image, data, config, user, git, terminal,
  star, cloud, lock, mail, calendar) in Mindmap/TreeView and inside Use Case
  icon actor frames, with a graceful generic fallback for unknown names.
  Agentflow `label`/`labelType` applies Markdown cleanup or literal labels.
- **Plugin API v18:** scene command hits (`command:<id>|<arg>`) pass the
  argument to the command through `Host::command_argument()` (Lua
  `ctx.args.value`); the argument is cleared after each run and existing
  permission/owner checks are unchanged (ADR-0075).
- **Linux CI green:** Application checks and Visual regression pass on Linux
  with headless-safe clipboard/X11 tests, font-independent caret baseline,
  platform executable names, the Git plugin's current API version, Linux
  sync key filename checks and Linux-canonical visual references.

## Under the hood

- Release-candidate gates passed on 2026-12-30: full `cargo test --workspace
  --locked -- --test-threads=8` (3348 passed, 0 failed, 61 ignored), clippy
  for new crates and `milly-mermaid` with `-D warnings`, full
  `aquilum-health` (included in the workspace run), `milly-cli i18n check`
  (2 languages, no missing or extra keys), `ui::lint` 5, Linux visual
  regression 88/88, and `git diff --check`. The dependency gate caught
  RUSTSEC-2026-0741 in the Linux D-Bus stack; `zbus`/`zvariant` were updated
  to the fixed versions and the Deny workflow is re-run on the release
  commit.
- `docs/MERMAID-NEXT.md`, `docs/MERMAID-COMPLIANCE.md` and
  `docs/MERMAID-SEMANTICS.md` record the single-engine architecture, family
  matrix and semantic audit; `vault_test/Notes/Галерея Mermaid.md` plus the
  official fixtures exercise every family.

## Install

Download the artifact matching your platform from the GitHub Release:

- **Windows 10/11:** `Milly_0.7.3_x64-setup.exe`,
  `Milly_0.7.3_arm64-setup.exe`, or `Milly_0.7.3_<arch>-portable.zip`
- **macOS 12+:** packages are deferred in this run while the
  `macos-26-intel` hosted runner pool is unavailable; macOS downloads remain
  on `0.7.2` until the packages can be built
- **Linux (x86_64):** `.deb`, `.rpm`, `Milly_0.7.3_amd64.AppImage`,
  `Milly_0.7.3_amd64.flatpak`, or the Arch `milly-bin` package
- **Android 8+:** `Milly_0.7.3_arm64.apk`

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
