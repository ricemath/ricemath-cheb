#!/usr/bin/env python3
"""Check that every wheel carries the repository licence texts.

The checker compares each packaged file with the root copy.
"""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    """Normalize line endings for cross-platform comparison."""
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def main() -> int:
    """Check all wheels in the requested folder."""
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} FOLDER", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parents[2]
    folder = Path(sys.argv[1])
    expected = {name: normalized((root / name).read_bytes()) for name in LICENCES}
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"no wheel files in {folder}", file=sys.stderr)
        return 1
    for wheel in wheels:
        with zipfile.ZipFile(wheel) as archive:
            names = set(archive.namelist())
            for licence, text in expected.items():
                matches = [
                    name for name in names
                    if name.endswith(f".dist-info/licenses/{licence}")
                ]
                if len(matches) != 1:
                    print(
                        f"{wheel}: expected one *.dist-info/licenses/{licence}",
                        file=sys.stderr,
                    )
                    return 1
                if normalized(archive.read(matches[0])) != text:
                    print(f"{wheel}: licence text differs: {licence}", file=sys.stderr)
                    return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
