"""Make python/pyo3/src/keep.rs from the C header, or check that it is current.

Usage: python3 -I tools/gen_keep.py [--check | --self-test]

The file holds one `#[used] static KEEP` with a pointer to every function that the header
declares, so that the linker keeps the C exports in the pyo3 module file. With --check the
file is not written: exit 1 when it differs from the text made from the header.
Standard library only.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_cheb.h"
TARGET = ROOT / "python" / "pyo3" / "src" / "keep.rs"
CRATE = "ricemath_cheb_capi"


def names(text: str) -> list[str]:
    """Return the sorted rm_ function names that the header text declares."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    text = re.sub(r"//[^\n]*", " ", text)
    lines = [line for line in text.split("\n") if not line.lstrip().startswith("#")]
    text = "\n".join(lines)
    found = re.findall(r"^[A-Za-z_][\w \t\*]*?\b(rm_\w+)\s*\(", text, flags=re.MULTILINE)
    return sorted(set(found))


def render(functions: list[str]) -> str:
    """Return the Rust text of keep.rs for these function names."""
    count = len(functions)
    body = "".join(
        f"    AtomicPtr::new(({CRATE}::{name} as *const ()).cast_mut()),\n" for name in functions
    )
    return (
        "//! Pointers to every exported C function: the linker keeps them in the module file.\n"
        "//! Made by `tools/gen_keep.py` from the C header. Do not edit by hand.\n"
        "\n"
        "use core::sync::atomic::AtomicPtr;\n"
        "\n"
        "#[used]\n"
        "#[rustfmt::skip]\n"
        f"static KEEP: [AtomicPtr<()>; {count}] = [\n"
        f"{body}"
        "];\n"
    )


def self_test() -> int:
    """Check that a function missing from the file makes the check text differ."""
    functions = names(HEADER.read_text(encoding="utf-8"))
    if len(functions) < 2 or render(functions) == render(functions[:-1]):
        sys.stderr.write("gen_keep: self-test failed\n")
        return 1
    sample = "int32_t rm_cheb_new_function(int x);\n#define rm_macro(x) x"
    if names(sample) != ["rm_cheb_new_function"]:
        sys.stderr.write("gen_keep: self-test failed: name scan\n")
        return 1
    return 0


def main(argv: list[str]) -> int:
    """Write or check keep.rs; return the exit code."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    functions = names(HEADER.read_text(encoding="utf-8"))
    if not functions:
        sys.stderr.write("gen_keep: no function in the header\n")
        return 1
    text = render(functions)
    if argv[1:] == ["--check"]:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            sys.stderr.write("gen_keep: keep.rs is not current; run tools/gen_keep.py\n")
            return 1
        return 0
    if argv[1:]:
        sys.stderr.write("usage: gen_keep.py [--check]\n")
        return 1
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
