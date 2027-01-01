# Copyright (c) 2026 Kevin J. Rice
"""Run the Python examples on the Worked examples page."""

import os
import re
import subprocess
import sys
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs/pages/examples.md"


def _examples(document: str) -> list[tuple[str, str, str, bool]]:
    """Return each heading, Python block, expected output, and Rust presence."""
    sections = re.split(r"(?m)^## (.+)$", document)
    examples = []
    for index in range(1, len(sections), 2):
        heading, body = sections[index], sections[index + 1]
        blocks = re.findall(r"(?ms)^```(\w*)\s*\n(.*?)^```\s*$", body)
        python = [textwrap.dedent(code) + "\n" for lang, code in blocks if lang == "python"]
        rust = any(lang == "rust" for lang, _ in blocks)
        output = [code for lang, code in blocks if lang == "text"]
        if rust and not python:
            message = f"{heading}: Rust block has no Python block"
            assert False, message
        if not python:
            message = f"{heading}: example has no Python block"
            assert False, message
        if len(python) != 1:
            message = f"{heading}: expected one Python block, found {len(python)}"
            assert False, message
        if len(output) != 1:
            message = f"{heading}: expected one result block, found {len(output)}"
            assert False, message
        examples.append((heading, python[0], output[0], rust))
    return examples


def test_examples_print_the_documented_output() -> None:
    """Given the page, when examples run, then every output matches its result block."""
    if not (ROOT / "docs").exists():
        print("Worked examples page check skipped: docs/ is not present")
        return
    assert PAGE.is_file(), f"Worked examples page is missing: {PAGE}"
    examples = _examples(PAGE.read_text(encoding="utf-8"))
    assert examples, "Worked examples page has no examples"
    for heading, source, expected, _ in examples:
        env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
        result = subprocess.run(
            [sys.executable, "-c", source],
            cwd=ROOT,
            env=env,
            capture_output=True,
            text=True,
            check=False,
            timeout=10,
        )
        message = f"{heading}: example failed: {result.stderr}"
        assert result.returncode == 0, message
        message = f"{heading}: printed {result.stdout!r}; expected {expected!r}"
        assert result.stdout == expected, message


if __name__ == "__main__":
    test_examples_print_the_documented_output()
    print("Worked examples Python blocks: passed")
