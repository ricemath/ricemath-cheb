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


def jobs(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Map each job name to the (first, last) 0-based line range of its block."""
    found = {}
    in_jobs = False
    current = None
    start = 0
    for index, line in enumerate(lines):
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if not in_jobs:
            continue
        if re.match(r"^\S", line):
            break
        header = JOB_HEADER.match(line)
        if header:
            if current is not None:
                found[current] = (start, index - 1)
            current, start = header.group(1), index
    if current is not None:
        found[current] = (start, len(lines) - 1)
    return found


def problems(text: str, name: str) -> list[str]:
    """Return one message per broken rule, each naming the file and line."""
    lines = text.splitlines()
    found = []
    job_ranges = jobs(lines)

    def job_of(index: int) -> str | None:
        for job, (first, last) in job_ranges.items():
            if first <= index <= last:
                return job
        return None

    for index, line in enumerate(lines):
        number = index + 1
        if PUBLISH.search(line) and not DRY_RUN.search(line):
            job = job_of(index)
            if job is None:
                found.append(f"{name}:{number}: npm publish is outside any job")
                continue
            first, last = job_ranges[job]
            body = lines[first:last + 1]
            if not any(re.match(r"^    environment:\s*npm\s*$", item) for item in body):
                found.append(f"{name}:{number}: publish in job {job} has no `environment: npm`")
            job_if = [item for item in body if re.match(r"^    if:", item)]
            if not job_if or not any("github.ref_type == 'tag'" in item for item in job_if):
                found.append(
                    f"{name}:{number}: publish in job {job} can run on workflow_dispatch "
                    "(its job if: does not require github.ref_type == 'tag')"
                )
        if USES.match(line):
            ref = USES.match(line).group(1)
            if not FULL_SHA.search(ref):
                found.append(f"{name}:{number}: action {ref} is not pinned by a 40-character commit sha")
        if FLOATING_NPM.search(line):
            found.append(f"{name}:{number}: npm is installed at a floating version; pin an exact 11.x")

    tag_lines = [(index + 1, item) for index, item in enumerate(lines) if TAGS_LINE.match(item)]
    if not tag_lines or not all(TAG_PATTERN.match(item) for _, item in tag_lines):
        number = tag_lines[0][0] if tag_lines else 1
        found.append(f"{name}:{number}: tag pattern is not npm-v*")

    if not any("npm-v$version" in line for line in lines) or not any("package.json" in line for line in lines):
        found.append(f"{name}:1: tag/version check missing (tag must be npm-v + package.json version)")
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


def self_test() -> None:
    """Prove that the good file passes and that each bad variant names its rule."""
    cases = {
        "dispatch-can-publish": (
            GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
            "can run on workflow_dispatch",
        ),
        "no-environment": (GOOD.replace("    environment: npm\n", ""), "no `environment: npm`"),
        "tag-pattern": (GOOD.replace("'npm-v*'", "'v*'"), "tag pattern is not npm-v*"),
        "no-tag-check": (GOOD.replace("npm-v$version", "x-$version").replace("package.json", "pkg.json"),
                         "tag/version check missing"),
        "unpinned-action": (GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "@v4"),
                            "not pinned by a 40-character"),
        "floating-npm": (GOOD.replace("npm@11.5.1", "npm@11"), "floating version"),
    }
    if problems(GOOD, "good"):
        raise SystemExit("npm workflow self-test: the good file failed: " + "; ".join(problems(GOOD, "good")))
    for case, (text, rule) in cases.items():
        found = problems(text, case)
        if not any(rule in item for item in found):
            raise SystemExit(f"npm workflow self-test: case {case} did not report '{rule}': {found}")
        if not all(re.match(rf"^{re.escape(case)}:\d+:", item) for item in found):
            raise SystemExit(f"npm workflow self-test: case {case} does not name a line: {found}")
    # the dispatch case must name the publish line, not only the job
    dispatch = problems(cases["dispatch-can-publish"][0], "dispatch-can-publish")
    if not any(":" in item and "npm publish" not in item and "workflow_dispatch" in item for item in dispatch):
        raise SystemExit("npm workflow self-test: dispatch case does not name the file and line")
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "bad.yml"
        path.write_text(cases["no-environment"][0], encoding="utf-8")
        if not problems(path.read_text(encoding="utf-8"), str(path)):
            raise SystemExit("npm workflow self-test: a file on disk was not checked")
    print("npm workflow self-test: OK")


def main(argv: list[str]) -> int:
    if argv and argv[0] == "--self-test":
        self_test()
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
