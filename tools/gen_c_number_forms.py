"""Generate checked C input forms from the number-form register."""

from __future__ import annotations

import csv
import re
import shutil
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from typing import TypedDict

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_cheb.h"
MARK = "/* @generated number forms: begin */"
END = "/* @generated number forms: end */"


class RunOptions(TypedDict):
    """Pass only the formatter command to subprocess.run."""

    args: list[str]


def example(row: dict[str, str], arguments: str, suffix: str) -> str:
    """Compare one register example with the plain and float calls."""
    pieces = re.split(r",(?![^\[]*\])", row["example"])
    setup, exact, plain, single = [], [], [], []
    scalar = "RmRatio" if suffix == "ratio" else "i64"
    for param, piece in zip(arguments.split(", ")[:-2], pieces, strict=True):
        ctype, arg = param.rsplit(" ", 1)
        if ctype == "rm_cheb_interval":
            exact.append(
                f"RmChebInterval {{ a: {number('-1', suffix)}, b: {number('1', suffix)} }}"
            )
            plain.append("RmChebInterval { a: -1.0, b: 1.0 }")
            single.append("RmChebInterval { a: -1.0, b: 1.0 }")
        elif ctype == "rm_cheb_slice":
            cells = piece[piece.index("[") + 1 : piece.index("]")].split(",")
            entries = ", ".join(number(c, suffix) for c in cells)
            setup.append(f"let {arg}: [{scalar}; {len(cells)}] = [{entries}];")
            exact.append(f"input(&{arg})")
            plain.append(
                "input(&[" + ", ".join(str(float(clean(c))) for c in cells) + "])"
            )
            single.append(plain[-1])
        else:
            exact.append(number(piece, suffix))
            val = (
                str(float(clean(piece)))
                if suffix == "ratio"
                else str(float(int(Fraction(clean(piece)))))
            )
            plain.append(val)
            single.append(val)
    vector = row["function"] == "amplitude_phase"
    initial = "[0.0; 4]" if vector else "0.0"
    out = "output(&mut result)" if vector else "&raw mut result"
    args = [*exact, out]
    if any("rm_cheb_slice " in p for p in arguments.split(", ")):
        args.append("output(&mut work)")
    args.append("core::ptr::null_mut()")
    refargs = [*plain, out, "core::ptr::null_mut()"]
    singleargs = [*single, out, "core::ptr::null_mut()"]
    name = "rm_cheb_" + row["function"]
    start = "\n    ".join(setup)
    comparison = (
        "for (a, b) in exact_result.into_iter().zip(result) { "
        "assert!((a - f64::from(b)).abs() <= 1e-5 * a.abs().max(1.0)); }"
        if vector
        else (
            "assert!((exact_result - f64::from(result)).abs() "
            "<= 1e-5 * exact_result.abs().max(1.0));"
        )
    )
    return f"""#[test]
fn {row["function"]}_{suffix}_example() {{
    {start}
    let mut work = [0.0; 64];
    let mut result = {initial};
    // SAFETY: all arrays and outputs are live, aligned and disjoint.
    let status = unsafe {{ {name}_{suffix}({", ".join(args)}) }};
    assert_eq!(status, 0);
    let exact_result = result;
    // SAFETY: all arrays and outputs are live, aligned and disjoint.
    let status = unsafe {{ {name}({", ".join(refargs)}) }};
    assert_eq!(status, 0);
    assert_eq!(exact_result, result);
    let mut result: {"[f32; 4]" if vector else "f32"} = {initial};
    // SAFETY: all arrays and outputs are live, aligned and disjoint.
    let status = unsafe {{ {name}_f32({", ".join(singleargs)}) }};
    assert_eq!(status, 0);
    {comparison}
}}

""".replace(
        "    let mut work = [0.0; 64];\n",
        "" if vector else "    let mut work = [0.0; 64];\n",
    )


def clean(text: str) -> str:
    """Remove Rust float suffixes from a register number."""
    return text.strip().replace("_f64", "").replace("_f32", "").replace("_", "")


def number(text: str, suffix: str) -> str:
    """Write a C input. Integer examples use the whole part of scalar inputs."""
    value = Fraction(clean(text))
    if suffix == "i64":
        return str(int(value))
    return f"RmRatio {{ num: {value.numerator}, den: {value.denominator} }}"


def form(row: dict[str, str], arguments: str, suffix: str) -> tuple[str, str]:
    """Build one full export and its declaration."""
    name = "rm_cheb_" + row["function"]
    scalar = "RmRatio" if suffix == "ratio" else "i64"
    cscalar = "rm_ratio" if suffix == "ratio" else "int64_t"
    rust, cargs, setup, call = [], [], [], []
    types = {
        "double": "f64",
        "double*": "*mut f64",
        "rm_cheb_slice_mut": "RmChebSliceMut<f64>",
    }
    arrays = False
    for param in arguments.split(", ")[:-1]:
        ctype, raw = param.rsplit(" ", 1)
        arg = raw.lstrip("*")
        if raw.startswith("*"):
            ctype += "*"
        if ctype == "double":
            ty, ct = scalar, cscalar
            setup.append(f'let {arg} = real({arg}, "{arg}")?;')
        elif ctype == "rm_cheb_slice":
            arrays = True
            ty, ct = f"RmChebSlice<{scalar}>", f"rm_cheb_slice_{suffix}"
            setup.append(
                "// SAFETY: caller provides valid disjoint input and work storage.\n"
                f'        let {arg} = unsafe {{ convert({arg}, work, "{arg}")? }};'
            )
        elif ctype == "rm_cheb_interval":
            ty, ct = f"RmChebInterval<{scalar}>", f"rm_cheb_interval_{suffix}"
            setup.append(
                f'let {arg} = RmChebInterval {{ a: real({arg}.a, "a")?, b: real({arg}.b, "b")? }};'
            )
        else:
            ty, ct = types[ctype], ctype
        rust.append(f"{arg}: {ty}")
        cargs.append(f"{ct} {arg}")
        call.append(arg)
    if arrays:
        rust.append("work: RmChebSliceMut<f64>")
        cargs.append("rm_cheb_slice_mut work")
    names = ", ".join(f'"{arg}"' for arg in call)
    names += ', "work"' if arrays else ""
    rust.append("detail: *mut RmChebErrorDetail")
    cargs.append("rm_cheb_error_detail *detail")
    body = "\n        ".join(setup)
    source = f"""/// Checked exact inputs for `{name}`. Rounded results use double precision.
///
/// # Safety
/// Follow the plain function storage rules. Work has one element per input element.
/// Work, output and detail are disjoint from all other storage in the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {name}_{suffix}({", ".join(rust)}) -> i32 {{
    // SAFETY: the caller provides live, aligned, disjoint storage as documented.
    let result = run(&[{names}], || {{
        {body}
        // SAFETY: caller provides valid disjoint output storage.
        unsafe {{ super::{name}_call({", ".join(call)}) }}
    }});
    finish(result, detail)
}}

"""
    core = f"ricemath_cheb::{row['module']}::{row['function']}"
    args = ", ".join(call)
    if row["module"] == "barycentric":
        expr = f"interpolate({core}, {args})"
    elif row["module"] == "clenshaw":
        values = (
            "coeffs, x"
            if row["function"] == "eval_series"
            else "Interval::new(interval.a, interval.b)?, coeffs, t"
        )
        expr = f"eval(|coeffs| {core}({values}), coeffs, out)"
    else:
        helper = {
            "definite_integral": "definite",
            "derivative_at": "point_value",
            "integral_between": "between",
            "amplitude_phase": "amplitude",
        }[row["function"]]
        expr = f"{helper}({core}, {args})"
    source = source.replace(f"super::{name}_call({args})", expr)
    return source, f"int32_t {name}_{suffix}({', '.join(cargs)});\n"


def outputs() -> dict[Path, str]:
    """Render exports and declarations."""
    header = HEADER.read_text()
    banner = (
        "/* @generated number forms by tools/gen_c_number_forms.py; "
        "plain declarations are manual. */\n"
    )
    if not header.startswith(banner):
        header = banner + header
    declarations = dict(
        re.findall(r"^int32_t (rm_cheb_\w+)\(([^\n]*)\);", header, re.MULTILINE)
    )
    source = [
        (
            "// @generated by tools/gen_c_number_forms.py. Do not edit.\n"
            "use super::number_forms::{RmRatio, convert, real};\n"
            "use super::{RmChebSlice, RmChebSliceMut, RmChebErrorDetail, run, interpolate, "
            "finish, RmChebInterval, definite, point_value, between, eval, Interval, "
            "amplitude};\n\n"
        )
    ]
    tests = [
        (
            "// @generated by tools/gen_c_number_forms.py. Do not edit.\n"
            "//! Register examples for the C number forms.\n"
            "use ricemath_cheb_capi::*;\n"
            "fn input<T>(a: &[T]) -> RmChebSlice<T> { "
            "RmChebSlice { ptr: a.as_ptr(), len: a.len() } }\n"
            "fn output<T>(a: &mut [T]) -> RmChebSliceMut<T> { "
            "RmChebSliceMut { ptr: a.as_mut_ptr(), len: a.len() } }\n"
        )
    ]
    types = [
        "typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;\n",
        (
            "typedef struct rm_cheb_slice_ratio { const rm_ratio *ptr; size_t len; } "
            "rm_cheb_slice_ratio;\n"
        ),
        "typedef struct rm_cheb_slice_i64 { const int64_t *ptr; size_t len; } rm_cheb_slice_i64;\n",
        (
            "typedef struct rm_cheb_interval_ratio { rm_ratio a; rm_ratio b; } "
            "rm_cheb_interval_ratio;\n"
        ),
        "typedef struct rm_cheb_interval_i64 { int64_t a; int64_t b; } rm_cheb_interval_i64;\n",
    ]
    with (ROOT / "docs/number-forms.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    for row in rows:
        name = "rm_cheb_" + row["function"]
        if row["ratio"] == "-" or row["function"] == "from_fn_adaptive":
            continue
        if row["ratio"] != "rounded":
            msg = f"{name}: exact output needs a checked rm_ratio conversion"
            raise ValueError(msg)
        for suffix, column in (("ratio", "ratio"), ("i64", "integer")):
            if row[column] != "-":
                rust, decl = form(row, declarations[name], suffix)
                source.append(rust)
                types.append(decl)
                tests.append(example(row, declarations[name], suffix))
    block = MARK + "\n" + "".join(types) + END
    if MARK in header:
        header = re.sub(
            re.escape(MARK) + ".*?" + re.escape(END),
            lambda _: block,
            header,
            flags=re.DOTALL,
        )
    else:
        header = header.replace(
            "int32_t rm_cheb_error_kind(int32_t code);",
            block + "\n\nint32_t rm_cheb_error_kind(int32_t code);",
        )
    options: RunOptions = {"args": [str(shutil.which("rustfmt")), "--edition", "2024"]}
    rust = subprocess.run(
        **options,
        input="".join(source),
        text=True,
        capture_output=True,
        check=True,
    ).stdout
    test_source = subprocess.run(
        **options,
        input="".join(tests),
        text=True,
        capture_output=True,
        check=True,
    ).stdout
    return {
        HEADER: header,
        ROOT / "capi/src/number_forms_generated.rs": rust,
        ROOT / "capi/tests/number_forms_generated.rs": test_source,
    }


def main(
    files: dict[Path, str] | None = None,
    *,
    root: Path = ROOT,
    label: str = "C number forms",
) -> int:
    """Write generated files, or fail if they are stale."""
    stale = False
    for path, text in (outputs() if files is None else files).items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != text:
                print(f"stale {label}: {path.relative_to(root)}")
                stale = True
        else:
            path.write_text(text)
    return int(stale)


if __name__ == "__main__":
    sys.exit(main())
