#!/usr/bin/env python3
"""Fail when the Python package version differs from the crate version (standard library only).

Usage: check_versions.py              check this repository
       check_versions.py --self-test  prove that equal versions pass and different versions fail
"""

import sys
import tempfile
import tomllib
from pathlib import Path


def check(root: Path) -> str | None:
    """Return None when the two versions are equal, else the error message."""
    with (root / "Cargo.toml").open("rb") as handle:
        crate = tomllib.load(handle)["package"]["version"]
    with (root / "python" / "pyproject.toml").open("rb") as handle:
        package = tomllib.load(handle)["project"]["version"]
    if package == crate:
        return None
    return f"python/pyproject.toml version {package} differs from Cargo.toml version {crate}"


def self_test() -> str | None:
    """Return None when the check behaves correctly on temporary trees."""
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        (root / "python").mkdir()
        (root / "Cargo.toml").write_text('[package]\nversion = "2.3.4"\n', encoding="utf-8")
        for version, equal in (("2.3.4", True), ("2.3.3", False), ("2.3.40", False)):
            text = f'[project]\nversion = "{version}"\n'
            (root / "python" / "pyproject.toml").write_text(text, encoding="utf-8")
            if (check(root) is None) != equal:
                return "self-test failed for Python version " + version
    return None


def main() -> None:
    """Run the check or the self-test; exit with the message on failure."""
    if sys.argv[1:] == ["--self-test"]:
        error = self_test()
    else:
        error = check(Path(__file__).resolve().parent.parent)
    if error:
        raise SystemExit("check_versions: " + error)


if __name__ == "__main__":
    main()
