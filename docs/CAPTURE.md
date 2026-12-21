# Quick capture and browser clipper (E4)

Milly accepts `milly://capture` links and saves them as regular Markdown notes
in `<vault>/Inbox/`. The parser and note builder live in
`aquilum-core/src/capture.rs`; the desktop app handles direct launches,
single-instance forwarding and the browser extension.

## URI

```text
milly://capture?url=https%3A%2F%2Fexample.test%2Fpost&title=Post&text=Clipped%20text
```

| Query key | Meaning |
| --- | --- |
| `url` / `source` | Page URL; written to `source` frontmatter and as a Markdown link |
| `title` | Note title; falls back to the URL host, first text line, then `Untitled` |
| `text` / `content` / `body` / `note` | Clipped text (URL-encoded; may contain newlines) |

Unknown query keys are ignored. Non-`milly:` arguments are left to normal
command-line parsing; malformed or unsupported `milly://` links fail with a
clear error.

The saved note is standard Markdown:

```markdown
---
title: "Post"
source: "https://example.test/post"
created: 2026-12-21
---

# Post

[Post](https://example.test/post)

Clipped text
```

- `created` is the local `YYYY-MM-DD` date.
- Duplicate names get numeric suffixes (`Post 2.md`, `Post 3.md`, ...).
- The note is created through the core file gate, so history, index updates
  and watcher events behave like any other new note.
- YAML strings are quoted and escaped; file names pass the shared
  cross-platform file-name sanitizer.

## Desktop integration

- `milly.exe "milly://capture?..."` is accepted by argument parsing.
- The first launch creates the note after opening the vault and opens it.
- When Milly is already running, the URI is forwarded through the existing
  single-instance request (`instance::Request.capture`) to the window for the
  matching vault; if no vault is specified, the first window handles it.
- On Windows the app registers `HKCU\Software\Classes\milly` with the current
  executable on desktop startup. Linux desktop files declare
  `MimeType=x-scheme-handler/milly;` and macOS `Info.plist` declares the
  `milly` URL scheme; package installs register the handler with the OS.
- A window without a vault reports that the capture was not saved and leaves
  the app usable.

## Browser extension

The Manifest V3 extension lives in the separate
[`milly-extras/browser-extension/`](https://github.com/32odin/milly-extras/tree/main/browser-extension)
folder (`milly-extras` commit `efc5e49`). Load it unpacked from
`chrome://extensions` / `edge://extensions`; the popup reads the current tab's
URL, title and selected text and opens the `milly://capture?...` link. It asks
only for `activeTab` and `scripting` and ignores pages where selection
scripting is unavailable.

## Tests

- `cargo test -p aquilum-core --lib capture` - URI parsing, frontmatter/body
  building, local date and unique `Inbox/` creation.
- `cargo test -p aquilum-native --lib args::tests` - `milly://capture`
  argument parsing and rejected/unknown arguments.
- `cargo test -p aquilum-native --lib instance::tests` - capture payload
  survives single-instance forwarding.
- `cargo test -p aquilum-native --lib a_quick_capture_lands_in_inbox_and_opens_the_new_note`
  - app saves into `Inbox/`, opens the note and numbers duplicates.
- Extras: `python scripts/validate.py` and `test_tooling.py` validate the
  browser extension manifest, popup files and capture URI.
