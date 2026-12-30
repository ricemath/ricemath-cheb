# Copyright (c) 2026 Kevin J. Rice
"""Print the GIL state before and after the import of the package, as two words: before after."""

import importlib
import sys


def probe() -> tuple[bool, bool]:
    """Return whether the GIL is on before and after the import."""
    check = getattr(sys, "_is_gil_enabled", lambda: True)
    before = check()
    importlib.import_module("pyrmathcheb")
    return before, check()


if __name__ == "__main__":
    print(*probe())
