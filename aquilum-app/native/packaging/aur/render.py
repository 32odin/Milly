#!/usr/bin/env python3
"""Render the release AUR PKGBUILD from the checked-in template and artifacts."""

import argparse
import hashlib
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
APP_ROOT = HERE.parents[1]


def digest(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", required=True)
    parser.add_argument("--appimage", required=True, type=pathlib.Path)
    parser.add_argument("--output", required=True, type=pathlib.Path)
    args = parser.parse_args()

    template = (HERE / "PKGBUILD.in").read_text(encoding="utf-8")
    desktop = APP_ROOT / "packaging" / "milly.desktop"
    icon = APP_ROOT / "icons" / "512x512.png"
    license_file = APP_ROOT.parent.parent / "LICENSE"
    replacements = {
        "@VERSION@": args.version,
        "@APPIMAGE_SHA256@": digest(args.appimage),
        "@DESKTOP_SHA256@": digest(desktop),
        "@ICON_SHA256@": digest(icon),
        "@LICENSE_SHA256@": digest(license_file),
    }
    for marker, value in replacements.items():
        template = template.replace(marker, value)
    missing = [marker for marker in replacements if marker in template]
    if missing:
        raise SystemExit("unresolved placeholders: " + ", ".join(missing))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(template, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
