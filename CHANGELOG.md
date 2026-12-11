# Changelog

All notable changes to the **Milly** fork (derived from Aquilum upstream) are
documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

### Changed

- Renamed the project to **Milly** (the name "Aquilum" and its logo are not
  licensed for modified versions).
- Changed the desktop application identifier from `com.dmitriy.aquilum-app`
  to `dev.milly.app` (data directory, packaging identifier).
- Updated user-facing branding strings: window title, dialogs, crash
  messages, autostart name, MCP messages, HTTP User-Agent.

### Added

- `NOTICE` and `AUTHORS` files (attribution).
- `CHANGELOG.md` (this file).

### Deferred (planned, not yet done)

- Android package rename (`com.dmitriy.aquilum` → …) and related identifiers.
- Update-check URLs still point to the upstream repository until the Milly
  repository and its releases exist.
- Full rebranding of `README.md` / `README.ru.md` / `DEVELOPMENT.md` and the
  CI workflows.
- Packaging icons (`.ico` / `.icns` / sized PNGs) generated from the Milly
  logo.
