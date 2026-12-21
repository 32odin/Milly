---
name: milly
description: Work with a local Milly Markdown vault from the terminal using milly-cli — search notes, append text safely, export notes to HTML/DOCX, open a note in the app, and inspect vault plugins.
---

# Milly companion CLI

Use `milly-cli` when the user wants to search, append to, export, open or
inspect notes in a local Milly vault. It runs headless on the Milly core and
does not need a running Milly window, except `open`, which starts the app.

## Select the vault

Pass the vault explicitly with `--vault <dir>` or set `MILLY_VAULT`. Without
either, the CLI uses the most recently opened workspace from the Milly data
directory (`--data-dir` overrides the platform app-data path).

## Commands

- Search full text (paths, headings, snippets; `--json` for structured data):

  ```bash
  milly-cli --vault /path/to/vault search "weekly review"
  milly-cli --vault /path/to/vault search "needle" --folder Notes --limit 5 --json
  ```

- Append text to a note. This is a write: always confirm with the user first
  and pass `--yes`. Without `--yes` the CLI refuses. Text can be arguments or
  stdin; the write is journaled with a rollback snapshot.

  ```bash
  milly-cli --vault /path/to/vault append "Inbox/Note" "Follow up tomorrow" --yes
  printf 'line from stdin\n' | milly-cli --vault /path/to/vault append Inbox --yes
  ```

- Export a note to HTML or DOCX (frontmatter is excluded; format defaults to
  HTML unless `--out` ends with `.docx`):

  ```bash
  milly-cli --vault /path/to/vault export "Inbox/Note" --format html --out /tmp/note.html
  milly-cli --vault /path/to/vault export "Inbox/Note" --out /tmp/note.docx
  ```

- Open a note in Milly (starts the app with `--vault` and `--open`; use
  `--app <path>` or `MILLY_APP` when the app binary is not a sibling `milly`):

  ```bash
  milly-cli --vault /path/to/vault open "Inbox/Note"
  ```

- Inspect plugin activation from `.milly/vault.toml` and installed vault packs:

  ```bash
  milly-cli --vault /path/to/vault plugin list
  milly-cli --vault /path/to/vault --json plugin list
  ```

## Rules

- Never pass `--yes` to `append` without explicit user approval for that exact
  edit.
- Notes resolve by vault-relative path (`.md` optional) or unique title; paths
  outside the vault are rejected.
- Use `--` before text that starts with `-`.
- Full reference: `docs/CLI.md` in the Milly repository.
