# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme, the package metadata and the install text."""

import code as code_module
import contextlib
import io
import re
import sys
import textwrap
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")


def _blocks() -> list[tuple[str, str]]:
    """Return each fenced block of the page as (language, dedented text)."""
    blocks: list[tuple[str, str]] = []
    lang = None
    lines: list[str] = []
    for line in README.splitlines():
        fence = re.match(r"^\s*```(\w*)\s*$", line)
        if fence and lang is None:
            lang, lines = fence.group(1), []
        elif fence:
            blocks.append((lang, textwrap.dedent("\n".join(lines)) + "\n"))
            lang = None
        elif lang is not None:
            lines.append(line)
    return blocks


def _examples() -> list[tuple[str, str]]:
    """Return each python block that a text block follows, with that text block."""
    blocks = _blocks()
    return [
        (code, blocks[i + 1][1])
        for i, (lang, code) in enumerate(blocks[:-1])
        if lang == "python" and blocks[i + 1][0] == "text"
    ]


def test_examples_print_the_documented_output() -> None:
    """Given each python block with a text block after it, when run, then it prints that text."""
    examples = _examples()
    assert len(examples) >= 32
    sys.path.insert(0, str(ROOT / "python"))
    try:
        for code, expected in examples:
            out, err = io.StringIO(), io.StringIO()
            interpreter = codeop_interpreter()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                interpreter.runcode(compile(code, "<readme>", "exec"))
            assert not err.getvalue(), (code, err.getvalue())
            assert expected.strip()
            assert out.getvalue() == expected, code
    finally:
        sys.path.remove(str(ROOT / "python"))


def codeop_interpreter() -> code_module.InteractiveInterpreter:
    """Return a fresh interpreter whose namespace is a new `__main__`."""
    return code_module.InteractiveInterpreter({"__name__": "__main__"})


def test_quick_start_is_first_example() -> None:
    """Given the readme, when read, then the first example is in the Quick start section."""
    quick = README.split("## Quick start\n", 1)[1].split("\n## ", 1)[0]
    assert quick.count("```python") == 2
    assert _examples()[0][0] in quick


def test_readme_sections_in_order() -> None:
    """Given the readme, when read, then the title and the sections are in order."""
    assert README.splitlines()[0] == "# pyrmathcheb"
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
        "Best polynomial (Remez method)",
        "Technical notes",
    ]
    assert "pip install pyrmathcheb" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_readme_links_are_absolute_and_text_is_clean() -> None:
    """Given the readme, when read, then each link is https or in-page and no banned text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=\"([^\"]*)\"", README)
    assert links
    assert [link for link in links if not link.startswith(("https://", "#"))] == []
    anchors = set(re.findall(r"^#{2,3} `?([\w ]+?)`?$", README, re.MULTILINE))
    for link in links:
        if link.startswith("#"):
            assert link[1:] in {a.lower().replace(" ", "-") for a in anchors}, link
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes layer", "pyo3"):
        # Case matters: the class name UnknownError holds these letters with a capital E.
        assert word not in README.partition("\n## Technical notes\n")[0], word


def test_readme_has_a_section_for_each_public_function() -> None:
    """Given the type stub, when compared, then each f64 function has a section with all parts."""
    stub = (ROOT / "python/pyrmathcheb/__init__.pyi").read_text(encoding="utf-8")
    names = {n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")}
    assert names
    functions = README.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    parts = re.split(r"^### `(\w+)`$", functions, flags=re.MULTILINE)
    sections = dict(zip(parts[1::2], parts[2::2], strict=True))
    assert set(sections) == names
    for name, body in sections.items():
        for part in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"- **{part}:**" in body, (name, part)
        assert f"{name}_f32" in body, name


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
