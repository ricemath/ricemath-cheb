"""Fail when a workflow pins a known-bad action commit or a non-SHA action ref.

Standard library only.

Usage: check_action_pins.py [DIR]       check every *.yml file under DIR
                                        (default .github/workflows)
       check_action_pins.py --self-test  prove that the bad pin, a short sha
                                        and a correct file are handled

No network: the commit is checked for its form only, never against GitHub.
"""

import re
import sys
import tempfile
from pathlib import Path

# The commit that does not exist in pypa/gh-action-pypi-publish (the v1.14.3 tag is 7245906f).
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses:\s*([^\s#]+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def problems(path: Path) -> list[str]:
    """Return one message per bad line of a workflow file, each naming the file and line."""
    found = []
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{path}:{number}: pins {BAD_PYPI_PIN}, which does not exist; "
                "use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3"
            )
            continue
        match = USES.match(line)
        if not match:
            continue
        target = match.group(1)
        if target.startswith(("./", "docker://")) or "@" not in target:
            continue
        ref = target.rsplit("@", 1)[1]
        if not FULL_SHA.fullmatch(ref):
            found.append(
                f"{path}:{number}: action ref {ref!r} is not a 40 lowercase hex commit sha"
            )
    return found


def check(root: Path) -> list[str]:
    """Return every problem in the workflow files under root."""
    result = []
    for path in sorted(root.glob("*.yml")):
        result.extend(problems(path))
    return result


def self_test() -> None:
    """Prove that the bad pin fails, a short sha fails and a correct file passes."""
    good = (
        "steps:\n"
        "  - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2\n"
        "  - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    bad_pin = f"steps:\n  - uses: {BAD_PYPI_PIN} # v1.14.3\n"
    short_sha = "steps:\n  - uses: actions/checkout@11bd719 # v4.2.2\n"
    cases = {"good.yml": good, "bad_pin.yml": bad_pin, "short_sha.yml": short_sha}
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for name, text in cases.items():
            (root / name).write_text(text, encoding="utf-8")
        assert problems(root / "good.yml") == [], "a correct file must pass"
        bad_found = problems(root / "bad_pin.yml")
        assert len(bad_found) == 1, "the bad pin must fail once"
        assert "bad_pin.yml:2" in bad_found[0], "the bad pin must name file and line"
        short_found = problems(root / "short_sha.yml")
        assert len(short_found) == 1, "a short sha must fail once"
        assert "short_sha.yml:2" in short_found[0], "a short sha must name file and line"
    print("check_action_pins: self-test passed")


def main() -> int:
    """Run the check on the given folder, or run the self-test."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(".github/workflows")
    errors = check(root)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"check_action_pins: every action in {root} is pinned by a full commit sha")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
