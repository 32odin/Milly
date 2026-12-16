# Milly release checklist

**Complete this at the very end, before any public release.** The release
identity and update path are now Milly-owned; remaining items are signing,
packaging verification and clean-install smoke tests. Do not publish a public
Milly build before the critical items below are closed.

## Critical: auto-update

Policy: Milly uses its own GitHub Releases feed and its own minisign key.
Auto-updates are never pointed at Aquilum.

- [x] Point `ENDPOINT` at
      `https://github.com/32odin/Milly/releases/latest/download/latest.json`
      in `aquilum-app/native/src/updater/release.rs`.
- [x] Replace Aquilum's `PUBLIC_KEY` with a Milly minisign public key and sign
      release artifacts with the matching Milly private key. The public key is
      embedded in the source; the private key and password stay outside git.
- [x] Rename the release signing secrets to `MILLY_UPDATE_SIGNING_KEY` and
      `MILLY_UPDATE_SIGNING_KEY_PASSWORD` in `.github/workflows/release.yml`.
- [ ] Add the Milly signing key and password to repository secrets
      (`MILLY_UPDATE_SIGNING_KEY`, `MILLY_UPDATE_SIGNING_KEY_PASSWORD`), plus
      `ANDROID_CERT_SHA256` for the Milly Android signing certificate.
      The locally generated keypair and password are in `.artifacts/release/`
      (gitignored): `milly-update.key` is the base64 secret key,
      `password.txt` is its password, and `milly-update.pub` is the public key
      already embedded in `release.rs`. Never commit the private key.
- [ ] Verify that an installed Milly never offers or installs an Aquilum update.
      A unit test guards the feed URL, key validity and key independence; the
      final check is the clean-install upgrade smoke test below.

## Release pipeline and packaging

- [x] Rebrand `.github/workflows/release.yml`: `Milly_*` artifacts, `milly`
      executable/base name, `dev.milly.app` data directories, `Milly` uninstall
      entry, Milly manifest URL and package names.
- [x] Rebrand packaging metadata: `aquilum-app/native/packaging/Info.plist`,
      `nfpm.yaml` (`milly` package, `/usr/bin/milly`, icons and desktop entry),
      `milly.desktop`, package homepage and native Cargo metadata.
- [x] Confirm `productName = "Milly"`, identifier `dev.milly.app`, executable
      name `milly`, icons and package names; Android uses application id
      `dev.milly.app`, `Milly` label/theme/permission/API authority.
- [x] Keep a deliberate data-migration rule for existing Aquilum users:
      `migrate_legacy_data` copies `com.dmitriy.aquilum-app` (then
      `com.dmitriy.quantum-app`) into `dev.milly.app` when the Milly directory is
      empty, with tests for both.
- [ ] Make sure every artifact carries Milly's description, repository URL and
      AGPL attribution after one full release run.

## User-facing links and documents

- [x] Update `README.md` and `README.ru.md`: download links, release badges,
      issues, screenshots, artifact names, Android data path and Aquilum product
      wording (upstream attribution is kept).
- [x] Update `DEVELOPMENT.md`, `aquilum-app/README.md`, Cargo `homepage`,
      Linux window identity, the Settings repository link and user-visible
      Aquilum identifiers.
- [ ] Move the `CHANGELOG.md` `[Unreleased]` section into release notes and keep
      `NOTICE`/`AUTHORS` intact.

## Version and release

- [ ] Choose Milly's first version. The current `0.3.44` is inherited from
      Aquilum; record the chosen version in Cargo metadata and package files.
- [ ] Create the tag and GitHub Release with release notes, title and
      description.
- [ ] Decide what is promised for the first public build (alpha/beta/stable).

## Verification before publishing

- [ ] Run the full workspace tests, `cargo deny check`, clippy for new code and
      the source-health audit for the release commit.
- [ ] Run the Release workflow and confirm every package type and signature.
- [ ] Clean install on Windows, macOS and Linux (and Android if shipping it).
- [ ] Install over the previous Milly build and check the update path; it must
      fetch Milly, never Aquilum.
- [ ] Check migration from an Aquilum data directory (`com.dmitriy.aquilum-app`)
      into `dev.milly.app`: settings, UI state and vault list are preserved.
- [ ] Uninstall and confirm no stale app or uninstall entries remain.
- [ ] For public distribution, check signing/notarization: Windows
      Authenticode/SmartScreen and macOS signing/notarization.
- [ ] Re-run the relevant tests and visual checks for the release commit.
