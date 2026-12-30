# Milly release checklist

**Complete this at the very end, before any public release.** The release
identity and update path are now Milly-owned; the critical items are packaging
verification, clean-install smoke tests and published SHA-256 checksums. OS
code signing (Windows Authenticode and macOS Developer ID/notarization) is
intentionally optional for beta builds — see
[OS code signing and unsigned beta builds](#os-code-signing-and-unsigned-beta-builds).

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
- [x] Upload the prepared release secrets to GitHub. All seven repository
      secrets are present and were verified with `gh secret list` on
      2026-12-17. The values are also kept in `.artifacts/release/` on this
      machine (gitignored, ACL restricted to the current user):
      `milly-update.key` + `password.txt` for the updater keypair,
      `milly-android-release.p12` / `android-keystore.b64` + passwords + alias
      + `android-cert-sha256.txt` for Android. `milly-update.pub` is the public
      updater key already embedded in `release.rs`. Back up the private key,
      keystore and passwords outside the repository. Never commit them.
      Re-upload with `aquilum-app/native/scripts/set-release-secrets.ps1`; the
      script passes trimmed values via `gh secret set --body` (PowerShell
      piping added CRLF endings that broke base64 decoding and cargo-packager
      signing) and never prints secret values.
- [x] Verify that an installed Milly never offers or installs an Aquilum update.
      A unit test guards the feed URL, key validity and key independence; the
      live `verifies_real_release_signature` test downloads and verifies the
      published Milly installer, and the 2026-12-20 update smoke below fetched
      `latest.json` and `Milly_0.5.0_x64-setup.exe` from `32odin/Milly`.

## Release signing isolation

The Release workflow separates building from signing (review finding H10):

- The manual `ref` input is validated in `preflight` to be `main` or a
  `vMAJOR.MINOR.PATCH` tag, resolved once to an immutable commit SHA, and all
  build jobs check out that SHA and use `--locked` builds.
- Windows, macOS, Linux and Android build jobs have no signing secrets. They
  upload unsigned artifacts (`unsigned-windows-*`, `unsigned-macos-*`,
  `unsigned-linux`, `unsigned-android`). The Windows/macOS/Linux jobs still run
  their install/launch smoke tests on the unsigned packages.
- `sign-desktop` and `sign-android` run in the `release-signing` GitHub
  environment, download only the unsigned artifacts, and never check out or
  execute project code. `sign-desktop` signs the desktop packages with
  `cargo packager signer sign`; `sign-android` signs the unsigned APK with
  `apksigner` using the release keystore, verifies the certificate digest, and
  signs the APK for the updater.
- Secrets are referenced only in the signing jobs. Configure the
  `release-signing` environment in GitHub repository settings with required
  reviewers and deployment-branch protection for `main` and `v*` release tags.

## Pinned Actions and tool versions (L5)

Every third-party GitHub Action is pinned to a full commit SHA with a version
comment; moving tags such as `@v7`, `@v2` or `@stable` are not used in
workflows. Review and update these pins monthly and before each release (check
upstream release notes/tags, update SHA and comment together, then parse the
YAML and run the relevant workflow). Current pins (2026-12-26):

- `actions/checkout` `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1)
- `actions/upload-artifact` `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (v7.0.2)
- `actions/download-artifact` `37930b1c2abaa49bbe596cd826c3c89aef350131` (v7.0.0)
- `actions/setup-java` `b6effb05e454b25005698d916606bdc6ffcbf961` (v5.7.0)
- `gradle/actions/setup-gradle` `0723195856401067f7a2779048b490ace7a47d7c` (v5.0.2)
- `swatinem/rust-cache` `d1527c8f67ef9af357290475d4af4b0fab8f12e0` (v2.9.3)
- `EmbarkStudios/cargo-deny-action` `bb119f768ea239e765aeaef5769558d4f21213aa` (v2.1.5)
- `dtolnay/rust-toolchain` `d915a31d3cb64096b97269d1c7dd6373c82e7d31` (v1/master)
  with explicit `toolchain: "1.100.1"` matching `rust-toolchain.toml`.

Tool versions are pinned in workflow env/inputs: Rust `1.100.1` (CI and
`cargo-deny-action` `rust-version`), `cargo-packager` `0.11.8`,
`cargo-ndk` `4.1.2`, `nfpm` `2.47.0`, Android NDK `29.0.14206865`,
build-tools `36.0.0`, Gradle `9.6.0` and Temurin Java 21. Rust jobs print
`rustc -Vv` and `cargo -V` in a **Show tool versions** step (plus
`cargo install --list` and tool versions where applicable), so the selected
compiler and installed helpers are verifiable from the workflow log.

## Android release signing

Android release builds use a dedicated release signing config when all signing
variables are present; otherwise Gradle builds `app-release-unsigned.apk` for
the separate `sign-android` job. The signing job requires these repository
secrets:

- `ANDROID_KEYSTORE` ? base64 of the release keystore file
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`
- `ANDROID_CERT_SHA256` ? lowercase SHA-256 digest from `keytool -list -v` or
  `apksigner verify --print-certs`

A dedicated Milly release keystore (PKCS12, RSA-4096, alias `milly`) and its
matching values are prepared in `.artifacts/release/`:
`milly-android-release.p12`, `android-keystore.b64`,
`android-keystore-password.txt`, `android-key-alias.txt`,
`android-key-password.txt` and `android-cert-sha256.txt`. Validate the first
CI Android build against these values and back up the keystore + passwords
outside the repository; losing them prevents APK updates.

If the key needs to be rotated later, generate it on a machine with JDK:

```bash
keytool -genkeypair -v -keystore milly-release.jks -alias milly \
  -keyalg RSA -keysize 4096 -validity 10000 -storetype PKCS12
keytool -list -v -keystore milly-release.jks -alias milly | grep SHA256
# base64 -w0 milly-release.jks > android-keystore.b64
```

## OS code signing and unsigned beta builds

Milly Beta ships without paid Windows Authenticode or Apple Developer ID
signing. Certificates cost roughly $100–900/year and require identity checks
that are not justified for a free, local-first Markdown editor at beta stage.
This is a deliberate decision: do not block a beta release on OS code signing.

How beta artifacts are verified instead:

- Auto-updates remain authenticated by the Milly minisign key; keep
  `MILLY_UPDATE_SIGNING_KEY*` and the signed `latest.json` flow unchanged.
- The Release `manifest` job writes `SHA256SUMS.txt` covering every package,
  `.sig` file and `latest.json`. Attach `SHA256SUMS.txt` to the GitHub Release
  and verify it before publishing.
- Unsigned-install steps are documented in `README.md`, `README.ru.md` and the
  release notes:
  - Windows: **More info → Run anyway** after SmartScreen warns.
  - macOS: right-click `Milly.app` → **Open**, or
    `xattr -dr com.apple.quarantine /Applications/Milly.app`.

If OS signing is revisited later:

- **Windows:** try free open-source programs first (SignPath Foundation,
  Certum Open Source Code Signing; check eligibility and country availability)
  or Microsoft Trusted Signing (~$10/month, cloud HSM, Azure identity
  validation) before buying a classic OV/EV certificate. Current CA rules
  require OV/EV private keys to live in a hardware token or cloud HSM.
- **macOS:** only Apple issues Developer ID certificates. This requires the
  Apple Developer Program ($99/year), a **Developer ID Application**
  certificate exported as `.p12`, and an App Store Connect API key for
  `notarytool`; replace `signingIdentity = "-"` in
  `aquilum-app/native/Cargo.toml` and add sign/notarize/staple steps to the
  Release workflow.
- Add signing secrets to GitHub only after the certificate is issued, extend
  the protected `release-signing` signing jobs to use them, and never commit
  certificates or private keys.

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
- [x] Make sure every artifact carries Milly's description, repository URL and
      AGPL attribution after one full release run. Verified on the
      `0.5.0` run: Windows installer has ProductName/ProductVersion,
      FileDescription and LegalCopyright, macOS bundles carry
      `NSHumanReadableCopyright` and `dev.milly.app`, nfpm metadata carries
      description/homepage/AGPL-3.0-only, and `LICENSE` is embedded through
      cargo-packager's `license_file`.
- [x] Release `manifest` job writes and self-checks `SHA256SUMS.txt` for all
      packages, `.sig` files and `latest.json`, and uploads it in the `release`
      artifact. Attach `SHA256SUMS.txt` to each GitHub Release; the published
      `v0.5.1` release now includes it as the 20th asset (generated from the
      GitHub asset SHA-256 digests).

## Windows portable ZIP (D1)

The Windows release job also builds a portable ZIP
`Milly_<version>_<arch>-portable.zip` (x64 and arm64) containing `milly.exe`
and an empty `milly.portable` marker next to it. With the marker present,
`aquilum_core::paths::resolve_data_dir` keeps settings, cache, history, logs
and other app state in a `data` folder beside the executable instead of
`%APPDATA%\dev.milly.app`; startup registration and the self-updater are
disabled for the process. The ZIP is signed, its launch/data isolation is
smoke-tested in the Windows job, and it is included in `SHA256SUMS.txt` (but
not in `latest.json`, so installed NSIS builds keep their normal update and
data paths). An explicit `--data-dir` still overrides the portable location.

## Linux Flatpak and AUR (D2)

The Linux release job packages the existing Linux artifacts into two more
formats without changing the app binary:

- **Flatpak:** `aquilum-app/native/packaging/flatpak/dev.milly.app.yml` builds
  a `dev.milly.app` bundle from the same `stage/milly` binary, desktop entry,
  metainfo and icons; `flatpak-builder` runs in CI and
  `Milly_<version>_amd64.flatpak` is signed with the Minisign key.
  AppStream compose is disabled in the manifest because flatpak-builder 1.2.2
  cannot run `appstream-compose` inside the 24.08 runtime; `metainfo.xml` is
  still installed under `/app/share/metainfo`.
- **AUR:** `aquilum-app/native/packaging/aur/PKGBUILD.in` plus `render.py`
  produce `dist/aur/PKGBUILD` with real SHA-256 sums of the release AppImage,
  desktop entry and icon; an `archlinux:base-devel` container builds
  `milly-bin` and its `.SRCINFO` from the local artifacts, and the resulting
  `Milly_<version>_amd64.pkg.tar.zst` is signed too. The manifest job flattens
  the sources to `PKGBUILD` and `SRCINFO` so `SHA256SUMS.txt` matches the
  GitHub Release asset names.
- Both packages are required by the `manifest` job, verified by the Minisign
  loop, and covered by `SHA256SUMS.txt`; neither is advertised in
  `latest.json` (the updater keeps using the AppImage/deb/rpm/installer
  entries). Runtime/session smoke checks are manual for now; CI verifies the
  builds, source checksums and signatures.

## Project security guards

- [x] `.gitignore` excludes `*.key`, `*.p12`, `*.pfx`, `*.pem`, `*.jks`,
      `*.keystore`, `.env*` and `.artifacts/`.
- [x] `aquilum-app/health/tests/secrets.rs` fails if the repository contains
      private-key markers, secret/signing file extensions, or loses a required
      `.gitignore` exclusion.
- [x] Release workflow build jobs have no signing secrets; `sign-desktop` and
      `sign-android` in the separate `release-signing` environment fail before
      signing when updater or Android signing secrets are missing.
- [x] Android release build uses the dedicated release signing config when
      configured and never silently signs release APKs with the debug key; the
      signing job verifies the certificate digest before publishing.

## User-facing links and documents

- [x] Update `README.md` and `README.ru.md`: download links, release badges,
      issues, screenshots, artifact names, Android data path and Aquilum product
      wording (upstream attribution is kept).
- [x] Update `DEVELOPMENT.md`, `aquilum-app/README.md`, Cargo `homepage`,
      Linux window identity, the Settings repository link and user-visible
      Aquilum identifiers.
- [x] Move the `CHANGELOG.md` `[Unreleased]` section into release notes and keep
      `NOTICE`/`AUTHORS` intact. The first release section is now
      `CHANGELOG.md` `[0.5.0] - 2026-12-18`, with curated GitHub release notes
      and suggested title/description in `docs/RELEASE-NOTES-0.5.0.md`.

## Version and release

- [x] Choose Milly's first public version: `0.5.0` (tag `v0.5.0`), positioned
      as **Beta**. Recorded in `aquilum-app/{core,native,android}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock`.
- [x] Create and push tag `v0.5.0` (annotated tag on release commit
      `d815b751`; the Release workflow built this commit successfully).
- [x] Create the GitHub Release with the prepared title, description and notes
      from `docs/RELEASE-NOTES-0.5.0.md`. Published as **Milly 0.5.0 Beta** at
      https://github.com/32odin/Milly/releases/tag/v0.5.0 with all 19 release
      assets (10 packages, 8 signatures and `latest.json`). It is intentionally
      a normal (latest) GitHub release, not a GitHub pre-release, so
      `/releases/latest/download/latest.json` serves the updater manifest.
- [x] Decide what is promised for the first public build: **Beta** — a first
      public build for update, migration and installation smoke checks before
      any stable promise.

## Next release: 0.5.1 Beta (prepared)

- [x] Bump versions to `0.5.1` in `aquilum-app/{core,native,android}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.5.1] - 2026-12-20` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.5.1.md`.
- [x] Run release-candidate gates (full workspace tests, clippy-new,
      cargo-deny, visual regression) on the prepared commit. 2026-12-20:
      `cargo test --workspace --locked` passed, `clippy-new` and local
      `cargo-deny` passed (`advisories ok, bans ok, licenses ok, sources ok`),
      and CI **Visual regression** (80/80), **Docs checks** and **Dependency &
      license gates** passed for the prepared release commit.
- [x] Push tag `v0.5.1` and run the **Release** workflow; verify all packages,
      signatures and `latest.json`. Tag `v0.5.1` points at `5dcd32a9`; Release
      workflow run `50578825422` is green across preflight, Windows x64/arm64,
      macOS aarch64/x64, Linux, Android and manifest; 19 release assets
      (10 packages, 8 `.sig` files and `latest.json`) passed signature checks.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.5.1.md` and run
      install/update smoke checks on the published 0.5.1 artifacts. **Milly
      0.5.1 Beta** is published at
      https://github.com/32odin/Milly/releases/tag/v0.5.1 (latest, not
      prerelease); `/releases/latest/download/latest.json` reports version
      `0.5.1`, the live signature test validates the published installer, and
      an installed 0.5.0 build auto-updated through the signed Milly feed to
      0.5.1 (`%LOCALAPPDATA%\Milly\milly.exe` updated, registry
      `DisplayVersion` 0.5.1, relaunched successfully).
- [x] Decide OS code signing policy for beta (20.12.2026): Windows/macOS
      builds ship unsigned and paid Authenticode/Apple certificates are
      intentionally deferred for this free Markdown editor. Release notes and
      READMEs document SmartScreen/Gatekeeper bypasses, and the Release
      manifest job now publishes `SHA256SUMS.txt`; see
      [OS code signing and unsigned beta builds](#os-code-signing-and-unsigned-beta-builds).

## Next release: 0.5.2 Beta (prepared)

- [x] Bump versions to `0.5.2` in `aquilum-app/{core,native,android}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.5.2] - 2026-12-20` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.5.2.md`.
- [x] Run release-candidate gates on the prepared commit (2026-12-20):
      `cargo test --workspace --locked -- --test-threads=8` passed (native
      1139 passed, 0 failed, 49 ignored; core 935 passed; health duplicates
      clean), `clippy-new` passed with `-D warnings`, local `cargo-deny 0.22.3
      --config deny.toml --locked check` reported `advisories ok, bans ok,
      licenses ok, sources ok`, visual regression passed 82/82, and new
      files pass `rustfmt --check`.
- [x] Push tag `v0.5.2` onto release commit `dabb2763` and run the **Release**
      workflow (run `50625334167`); preflight, Windows x64/arm64, macOS
      aarch64/x64, Linux, Android and manifest all passed. The manifest verified
      every signature and published `latest.json` and `SHA256SUMS.txt` for the
      ten packages and eight updater signatures.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.5.2.md` and verify
      the live updater feed and published artifacts. **Milly 0.5.2 Beta** is
      published at https://github.com/32odin/Milly/releases/tag/v0.5.2
      (latest, not prerelease) with 20 assets; the live updater feed reports
      version `0.5.2` and all local SHA-256 checksums match. CI on the release
      commit is green: visual regression 82/82, Docs checks, Dependency &
      license gates and native checks. Workflow smoke tests verified clean
      install/update/launch/quit and Android release signing on all platforms.

## Next release: 0.6.0 Beta (prepared)

- [x] Bump versions to `0.6.0` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1` (the script now includes `milly-cli`).
- [x] Add `CHANGELOG.md` `[0.6.0] - 2026-12-22` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.6.0.md`.
- [x] Run release-candidate gates on the release code (2026-12-22):
      `cargo check --workspace --locked` passed;
      `cargo test --workspace --locked --no-fail-fast` passed; `aquilum-health`
      passed (architecture, crutches, dead code, dependencies, duplicates,
      secrets); clippy `--no-deps -D warnings` passed for the new crates plus
      `milly-editor`, `milly-plugin-system` and `milly-plugin-git` after the
      clippy fixes in `aee9eaff`; local `cargo-deny 0.22.3 --config deny.toml`
      reported `advisories ok, bans ok, licenses ok, sources ok` with only
      unused-allowance/yanked warnings; `milly-cli i18n check` reported 2
      languages with no missing/extra keys; `milly-extras` validation passed
      (12 plugins, 8 themes, 5 presets) and tooling tests 23 passed; visual
      regression passed **86/86** after refreshing the two settings-shortcuts
      references (`1eb8a257`); `git diff --check v0.5.2..HEAD` was clean.
- [x] Push tag `v0.6.0` (annotated, points at `c51ade2a`: release code
      `ec2214ee` plus release CI fixes `b028b94d`, `98f2b7f0`, `c51ade2a`) and
      run the **Release** workflow (run `50987824070`, green): preflight,
      Windows x64/arm64 NSIS + portable ZIP, macOS x64 and arm64 (arm64
      cross-built on `macos-15-intel` because GitHub's macOS arm64 hosted
      runners were unavailable; DMG signature, metadata and `lipo` arch were
      checked, arm64 launch/quit smoke was skipped), Linux
      AppImage/deb/rpm/Flatpak/AUR, Android APK and manifest. All 14 packages,
      12 updater signatures, `latest.json` and `SHA256SUMS.txt` passed; the
      manifest job verified every signature and generated 13 platform entries
      for version `0.6.0`.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.6.0.md` and verify
      the live updater feed and published artifacts. **Milly 0.6.0 Beta** is
      published at https://github.com/32odin/Milly/releases/tag/v0.6.0
      (latest, not prerelease) with 30 assets (14 packages, 12 `.sig` files,
      `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`, `SRCINFO`). The live
      `/releases/latest` redirects to `v0.6.0`;
      `/releases/latest/download/latest.json` reports `0.6.0` with 13 platform
      entries; live `latest.json` and `SHA256SUMS.txt` hashes match the
      published assets; all 29 checksum lines match GitHub asset digests; and
      the ignored `updater::tests::verifies_real_release_signature` test passed
      against the live feed and downloaded x64 installer. CI verified the
      installed Linux `.deb` upgrade `v0.5.2` -> `0.6.0`; the Windows job
      clean-installed `0.6.0` (its previous-release lookup returned none) and
      verified portable ZIP isolation and uninstall keeping data.
- [x] Manual app smoke on the Windows debug build of `ec2214ee` (2026-12-22,
      isolated vault/data directory, no crashes): Today plugin tab opens,
      searches and opens `Projects/Plan.md`; task hits toggle `Home.md`; Git
      panel shows branch/status/history and stages the active note with
      `git-journal.jsonl` entries and the commit-message hint; `Ctrl+W` then
      `Ctrl+Shift+T` restores the closed note; Settings -> Data shows the
      semantic model/index, **Rebuild** builds the index and search
      Semantic/Hybrid modes return hits; Vim `daw`, `iX`, Esc and `:w` with
      `.milly/vimrc` `expandtab tabstop=2` saves `X  \n`; Footnotes, unlinked
      mentions, focus mode with outline/minimap, Plugins/MCP/Dictation
      settings, Canvas preview + add/undo/redo/close (unknown fields and group
      colour preserved), and Bases list -> table (comments/unknown keys
      preserved) all work. `milly-cli` search, plugin list, i18n check,
      semantic status/`search --hybrid`, append, export html/docx and OCR
      model install/recognition/note save passed; `milly://capture` created and
      opened `Inbox/` notes with duplicate numbering; OCR/audio missing-model
      hints are explicit; MCP settings keep **Ask before changes** on and
      `mcp-journal.json` recorded rollback hashes.
- [x] Speech/transcription smoke (24.12.2026): downloaded the Accurate
      dictation tier (291,570,662 bytes across the engine, Russian draft,
      final and echo models) into an isolated speech root and ran the ignored
      `speech::session::tests::installs_the_accurate_tier_and_transcribes_a_recording`
      test with a 16 kHz mono synthetic Russian recording (Microsoft Irina).
      The streaming session produced 11 drafts and two finals — «Мили проверяет
      диктовку и распознавание речи.» and «Привет, это тестовая запись.» — with
      install/installed/disk-size assertions passing. Physical microphone
      capture stays hardware-dependent; the simulated microphone/echo paths
      are covered by the session tests.

## Next release: 0.6.1 Beta (prepared)

- [x] Bump versions to `0.6.1` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.6.1] - 2026-12-23` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.6.1.md`.
- [x] Run release-candidate gates on the prepared code (2026-12-23):
      `cargo test --workspace --locked` passed; `clippy --no-deps -D warnings`
      for the new crates passed; visual regression passed 86/86;
      `aquilum-health --test duplicates` passed; milly-extras validation
      passed (12 plugins, 8 themes, 5 presets) and tooling tests passed (23);
      new files pass `rustfmt --check` and `git diff --check`. Local
      `cargo-deny` is not installed on this machine and dependencies/lockfile
      did not change since the 0.6.0 green run; the release/CI dependency gate
      re-verifies licenses.
- [x] Push tag `v0.6.1` (annotated, points at `014f70b9`) and run the
      **Release** workflow (run `51200783250`, attempt 3 green; attempts 1-2
      were cancelled by GitHub before acquiring the `macos-15-intel` x64
      runner). All jobs passed: Windows x64/arm64 NSIS + portable ZIP, macOS
      x64 and arm64 (cross-built on `macos-15-intel`; x64 DMG launch, quit with
      Cmd+Q and window-state save passed; arm64 cross-build launch/quit smoke
      skipped), Linux AppImage/deb/rpm/Flatpak/AUR, Android APK and manifest.
      The manifest verified all 14 packages, 12 updater signatures,
      `latest.json` and `SHA256SUMS.txt`, and wrote 13 platform entries for
      `0.6.1`. CI clean-installed `0.6.1` on Windows (its previous-release
      lookup returns none because the job blackholes GitHub hosts), verified
      portable ZIP isolation, window state save on close and uninstall keeping
      data; Linux verified the `.deb` upgrade `v0.6.0` -> `0.6.1`.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.6.1.md` and verify
      the live updater feed and published artifacts. **Milly 0.6.1 Beta** is
      published at https://github.com/32odin/Milly/releases/tag/v0.6.1
      (latest, not prerelease) with 30 assets (14 packages, 12 `.sig` files,
      `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`, `SRCINFO`). Draft asset
      digests matched the local build before publishing; live
      `/releases/latest` redirects to `v0.6.1`;
      `/releases/latest/download/latest.json` reports `0.6.1` with 13 platform
      entries and matches the artifact; live `SHA256SUMS.txt` matches the
      artifact and all 29 checksum lines match GitHub asset digests; all 12
      Minisign signatures verified locally; the ignored
      `updater::tests::verifies_real_release_signature` test passed against the
      live feed and downloaded x64 installer.
- [x] Windows debug manual smoke on the release commit (`014f70b9`,
      2026-12-23, isolated vault/data directory): the app launched and
      rendered the matte interface and the new 1.65 editor leading, then
      closed cleanly via WM_CLOSE with exit code 0 (no spellcheck shutdown
      hang). Modal Tab trapping, settings, menus and plugin views are covered
      by the release-candidate gates (`app::tests::keys`/`dialogs`,
      `ui::settings`, `ui::plugin_view`, visual regression 86/86).

## Next release: 0.6.2 Beta (prepared)

- [x] Bump versions to `0.6.2` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.6.2] - 2026-12-23` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.6.2.md`.
- [x] Run release-candidate gates on the prepared code (2026-12-23):
      `cargo test --workspace --locked` passed (2924 passed, 0 failed, 61
      ignored; `aquilum-native` 1264 passed / 49 ignored, `aquilum-core` 996
      passed / 12 ignored); `clippy --no-deps -D warnings` for the new crates
      passed; visual regression passed 86/86 (70 references refreshed for the
      flat toolbar capsule); `aquilum-health` passed (architecture, crutches,
      dead code, dependencies, duplicates, secrets); local `cargo deny check`
      reported `advisories ok, bans ok, licenses ok, sources ok` with existing
      unused-license and yanked-transitive warnings; `milly-cli i18n check`
      reported 2 languages with no missing or extra keys; `git diff --check`
      passed. Gate fixes: the desktop toolbar capsule is flat (no shadow paint
      insets leaking into edit-scroll damage), the speech test helper enables
      the dictation button explicitly, editor render tests take the theme test
      lock, and `clippy-new`/`docs/TESTING.md` pass `--no-deps` to skip
      inherited upstream warnings.
- [x] Push tag `v0.6.2` (annotated, points at `1b509297`).
- [x] Run the **Release** workflow (manual `workflow_dispatch`) and verify all
      packages, signatures and `latest.json`. Attempts 1-9 of run `51295754801`
      had both `macos-15-intel` jobs cancelled by GitHub before runner
      acquisition (upstream `actions/runner-images#15291` macOS hosted capacity
      issue) while Windows x64/arm64, Linux and Android succeeded. Switched the
      macOS matrix to `macos-26-intel` (`bb06f55c`) and dispatched fresh run
      `51405880012` on `main` with `ref=v0.6.2`: attempt 1 was also cancelled
      before acquisition, attempt 2 is green across preflight, Windows x64/arm64
      NSIS + portable ZIP, macOS x64 and arm64 (cross-built on
      `macos-26-intel`; x64 DMG launch, quit with Cmd+Q and window-state save
      passed; arm64 cross-build launch/quit smoke skipped), Linux
      AppImage/deb/rpm/Flatpak/AUR, Android APK and manifest. The manifest
      verified all 14 packages, 12 updater signatures, `latest.json` and
      `SHA256SUMS.txt`, and wrote 13 platform entries for `0.6.2`.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.6.2.md` and verify
      the live updater feed and published artifacts. **Milly 0.6.2 Beta** is
      published at https://github.com/32odin/Milly/releases/tag/v0.6.2 (latest,
      not prerelease) with 30 assets (14 packages, 12 `.sig` files,
      `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`, `SRCINFO`); tag `v0.6.2`
      remains annotated at `1b509297`. Local `SHA256SUMS.txt` verified 29/29
      files; draft asset digests matched the local artifact 30/30; live
      `/releases/latest` redirects to `v0.6.2`;
      `/releases/latest/download/latest.json` reports `0.6.2` with 13 platform
      entries and matches the artifact byte-for-byte; live `SHA256SUMS.txt`
      matches the artifact and all 29 checksum lines match GitHub asset digests;
      the ignored `updater::tests::verifies_real_release_signature` test passed
      against the live feed and downloaded x64 installer.
- [x] Live self-update smoke `0.6.1 → 0.6.2` on Windows (24.12.2026):
      installed the published `Milly_0.6.1_x64-setup.exe` silently into
      `%LOCALAPPDATA%\Milly` and launched it with an isolated APPDATA. The app
      fetched the live Milly feed, downloaded and verified the signed 0.6.2
      installer, wrote `update-handoff.log` stages through `installer exited
      code 0`, replaced the app with registry `DisplayVersion` `0.6.2`, and
      relaunched a visible process; `update-attempt.json` was cleared, window
      state saved on WM_CLOSE, and silent uninstall removed the app and
      registry entry while preserving data. The default APPDATA stayed
      untouched.
- [x] Windows debug manual smoke on the release commit (`1b509297`,
      24.12.2026, isolated vault/data directory): debug binary built from tag
      `v0.6.2` launched and rendered the normal matte interface with the flat
      desktop mode capsule; the capsule switched Live → Source → Reading →
      Focus (source showed raw Markdown, reading hid metadata, focus kept the
      capsule and minimap); inline metadata expanded and the right-side
      Properties panel showed title/status/rating values and tag chips (outline
      panel also opened); the note actions menu and editor context menu with
      its Formatting flyout opened; scrolling a 1472-word note moved from
      Section 1 to Sections 15-19 with the scrollbar advancing; the app closed
      cleanly via WM_CLOSE with exit code 0 and no crash log. Screenshots were
      captured in the smoke workspace.

## Next release: 0.6.3 Beta (prepared)

- [x] Bump versions to `0.6.3` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.6.3] - 2026-12-24` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.6.3.md`.
- [x] Run release-candidate gates on the prepared code (24.12.2026):
      `cargo test --workspace --locked` passed (3011 passed, 0 failed, 61
      ignored; `aquilum-native` 1274 passed / 49 ignored, `aquilum-core` 970
      passed / 12 ignored, `milly-speech` 25 passed); clippy
      `--no-deps -D warnings` for `milly-content`/`milly-editor`/
      `milly-editor-ui`/`milly-speech`/`milly-sync` passed; visual regression
      passed 86/86; full `aquilum-health` passed; local `cargo deny check`
      reported `advisories ok, bans ok, licenses ok, sources ok` (existing
      unused-license and yanked-transitive warnings); `milly-cli i18n check`
      reported 2 languages with no missing or extra keys; `git diff --check`
      passed. Gate fix: the visible guest-index announcement test now polls the
      notifier callback with a bounded timeout instead of racing scan
      completion.
- [x] Push tag `v0.6.3` (annotated, points at `44cad111`).
- [x] Run the **Release** workflow and verify all packages, signatures and
      `latest.json`. Runs `51595230528`, `51602898639`, `51609461213` and
      `51612175035` failed only because GitHub cancelled both macOS jobs
      (`macos-26-intel`, `macos-15` arm64 and `macos-15-intel`) before runner
      acquisition (upstream `actions/runner-images#15291`); Windows x64/arm64,
      Linux and Android succeeded. With no macOS test hardware and the hosted
      runner outage ongoing, macOS packages were deferred to the next larger
      slice: `cfe64152` added the boolean `skip_macos` Release input (skips both
      macOS jobs and omits macOS files plus `darwin-*` entries from
      `SHA256SUMS.txt`/`latest.json`; default `false` keeps full releases).
      Fresh run `51615860508` on `main` with `ref=v0.6.3` and
      `skip_macos=true` is green across preflight, Windows x64/arm64 NSIS +
      portable ZIP, Linux AppImage/deb/rpm/Flatpak/AUR, Android APK and
      `manifest`; both macOS jobs were skipped. The manifest verified all 10
      packages, 10 updater signatures, `latest.json` (9 platform entries, no
      darwin entries) and `SHA256SUMS.txt`. macOS `0.6.2` remains the current
      Mac build; update macOS in the next larger slice.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.6.3.md` and verify
      the live updater feed and published artifacts. **Milly 0.6.3 Beta** is
      published at https://github.com/32odin/Milly/releases/tag/v0.6.3 (latest,
      not prerelease) with 24 assets (10 packages, 10 `.sig` files,
      `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`, `SRCINFO`); tag `v0.6.3`
      remains annotated at `44cad111`, and the workflow ran from `main`
      `cfe64152`. Local `SHA256SUMS.txt` verified 24/24 files; published asset
      digests matched the local artifact 24/24; live `/releases/latest`
      redirects to `v0.6.3`; live `/releases/latest/download/latest.json`
      reports `0.6.3` with 9 platform entries (Windows, Linux, Android; no
      darwin entries) and matches the artifact byte-for-byte; live
      `SHA256SUMS.txt` matches the artifact; the ignored
      `updater::tests::verifies_real_release_signature` test passed against the
      live feed and downloaded x64 installer.
- [ ] Windows debug manual smoke on the release commit (interface, editor,
      sync, export and existing vault compatibility).

## Next release: 0.6.4 Beta (prepared)

- [x] Bump versions to `0.6.4` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json` and `aquilum-app/Cargo.lock` with
      `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.6.4] - 2026-12-26` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.6.4.md`.
- [x] Add `vault_test/` demo/test vault with project notes, Bases examples
      (table/formulas/summaries/groupBy plus optional Kanban/Cards/Calendar
      views), Mermaid Kanban/diagrams, Dataview, Canvas, daily notes, templates
      and Markdown examples (`b2ed4548`).
- [x] Run release-candidate gates on the prepared code (26.12.2026):
  `cargo test --workspace --locked` passed (3046 passed, 0 failed, 61 ignored;
  `aquilum-native` 1288 passed / 49 ignored, `aquilum-core` 978 passed / 12
  ignored, `milly-speech` 25 passed); clippy `--no-deps -D warnings` for the
  new crates passed; visual regression passed 86/86; full `aquilum-health`
  passed; local `cargo deny check` reported `advisories ok, bans ok, licenses
  ok, sources ok` (existing unused-license and yanked-transitive warnings);
  `milly-cli i18n check` reported 2 languages with no missing or extra keys;
  `git diff --check` passed. `vault_test/` bases/canvas/frontmatter and wiki
  links were also validated (`validate-vault-test.py`, `check-links.py`).
- [x] Push tag `v0.6.4` (annotated, points at `3f068f33`).
- [x] Run the **Release** workflow and verify all packages, signatures and
      `latest.json` (including macOS packages). First dispatch `51898302623`
      on `main` with `ref=v0.6.4` built and verified Windows x64/arm64, Linux
      and Android, but both `macos-15-intel` jobs were cancelled by GitHub
      before runner acquisition (upstream `actions/runner-images#15291`).
      Switched the macOS matrix to `macos-26-intel` (`841d53d2`) and dispatched
      fresh run `51899897991` on `main` with `ref=v0.6.4`: attempt 1 is green
      across preflight, Windows x64/arm64 NSIS + portable ZIP, macOS x64 and
      arm64 (cross-built on `macos-26-intel`; x64 DMG launch/quit passed and
      arm64 cross-build smoke skipped), Linux AppImage/deb/rpm/Flatpak/AUR,
      Android APK and `manifest`. The manifest verified all 14 packages, 12
      updater signatures, `latest.json` and `SHA256SUMS.txt`, and wrote 13
      platform entries for `0.6.4` (including four `darwin-*` entries).
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.6.4.md` and verify
      the live updater feed and published artifacts. **Milly 0.6.4 Beta** is
      published at https://github.com/32odin/Milly/releases/tag/v0.6.4 (latest,
      not prerelease) with 30 assets (14 packages, 12 `.sig` files,
      `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`, `SRCINFO`); tag `v0.6.4`
      remains annotated at `3f068f33`, and the workflow ran from `main`
      `841d53d2`. Local `SHA256SUMS.txt` verified 30/30 files; published asset
      digests matched the local artifact 30/30; live `/releases/latest`
      redirects to `v0.6.4`; live `/releases/latest/download/latest.json`
      reports `0.6.4` with 13 platform entries (including macOS) and matches
      the artifact byte-for-byte; live `SHA256SUMS.txt` matches the artifact;
      the ignored `updater::tests::verifies_real_release_signature` test passed
      against the live feed and downloaded x64 installer.
- [ ] Windows debug manual smoke on the release commit (interface, editor,
      sync, export and existing vault compatibility).

## Next release: 0.7.0 Beta (prepared)

- [x] Bump versions to `0.7.0` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json`, `aquilum-app/package-lock.json` and
      `aquilum-app/Cargo.lock` with `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.7.0] - 2026-12-27` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.7.0.md`.
- [x] Update visual references for the intentional Markdown card changes
      (`screen-dark-markdown-end.png`, `screen-light-markdown-end.png`), remove
      the stale `milly-plugin-mermaid` clippy package from CI and `justfile`,
      and drop the unused `ratex-font` dependency from `milly-export`.
- [x] Run release-candidate gates on the prepared code (27.12.2026):
  `cargo test --workspace --locked` passed (3116 passed, 0 failed, 61 ignored;
  `aquilum-native` 1319 passed / 49 ignored, `aquilum-core` 1001 passed / 12
  ignored, `milly-speech` 25 passed); clippy `--locked --no-deps -D warnings`
  for the new crates passed; visual regression passed 86/86; full
  `aquilum-health` passed; `milly-plugin-bases` passed 41; `milly-cli i18n
  check` reported 2 languages with no missing/extra keys; `git diff --check`
  passed. Local `cargo deny` is not installed; the Deny workflow runs on push
  (the same new export dependencies passed it on `2c04f544`).
- [x] Run the **Release** workflow from `main` with `ref=v0.7.0` (packaging
  fixes in `main`/tag): tolerate `yes | sdkmanager` SIGPIPE (`9d45f1b1`),
  create the macOS `.app.tar.gz` updater archive explicitly now that build jobs
  are unsigned, and bundle the cargo-packager NSIS template with
  `association.extensions` in the uninstall loop so file associations are
  removed (`530951c2`). Tag `v0.7.0` was advanced from `b46e43ac` to
  `530951c2` before publication. Run `52052065633` on `main` with
  `ref=v0.7.0` is green across preflight, Windows x64/arm64 (NSIS install,
  portable ZIP smoke, clean install/update/uninstall with association
  cleanup), macOS x64/arm64 (DMG launch/quit smoke; arm64 cross-build smoke
  skipped), Linux (AppImage/deb/rpm/Flatpak/AUR), Android APK and `manifest`;
  the manifest verified all 14 packages, 12 updater signatures, `latest.json`
  and `SHA256SUMS.txt`, with 13 platform entries including four `darwin-*`
  entries.
- [x] Push tag `v0.7.0` (annotated) and run the **Release** workflow.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.7.0.md` and verify
      the live updater feed, signatures and `SHA256SUMS.txt`. **Milly 0.7.0
      Beta** is published at https://github.com/32odin/Milly/releases/tag/v0.7.0
      (latest, not prerelease) with 30 assets (14 packages, 12 `.sig` files,
      `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`, `SRCINFO`). Local
      `SHA256SUMS.txt` verified 29/29 files; all 30 published GitHub asset
      digests were present and the 29 checksummed files matched 29/29; live
      `/releases/latest` redirects to `v0.7.0`; live
      `/releases/latest/download/latest.json` reports `0.7.0` with 13 platform
      entries and matches the artifact byte-for-byte; live `SHA256SUMS.txt`
      matches the artifact; the ignored
      `updater::tests::verifies_real_release_signature` test passed against the
      live feed and downloaded x64 installer.
- [ ] Windows debug manual smoke on the release commit (interface, editor,
      sync, export and existing vault compatibility).

## Next release: 0.7.3 Beta (prepared)

- [x] Bump versions to `0.7.3` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json`, `aquilum-app/package-lock.json` and
      `aquilum-app/Cargo.lock` with `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.7.3] - 2026-12-30` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.7.3.md`.
- [x] Run release-candidate gates on the prepared code (2026-12-30):
      `cargo test --workspace --locked -- --test-threads=8` passed (3348
      passed, 0 failed, 61 ignored); clippy `--locked --no-deps -- -D warnings`
      for the new crates and `milly-mermaid` passed; `milly-cli i18n check`
      reported 2 languages with no missing/extra keys; `ui::lint` 5; `git diff
      --check` passed. The Deny workflow caught RUSTSEC-2026-0741 on the
      prepared lockfile; `zbus 5.19.2`/`zvariant 5.15.2` fixed it and the gate
      is re-run on the final release commit. Local `cargo deny` is not
      installed.
- [x] Refresh Linux visual references for the 0.7.3 What's new changelog
      (`screen-dark-whats-new.png`, `screen-light-whats-new.png` from the
      Linux `visual-references` artifact).
- [x] Push tag `v0.7.3` (annotated, points at `6dbe593a`; moved from
      `2058fdb0` before publication to include the deferred-macOS release
      note) and run the **Release** workflow. The first run (`52775790384`)
      passed Windows/Linux/Android but its macOS jobs were cancelled after
      15 minutes waiting for the `macos-26-intel` hosted runner; rerun
      `52778755052` with `skip_macos=true` is green across preflight, Windows
      x64/arm64 NSIS + portable ZIP, Linux AppImage/deb/rpm/Flatpak/AUR,
      Android APK, signing jobs and manifest.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.7.3.md` and verify
      the live updater feed. **Milly 0.7.3 Beta** is published as latest at
      https://github.com/32odin/Milly/releases/tag/v0.7.3 with 24 assets (10
      packages, 10 signatures, `latest.json`, `SHA256SUMS.txt`, `PKGBUILD`,
      `SRCINFO`; macOS packages deferred); local `SHA256SUMS.txt` verified
      23/23 files, live `latest.json` (version `0.7.3`, 9 platform entries)
      and live `SHA256SUMS.txt` match the artifact byte-for-byte, and the
      ignored `updater::tests::verifies_real_release_signature` test passed
      against the live feed and downloaded installer.
- [ ] Windows debug/manual smoke on the release commit.

## Next release: 0.7.2 Beta (prepared)

- [x] Bump versions to `0.7.2` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json`, `aquilum-app/package-lock.json` and
      `aquilum-app/Cargo.lock` with `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.7.2] - 2026-12-29` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.7.2.md`.
- [x] Run release-candidate gates on the prepared code (2026-12-29): full
      `cargo test --workspace --locked -- --test-threads=8` passed (3241 passed,
      0 failed, 61 ignored; `aquilum-native` 1431 passed / 49 ignored,
      `aquilum-core` 1008 passed / 12 ignored); clippy `--locked --no-deps --
      -D warnings` for new crates passed after fixing one Bases `manual_clamp`;
      full `aquilum-health` passed; `milly-cli i18n check` clean; `ui::lint` 5;
      visual regression 88/88 after refreshing the What's new dark/light
      references; `git diff --check` passed. Local `cargo deny` is not installed; the Deny
      workflow runs on push (no dependency changes).
- [x] Push tag `v0.7.2` (annotated, points at `083504fa`) and run the
      **Release** workflow (run `52457208487`, green across preflight, Windows
      x64/arm64 NSIS + portable ZIP, macOS x64/arm64, Linux
      AppImage/deb/rpm/Flatpak/AUR, Android APK, signing jobs and manifest).
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.7.2.md` and verify
      the live updater feed. **Milly 0.7.2 Beta** is published as latest at
      https://github.com/32odin/Milly/releases/tag/v0.7.2 with 30 assets;
      local `SHA256SUMS.txt` verified 29/29 files; live `latest.json` matches
      the artifact byte-for-byte and reports `0.7.2`; live `SHA256SUMS.txt`
      matches the artifact byte-for-byte; the ignored
      `updater::tests::verifies_real_release_signature` test passed against the
      live feed and downloaded installer.
- [ ] Windows debug/manual smoke on the release commit (Mermaid gallery,
      embeds, attachments, settings, themes and existing vault compatibility).

## Next release: 0.7.1 Beta (prepared)

- [x] Bump versions to `0.7.1` in `aquilum-app/{core,native,android,cli}/Cargo.toml`,
      `aquilum-app/package.json`, `aquilum-app/package-lock.json` and
      `aquilum-app/Cargo.lock` with `scripts/set-version.ps1`.
- [x] Add `CHANGELOG.md` `[0.7.1] - 2026-12-28` and curated GitHub notes in
      `docs/RELEASE-NOTES-0.7.1.md`.
- [x] Refresh all visual references after the 0.7.x UX changes and the gallery
      modal-capture fix; visual regression compare passes 86/86.
- [x] Run release-candidate gates on the prepared code (2026-12-28): full
      `cargo test --workspace --locked -- --test-threads=8` passed (3202 passed,
      0 failed, 61 ignored; `aquilum-native` 1395 passed / 49 ignored,
      `aquilum-core` 1007 passed / 12 ignored); clippy
      `--locked --no-deps -- -D warnings` for new crates passed; full
      `aquilum-health` passed; `milly-cli i18n check` reported 2 languages with
      no missing/extra keys; `ui::lint` 5 passed inside the native suite;
      visual regression passed 86/86; `git diff --check` passed. Local
      `cargo deny` is not installed; the Deny workflow runs on push (no
      dependency changes since 0.7.0).
- [x] Push tag `v0.7.1` (annotated, points at `162977f8`) and run the
      **Release** workflow (run `52146021659`, green across preflight, Windows
      x64/arm64 NSIS + portable ZIP, macOS x64/arm64, Linux
      AppImage/deb/rpm/Flatpak/AUR, Android APK and manifest). The manifest
      verified all 14 packages, 12 updater signatures, `latest.json` and
      `SHA256SUMS.txt`.
- [x] Publish the GitHub Release with `docs/RELEASE-NOTES-0.7.1.md` and verify
      the live updater feed. **Milly 0.7.1 Beta** is published at
      https://github.com/32odin/Milly/releases/tag/v0.7.1 (latest, not
      prerelease) with 30 assets; local `SHA256SUMS.txt` verified 29/29 files;
      live `latest.json` matches the local artifact and reports `0.7.1` with 13
      platform entries; the ignored `verifies_real_release_signature` test
      passed against the live feed.
- [ ] Windows debug/manual smoke on the release commit (interface, editor,
      paste, reader, transfer and existing vault compatibility).

## Testing updates with a custom build version

To exercise the signed auto-update path on installed builds, produce test
packages with a distinct version without editing the repository:

- Run the **Release** workflow with the optional `version` input
  (MAJOR.MINOR.PATCH, for example `0.5.1`). It patches the app version for all
  runners without committing it: Windows NSIS, macOS app/DMG, Linux
  AppImage/deb/rpm, Android `versionName`/`versionCode` and `latest.json` carry
  that version.
- Run the **Release** workflow with `skip_macos=true` when macOS packages are
  intentionally deferred (for example, during a temporary macOS hosted-runner
  outage or before macOS test hardware is available). Both macOS jobs are
  skipped; `manifest` then omits the macOS files and `darwin-*` entries from
  `SHA256SUMS.txt` and `latest.json`, while still requiring Windows x64/arm64,
  Linux and Android. Leave it `false` for full releases.
- Locally run
  `pwsh -NoProfile -ExecutionPolicy Bypass -File aquilum-app/scripts/set-version.ps1 -Version 0.5.1`
  (updates `core`/`native`/`android` `Cargo.toml`, `package.json` and
  `Cargo.lock`; review, commit or revert as appropriate).
- Publish the matching GitHub Release/tag and verify that an installed older
  build offers and installs it on each target system (`.deb`/`.rpm` installs do
  not self-update; Windows, macOS, AppImage and Android do). For a real release,
  bump the repository version and tag it instead of relying on a temporary
  override.

Version overrides stay in the build/release tooling and are intentionally not
exposed in Settings, keeping the regular user interface simple.

## Verification before publishing

- [x] Run the full workspace tests, clippy for new code and the source-health
      audit for the release commit (2026-12-18: `cargo test --workspace
      --locked` passed, including `aquilum-health`; `clippy-new` and
      `cargo fmt --check` for the new crates passed).
- [x] Run `cargo deny check` for the release commit (2026-12-19: temporary
      `cargo-deny 0.22.3` with `--config deny.toml --locked check` passed:
      advisories/bans/licenses/sources all ok; warnings only for unused
      allowed-license entries and one yanked transitive crate).
- [x] Run the Release workflow and confirm every package type and signature.
      Run `50440882432` on `v0.5.0` (`d815b751`) is green: preflight, Windows
      x64/arm64 NSIS, macOS arm64/Intel app+DMG, Linux AppImage/deb/rpm,
      Android APK and `manifest` pass; all package signatures verified (10
      packages, 8 `.sig` files) and `latest.json` was generated. The
      first-release path skipped previous release downloads as designed.
- [x] Clean install on Windows (clean NSIS install/launch/close/uninstall),
      macOS (DMG mount with accepted AGPL license, app launch, Cmd+Q quit),
      and Linux (AppImage under a window manager; deb/rpm in clean Ubuntu
      22.04/24.04 and Fedora containers).
- [x] Android APK install/launch smoke on a device or emulator (2026-12-20:
      debug x86_64 APK installed and cold-launched on the
      `Medium_Phone_API_37.0` emulator with WHPX after enabling Hyper-V; the
      empty state rendered, a note was created, no crash was logged and the
      adaptive icon resolved to `mipmap-anydpi-v26/ic_launcher.xml`; the
      workflow verified the release build, same release keystore signer and
      updater signature).
- [x] Install over the previous Milly build and check the update path; it must
      fetch Milly, never Aquilum. On 2026-12-20 a local 0.4.9 build placed in
      the installed `%LOCALAPPDATA%\Milly` directory was launched with an
      isolated APPDATA: it downloaded the signed Milly 0.5.0 NSIS installer
      from the Milly feed to `%TEMP%\milly-update`, verified its minisign
      signature, exited, ran the silent installer, and the relaunched app
      reported version 0.5.0 (registry `DisplayVersion` 0.5.0); installed
      binaries matched the pre-update 0.5.0 backup and no Aquilum URL was used.
- [x] Check migration from an Aquilum data directory (`com.dmitriy.aquilum-app`)
      into `dev.milly.app`: settings, UI state and vault list are preserved.
      Core and UI migration tests pass (14/14). Installed-binary smoke on
      2026-12-20 used an isolated APPDATA copy of demo legacy data with the
      release executable: `settings.json`, `interface.json`,
      `navigation.json`, `device-id` and `secrets.key` matched byte-for-byte,
      the SQLite `workspaces` table kept both vault entries, the `search-v2`
      cache sentinel was not copied and the app started with the API ready
      (missing legacy vault path logged gracefully, no crash).
- [x] Uninstall and confirm no stale app or uninstall entries remain (Windows
      workflow verified removal of the installed app directory and `Milly`
      uninstall registry entry while preserving app data).
- [x] For public distribution, check signing/notarization: beta builds are
      intentionally unsigned on Windows/macOS with documented bypasses;
      SHA-256 checksum verification via `SHA256SUMS.txt` and minisign updater
      signatures replace OS signing until the audience justifies certificates.
- [x] Re-run the relevant tests and visual checks for the release commit
      (2026-12-18: full workspace tests, clippy new, cargo fmt new crates,
      cargo deny and visual regression 78 passed, 0 failed).
