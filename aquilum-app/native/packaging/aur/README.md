# AUR package (`milly-bin`)

The release workflow renders `PKGBUILD` from `PKGBUILD.in` + `render.py` and
publishes it together with `SRCINFO` in the GitHub release assets.

## First publication

Prerequisites: an AUR account with an SSH key uploaded at
https://aur.archlinux.org/ (Account → SSH Public Key).

```bash
git clone ssh://aur@aur.archlinux.org/milly-bin.git
cd milly-bin

# Download the release-rendered PKGBUILD and SRCINFO for the current version.
VERSION=0.7.3
base="https://github.com/32odin/Milly/releases/download/v${VERSION}"
curl -fLO "${base}/PKGBUILD"
curl -fLO "${base}/SRCINFO"
mv SRCINFO .SRCINFO

# Optional: validate and regenerate .SRCINFO locally.
namcap PKGBUILD
makepkg --printsrcinfo > .SRCINFO

git add PKGBUILD .SRCINFO
git commit -m "Initial import: milly-bin ${VERSION}"
git push
```

## Update for a new release

Download the new `PKGBUILD` and `SRCINFO` from the release assets, replace the
files, then:

```bash
makepkg --printsrcinfo > .SRCINFO
git add PKGBUILD .SRCINFO
git commit -m "Update to ${VERSION}"
git push
```

After publication users can install with `yay -S milly-bin` or
`paru -S milly-bin`, and Repology picks the package up automatically.
