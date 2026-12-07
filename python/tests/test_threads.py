# Copyright (c) 2026 Kevin J. Rice
"""Check concurrent fixture calls against serial calls, including errors."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_cheb as rc
from test_replay import FUNCTIONS, Row, call_row, read_rows


def outcome(row: Row) -> tuple[object, ...]:
    """Keep exact result bits or the error class, status, and field name."""
    try:
        values = call_row(row)
    except rc.ChebError as error:
        return type(error), error.status, error.name
    return tuple(struct.pack(">d", value) for value in values)


def test_threads_equal_serial_bits() -> None:
    """Given 8 threads, when each R row runs 4 times, then serial bits and errors match."""
    start = monotonic()
    rows, end = read_rows()
    assert rows
    assert len(rows) == end
    for kind in ("f64", "f32"):
        assert {row.name for row in rows if row.kind == kind} == set(FUNCTIONS)
    covered = {row.name + ("_f32" if row.kind == "f32" else "") for row in rows}
    assert covered == {name for name in vars(rc)["__all__"] if name.islower()}
    serial = [outcome(row) for row in rows]
    # The C library has no state. Each call makes its own detail struct.
    # ctypes releases the lock during C calls; Python callbacks acquire it again.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            assert list(pool.map(outcome, rows)) == serial
    assert monotonic() - start < 20, "thread test exceeded 20 s"
