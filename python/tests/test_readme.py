# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme, the package metadata and the install text."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def test_example_prints_the_documented_output() -> None:
    """Given the first python block, when run, then it prints the text block after it."""
    pattern = r"```python\n(.*?)```\s*(?:[^\n`]+\n\s*)?```text\n(.*?)```"
    match = re.search(pattern, README, re.DOTALL)
    assert match is not None
    assert match.start() == README.index("```python\n")
    code, expected = match.groups()
    run = subprocess.run
    result = run(
        [sys.executable, "-c", code],
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    assert result.returncode == 0, result.stderr
    assert expected.strip()
    assert result.stdout == expected


def test_readme_sections_in_order() -> None:
    """Given the readme, when read, then the title and the sections are in order."""
    assert README.splitlines()[0] == "# pyrmathcheb"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathcheb" in README


def test_readme_links_are_absolute_and_text_is_clean() -> None:
    """Given the readme, when read, then each link is https and no repository text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=\"([^\"]*)\"", README)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        # Case matters: the class name UnknownError holds these letters with a capital E.
        assert word not in README, word


def test_readme_names_each_public_function() -> None:
    """Given the type stub, when compared, then the readme names each f64 function."""
    stub = (ROOT / "python/pyrmathcheb/__init__.pyi").read_text(encoding="utf-8")
    names = {n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")}
    assert names
    section = README.split("## What you can calculate\n", 1)[1].split("\n## ", 1)[0]
    assert names <= set(re.findall(r"`(\w+)`", section))


def test_metadata() -> None:
    """Given pyproject.toml, when read, then the readme, description and urls are set."""
    text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert 0 < len(project["description"]) <= 120
    repository = "https://github.com/ricemath/ricemath-cheb"
    assert project["urls"] == {
        "Homepage": repository,
        "Documentation": f"{repository}/blob/main/docs/python.md",
        "Repository": repository,
        "Issues": f"{repository}/issues",
        "Install": f"{repository}/blob/main/docs/python-install.md",
        "Wheels": f"{repository}/blob/main/docs/python-wheels.md",
        "Python notes": f"{repository}/blob/main/docs/python-notes.md",
        "Changelog": f"{repository}/blob/main/CHANGELOG.md",
    }


def test_install_document() -> None:
    """Given docs/python.md, when read, then the install section has pip and a source build."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    install = document.split("## Install\n", 1)[1].split("\n## ", 1)[0]
    assert "pip install pyrmathcheb" in install
    assert "maturin build --release --locked" in install
    for phrase in ("nothing publishes", "not published", "not yet published"):
        assert phrase not in document.lower(), phrase
    assert re.search(r"\bowner\b", document, re.IGNORECASE) is None
