# Copyright (c) 2026 Kevin J. Rice
"""Check the Python example, its output, and the documented public API."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_cheb as rc

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read the nonempty text block immediately after the example marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    match = re.match(r"\s*```text\n([^`]+)```", document.split(marker)[1])
    assert match is not None
    output = match.group(1)
    assert output.strip()
    return output


def test_example_matches_documents() -> None:
    """Given the example, when run, then output equals both documented text blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = expected_output(document, "python/examples/example.py")
    assert expected == expected_output(
        (ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c"
    )
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    # Both command paths come from this checkout and the running interpreter.
    run_example = subprocess.run
    result = run_example(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert not result.stderr


def test_document_covers_public_api() -> None:
    """Given the document, when checked, then required sections and all exports exist."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    api = api.split("Each `ChebError` has these fields:", 1)[0]
    names = set(re.findall(r"^\| `([a-zA-Z_][a-zA-Z_0-9]*)` \|", api, re.MULTILINE))
    assert names == set(vars(rc)["__all__"])
