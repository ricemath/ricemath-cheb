"""Check generated f32 and ratio forms against each module list.

Usage: python3 -I tools/gen_number_forms.py --check [--complete]
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
COLUMNS = (
    "function", "f64", "f32", "uncertain", "ratio", "integer", "formula", "example", "reason"
)
HEAD = "\t".join(COLUMNS)
FUNCTION = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")


def modules() -> list[str]:
    """Return Rust modules that define public functions."""
    out = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if path.parent.name == "generated" or path.stem in {"lib", "number"}:
            continue
        if FUNCTION.search(path.read_text(encoding="utf-8")):
            out.append(path.relative_to(ROOT / "src").with_suffix("").as_posix())
    return out


def check(*, complete: bool) -> None:
    """Check list headers and report missing lists when complete mode is set."""
    listed = (
        sorted(path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    if complete and missing:
        sys.exit("\n".join(f"{module}: no docs/number-forms/{module}.tsv" for module in missing))
    for module in listed:
        path = LISTS / f"{module}.tsv"
        lines = path.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0] != HEAD:
            sys.exit(f"{path.relative_to(ROOT)}: invalid header")
        for line in lines[1:]:
            if line.startswith("#"):
                continue
            cells = line.split("\t")
            if len(cells) != len(COLUMNS):
                sys.exit(f"{path.relative_to(ROOT)}: invalid row")
            if "?" in cells:
                sys.exit(f"{path.relative_to(ROOT)}: {cells[0]}: replace the `?`")
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the requested check."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"} and "--check" in args:
        check(complete="--complete" in args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
