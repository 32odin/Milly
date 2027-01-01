# Milly discoverability kit

Passive, intent-driven visibility only: listings where people already search for
open-source note-taking and Markdown alternatives. No launch posts or social
media campaigns.

## Status

GitHub repository metadata (updated 2026-12-31):

- Description: `Open-source, local-first Markdown knowledge base for Windows,
  macOS, Linux and Android: native Rust editor, wiki links, graph,
  Dataview/Bases, Mermaid, book reader, export and MCP`
- Homepage: `https://github.com/32odin/Milly`
- Topics: `android`, `dataview`, `desktop-app`, `knowledge-base`, `linux`,
  `local-first`, `markdown`, `markdown-editor`, `markdown-notes`, `mcp`,
  `mermaid`, `note-taking`, `notes`, `obsidian-alternative`, `open-source`,
  `pkm`, `rust`, `windows`
- Issues and Discussions are enabled.

Decision (2026-12-31): the repository stays a GitHub fork (`isFork: true`).
The fork relation is intentionally kept as visible lineage and attribution to
Aquilum; discovery relies on catalogs, awesome lists and package stores rather
than GitHub search, which hides forks by default.

## Canonical copy

### Name and tagline

- Name: **Milly**
- Tagline (EN): *A quiet, local-first Markdown workspace.*
- Tagline (RU): *Тихая локальная среда для заметок в Markdown.*

### One-line descriptions

- EN: `Open-source, local-first Markdown knowledge base for Windows, macOS,
  Linux and Android.`
- RU: `Открытая локальная база знаний и редактор Markdown для Windows, macOS,
  Linux и Android.`

### Short description (EN)

> Milly is a free, open-source (AGPL-3.0-only) local-first Markdown knowledge
> base and editor for Windows, macOS, Linux and Android. It works directly with
> plain `.md` files in a folder you choose, has no account and no WebView, and
> is built with a native Rust interface.

### Short description (RU)

> Milly — бесплатная открытая (AGPL-3.0-only) локальная база знаний и редактор
> Markdown для Windows, macOS, Linux и Android. Работает напрямую с обычными
> файлами `.md` в выбранной папке, без аккаунта и WebView, на нативном
> интерфейсе на Rust.

### Medium description (EN)

> Milly is a quiet, local-first Markdown workspace. Notes stay as ordinary
> files on disk: there is no account, no proprietary format and no WebView.
> Live, Source and Reading modes, wiki links, backlinks, a knowledge graph,
> full-text and regex search, Dataview and Bases queries, Mermaid diagrams,
> math, callouts, history and trash sit beside a native Rust editor. It also
> includes an EPUB/MOBI/AZW3/FB2 book reader, PDF/DOCX/HTML export, `.millypack`
> plugins and an optional local MCP server for AI tools. Available for Windows,
> macOS, Linux and Android under AGPL-3.0-only.

### Medium description (RU)

> Milly — тихая локальная среда для работы с Markdown. Заметки остаются
> обычными файлами на диске: без аккаунта, проприетарного формата и WebView.
> Режимы Live, Source и Reading, вики-ссылки, обратные ссылки, граф знаний,
> полнотекстовый и regex-поиск, запросы Dataview и Bases, диаграммы Mermaid,
> формулы, callout-блоки, история версий и корзина сочетаются с нативным
> редактором на Rust. Есть читалка EPUB/MOBI/AZW3/FB2, экспорт в PDF, DOCX и
> HTML, плагины `.millypack` и необязательный локальный MCP-сервер для
> ИИ-инструментов. Доступна для Windows, macOS, Linux и Android под
> AGPL-3.0-only.

### Alternatives keywords

Use only where the venue asks for alternatives or categories; do not claim
compatibility that does not exist:

> Open-source alternative to Obsidian, Notion, Logseq, Joplin, Zettlr, Typora
> and MarkText for local Markdown files.

### Facts for forms

- License: AGPL-3.0-only
- Language: Rust (native Masonry/winit/vello_cpu shell, no Electron/WebView)
- Platforms: Windows 10/11 (x64, ARM64), macOS 12+ (Intel, Apple Silicon),
  Linux x86_64, Android 8+ (arm64)
- Pricing: free
- Source: https://github.com/32odin/Milly
- Releases: https://github.com/32odin/Milly/releases
- Issues: https://github.com/32odin/Milly/issues
- Discussions: https://github.com/32odin/Milly/discussions
- Demo vault: `vault_test/` in the repository
- UI languages: English, Russian

## Submission checklist

### 1. AlternativeTo

- URL: https://alternativeto.net/manage/new/
- Name: Milly
- License: AGPL-3.0-only (Open Source)
- Platforms: Windows, macOS, Linux, Android
- Alternatives to list: Obsidian, Notion, Logseq, Joplin, Zettlr, Typora,
  MarkText
- Description: use the medium description above
- Icon and screenshots: `docs/assets/branding/milly-logo.png` and
  `docs/assets/screenshots/readme/*.png`

### 2. Open-source alternative directories

Submit the repository URL and the short description to:

- https://openalternative.co/submit
- https://www.opensourcealternatives.to/submit
- https://www.libhunt.com/ (claim the project)
- https://slant.co/ (add as an option on Markdown/note-taking comparisons)

### 3. Distribution stores (passive discovery)

- **Flathub** — not listed yet. The Flatpak manifest and AppStream metadata live
  in `aquilum-app/native/packaging/flatpak/` (`dev.milly.app.yml`,
  `dev.milly.app.metainfo.xml`, `dev.milly.app.desktop`). Check sandbox access
  for vault folders and the optional local MCP port before submitting to
  `flathub/flathub`.
- **FlatPark** — independent listing is allowed (license and toolkit do not
  matter; Linux build and Flatpak sandbox support required). This is NOT the
  curated ArtCraft collection. See https://flatpark.org/docs/packagers/submitting/
- **AUR** — publish the existing `milly-bin` package from the release
  `PKGBUILD`/`SRCINFO`.
- **winget-pkgs** — add manifests for the x64 and ARM64 installers; validate
  with `winget validate` and `winget install --manifest`.
- **Repology** — picks up AUR/Flathub/other repositories automatically after
  packages appear.

### 4. Awesome lists (3-5 targeted PRs, follow each list's rules)

Candidate entry lines (adapt to the list's format and category):

- `mundimark/awesome-markdown-editors`:
  `- [Milly](https://github.com/32odin/Milly) - Native Rust local-first Markdown knowledge base with wiki links, graph, Dataview/Bases and Mermaid; Windows, macOS, Linux, Android. (AGPL-3.0-only)`
- `TaKO8Ki/awesome-alternatives-in-rust`:
  `- [Milly](https://github.com/32odin/Milly) — local-first Markdown knowledge base and editor (alternative to Obsidian/Notion).`
- `slimhk45/awesome-obsidian-alternatives`:
  `Milly — Rust-native local-first Markdown workspace with wiki links, graph, Dataview/Bases and a book reader; Windows, macOS, Linux, Android.`
- `doanhthong/awesome-pkm`:
  `- [Milly](https://github.com/32odin/Milly) - Local-first Markdown knowledge base and editor with graph, Dataview/Bases, Mermaid and book reader.`
- Local-first lists (`alexanderop/awesome-local-first`,
  `alantriesagain/awesome-local-first`, `schickling/awesome-local-first`):
  use the short EN description plus platforms.

Before opening an awesome-list PR, read that repository's `CONTRIBUTING.md`,
alphabetical ordering rules and the required format.

## Rules

- Keep every listing truthful and current; update descriptions and links after
  each major release.
- Do not mass-post on Product Hunt, Hacker News, Reddit or Telegram as part of
  this checklist.
- Do not claim Obsidian plugin compatibility or import support that is not
  implemented.
