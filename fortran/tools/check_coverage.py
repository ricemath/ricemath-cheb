#!/usr/bin/env python3
"""Fail when a function of capi/include/ricemath_cheb.h is not in the Fortran module.

Run from the repository root: python3 -I fortran/tools/check_coverage.py [repo-root]
The module has one generic name for the real64 and the real32 form of a function.
"""
import re
import sys
from pathlib import Path

# Functions that the module does not offer, each with a reason. None today.
EXCEPTIONS: dict[str, str] = {}


def main() -> int:
    root = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    header = (root / "capi/include/ricemath_cheb.h").read_text()
    module = (root / "fortran/src/ricemath_cheb.f90").read_text()
    names = set()
    for m in re.finditer(r"^(?:int32_t|const char \*) rm_cheb_(\w+)\(", header, re.M):
        base = m.group(1)
        if base.endswith("_f32"):
            base = base[:-4]
        names.add(base)
    if len(names) < 40:
        print(f"the header scan found only {len(names)} functions")
        return 1
    missing = []
    for n in sorted(names):
        if n in EXCEPTIONS:
            continue
        if not re.search(rf"^\s*public :: {re.escape(n)}\b", module, re.M) and f'name="rm_cheb_{n}"' not in module:
            missing.append(n)
    if missing:
        print("not in the Fortran module:", ", ".join(missing))
        return 1
    print(f"fortran coverage: ok, {len(names)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
