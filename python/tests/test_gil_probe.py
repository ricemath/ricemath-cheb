# Copyright (c) 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import multiprocessing
import sysconfig
from concurrent.futures import ProcessPoolExecutor

from gil_probe import probe


def same(pair: tuple[bool, bool]) -> bool:
    """Return whether the import left the GIL state as it was."""
    return pair[0] == pair[1]


def test_compare_finds_a_wrong_pair() -> None:
    """Given a pair that differs, when compared, then it is not the same."""
    assert same((True, True))
    assert not same((False, True))


def test_import_leaves_the_gil_state() -> None:
    """Given a fresh process, when the package loads, then the GIL state is kept."""
    context = multiprocessing.get_context("spawn")
    with ProcessPoolExecutor(max_workers=1, mp_context=context) as pool:
        pair = pool.submit(probe).result()
    assert same(pair)
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        assert pair == (False, False)
