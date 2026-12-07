# Copyright (c) 2026 Kevin J. Rice
"""Tests of the package: result bits against the Rust core, errors, stubs, version, loader."""

from __future__ import annotations

import ast
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_cheb as rc

ROOT = Path(__file__).resolve().parents[2]
RESULTS = os.environ.get("RICEMATH_CHEB_RESULTS")
SIZE = {"f64": "<d", "f32": "<f"}
ROUTINES = {
    "chebyshev_points_first",
    "chebyshev_points_second",
    "eval_series",
    "eval_series_on",
    "derivative",
    "integral",
    "definite_integral",
    "series_add",
    "series_multiply",
    "hessenberg_eigenvalues",
}


def _rows() -> list[tuple[str, str, list[float], list[float]]]:
    """Two successful rows of each routine and precision.

    The file is one run of the Rust functions (`fixture_results`): the arguments and the
    results are hex bit patterns of f64 values. A value of an f32 row is an exact f32 value.
    """
    if not RESULTS:
        return []
    taken: dict[tuple[str, str], int] = {}
    rows = []
    for line in Path(RESULTS).read_text().splitlines():
        fields = line.split("\t")
        if fields[0] != "R" or fields[2] not in ROUTINES or fields[6] != "0":
            continue
        key = (fields[1], fields[2])
        if taken.get(key, 0) < 2:
            taken[key] = taken.get(key, 0) + 1
            numbers = [
                [struct.unpack(">d", bytes.fromhex(h))[0] for h in field.split(",") if h]
                for field in (fields[5], fields[7])
            ]
            rows.append((fields[1], fields[2], numbers[0], numbers[1]))
    return rows


def _call(name: str, args: list[float]) -> list[float]:
    """Call the function with the arguments of a result row. Return its output values."""
    n = int(args[0]) if args else 0
    match name.removesuffix("_f32"):
        case "chebyshev_points_first" | "chebyshev_points_second":
            out = [0.0] * n
            getattr(rc, name)(out)
        case "eval_series":
            return [getattr(rc, name)(args[1:], args[0])]
        case "eval_series_on":
            return [getattr(rc, name)(tuple(args[:2]), args[3:], args[2])]
        case "definite_integral":
            return [getattr(rc, name)(tuple(args[:2]), args[2:])]
        case "derivative" | "integral":
            out = [0.0] * (len(args) - 2 + name.startswith("integral"))
            getattr(rc, name)(tuple(args[:2]), args[2:], out)
        case "series_add":
            a, b = args[1 : 1 + n], args[1 + n :]
            out = [0.0] * max(len(a), len(b))
            getattr(rc, name)(a, b, out)
        case "series_multiply":
            m = int(args[1])
            out = [0.0] * n
            getattr(rc, name)(args[2 : 2 + m], args[2 + m :], out)
        case _:
            re, im = [0.0] * n, [0.0] * n
            getattr(rc, name)(args[1:], n, re, im)
            out = re + im
    return out


@pytest.mark.parametrize(
    ("kind", "routine", "args", "expected"),
    _rows(),
    ids=lambda v: v if isinstance(v, str) else "",
)
def test_bits_of_rust_core(
    kind: str, routine: str, args: list[float], expected: list[float]
) -> None:
    """Given a result row of the Rust core, when the function runs, then the bits are equal."""
    name = routine + ("_f32" if kind == "f32" else "")
    packed = SIZE[kind]
    got = [struct.pack(packed, v) for v in _call(name, args)]
    assert got == [struct.pack(packed, v) for v in expected]


# The status, name and position that the C library gives for each input.
ERRORS = [
    (rc.series_add, ([], [1.0], [0.0]), rc.EmptySliceError, ValueError, 261, "a", 0),
    (rc.chebyshev_points_first, ([],), rc.EmptySliceError, ValueError, 261, "out", 0),
    (rc.eval_series, ([1.0], float("nan")), rc.InvalidInputError, ValueError, 513, "x", 1),
    (
        rc.derivative,
        ((1.0, 0.0), [1.0, 2.0], [0.0, 0.0]),
        rc.InvalidInputError,
        ValueError,
        257,
        "b",
        0,
    ),
    (
        rc.hessenberg_eigenvalues,
        ([1.0, 2.0, 3.0], 2, [0.0] * 2, [0.0] * 2),
        rc.LengthMismatchError,
        ValueError,
        259,
        "h",
        0,
    ),
]


@pytest.mark.parametrize("case", ERRORS)
def test_error_fields(
    case: tuple[object, tuple[object, ...], type[rc.ChebError], type[Exception], int, str, int],
) -> None:
    """Given an error input, when the function runs, then it raises with the C fields."""
    function, args, error, base, status, name, position = case
    with pytest.raises(error) as caught:
        function(*args)  # type: ignore[operator]
    assert isinstance(caught.value, base)
    assert (caught.value.status, caught.value.name, caught.value.position) == (
        status,
        name,
        position,
    )
    assert isinstance(caught.value.reason, str)
    if caught.value.kind == rc.Kind.INVALID_INPUT:
        assert caught.value.reason
    assert caught.value.kind == status & 255
    assert caught.value.kind_name


def test_number_fields_follow_the_set_mask() -> None:
    """Given a length error, then expected and found are set and index is None."""
    with pytest.raises(rc.LengthMismatchError) as caught:
        rc.hessenberg_eigenvalues([1.0, 2.0, 3.0], 2, [0.0] * 2, [0.0] * 2)
    assert (caught.value.expected, caught.value.found, caught.value.index) == (4, 3, None)


def test_stub_names_and_parameters_match() -> None:
    """Given `__all__`, then each name is in the stub with the same parameter names."""
    tree = ast.parse((ROOT / "python/ricemath_cheb/__init__.pyi").read_text())
    stub = {
        node.name: [a.arg for a in node.args.args] if isinstance(node, ast.FunctionDef) else None
        for node in tree.body
        if isinstance(node, ast.FunctionDef | ast.ClassDef)
    }
    for name in rc.__all__:
        assert name in stub, name
        if inspect.isfunction(obj := getattr(rc, name)):
            assert list(inspect.signature(obj).parameters) == stub[name], name
            assert obj.__name__ == name


def test_version_is_the_crate_version() -> None:
    """Given `Cargo.toml`, then `__version__` is its package version."""
    text = (ROOT / "Cargo.toml").read_text()
    found = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    assert found
    assert found.group(1) == rc.__version__


def test_missing_library_fails_the_import() -> None:
    """Given a missing library file, when the package is imported, then it fails."""
    env = {**os.environ, "RICEMATH_CHEB_LIB": str(ROOT / "target/no-such-library.so")}
    env["PYTHONPATH"] = str(ROOT / "python")
    run = subprocess.run(
        [sys.executable, "-c", "import ricemath_cheb"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert run.returncode != 0
    assert "LibraryNotFoundError" in run.stderr
    assert "no-such-library.so" in run.stderr


@pytest.mark.parametrize("routine", ["from_fn", "from_fn_adaptive"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("error", [ValueError, KeyboardInterrupt, SystemExit])
def test_callback_preserves_base_exception(
    routine: str, suffix: str, error: type[BaseException]
) -> None:
    """Given a callback error, when C returns, then the same exception is raised."""
    original = error("callback stopped")

    def fail(_t: float) -> float:
        raise original

    args = ((-1.0, 1.0),)
    if routine == "from_fn_adaptive":
        args += (0.001,)
    with pytest.raises(error) as caught:
        getattr(rc, routine + suffix)(fail, *args, [0.0] * 33, [0.0] * 33)
    assert caught.value is original
