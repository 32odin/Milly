# Milly release checklist

**Complete this at the very end, before any public release.** The app is
functional, but parts of the release identity and auto-update path still point
to Aquilum. Do not publish a public Milly build before the critical item below
is closed.

## Critical: auto-update

- [ ] Decide Milly's update policy: own GitHub Releases feed + own minisign key,
      or disable auto-updates until that feed exists.
- [ ] Replace `ENDPOINT` and `PUBLIC_KEY` in
      `aquilum-app/native/src/updater/release.rs`. They currently point at
      Aquilum releases and Aquilum's signing key.
- [ ] Generate Milly signing keys and store them as repository secrets. Never
      reuse Aquilum's release feed or open a public release with the upstream
      key.
- [ ] Verify that an installed Milly never offers or installs an Aquilum update.

## Release pipeline and packaging

- [ ] Rebrand `.github/workflows/release.yml`: artifact names (`Milly_*`),
      previous-release compatibility checks, data directories
      (`dev.milly.app`), uninstall names, `latest.json` URLs and package names.
      Remove the remaining `Freaction/Aquilum` checks.
- [ ] Rebrand packaging metadata: `aquilum-app/native/packaging/Info.plist`,
      `nfpm.yaml`, `aquilum-app.desktop`, package homepage and any remaining
      Aquilum names.
- [ ] Confirm `productName = "Milly"`, identifier `dev.milly.app`, icons and
      the final executable/package names. Keep a deliberate data-migration rule
      for existing Aquilum users.
- [ ] Make sure every artifact carries Milly's description, repository URL and
      AGPL attribution.

## User-facing links and documents

- [ ] Update `README.md` and `README.ru.md`: download links, release badges,
      issues, Telegram, screenshots and any remaining Aquilum product wording.
- [ ] Update `DEVELOPMENT.md`, Cargo `homepage`, the Settings repository link
      and any user-visible Aquilum identifiers.
- [ ] Move the `CHANGELOG.md` `[Unreleased]` section into release notes and
      keep `NOTICE`/`AUTHORS` intact.

## Version and release

- [ ] Choose Milly's first version. The current `0.3.44` is inherited from
      Aquilum; record the chosen version in Cargo metadata and package files.
- [ ] Create the tag and GitHub Release with release notes, title and description.
- [ ] Decide what is promised for the first public build (alpha/beta/stable).

## Verification before publishing

- [ ] Clean install on Windows, macOS and Linux (and Android if shipping it).
- [ ] Install over the previous Milly build and check the update path; it must
      fetch Milly, never Aquilum.
- [ ] Uninstall and confirm no stale app or uninstall entries remain.
- [ ] For public distribution, check signing/notarization: Windows
      Authenticode/SmartScreen and macOS signing/notarization.
- [ ] Re-run the relevant tests and visual checks for the release commit.
