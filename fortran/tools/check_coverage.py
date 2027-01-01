"""Fail when a function of capi/include/ricemath_cheb.h is not in the Fortran module.

Run from the repository root: python3 -I fortran/tools/check_coverage.py [repo-root]
The module has one generic name for the real64 and the real32 form of a function.
"""
import re
import sys
from pathlib import Path


def main() -> int:
    """Check that the Fortran module offers each function of the C header."""
    root = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    header = (root / "capi/include/ricemath_cheb.h").read_text()
    module = (root / "fortran/src/ricemath_cheb.f90").read_text()
    page = (root / "fortran/README.md").read_text()
    # The page names each deferred form and gives its reason.
    exceptions = set(re.findall(
        r"^\| `rm_cheb_(\w+)` \| the forms of this language come with its own task \|$",
        page, re.MULTILINE,
    ))
    batch_exceptions = set(re.findall(
        r"^\| `rm_cheb_(\w+)` \| the other languages get the batch calls with a later task \|$",
        page, re.MULTILINE,
    ))
    names = set()
    pattern = re.compile(r"^(?:int32_t|const char \*) rm_cheb_(\w+)\(", re.MULTILINE)
    for m in pattern.finditer(header):
        base = m.group(1).removesuffix("_f32")
        names.add(base)
    if len(names) < 40:
        print(f"the header scan found only {len(names)} functions")
        return 1
    missing = []
    for n in sorted(names):
        if n in {"eval_series_batch", "eval_series_on_batch"} and n in batch_exceptions:
            continue
        if n in exceptions and n.endswith(("_ratio", "_i64")) and n.rsplit("_", 1)[0] in names:
            continue
        public = re.search(rf"^\s*public :: {re.escape(n)}\b", module, re.MULTILINE)
        if not public and f'name="rm_cheb_{n}"' not in module:
            missing.append(n)
    if missing:
        print("not in the Fortran module:", ", ".join(missing))
        return 1
    print(f"fortran coverage: ok, {len(names)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
