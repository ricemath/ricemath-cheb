# Copyright (c) 2026 Kevin J. Rice
"""Check concurrent fixture calls against serial calls, including errors."""

import struct
from concurrent.futures import ThreadPoolExecutor
from dataclasses import replace
from time import monotonic

import ricemath_cheb as rc
from test_replay import FUNCTIONS, Row, call_row, read_rows

ADDED_FUNCTIONS = {
    "series_multiply_x",
    "series_from_monomial",
    "series_to_monomial",
    "derivative_at",
    "derivative_n",
    "integral_between",
    "clenshaw_curtis_weights",
    "fejer_weights",
}


def call_added(row: Row) -> list[float]:
    """Use derivative R arguments for the routines added after the reference emitter."""
    suffix = "_f32" if row.kind == "f32" else ""
    function = getattr(rc, row.name + suffix)
    interval = tuple(row.args[:2])
    coeffs = list(row.args[2:])
    out = [0.0] * (len(coeffs) + (row.name == "series_multiply_x"))
    match row.name:
        case "derivative_at":
            return [function(interval, coeffs, interval[0])]
        case "integral_between":
            return [function(interval, coeffs, *interval)]
        case "derivative_n":
            function(interval, coeffs, 2, out)
        case "series_to_monomial":
            function(coeffs, out, [0.0] * (2 * len(coeffs)))
        case "clenshaw_curtis_weights" | "fejer_weights":
            function(out)
        case _:
            function(coeffs, out)
    return out


def outcome(row: Row) -> tuple[object, ...]:
    """Keep exact result bits or the error class, status, and field name."""
    try:
        values = call_added(row) if row.name in ADDED_FUNCTIONS else call_row(row)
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
    # Later routines have no R records yet. Reuse coefficients and intervals
    # from a successful derivative record, and also check empty coefficients.
    for kind in ("f64", "f32"):
        seed = next(
            row for row in rows if row.kind == kind and row.name == "derivative" and row.status == 0
        )
        for name in sorted(ADDED_FUNCTIONS):
            rows.extend((replace(seed, name=name), replace(seed, name=name, args=seed.args[:2])))
    covered = {row.name + ("_f32" if row.kind == "f32" else "") for row in rows}
    assert covered == {name for name in vars(rc)["__all__"] if name.islower()}
    serial = [outcome(row) for row in rows]
    # The C library has no state. Each call makes its own detail struct.
    # ctypes releases the lock during C calls; Python callbacks acquire it again.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            assert list(pool.map(outcome, rows)) == serial
    assert monotonic() - start < 20, "thread test exceeded 20 s"
