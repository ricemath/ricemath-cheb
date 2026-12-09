"""Fail when the npm publish workflow can publish on a manual run, or breaks a release rule.

Standard library only. Reads .github/workflows/npm.yml as text (no YAML parser).

Usage: check_npm_workflow.py [FILE]       check FILE (default .github/workflows/npm.yml)
       check_npm_workflow.py --self-test  prove that each failure is caught and a good file passes

Rules:
  1. every line that runs `npm publish` without `--dry-run` sits in a job with `environment: npm`
     and a job `if:` that requires `github.ref_type == 'tag'` (so workflow_dispatch cannot publish);
  2. the push trigger uses the tag pattern `npm-v*`;
  3. the tag is checked against `npm-v$version` from wasm/js/package.json;
  4. every `uses:` ref is a full 40-character commit sha;
  5. npm is installed at a fixed version (not a floating `npm@11`).
"""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

DEFAULT = ".github/workflows/npm.yml"
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"--dry-run\b")
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"@[0-9a-f]{40}$")
TAG_PATTERN = re.compile(r"^\s*tags:\s*\[?\s*['\"]?npm-v\*['\"]?\s*\]?\s*$")
TAGS_LINE = re.compile(r"^\s*tags:")
FLOATING_NPM = re.compile(r"npm@11(?![.\d])")
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$")
TAG_IF = "github.ref_type == 'tag'"


def job_ranges(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to the first and last 0-based line of its block."""
    found: dict[str, tuple[int, int]] = {}
    current = ""
    start = 0
    in_jobs = False
    for index, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
        elif in_jobs and re.match(r"^\S", line):
            break
        elif in_jobs and (header := JOB_HEADER.match(line)):
            if current:
                found[current] = (start, index - 1)
            current = header.group(1)
            start = index
    if current:
        found[current] = (start, len(lines) - 1)
    return found


def job_of(ranges: dict[str, tuple[int, int]], index: int) -> str | None:
    """Return the job that holds the 0-based line index, or None."""
    for job, (first, last) in ranges.items():
        if first <= index <= last:
            return job
    return None


def publish_problems(
    lines: list[str], index: int, ranges: dict[str, tuple[int, int]], name: str
) -> list[str]:
    """Return the rule breaks of one npm publish line that has no --dry-run."""
    number = index + 1
    job = job_of(ranges, index)
    if job is None:
        return [f"{name}:{number}: npm publish is outside any job"]
    first, last = ranges[job]
    body = lines[first:last + 1]
    found = []
    if not any(ENVIRONMENT.match(item) for item in body):
        found.append(f"{name}:{number}: publish in job {job} has no `environment: npm`")
    job_if = [item for item in body if item.startswith("    if:")]
    if not any(TAG_IF in item for item in job_if):
        found.append(
            f"{name}:{number}: publish in job {job} can run on workflow_dispatch "
            f"(its job if: does not require {TAG_IF})"
        )
    return found


def line_problems(line: str, name: str, number: int) -> list[str]:
    """Return the rule breaks of one line: unpinned actions and floating npm."""
    found = []
    match = USES.match(line)
    if match and not FULL_SHA.search(match.group(1)):
        found.append(
            f"{name}:{number}: action {match.group(1)} is not pinned by a 40-character commit sha"
        )
    if FLOATING_NPM.search(line):
        found.append(f"{name}:{number}: npm is installed at a floating version; pin an exact 11.x")
    return found


def tag_problems(lines: list[str], name: str) -> list[str]:
    """Return the rule breaks of the tag trigger and of the tag/version check."""
    found = []
    tag_lines = [(index + 1, item) for index, item in enumerate(lines) if TAGS_LINE.match(item)]
    if not tag_lines or not all(TAG_PATTERN.match(item) for _, item in tag_lines):
        number = tag_lines[0][0] if tag_lines else 1
        found.append(f"{name}:{number}: tag pattern is not npm-v*")
    text = "\n".join(lines)
    if "npm-v$version" not in text or "package.json" not in text:
        found.append(
            f"{name}:1: tag/version check missing (tag must be npm-v + package.json version)"
        )
    return found


def problems(text: str, name: str) -> list[str]:
    """Return one message per broken rule, each naming the file and line."""
    lines = text.splitlines()
    ranges = job_ranges(lines)
    found: list[str] = []
    for index, line in enumerate(lines):
        if PUBLISH.search(line) and not DRY_RUN.search(line):
            found.extend(publish_problems(lines, index, ranges, name))
        found.extend(line_problems(line, name, index + 1))
    found.extend(tag_problems(lines, name))
    return found


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: tag check
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          test "$GITHUB_REF_NAME" = "npm-v$version"
      - run: npm install -g npm@11.5.1
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def cases() -> dict[str, tuple[str, str]]:
    """Return the bad workflow variants, each with the rule text it must report."""
    return {
        "dispatch-can-publish": (
            GOOD.replace(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""
            ),
            "can run on workflow_dispatch",
        ),
        "no-environment": (GOOD.replace("    environment: npm\n", ""), "no `environment: npm`"),
        "tag-pattern": (GOOD.replace("'npm-v*'", "'v*'"), "tag pattern is not npm-v*"),
        "no-tag-check": (
            GOOD.replace("npm-v$version", "x-$version").replace("package.json", "pkg.json"),
            "tag/version check missing",
        ),
        "unpinned-action": (
            GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "@v4"),
            "not pinned by a 40-character",
        ),
        "floating-npm": (GOOD.replace("npm@11.5.1", "npm@11"), "floating version"),
    }


def self_test() -> list[str]:
    """Return the self-test failures; an empty list means every case passed."""
    failures = []
    good = problems(GOOD, "good")
    if good:
        failures.append(f"the good file failed: {'; '.join(good)}")
    for case, (text, rule) in cases().items():
        found = problems(text, case)
        if not any(rule in item for item in found):
            failures.append(f"case {case} did not report '{rule}': {found}")
        if not all(re.match(rf"^{re.escape(case)}:\d+:", item) for item in found):
            failures.append(f"case {case} does not name a line: {found}")
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "bad.yml"
        path.write_text(cases()["no-environment"][0], encoding="utf-8")
        if not problems(path.read_text(encoding="utf-8"), str(path)):
            failures.append("a file on disk was not checked")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file; return the exit status."""
    if argv and argv[0] == "--self-test":
        failures = self_test()
        for item in failures:
            print(item, file=sys.stderr)
        if failures:
            return 1
        print("npm workflow self-test: OK")
        return 0
    path = Path(argv[0] if argv else DEFAULT)
    found = problems(path.read_text(encoding="utf-8"), str(path))
    if found:
        for item in found:
            print(item, file=sys.stderr)
        return 1
    print(f"npm workflow: {path} OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
