# Copyright (c) 2026 Kevin J. Rice
"""Check 4 threads against one thread, and that the import keeps the GIL off when it was off."""

import importlib
import multiprocessing
import os
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from unittest import mock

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


def gil_after_import() -> tuple[bool, bool]:
    """Return whether the GIL is on before and after the import, as seen in a fresh process."""
    check = getattr(sys, "_is_gil_enabled", None)
    assert check is not None
    before = check()
    importlib.import_module("pyrmathcheb")
    return before, check()


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when pyrmathcheb loads, then it is still off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        return
    context = multiprocessing.get_context("spawn")
    with (
        mock.patch.dict(os.environ, {"PYTHON_GIL": "0"}),
        ProcessPoolExecutor(max_workers=1, mp_context=context) as pool,
    ):
        assert pool.submit(gil_after_import).result() == (False, False)


if __name__ == "__main__":
    test_four_threads_equal_one_thread_bits()
    test_import_keeps_the_gil_off()
    print("ok")
