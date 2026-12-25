"""Check that the text a user reads has no words from the work on the library.

Standard library only. It fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "CHEB-" followed by three more words in capitals joined by "-";
  - "Row " or "task " before a word that starts with "CHEB-".

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ and docs/sources/: names such as RM-...-OK are real COBOL names.
The key "row:" of a spec file stays: no page shows it.

Usage:
  python3 -I tools/check_user_text.py            check the repository (exit 1 on a hit)
  python3 -I tools/check_user_text.py --self-test
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: path -> reason. They are not read.
WORK_NOTES = {
    "docs/factory-progress.md": "factory progress log for the build, not a page of the site",
    "docs/release-checklist-0.1.md": "owner checklist for the release, not a page of the site",
    "docs/ci-template.md": "CI template for the factory, not a page of the site",
}

CITATION_FIELDS = ("source", "via", "read", "locator", "note")

PATTERNS = [
    (re.compile(r"\bplan rows?\b"), "plan row"),
    (re.compile(r"\bCHEB-[A-Z0-9]+(?:-[A-Z0-9]+){2}"), "task name"),
    (re.compile(r"\b(?:Row|task) CHEB-"), "Row or task before a CHEB- name"),
]

SPEC_FIELD = re.compile(r"^\s*(?:-\s+)?(" + "|".join(CITATION_FIELDS) + r"):\s*(.*)$")


def check_line(path: str, lineno: int, text: str, hits: list[str]) -> None:
    """Append one hit for each pattern that matches the text of a line."""
    for pattern, what in PATTERNS:
        if pattern.search(text):
            hits.append(f"{path}:{lineno}: {what}: {text.strip()}")


def scan_markdown(path: Path, hits: list[str]) -> None:
    """Check the prose of a Markdown file, skipping fenced code blocks."""
    in_code = False
    with path.open(encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            if text.lstrip().startswith("```"):
                in_code = not in_code
                continue
            if not in_code:
                check_line(rel(path), lineno, text, hits)


def scan_spec(path: Path, hits: list[str]) -> None:
    """Check the citation fields of a spec file."""
    with path.open(encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            match = SPEC_FIELD.match(text)
            if match:
                check_line(rel(path), lineno, match.group(2), hits)


def scan_rust(path: Path, hits: list[str]) -> None:
    """Check the doc comments of a Rust file."""
    with path.open(encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            stripped = text.lstrip()
            if stripped.startswith(("///", "//!")):
                check_line(rel(path), lineno, stripped, hits)


def rel(path: Path) -> str:
    """Return the path relative to the repository root, with / separators."""
    return path.resolve().relative_to(ROOT).as_posix()


def collect_files(root: Path) -> list[Path]:
    """Return the Markdown files that a user reads, sorted and without work notes."""
    files = [root / "README.md", root / "CHANGELOG.md"]
    files += root.glob("*/README.md")
    files += (root / "docs").glob("*.md")
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += (root / folder).glob("**/*.md")
    return sorted(
        {f for f in files if f.is_file() and rel_to(f, root) not in WORK_NOTES}
    )


def rel_to(path: Path, root: Path) -> str:
    """Return the path relative to root, with / separators."""
    return path.relative_to(root).as_posix()


def check_repository(root: Path) -> list[str]:
    """Return every hit in the repository rooted at root."""
    hits: list[str] = []
    for path in collect_files(root):
        scan_markdown(path, hits)
    for path in sorted((root / "spec").glob("*.yaml")):
        scan_spec(path, hits)
    for path in sorted((root / "src").rglob("*.rs")):
        scan_rust(path, hits)
    return [h.replace(str(root) + "/", "") for h in hits]


def self_test() -> int:
    """Check the patterns on known texts. Return 0 when all cases agree."""
    cases = [
        ("the plan row is done", True),
        ("see the plan rows", True),
        ("task CHEB-REMEZ-MINIMAX-RS", True),
        ("Row CHEB-SERIES-QUOTIENT-AND-COMPOSITION", True),
        ("RM-CHEB-OK is the status code", False),
        ("call RM-CHEB-ERROR-DETAIL", False),
        ("the rm_cheb_fast_work_len function", False),
    ]
    failed = []
    for text, expect_hit in cases:
        hits: list[str] = []
        check_line("self-test", 1, text, hits)
        if bool(hits) != expect_hit:
            failed.append(text)
    if failed:
        names = ", ".join(failed)
        print(f"check_user_text self-test: FAILED on {names}")
        return 1
    print(f"check_user_text self-test: ok ({len(cases)} cases)")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, then check the repository. Return the exit code."""
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    hits = check_repository(ROOT)
    for hit in hits:
        print(hit)
    if hits:
        print(f"check_user_text: {len(hits)} hit(s)")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
