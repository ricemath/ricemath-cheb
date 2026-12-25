# Copyright (c) 2026 Kevin J. Rice
"""Check 4 threads against one thread, and that the import keeps the GIL off when it was off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_rows
from test_threads import outcome


def test_four_threads_equal_one_thread_bits() -> None:
    """Given 4 threads, when each runs the replay rows, then each result has the one-thread bits."""
    rows, _ = read_rows()
    assert rows
    single = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        for _ in range(2):
            assert list(pool.map(outcome, rows)) == single


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when pyrmathcheb loads, then it is still off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        return
    code = (
        "import sys\n"
        "assert not sys._is_gil_enabled()\n"
        "import pyrmathcheb\n"
        "assert not sys._is_gil_enabled()\n"
    )
    subprocess.run([sys.executable, "-X", "gil=0", "-c", code], check=True)  # noqa: S603 - fixed argv: our own interpreter and a literal script


if __name__ == "__main__":
    test_four_threads_equal_one_thread_bits()
    test_import_keeps_the_gil_off()
    print("ok")
