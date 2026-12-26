# Companion CLI (`milly-cli`)

`milly-cli` is the headless companion binary for Milly. It lives in
`aquilum-app/cli` (workspace crate `milly-cli`, not part of the default GUI
build) and reuses `aquilum-core` directly, so basic commands do not need a
running Milly window.

```text
milly-cli [--data-dir <dir> | --profile <name>] [--vault <dir>] [--app <path>] [--json] <command> [options]
```

## Commands

| Command | What it does |
| --- | --- |
| `search <query...> [--folder <dir>] [--limit <n>]` | Builds/reuses the vault search index and runs `search_notes`; prints paths, headings and snippets, or JSON with `--json`. |
| `append <note> [text...] --yes` | Appends text to a note through the MCP `update_note` path. Without `--yes` it refuses; text can come from arguments or stdin. The write is journaled with a rollback snapshot. |
| `export <note> [--format html\|docx] [--out <path>] [--force] [--allow-external-images]` | Renders a note with `milly-export` (frontmatter excluded, figure labels follow `ui.language`). Format defaults to HTML, or DOCX when `--out` ends with `.docx`; without `--out` the file is written next to the note. Existing output requires `--force`; the source note is never overwritten. By default images are embedded only from the note folder/vault (symlinks escaping it are skipped) and HTML is exported as an offline profile with raw HTML escaped, safe links only and a restrictive CSP; `--allow-external-images` explicitly opts into embedding local image files outside the vault. |
| `open <note> [--app <path>]` | Resolves the note and starts the Milly app binary with `--vault <dir> --open <note>` (plus `--profile` or `--data-dir` when given). The binary defaults to `MILLY_APP` or a sibling `milly` next to `milly-cli`. |
| `plugin list` | Lists built-in plugins and `.milly/plugins/*` packs with their effective on/off state from `.milly/vault.toml` (disabled list, allowlist, safe mode). |
| `i18n check [--json]` | Audits every embedded locale against canonical English and reports missing or unexpected extra keys; exits non-zero on issues. |
| `semantic status [--json]` | Shows whether a local semantic model pack and index are installed, with chunk/note counts and file/memory byte measurements. |
| `semantic model install <file>` / `semantic model remove` | Installs a user-supplied JSON model pack into device-local app data, or removes it; no network is used. |
| `semantic index [--rebuild]` | Rebuilds the device-local semantic index from Markdown notes using the installed model pack. |
| `semantic remove` | Deletes the semantic index; the next search requires `semantic index --rebuild`. |
| `semantic search <query...> [--hybrid] [--limit <n>]` | Cosine-searches indexed chunks and prints source path/line/excerpt; `--hybrid` fuses results with FTS and marks semantic/lexical sources. |
| `ingest status [--json]` | Reports OCR model readiness and local speech-model availability. |
| `ingest ocr-model install <file>` / `ingest ocr-model remove` | Installs or removes an optional local glyph-template OCR model pack; no network is used. |
| `ingest ocr <image> [--source <name>] [--page <n>] [--title <t>] [--out <note> --yes]` | Runs local OCR over a PNM/PNG/JPEG/WebP/GIF/BMP image and prints or writes a Markdown note with a source/page link. |
| `ingest audio <file.wav> [--source <name>] [--title <t>] [--out <note> --yes]` | Transcribes a 16-bit PCM WAV locally with the Accurate dictation model and prints or writes a Markdown note with a source/timecode link. |

Notes are resolved like Milly links: a vault-relative path (`.md` is optional)
first, then a unique title match. Paths outside the vault are rejected.

## Global options

- `--data-dir <dir>` — Milly data directory (defaults to the same platform
  app-data directory as the app, including portable mode). Mutually exclusive
  with `--profile`.
- `--profile <name>` — named profile at `<app-data>/profiles/<name>` (portable:
  `data/profiles/<name>`); shares the same isolated settings, vault list,
  instance lock/port, secrets, MCP port/journal and state as `milly --profile`.
  Unicode names are allowed; path separators, reserved Windows names and
  trailing dots/spaces are rejected.
- `--vault <dir>` — vault root; defaults to `MILLY_VAULT` or the most recent
  known workspace in the app data directory.
- `--app <path>` — GUI binary used by `open`; defaults to `MILLY_APP` or a
  sibling `milly`/`milly.exe`.
- `--json` - machine-readable output for `search`, `export`, `open`,
  `plugin list`, `semantic` and `ingest` commands.
- `--` — stops option parsing, for text that starts with a dash.

## Safety

Read-only commands (`search`, `export`, `open`, `plugin list`, `semantic
status/search`, `ingest status`, `ingest ocr/audio` without `--out`) never
modify the vault. `append` and `ingest ... --out` require the explicit `--yes`
flag in addition to the existing `mcp.allowWrite` setting; they call
`aquilum_core::mcp::invoke_confirmed`, which
keeps the journal, proposal preview/rollback and `is_dangerous` checks but skips
the interactive UI confirmation dialog. Normal interactive MCP calls keep
asking for confirmation unchanged.

## Examples

```bash
cargo build -p milly-cli --release
milly-cli --vault ./vault search "weekly review"
milly-cli --vault ./vault search "needle" --folder Notes --limit 5 --json
printf 'follow-up\n' | milly-cli --vault ./vault append Inbox --yes
milly-cli --vault ./vault export Inbox/Note --format html --out note.html
milly-cli --vault ./vault export Inbox/Note --format html --out note.html --force --allow-external-images
milly-cli --vault ./vault open Inbox/Note
milly-cli --vault ./vault plugin list
milly-cli --profile beta --vault ./vault search "weekly review"
```

An agent skill describing this workflow lives in
[`skills/milly/SKILL.md`](../skills/milly/SKILL.md).
