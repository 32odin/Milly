<p align="center">
  <img src="docs/assets/branding/milly-logo.png" alt="Milly" width="112">
</p>

<h1 align="center">Milly</h1>

<p align="center">
  A quiet, local-first Markdown workspace for Windows, macOS, Linux and Android.<br>
  Plain files on your disk, a fast native editor, and the tools to keep ideas connected.
</p>

<p align="center">
  <a href="https://github.com/32odin/Milly/releases"><b>Download</b></a>
  · <a href="#install">Install</a>
  · <a href="#development">Development</a>
  · <a href="README.ru.md">Русский</a>
</p>

Milly works directly with ordinary `.md` files inside a folder you choose (on Android, vaults live in the app's own folder). There is no account, no proprietary note format and no WebView: the desktop interface is native Rust on Masonry, winit and vello_cpu, and your notes remain yours to back up, sync or read with any other tool.

Milly is an open-source (AGPL-3.0-only) fork of [Aquilum](https://github.com/Freaction/Aquilum) by Dmitriy Chaplinskiy.

> [!NOTE]
> Milly is a young, actively evolving project in public beta. It is not yet stable: features, file formats, behavior, and plugin APIs may change between releases. Keep backups of important vaults and report problems in [Issues](https://github.com/32odin/Milly/issues).

<p align="center">
  <img src="docs/assets/screenshots/readme/editor.png" alt="Milly editor showing a Markdown note, table and file tree" width="880">
</p>

## Find

Search runs against a local full-text index and updates as you type. Results show context around every match, so you can judge a hit before opening it. `Ctrl+O` opens global search, `Ctrl+F` searches inside the current note, and regex mode is one click away.

<p align="center">
  <img src="docs/assets/screenshots/readme/search.png" alt="Full-text search with highlighted matches" width="880">
</p>

## Connect

Wiki links, backlinks and a navigable graph turn a folder of notes into a map. Pan, zoom, filter and open notes directly from the graph, or switch to the outline, history and analysis panels when you need a closer view.

<p align="center">
  <img src="docs/assets/screenshots/readme/graph.png" alt="Knowledge graph of a demo vault" width="880">
</p>

## Organize

Inline `#tags` and YAML frontmatter stay ordinary Markdown, while the side panel collects every tag in scope with its note count. The file tree, reorderable tabs and session restore keep longer projects close at hand.

<p align="center">
  <img src="docs/assets/screenshots/readme/tags.png" alt="Tags panel beside a Markdown note" width="880">
</p>

## Make it yours

The interface is a full workspace, not a single editor theme: light, dark, night or system theme; English or Russian; accent color, density, fonts, reading layout and more.

<p align="center">
  <img src="docs/assets/screenshots/readme/settings.png" alt="Milly appearance settings" width="880">
</p>

## Also in Milly

- Live queries (`TABLE`, `LIST`, `TASK`), structured metadata, templates and typed frontmatter.
- Standard Markdown, tables, tasks, callouts, footnotes, math and Mermaid diagrams.
- Note history, trash with restore, and conflict copies for competing edits.
- EPUB, MOBI, AZW3 and FB2 library with a two-column reader and saved reading positions.
- PDF export, local attachments and image cropping.
- Optional local MCP server for AI tools, with merge-safe edits.
- Plugin API, built-in examples and installable `.millypack` packages.
- Multi-window sessions, reorderable tabs and quick open with `Ctrl+P`.
- Open `.md` and `.markdown` files straight from Explorer, Finder or a Linux
  file manager as single notes outside a vault; installed packages register
  the handler (the portable ZIP stays registry-free).
- On Android, open `.md`, `.markdown` and `.txt` documents from the file
  manager's **Open with** menu: notes open read-only in Reading view, switch to
  Live or Source for editing, and can be added to a vault folder through the
  searchable folder picker.

Screenshots show the light theme on a small demo vault.

## Install

Download a build for your platform from [Releases](https://github.com/32odin/Milly/releases):

- **Windows 10/11:** x64 or ARM64 installer, or a portable ZIP that keeps its data in a `data` folder next to `milly.exe` (no registry or system data writes; auto-update and startup entry are disabled in portable mode).
- **macOS 12+:** `.dmg` for Apple Silicon or Intel.
- **Linux (x86_64):** `.deb`, `.rpm`, AppImage or Flatpak bundle; Arch Linux users can build the `milly-bin` package from the release `PKGBUILD`.
- **Android 8+:** arm64 APK.

On Windows, the installer installs per user. Windows and macOS beta builds are not OS-code-signed yet, so SmartScreen or Gatekeeper may warn:

- **Windows:** choose **More info → Run anyway** if you downloaded the installer from this repository.
- **macOS:** right-click `Milly.app` and choose **Open**, or run `xattr -dr com.apple.quarantine /Applications/Milly.app` for a build downloaded from this repository.

Release assets include `SHA256SUMS.txt`; verify a download with `sha256sum -c SHA256SUMS.txt` on Linux/macOS or compare `Get-FileHash <file> -Algorithm SHA256` on Windows. Auto-updates are still authenticated with the Milly minisign key.

### Named profiles

Run independent settings and vault lists side by side with `--profile <name>`:

```powershell
milly --profile stable
milly --profile beta
```

A profile stores its data in `<app-data>/profiles/<name>` (for example
`%APPDATA%\dev.milly.app\profiles\beta` on Windows, `data/profiles/<name>` in
portable mode) with its own instance lock/port, settings, vault list, secrets,
search/history caches, synchronization records, MCP port/journal and window
state. A second launch with the same profile talks to the running instance;
different profiles run as separate processes. The profile name appears in the
window title and Windows menu (`Milly (beta)`). `--profile` and `--data-dir`
are mutually exclusive; `--data-dir` remains the exact custom-directory option.
`milly-cli --profile <name>` uses the same profile, and `--mcp-stdio` accepts
`--profile` so MCP clients connect to that profile's port (give simultaneous
profiles distinct MCP ports in Settings → MCP).

## Development

Milly is a Rust workspace: a thin API and kernel, pure editor, editor-UI, sync and plugin-system crates, and a native Masonry/winit/vello_cpu shell. Build and test commands are in [DEVELOPMENT.md](DEVELOPMENT.md) and [aquilum-app/README.md](aquilum-app/README.md); architecture and release notes live in [docs](docs/).

## Feedback

Report bugs and suggestions in [Issues](https://github.com/32odin/Milly/issues) or [Discussions](https://github.com/32odin/Milly/discussions). The app version is in **Settings → System → About**.

## License

Milly is licensed under [AGPL-3.0-only](LICENSE). See [NOTICE](NOTICE), [AUTHORS](AUTHORS) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for attribution and third-party licenses.

Milly is based on [Aquilum](https://github.com/Freaction/Aquilum) by Dmitriy Chaplinskiy. The Aquilum name and logo identify the original project and are not licensed for modified versions.
