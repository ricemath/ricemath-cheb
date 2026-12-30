# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def same(before: bool, after: bool) -> bool:
    """Return whether the import left the GIL state as it was."""
    return before == after


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs, when compared, then it is not the same."""
    assert same(True, True)
    assert not same(False, True)


def test_import_leaves_the_gil_state() -> None:
    """Given a fresh process, when the package loads, then the GIL state is kept."""
    done = subprocess.run(
        [sys.executable, "-I", str(PROBE)], capture_output=True, text=True, check=True
    )
    before, after = (word == "True" for word in done.stdout.split())
    assert same(before, after)
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        assert (before, after) == (False, False)
