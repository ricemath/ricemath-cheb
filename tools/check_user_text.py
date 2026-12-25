#!/usr/bin/env python3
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

import glob
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))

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


def check_line(path, lineno, text, hits):
    for pattern, what in PATTERNS:
        if pattern.search(text):
            hits.append("%s:%d: %s: %s" % (path, lineno, what, text.strip()))


def scan_markdown(path, hits):
    in_code = False
    with open(path, encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            if text.lstrip().startswith("```"):
                in_code = not in_code
                continue
            if not in_code:
                check_line(path, lineno, text, hits)


def scan_spec(path, hits):
    with open(path, encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            match = SPEC_FIELD.match(text)
            if match:
                check_line(path, lineno, match.group(2), hits)


def scan_rust(path, hits):
    with open(path, encoding="utf-8") as handle:
        for lineno, text in enumerate(handle, 1):
            stripped = text.lstrip()
            if stripped.startswith("///") or stripped.startswith("//!"):
                check_line(path, lineno, stripped, hits)


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def collect_files(root):
    files = []
    for name in ("README.md", "CHANGELOG.md"):
        files.append(os.path.join(root, name))
    files += glob.glob(os.path.join(root, "*", "README.md"))
    files += glob.glob(os.path.join(root, "docs", "*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        files += glob.glob(os.path.join(root, folder, "**", "*.md"), recursive=True)
    return sorted(
        {os.path.normpath(f) for f in files if os.path.isfile(f) and rel(f) not in WORK_NOTES}
    )


def check_repository(root):
    hits = []
    for path in collect_files(root):
        scan_markdown(path, hits)
    for path in sorted(glob.glob(os.path.join(root, "spec", "*.yaml"))):
        scan_spec(path, hits)
    for path in sorted(glob.glob(os.path.join(root, "src", "**", "*.rs"), recursive=True)):
        scan_rust(path, hits)
    return [h.replace(root + os.sep, "") for h in hits]


def self_test():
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
        hits = []
        check_line("self-test", 1, text, hits)
        if bool(hits) != expect_hit:
            failed.append(text)
    if failed:
        print("check_user_text self-test: FAILED on %s" % ", ".join(failed))
        return 1
    print("check_user_text self-test: ok (%d cases)" % len(cases))
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    hits = check_repository(ROOT)
    for hit in hits:
        print(hit)
    if hits:
        print("check_user_text: %d hit(s)" % len(hits))
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
