# Local semantic search

E8 adds optional local semantic search over Markdown notes without bundling a
model or using the network from Milly. The core module lives in
`aquilum-app/core/src/semantic.rs`; the headless companion CLI exposes it
(`milly-cli semantic ...`). The default installer does not gain any model
assets or heavy dependencies.

## Model pack

The model is a user-supplied JSON file of token vectors. It is not downloaded
automatically; install a local file explicitly:

```json
{
  "name": "my-local-model",
  "dimensions": 4,
  "vectors": {
    "rust": [1, 0, 0, 0],
    "search": [0.8, 0.2, 0, 0],
    "garden": [0, 0, 0, 1]
  }
}
```

- `dimensions` is optional when every vector has the same length (1..=1024).
- Tokens are lowercased word tokens; vectors are L2-normalized on load.
- `tokens` is accepted as an alias for `vectors`. The model name is optional.
- Missing model: semantic commands fail with an explicit hint showing where
  `model.json` belongs (`<app-data>/semantic/model.json`) and which command
  installs it.

```bash
milly-cli --vault ./vault --data-dir ./data semantic model install ./model.json
milly-cli --vault ./vault --data-dir ./data semantic model remove
```

## Index

The index is device-local (`<app-data>/semantic/index.json`), not in the vault.
It stores chunks with path, 1-based line, byte range (`byteStart`/`byteEnd`),
heading, excerpt and vector. Chunks split on blank lines and headings, cap at
1600 characters and skip chunks with no known model tokens.

```bash
milly-cli --vault ./vault --data-dir ./data semantic index --rebuild
milly-cli --vault ./vault --data-dir ./data semantic status --json
milly-cli --vault ./vault --data-dir ./data semantic remove
```

- Rebuilding replaces the index from the current vault; deleting it is always
  safe. Changing the model file invalidates the old index until rebuild.
- `status` reports document/chunk counts, vector bytes, index file bytes and
  an estimate of in-memory index bytes (`memoryBytes`) for size/memory
  measurements.
- Hidden/service folders (`.git`, `.milly`, `.obsidian`, trash/history) are
  excluded by the same Markdown scan as the FTS index.

## Search and hybrid FTS

```bash
milly-cli --vault ./vault --data-dir ./data semantic search "rust search"
milly-cli --vault ./vault --data-dir ./data semantic search "rust search" --hybrid --json
```

- Semantic results are cosine-ranked chunks in the source note; each hit
  includes `path`, `line`, `byteStart`, `byteEnd`, `heading` and `excerpt`
  so a UI/agent can jump to the exact fragment.
- `--hybrid` runs the existing Tantivy FTS query, keeps semantic fragments and
  lexical-only results, boosts paths found by both and annotates each hit with
  `semantic`/`lexical` flags. This is a local re-rank.
- No network code is used by semantic search; downloading or choosing a model
  is a separate user action.

## Search popup modes

The app search popup (`Ctrl/Cmd+O`) keeps its normal FTS and `Regex` modes and
adds `Semantic` and `Hybrid` toggles. All modes are mutually exclusive.

- `Semantic` shows cosine-ranked fragments with their heading/excerpt and line
  label; opening a result jumps to the fragment start in the note.
- `Hybrid` merges FTS results with semantic fragments, labels each row as
  `semantic`, `text` or `semantic + text`, and opens the source fragment.
- Missing model, missing index and a model/index hash mismatch render explicit
  guidance in the popup (model path and the `milly-cli semantic ...` commands)
  instead of an empty result list. Other read failures show the reason.

## Settings

**Settings -> Data -> Local semantic search** manages the optional local files
without using the network:

- **Model:** shows the installed model name, dimensions, token count and file
  size, or the expected `model.json` path. **Choose model.json…** opens a local
  file picker, validates the pack and copies it to
  `<app-data>/semantic/model.json`.
- **Index:** shows note/fragment counts, disk size and estimated memory size.
  **Rebuild index** scans the open knowledge base with the installed model;
  **Remove index** deletes the rebuildable index. Both run in the background
  and disable the actions while working. A model/index hash mismatch is shown
  as an explicit rebuild hint.
- The CLI commands above remain available for headless/agent workflows. No
  model is bundled and no network access is used.

## Tests

- `cargo test -p aquilum-core --lib semantic`
- `cargo test -p milly-cli --locked semantic`
- `cargo test -p aquilum-native --lib panels::search`
- `cargo test -p aquilum-native --lib semantic_settings`
