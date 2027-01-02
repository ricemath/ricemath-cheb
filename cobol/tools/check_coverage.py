"""Fail when a function of capi/include/ricemath_cheb.h has no COBOL call and no reason.

Run from the repository root: python3 -I cobol/tools/check_coverage.py [repo-root]
A function is in COBOL when the replay program cobol/test/replay.cob calls it, or when
cobol/test/errors.cob or cobol/example/example.cob does. A function that COBOL cannot call has an
entry in EXCEPTIONS with the reason, and the page cobol/README.md names it.
"""
import re
import sys
from pathlib import Path

EXCEPTIONS: dict[str, str] = {
    "eval_series_batch": "the other languages get the batch calls with a later task",
    "eval_series_on_batch": "the other languages get the batch calls with a later task",
    "from_fn": "takes a callback; a COBOL program takes its arguments by address",
    "from_fn_adaptive": "takes a callback; a COBOL program takes its arguments by address",
    "minimax": "takes a callback; a COBOL program takes its arguments by address",
    "minimax_weighted": "takes callbacks; a COBOL program takes its arguments by address",
    "minimax_work_len": "gives the work size for minimax, which COBOL cannot call (callback)",
}


def main() -> int:
    """Check that each C function is used in the COBOL tests and named in the README."""
    root = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    header = (root / "capi/include/ricemath_cheb.h").read_text()
    sources = "".join((root / p).read_text() for p in (
        "cobol/test/replay.cob", "cobol/test/errors.cob", "cobol/example/example.cob"))
    readme = (root / "cobol/README.md").read_text()
    # The float form (ending _f32) of each function is called in the same program as the plain form.
    pattern = re.compile(r"^(?:int32_t|const char \*) rm_cheb_(\w+)\(", re.MULTILINE)
    names = {m.group(1) for m in pattern.finditer(header)}
    names = {n for n in names if not n.endswith("_f32") and not (
        n.endswith(("_ratio", "_i64")) and n.rsplit("_", 1)[0] in names
    )}  # The forms of this language come with its own task.
    if len(names) < 40:
        print(f"the header scan found only {len(names)} functions")
        return 1
    missing = []
    for n in sorted(names):
        if n in EXCEPTIONS:
            if f"`{n}`" not in readme:
                missing.append(n + " (exception not named in cobol/README.md)")
        elif f'"rm_cheb_{n}"' not in sources:
            missing.append(n)
    if missing:
        print("not in COBOL:", ", ".join(missing))
        return 1
    print(f"cobol coverage: ok, {len(names)} functions, {len(EXCEPTIONS)} exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
