# OCR and local transcription

E9 adds two local ingestion pipelines over the existing optional models:

- **OCR** turns a scanned/exported page image into a Markdown note with a
  source/page link. It uses an optional, user-supplied glyph-template model
  pack in device-local app data (`<app-data>/ocr/model.json`); no model is
  bundled and no network is used.
- **Local transcription** turns a PCM WAV audio file into a Markdown note with
  a source/timecode link. It reuses the existing local dictation models
  (`Speech`, Sherpa-ONNX) and requires the **Accurate** tier installed from
  **Settings -> Dictation**. No audio leaves the machine.

Source files are only read; Milly never edits or moves them. Both pipelines
write a new note through the same journaled/confirmed `create_note` path as
other CLI writes (`--out <note> --yes`), or print the Markdown note to stdout
when `--out` is omitted.

## OCR model pack

```json
{
  "name": "my-ocr",
  "glyphs": {
    "H": ["101", "101", "111", "101", "101"],
    "I": ["111", "010", "010", "010", "111"],
    "A": ["010", "101", "111", "101", "101"]
  }
}
```

Glyph rows use `1`/`#`/`X` for ink and `0`/`.`/space for paper; every glyph in
a pack must share the same dimensions (1..=64). `width`/`height` are optional
and checked against the templates when present.

```bash
milly-cli --vault ./vault --data-dir ./data ingest ocr-model install ./ocr-model.json
milly-cli --vault ./vault --data-dir ./data ingest ocr-model remove
```

Without a model, OCR fails with a hint showing the expected
`<app-data>/ocr/model.json` path.

## OCR input and output

```bash
milly-cli --vault ./vault --data-dir ./data ingest ocr ./scan.pgm \
  --source "Scans/Scan 1.pdf" --page 2 --title "Scanned page"

milly-cli --vault ./vault --data-dir ./data ingest ocr ./scan.png \
  --out "Scans/Scan 1" --yes
```

- Input images: PNM (`P1`, `P2`, `P4`, `P5`) natively, plus PNG, JPEG, WebP,
  GIF and BMP through the `image` crate; images are converted to grayscale in
  memory. Page images rendered from a PDF can point at the PDF page in
  `--source`/`--page`.
- Output frontmatter: `title`, `source`, `ocr: true`, `page`; the body starts
  with `[p. N](<source#page=N>)` so the note links back to the source
  fragment. `--json` without `--out` reports recognised text, confidence,
  lines, source, page and the generated note.
- Recognition is deterministic template matching on segmented lines/glyphs;
  it is intended for clean scans/renders and reports confidence and `?` for
  cells below the match threshold.

## Local audio transcription

```bash
milly-cli --vault ./vault --data-dir ./data ingest audio ./recording.wav \
  --title "Interview" --out "Inbox/Interview transcript" --yes
```

- Input: 16-bit PCM RIFF/WAVE, mono or stereo, 4-48+ kHz (resampled in memory
  to 16 kHz). Other formats return an explicit unsupported-audio error.
- Without the Accurate dictation model the command fails with:
  `local transcription requires the Accurate dictation model; open Settings
  -> Dictation and download the Accurate tier`.
- Output frontmatter: `title`, `source`, `transcribed: true`,
  `duration_ms`; the body starts with `[00:00](<source#t=0>)` and the
  recognised text. The current session recognizer returns a full utterance
  without per-word timing, so the source anchor starts at `00:00`; the note
  format is ready for timed segments later.
- Audio decoding and recognition run in memory; source files are not changed.

## CLI status

```bash
milly-cli --vault ./vault --data-dir ./data ingest status --json
```

Reports the installed OCR model (name/size/glyph count/bytes), whether the
local speech engine is supported on the platform and whether the Accurate
dictation model is ready.

## Tests

- `cargo test -p aquilum-core --lib ingest`
- `cargo test -p aquilum-core --lib speech::file`
- `cargo test -p milly-cli --locked ingest`
