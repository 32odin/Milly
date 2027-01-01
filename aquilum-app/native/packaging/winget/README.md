# winget manifests

Ready-to-submit manifests for [winget-pkgs](https://github.com/microsoft/winget-pkgs).

The directory layout mirrors the winget-pkgs repository:

```
manifests/3/32odin/Milly/<version>/
```

Current version: `0.7.3` (x64 and ARM64 Nullsoft/NSIS installers, per-user
scope).

## Validate locally

```powershell
winget validate --manifest aquilum-app/native/packaging/winget/32odin/Milly/0.7.3
```

## Update for a new release

1. Copy the version folder and bump `PackageVersion` in all three manifests.
2. Replace `ReleaseDate`, `InstallerUrl`, `InstallerSha256` and
   `ReleaseNotesUrl` with the values from the release `SHA256SUMS.txt`.
3. Re-run `winget validate`.

## Submit to winget-pkgs

1. Fork `microsoft/winget-pkgs`.
2. Copy `32odin/Milly/<version>/` to `manifests/3/32odin/Milly/<version>/`.
3. Commit, push a branch and open a pull request titled
   `Add 32odin.Milly version <version>`.

PackageIdentifier `32odin.Milly` can be adjusted before the first submission;
update all three manifests together if it changes.
