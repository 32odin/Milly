# ADR-0068: Speech engine crate and model/plugin contracts

**Status:** Implemented
**Date:** 2026-12-24

## Context

`core/src/speech` currently contains the complete local dictation stack:

- the host-owned model catalog and installer (`catalog`, `store`, `fetch`,
  `unpack`): pinned sherpa-onnx runtime libraries, streaming draft models for
  multilingual/English text, the Accurate final model and the DTLN echo-cancel
  models; `Tier::Light`/`Tier::Accurate`, SHA-256/byte checks and `.part`
  atomic replacement;
- the audio pipeline and recognition wrappers (`engine`, `draft`, `fine`,
  `resample`, `dtln`, `align`, `gain`, `mix`, `voice`, `track`, `finals`,
  `session`, `file`), including the WAV decoder and local file transcription;
- host glue: HTTP downloads use `aquilum_core::web_agent` (shared TLS roots and
  corporate proxy/`NO_PROXY` routing), default thread counts use
  `aquilum_core::threads`, and `native/src/dictation` owns audio capture,
  devices, UI progress, worker orders, language selection and editor insertion.

The plugin surface is deliberately narrow: `milly-api` exposes `SpeechApi` for
toggle/pause/resume, status (`active`/`paused`/`ready`/`source`) and
observation-only `SpeechEvent` subscriptions, gated by the `microphone`
permission. `milly-kernel::SpeechQueue` queues controls and keeps subscribers;
the opt-in `milly.speech` plugin only controls dictation and observes results.
There is no plugin model/provider contract, and `API_VERSION` is 15.

Extracting speech without deciding that boundary would either pull
`aquilum-core`, network/TLS policy and host scheduling into a "pure" crate or
accidentally expose model paths/downloads/native engine loading to untrusted
plugins.

## Decision

- Add a leaf crate `milly-speech` under `aquilum-app/speech` as a workspace
  member/default member. It owns the local speech engine, audio pipeline,
  WAV/file transcription, model catalog and model install/unpack logic. It must
  not depend on `aquilum-core`, `milly-api`, `milly-kernel`,
  `milly-plugin-system`, `aquilum-native`, `milly-editor*`, `milly-export` or
  UI crates. Its runtime dependencies are limited to the speech/data crates
  already pinned in the workspace (`serde`, `serde_json`, `sha2`, `tar`,
  `bzip2`, `libloading`, `ort`); `aquilum-health` classifies it as a leaf and
  `aquilum-core` is allowed to depend on it.
- `milly-speech` owns:
  - **Model contract (host-internal):** static `Tier` values, language draft
    selection (`english` flag), pinned model/runtime descriptors with source
    URLs, SHA-256 hashes and byte sizes, platform engine selection,
    `supported()`, `root(data_dir)` and installed/missing/disk/tidy/remove
    lifecycle. Models are app-data assets, never vault content and never
    provided by plugins.
  - **Installation:** unpack, checksum/byte validation, atomic `.part` rename,
    progress callbacks and cancellation. Network transfer is injected through
    a small downloader callback/trait supplied by the host; the crate itself
    does not depend on `ureq`, `milly-sync` or `core::web_agent`, so corporate
    TLS roots/proxy routing stay in the core adapter.
  - **Engine and pipeline:** sherpa-onnx library loading/FFI declarations,
    draft/fine recognizers, resampling, DTLN echo cancellation, alignment/gain/
    mix/voice/track phrase handling, `Session`/`Update`, `Failure`, `Wav`,
    `decode_wav`, `transcribe_samples` and `transcribe_wav`. Callers supply
    thread counts; host priority/thread-pool policy stays outside the crate
    (plain named worker threads or an injected spawner), and progress/cancel
    remain callbacks.
  - **Tests:** unit tests for catalog/tier layout, unpack/install, WAV decode,
    gain/align/mix/track and session logic move with the code. Ignored model/
    recording tests remain gated by the existing environment variables and
    are run only in the manual speech smoke.
- `aquilum-core::speech` stays as a thin adapter re-exporting the public
  `milly-speech` API and wiring the existing `web_agent::agent_for("speech", …)`
  downloader plus `threads::count(Work::Burst)` defaults. Existing
  `aquilum_core::speech::*` paths remain source-compatible.
- `native/src/dictation` keeps capture (`cpal`), devices, live monitoring,
  download UI/progress, worker orders, language selection from
  `milly-i18n`, capsule/events and editor insertion. `kernel::SpeechQueue` and
  `api::SpeechApi` keep their current contract.
- **Plugin/model boundary:** plugins do not own, select, download or provide
  speech models or engines. The built-in catalog, paths, hashes and native
  library loading remain host-owned and validated. `SpeechApi` stays
  control/status/observation-only (`Toggle`/`Pause`/`Resume`, state getters,
  `subscribe`/`cancel`), `SpeechEvent` stays observation-only (the host applies
  text to the editor), and the `microphone` permission gate remains.
  `API_VERSION` stays **15**; `milly.speech` stays opt-in/disabled by default
  in the vault profile.
- A future plugin-supplied model, custom provider or engine contract requires
  its own ADR (and API version bump if it touches `milly-api`), including an
  explicit permission and validation/sandbox rules; it is out of scope for
  this extraction.

## Consequences

- Speech engine/pipeline tests can run in isolation without core, UI, network
  or native host code; `aquilum-core::speech` and `native::dictation` become
  adapters over the leaf crate.
- Download security and enterprise routing are preserved: pinned hashes and
  sizes stay in the catalog, while the host injects the existing TLS/proxy
  aware HTTP agent.
- No plugin API or `API_VERSION` change is involved; untrusted plugins still
  cannot access models, file paths, native libraries or audio devices beyond
  the existing permission-gated controls and observed text.
- The workspace gains one crate using dependencies already present in the
  lockfile; health architecture/dependency gates must include `milly-speech`
  before implementation lands.
- Extraction can proceed in small slices: crate skeleton + catalog/store/file
  helpers, then engine/session pipeline, then adapter thinning and health/docs
  updates.

## Related

- ADR-0013 (speech/books as plugins), ADR-0014 (editor/speech host services),
  ADR-0017 (speech controls), ADR-0018 (observation-only speech events),
  ADR-0043 (cancellable subscriptions)
- ADR-0066 (`Language` metadata including `speech_english`)
- ADR-0058/ADR-0044 (crate-boundary and health-gate pattern)
- `docs/ARCHITECTURE.md` §2, `docs/INGEST.md`, `docs/LUA-PLUGINS.md`
