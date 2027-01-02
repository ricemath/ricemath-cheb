# Copyright (c) 2026 Kevin J. Rice
"""Replay every Rust result row through the Python package with equal bits."""

from __future__ import annotations

import ctypes
import inspect
import math
import os
import re
import shutil
import struct
import subprocess
import sys
from dataclasses import dataclass
from functools import cache
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast
from unittest.mock import patch

import pyrmathcheb as rc

if TYPE_CHECKING:
    from collections.abc import Callable

# Each entry names the package function and the integer positions in the R arguments.
FUNCTIONS = {
    "chebyshev_points_first": (rc.chebyshev_points_first, (0,)),
    "chebyshev_points_second": (rc.chebyshev_points_second, (0,)),
    "eval_series": (rc.eval_series, ()),
    "eval_series_on": (rc.eval_series_on, ()),
    "values_to_coeffs": (rc.values_to_coeffs, ()),
    "coeffs_to_values": (rc.coeffs_to_values, ()),
    "values_first_to_coeffs": (rc.values_first_to_coeffs, ()),
    "coeffs_to_values_first": (rc.coeffs_to_values_first, ()),
    "barycentric_weights_first": (rc.barycentric_weights_first, (0,)),
    "barycentric_weights_second": (rc.barycentric_weights_second, (0,)),
    "barycentric_eval": (rc.barycentric_eval, ()),
    "barycentric_eval_first": (rc.barycentric_eval_first, ()),
    "derivative": (rc.derivative, ()),
    "integral": (rc.integral, ()),
    "definite_integral": (rc.definite_integral, ()),
    "series_add": (rc.series_add, (0,)),
    "series_multiply": (rc.series_multiply, (0, 1)),
    "hessenberg_eigenvalues": (rc.hessenberg_eigenvalues, (0,)),
    "roots": (rc.roots, ()),
    "from_fn": (rc.from_fn, (2,)),
    "from_fn_adaptive": (rc.from_fn_adaptive, (3, 4)),
}
FUNCTIONS.update(
    {
        name: (getattr(rc, name), ())
        for name in (
            "series_multiply_x",
            "series_from_monomial",
            "series_to_monomial",
            "derivative_at",
            "integral_between",
            "clenshaw_curtis_weights",
            "fejer_weights",
        )
    }
)
FUNCTIONS["derivative_n"] = (rc.derivative_n, (2,))
FUNCTIONS["clenshaw_curtis_weights"] = (rc.clenshaw_curtis_weights, (0,))
FUNCTIONS["fejer_weights"] = (rc.fejer_weights, (0,))
for _name in (
    "values_to_coeffs_fast",
    "values_first_to_coeffs_fast",
    "coeffs_to_values_fast",
    "coeffs_to_values_first_fast",
    "values_to_coeffs_u",
    "coeffs_to_values_u",
    "eval_series_u",
    "amplitude_phase",
    "fast_work_len",
):
    FUNCTIONS[_name] = (getattr(rc, _name), ())
UNBOUND = {
    "barycentric_derivative",
    "barycentric_derivative_first",
    "series_extrema",
    "series_quotient",
    "series_compose",
}
TEST_FUNCTIONS = (
    "const3",
    "line",
    "poly5",
    "exp",
    "runge",
    "nearpole",
    "abs",
    "osc",
    "nan",
)
ROOT = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Row:
    """One decoded R record. Results keep the f64 encoding used by the emitter."""

    kind: str
    name: str
    case: str
    callback: str
    args: tuple[float | int, ...]
    status: int
    results: tuple[str, ...]
    field: str


def decode_numbers(encoded: str) -> tuple[float, ...]:
    """Decode the f64 bit patterns used for both input precisions."""
    if not encoded:
        return ()
    tokens = encoded.split(",")
    assert all(re.fullmatch(r"[0-9a-f]{16}", token) for token in tokens), encoded
    return tuple(struct.unpack(">d", bytes.fromhex(token))[0] for token in tokens)


def decode_line(line: str) -> Row:
    """Decode and validate one R line for replay or a thread test."""
    fields = line.split("\t")
    assert len(fields) == 9, f"record field count: {line}"
    tag, kind, name, case, callback, encoded, status, results, field = fields
    assert tag == "R", tag
    assert kind in {"f64", "f32"}, kind
    assert name in FUNCTIONS, f"no table entry: {name}"
    assert re.fullmatch(r"[0-9]+", status), status
    args = list(decode_numbers(encoded))
    for position in FUNCTIONS[name][1]:
        value = args[position]
        assert 0 <= value <= 16777216, (name, position, value)
        assert value == int(value), (name, position, value)
        args[position] = int(value)
    if status == "0":
        decode_numbers(results)
        assert field == "-", field
    else:
        assert results == "-", results
    return Row(
        kind,
        name,
        case,
        callback,
        tuple(args),
        int(status),
        tuple(results.split(",")) if results and status == "0" else (),
        "" if field == "-" else field,
    )


def read_rows() -> tuple[list[Row], int]:
    """Require the reference file, validate its framing, and return its rows and END count."""
    path = os.environ.get("RICEMATH_CHEB_RESULTS")
    assert path, "RICEMATH_CHEB_RESULTS must name the Rust fixture_results.tsv file"
    rows = []
    total = 0
    end = None
    paths = [path]
    extra = os.environ.get("RICEMATH_CHEB_UNCERTAINTY_RESULTS")
    if extra:
        paths.append(extra)
    lines = []
    for source in paths:
        records = Path(source).read_text().splitlines()
        assert records.pop() == f"END {len(records)}"
        lines.extend(records)
    lines.append(f"END {len(lines)}")
    for line in lines:
        assert end is None, "record after END"
        if line.startswith("END "):
            assert re.fullmatch(r"END [0-9]+", line), line
            end = int(line[4:])
        else:
            total += 1
            fields = line.split("\t")
            assert len(fields) == 9
            if fields[2] in UNBOUND:
                assert fields[0] == "R"
                assert fields[1] in {"f64", "f32"}
                continue
            rows.append(decode_line(line))
    assert end is not None, "missing END count"
    assert total == end, "complete reference END count"
    return rows, len(rows)


def sample_rows(names: set[str]) -> list[Row]:
    """Select two successful records per name and precision for the smoke tests."""
    taken: dict[tuple[str, str], int] = {}
    selected = []
    for row in read_rows()[0]:
        key = (row.kind, row.name)
        if row.name in names and row.status == 0 and taken.get(key, 0) < 2:
            selected.append(row)
            taken[key] = taken.get(key, 0) + 1
    return selected


def cargo_build_command(platform: str = sys.platform) -> list[str]:
    """Return the argument list that builds the reference callback library.

    The list runs with shell=False. On Windows there is no /usr/bin/nice, so the
    command starts cargo (cargo.exe, found on PATH) directly. Elsewhere it lowers
    the build priority with nice when nice exists.
    """
    build = [
        "cargo",
        "build",
        "--offline",
        "--locked",
        "-j",
        "2",
        "--release",
        "-p",
        "ricemath-cheb-wasm",
    ]
    if platform == "win32":
        return build
    nice = shutil.which("nice")
    return [nice, "-n", "10", *build] if nice else build


@cache
def reference_callback(name: str, kind: str) -> Callable[[float], float]:
    """Use the Rust callback formulas, as the JavaScript replay does.

    The native library is built with the reference emitter. Its test functions use
    libm and round each operation to the requested precision. Python math uses the
    host math library and cannot supply this bit equality for exp and sin.
    Only callback values come from this library; all calls under test use the package.
    """
    extension = ".dylib" if sys.platform == "darwin" else ".so"
    filename = (
        "ricemath_cheb_wasm.dll"
        if sys.platform == "win32"
        else (f"libricemath_cheb_wasm{extension}")
    )
    path = ROOT / "target" / "release" / filename
    if not path.is_file():
        # Only the fixed Cargo build runs. No replay value enters the command.
        options = {
            "args": cargo_build_command(),
            "cwd": ROOT,
            "shell": False,
            "capture_output": True,
            "text": True,
            "timeout": 45,
        }
        subprocess.run(check=True, **options)
    library = ctypes.CDLL(str(path))
    scalar = ctypes.c_float if kind == "f32" else ctypes.c_double
    suffix = "_f32" if kind == "f32" else ""
    function = getattr(library, f"rm_cheb_wasm_test_function{suffix}")
    function.argtypes = [ctypes.c_uint32, scalar]
    function.restype = scalar
    index = TEST_FUNCTIONS.index(name)
    return lambda t: function(index, t)


def call_uncertainty(
    row: Row, function: Callable[..., Any], args: list[float | int]
) -> list[float]:
    """Replay fast transforms and uncertainty calls with the native output layout."""
    if row.name.endswith("_fast"):
        out = [0.0] * len(args)
        function(args, out, [0.0] * rc.fast_work_len(len(args)))
        return out
    if row.name in {"values_to_coeffs_u", "coeffs_to_values_u"}:
        n = int(args[0])
        out, std = [0.0] * n, [0.0] * n
        function(args[1 : 1 + n], args[1 + n :], out, std)
        return out + std
    if row.name == "eval_series_u":
        n = int(args[1])
        return list(function(args[2 : 2 + n], args[2 + n :], args[0]))
    if row.name == "amplitude_phase":
        out = [0.0] * 4
        function(*args, out)
        return out
    if row.name == "fast_work_len":
        return [float(function(int(args[0])))]
    raise AssertionError(row.name)


def call_row(row: Row) -> list[float]:
    """Call the package with the same array sizes and argument order as the emitter."""
    base = FUNCTIONS[row.name][0]
    function = getattr(rc, base.__name__ + "_f32") if row.kind == "f32" else base
    args = list(row.args)
    if row.name in {
        "series_multiply_x",
        "series_from_monomial",
        "series_to_monomial",
        "derivative_at",
        "derivative_n",
        "integral_between",
    }:
        return call_extension(row, function, args)
    if row.name.endswith(("_fast", "_u")) or row.name in {"amplitude_phase", "fast_work_len"}:
        return call_uncertainty(row, function, args)
    return call_standard(row, function, args)


def call_standard(row: Row, function: Callable[..., Any], args: list[float | int]) -> list[float]:
    """Replay the standard transforms, series calls, and construction routines."""
    match row.name:
        case (
            "chebyshev_points_first"
            | "chebyshev_points_second"
            | "barycentric_weights_first"
            | "barycentric_weights_second"
            | "clenshaw_curtis_weights"
            | "fejer_weights"
        ):
            out = [0.0] * cast("int", args[0])
            function(out)
        case (
            "values_to_coeffs"
            | "coeffs_to_values"
            | "values_first_to_coeffs"
            | "coeffs_to_values_first"
        ):
            out = [0.0] * len(args)
            function(args, out)
        case "eval_series" | "barycentric_eval" | "barycentric_eval_first":
            return [function(args[1:], args[0])]
        case "eval_series_on":
            out = [function(tuple(args[:2]), args[3:], args[2])]
        case "definite_integral":
            return [function(tuple(args[:2]), args[2:])]
        case "derivative" | "integral":
            out = [0.0] * (len(args) - 2 + (row.name == "integral"))
            function(tuple(args[:2]), args[2:], out)
        case "series_add" | "series_multiply":
            offset = 1 if row.name == "series_add" else 2
            n = cast("int", args[offset - 1])
            left, right = args[offset : offset + n], args[offset + n :]
            size = max(len(left), len(right)) if offset == 1 else cast("int", args[0])
            out = [0.0] * size
            function(left, right, out)
        case "hessenberg_eigenvalues":
            n = cast("int", args[0])
            real, imag = [0.0] * n, [0.0] * n
            function(args[1:], n, real, imag)
            return real + imag
        case _:
            return call_roots_or_callback(row, function, args)
    return out


def call_extension(row: Row, function: Callable[..., Any], args: list[float | int]) -> list[float]:
    """Call the declared extension with the emitter layout."""
    match row.name:
        case "series_multiply_x" | "series_from_monomial" | "series_to_monomial":
            out = [0.0] * (len(args) + (row.name == "series_multiply_x"))
            work = [[0.0] * (2 * len(args) + 1)] if row.name == "series_to_monomial" else []
            function(args, out, *work)
        case "derivative_at":
            return [function(tuple(args[:2]), args[3:], args[2])]
        case "derivative_n":
            out = [0.0] * (len(args) - 3)
            function(tuple(args[:2]), args[3:], args[2], out)
        case "integral_between":
            return [function(tuple(args[:2]), args[4:], args[2], args[3])]
        case _:
            message = f"no extension layout: {row.name}"
            raise AssertionError(message)
    return out


def call_roots_or_callback(
    row: Row, function: Callable[..., Any], args: list[float | int]
) -> list[float]:
    """Allocate the reference work arrays for roots and construction calls."""
    match row.name:
        case "roots":
            degree = min(max(len(args) - 3, 0), 256)
            out = [0.0] * max(degree, 1)
            work = [0.0] * max(degree * degree + 2 * degree, 1)
            count = function(tuple(args[:2]), args[2:], out, work)
            return out[:count]
        case "from_fn" | "from_fn_adaptive":
            callback = reference_callback(row.callback, row.kind)
            if row.name == "from_fn":
                out = [0.0] * cast("int", args[2])
                function(callback, tuple(args[:2]), out, [0.0] * len(out))
            else:
                out = [0.0] * cast("int", args[3])
                work = [0.0] * cast("int", args[4])
                count = function(callback, tuple(args[:2]), args[2], out, work)
                return out[:count]
        case _:
            message = f"no call layout: {row.name}"
            raise AssertionError(message)
    return out


def compare_row(row: Row) -> None:
    """Compare one package call with its Rust error kind, result bits, and detail field."""
    try:
        actual = call_row(row)
    except rc.ChebError as error:
        # Rust rows contain the core kind. C status also includes the argument position.
        status, field = error.kind, error.name
    else:
        status, field = 0, ""
        bits = tuple(struct.pack(">d", value).hex() for value in actual)
        assert bits == row.results, f"result bits or count: {bits} != {row.results}"
    assert status == row.status, f"status: {status} != {row.status}"
    assert field == row.field, f"detail field: {field!r} != {row.field!r}"


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when the package replays each row, then bits and errors match."""
    rows, end = read_rows()
    assert len(rows) == end, "END count"
    differences = []
    failed = 0
    for row in rows:
        try:
            compare_row(row)
        except (
            AssertionError,
            ValueError,
            TypeError,
            OSError,
            subprocess.SubprocessError,
        ) as error:
            failed += 1
            if len(differences) < 10:
                differences.append(f"{row.kind} {row.name} {row.case}: {error}")
    assert not failed, f"{failed} replay differences:\n" + "\n".join(differences)


def test_every_function_covered() -> None:
    """Given the reference file, when checked, then every function and END count match."""
    rows, end = read_rows()
    assert len(rows) == end, f"R count {len(rows)} != END {end}"
    # The minimax functions have their own reference file (tests/data/remez.tsv).
    # The batch functions are checked bit for bit in python/tests/test_batch.py.
    minimax = set(rc.MINIMAX_FUNCTIONS) | set(rc.BATCH_FUNCTIONS)
    public = {
        name.removesuffix("_f32")
        for name in vars(rc)["__all__"]
        if name.islower() and name not in minimax
    }
    assert set(FUNCTIONS) == public
    for kind in ("f64", "f32"):
        covered = {row.name for row in rows if row.kind == kind}
        assert covered == set(FUNCTIONS), f"{kind} missing: {set(FUNCTIONS) - covered}"


def test_c_status_keeps_argument_position() -> None:
    """Given bad inputs, when either twin runs, then full C status and position match."""
    cases = (
        ("series_add", ([], [1.0], [0.0]), 261, "a", 0),
        ("eval_series", ([1.0], float("nan")), 513, "x", 1),
        ("derivative", ((1.0, 0.0), [1.0], [0.0]), 257, "b", 0),
    )
    for suffix in ("", "_f32"):
        for name, args, status, field, position in cases:
            try:
                getattr(rc, name + suffix)(*args)
            except rc.ChebError as error:
                actual = (error.status, error.name, error.position, error.kind)
            else:
                message = f"{name}{suffix}: expected C status {status}"
                raise AssertionError(message)
            assert actual == (status, field, position, status & 255)


def test_backend_is_pyo3_when_required() -> None:
    """Given PYRMATHCHEB_REQUIRE_PYO3=1, when the package loads, then the pyo3 module runs.

    Scenario 'pyo3 replay has equal bits' of python/tests/features/pyo3_replay.feature: with this
    variable, test_fixture_rows_replay compares the pyo3 results, f64 and f32, bit for bit.
    """
    backend = vars(rc)["_BACKEND_NAME"]
    if os.environ.get("PYRMATHCHEB_REQUIRE_PYO3") == "1":
        assert backend == "pyrmathcheb._native_pyo3", f"backend in use: {backend}"
        native = vars(rc)["_BACKEND"]
        for name in FUNCTIONS:
            for suffix in ("", "_f32"):
                assert inspect.unwrap(getattr(rc, name + suffix)) is getattr(
                    native, name + suffix
                ), name + suffix
        assert rc.ChebError is native.ChebError
    else:
        assert backend in {"pyrmathcheb._native_pyo3", "pyrmathcheb._native"}, backend


def test_cargo_build_command_runs_on_windows() -> None:
    """Given Windows, when the from_fn library build command is made, then no POSIX path starts it.

    The Windows wheel replay failed with WinError 2 on every from_fn row: the command began
    with /usr/bin/nice, which does not exist on Windows.
    """
    command = cargo_build_command("win32")
    assert command[0] == "cargo", command
    assert not any(part.startswith("/") for part in command), command
    assert "nice" not in command, command
    for platform in ("linux", "darwin"):
        posix = cargo_build_command(platform)
        assert posix[-9:] == command, posix
        assert posix[0] == "cargo" or Path(posix[0]).stem.lower() == "nice", posix


def test_reference_environment_is_required() -> None:
    """Given no reference variable, when rows load, then the failure names the variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_CHEB_RESULTS", None)
        try:
            read_rows()
        except AssertionError as error:
            message = str(error)
        else:
            message = "read_rows accepted a missing reference variable"
            raise AssertionError(message)
    assert "RICEMATH_CHEB_RESULTS" in message


def test_reference_callback_build_command() -> None:
    """Given a missing library, when a callback loads, then the fixed build runs without a shell."""
    with (
        patch("shutil.which", return_value="/usr/bin/nice"),
        patch.object(Path, "is_file", return_value=False),
        patch("subprocess.run") as run,
        patch("ctypes.CDLL") as load,
    ):
        reference_callback.__wrapped__("line", "f64")
        run.assert_called_once_with(
            args=cargo_build_command(),
            cwd=ROOT,
            shell=False,
            check=True,
            capture_output=True,
            text=True,
            timeout=45,
        )
        load.assert_called_once()


ORACLE_NAMES = {
    "eval_series",
    "values_to_coeffs",
    "coeffs_to_values",
    "values_first_to_coeffs",
    "coeffs_to_values_first",
    "barycentric_weights_first",
    "barycentric_weights_second",
    "barycentric_eval",
    "barycentric_eval_first",
    "derivative",
    "integral",
    "series_add",
    "hessenberg_eigenvalues",
    "roots",
    "from_fn",
    "from_fn_adaptive",
}
ORACLE_FUNCTIONS = {
    "const3": lambda _t: 3.0,
    "line": lambda t: 2 * t - 1,
    "poly5": lambda t: ((t * t - 2) * t * t + 0.5) * t,
    "exp": math.exp,
    "runge": lambda t: 1 / (1 + 25 * t * t),
    "nearpole": lambda t: 1 / (1.0625 - t),
    "abs": abs,
    "osc": lambda t: math.sin(6 * t),
}


def _oracle_numbers(value: str) -> list[float]:
    return [] if value in ("", "-") else list(map(float, value.split(",")))


@dataclass
class OracleReplay:
    """Compare one binding precision directly with generated independent O values."""

    suffix: str
    eps: float
    covered: set[str]

    def table(self, base: str) -> list[dict[str, str]]:
        """Read named oracle columns without using implementation output."""
        path = ROOT / "tests" / "fixtures" / f"{base}{self.suffix}.tsv"
        lines = [
            line.split("\t")
            for line in path.read_text().splitlines()
            if line and not line.startswith("#")
        ]
        return [dict(zip(lines[0], row, strict=True)) for row in lines[1:]]

    def near(self, name: str, actual: list[float], expected: list[float], bound: float) -> None:
        """Check each output and record its routine only after agreement."""
        assert len(actual) == len(expected), (self.suffix, name, "count")
        for got, want in zip(actual, expected, strict=True):
            assert abs(got - want) <= bound, (self.suffix, name, got, want, bound)
        self.covered.add(name)

    def call_array(self, name: str, args: list[Any], length: int) -> list[float]:
        """Call a binding with output storage of the requested length."""
        out = [0.0] * length
        getattr(rc, name + self.suffix)(*args, out)
        return out

    def points(self) -> None:
        """Check both weight arrays against their generated O columns."""
        sets: dict[tuple[str, int], list[dict[str, str]]] = {}
        for row in self.table("points"):
            sets.setdefault((row["kind"], int(row["n"])), []).append(row)
        for (kind, length), rows in sets.items():
            name = "barycentric_weights_" + kind
            self.near(
                name,
                self.call_array(name, [], length),
                [float(r["w"]) for r in rows],
                float(rows[0]["k"]) * self.eps,
            )

    def coeffs(self) -> None:
        """Check both transforms and fixed construction against independent samples."""
        for row in self.table("coeffs"):
            first = row["kind"] == "first"
            values, coeffs = _oracle_numbers(row["values"]), _oracle_numbers(row["coeffs"])
            length = int(row["n"])
            name = "values_first_to_coeffs" if first else "values_to_coeffs"
            self.near(
                name,
                self.call_array(name, [values], length),
                coeffs,
                float(row["k_vc"]) * self.eps * float(row["vscale"]) * math.sqrt(length),
            )
            name = "coeffs_to_values_first" if first else "coeffs_to_values"
            self.near(
                name,
                self.call_array(name, [coeffs], length),
                values,
                float(row["k_cv"]) * self.eps * float(row["csum"]) * math.sqrt(length),
            )
            if not first:
                out = [0.0] * length
                getattr(rc, "from_fn" + self.suffix)(
                    ORACLE_FUNCTIONS[row["function"]],
                    (float(row["a"]), float(row["b"])),
                    out,
                    [0.0] * length,
                )
                bound = (
                    float(row["k_f"])
                    * self.eps
                    * (float(row["vscale"]) + float(row["dscale"]))
                    * math.sqrt(length)
                )
                self.near("from_fn", out, coeffs, bound)

    def eval(self) -> None:
        """Check direct series evaluation against the O sum."""
        for row in self.table("eval"):
            a, b, t = (float(row[k]) for k in ("a", "b", "t"))
            got = getattr(rc, "eval_series" + self.suffix)(
                _oracle_numbers(row["coeffs"]), (t - (a + b) / 2) / ((b - a) / 2)
            )
            self.near(
                "eval_series",
                [got],
                [float(row["o"])],
                float(row["k"]) * self.eps * (float(row["csum"]) + float(row["dterm"])),
            )

    def interp(self) -> None:
        """Check each interpolant against independent Lagrange values."""
        for row in self.table("interp"):
            name = "barycentric_eval_first" if row["kind"] == "first" else "barycentric_eval"
            got = getattr(rc, name + self.suffix)(_oracle_numbers(row["values"]), float(row["x"]))
            self.near(
                name, [got], [float(row["o"])], float(row["k"]) * self.eps * float(row["lam"])
            )

    def calculus(self) -> None:
        """Check derivative and primitive coefficients against O."""
        for row in self.table("calculus"):
            name = row["op"]
            if name == "definite_integral":
                continue
            expected = _oracle_numbers(row["o"])
            args = [(float(row["a"]), float(row["b"])), _oracle_numbers(row["coeffs"])]
            self.near(
                name,
                self.call_array(name, args, len(expected)),
                expected,
                float(row["k"]) * float(row["unit"]),
            )

    def algebra(self) -> None:
        """Check addition against the O coefficient vector."""
        for row in self.table("algebra"):
            if row["op"] == "add":
                expected = _oracle_numbers(row["o"])
                self.near(
                    "series_add",
                    self.call_array(
                        "series_add",
                        [_oracle_numbers(row["a"]), _oracle_numbers(row["b"])],
                        len(expected),
                    ),
                    expected,
                    float(row["k"]) * float(row["unit"]),
                )

    def eigen(self) -> None:
        """Match every eigenvalue to a distinct O value within its bound."""
        for row in self.table("eigen"):
            length = int(row["n"])
            re, im = [0.0] * length, [0.0] * length
            getattr(rc, "hessenberg_eigenvalues" + self.suffix)(
                _oracle_numbers(row["h"]), length, re, im
            )
            expected = list(
                zip(
                    _oracle_numbers(row["re"]),
                    _oracle_numbers(row["im"]),
                    _oracle_numbers(row["units"]),
                    strict=True,
                )
            )
            for real, imag in zip(re, im, strict=True):
                best = min(
                    range(len(expected)),
                    key=lambda i: math.hypot(real - expected[i][0], imag - expected[i][1]),
                )
                er, ei, unit = expected.pop(best)
                assert math.hypot(real - er, imag - ei) <= float(row["k"]) * unit
            assert not expected
            self.covered.add("hessenberg_eigenvalues")

    def roots(self) -> None:
        """Check root count and every ordered coordinate against O."""
        for row in self.table("roots"):
            if row["error"] != "-":
                continue
            coeffs = _oracle_numbers(row["coeffs"])
            degree = int(row["deg"])
            out = [0.0] * degree
            count = getattr(rc, "roots" + self.suffix)(
                (float(row["a"]), float(row["b"])),
                coeffs,
                out,
                [0.0] * (degree * degree + 2 * degree),
            )
            assert count == int(row["count"])
            for got, want, unit in zip(
                out[:count],
                _oracle_numbers(row["roots"]),
                _oracle_numbers(row["units"]),
                strict=True,
            ):
                assert abs(got - want) <= float(row["k"]) * unit
            self.covered.add("roots")

    def adaptive(self) -> None:
        """Check accepted lengths and independent function values."""
        for row in self.table("adaptive"):
            if row["error"] != "-":
                continue
            capacity = int(row["cap"])
            interval = (float(row["a"]), float(row["b"]))
            out = [0.0] * capacity
            length = getattr(rc, "from_fn_adaptive" + self.suffix)(
                ORACLE_FUNCTIONS[row["function"]],
                interval,
                float(row["tol"]),
                out,
                [0.0] * capacity,
            )
            assert int(row["l_lo"]) <= length <= int(row["l_hi"])
            actual = [
                getattr(rc, "eval_series_on" + self.suffix)(interval, out[:length], t)
                for t in _oracle_numbers(row["ts"])
            ]
            self.near("from_fn_adaptive", actual, _oracle_numbers(row["fts"]), float(row["bound"]))


def test_originals_against_independent_oracles() -> None:
    """Given O rows, when both twins run, then all 16 names meet stored bounds."""
    for suffix, eps in (("", 2.0**-52), ("_f32", 2.0**-23)):
        replay = OracleReplay(suffix, eps, set())
        replay.points()
        replay.coeffs()
        replay.eval()
        replay.interp()
        replay.calculus()
        replay.algebra()
        replay.eigen()
        replay.roots()
        replay.adaptive()
        assert replay.covered == ORACLE_NAMES, (suffix, ORACLE_NAMES - replay.covered)


def main() -> int:
    """Run every test of this file without pytest; return 0 when all pass."""
    failed = 0
    for name, test in sorted(globals().items()):
        if name.startswith("test_") and callable(test):
            try:
                test()
            except AssertionError as error:
                failed += 1
                print(f"FAIL {name}: {error}")
            else:
                print(f"ok {name}")
    print(f"package: {rc.__file__}")
    print(f"backend: {vars(rc)['_BACKEND_NAME']}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
