"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a routine module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file (or `all`). Each `pub fn` of a routine module is in the `functions`
list of exactly one spec of that module. A spec has status `implemented` exactly when all its
functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "points",
    "clenshaw",
    "transform",
    "barycentric",
    "construct",
    "adaptive",
    "calculus",
    "algebra",
    "eigen",
    "roots",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the fixture keys, or None if the file is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def check_fixture(fixture: str, where: pathlib.Path, errors: list[str]) -> None:
    """Check that the fixture and its requested key exist."""
    parts = fixture.split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
    else:
        ks = keys_of(parts[0])
        if ks is None:
            errors.append(f"{where}: fixture file {parts[0]} missing")
        elif parts[1] != "all" and parts[1] not in ks:
            errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")


def check_validation(text: str, where: pathlib.Path, errors: list[str]) -> list[str]:
    """Check citation reads and validation routes; return their test paths."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != len(
        re.findall(r"^\s+via:", text, re.MULTILINE)
    ):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return tests


def check_status(
    status: str,
    listed: list[str],
    mod: str,
    fns: dict[str, str],
    tests: list[str],
    where: pathlib.Path,
    errors: list[str],
) -> None:
    """Check implementation status and its test files."""
    exist = [fns.get(f) == mod for f in listed]
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"
        )
    elif status == "implemented":
        errors += [
            f"{where}: test file {t} missing"
            for t in set(tests)
            if not (ROOT / t).is_file()
        ]


def check_spec(
    spec: pathlib.Path,
    text: str,
    top: dict[str, str],
    where: pathlib.Path,
    fns: dict[str, str],
    owner: dict[str, pathlib.Path],
    errors: list[str],
) -> None:
    """Check the names, ownership, references, and status of one spec."""
    name, mod, status = top["name"], top["module"], top["status"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a routine module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")
    check_fixture(top["fixture"], where, errors)
    tests = check_validation(text, where, errors)
    check_status(status, listed, mod, fns, tests, where, errors)


def main() -> None:
    """Report missing or inconsistent routine specifications."""
    errors = []
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(
                f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs"
            )
            continue
        for name in re.findall(
            r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE
        ):
            fns[name] = mod
    owner = {}
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        check_spec(spec, text, top, where, fns, owner, errors)
    errors += [
        f"src/{mod}.rs: pub fn {n} is in no spec"
        for n, mod in fns.items()
        if n not in owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} routines, {len(fns)} implemented, all consistent"
    )


if __name__ == "__main__":
    main()
