"""Check the assistant catalogue through the package resource API."""

import json
from importlib.resources import files
from pathlib import Path

import pyrmathcheb


def test_package_catalogue() -> None:
    """The source package or installed wheel contains the complete catalogue."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    resource = files("pyrmathcheb").joinpath("assistant.json").read_bytes()
    assert resource == source.read_bytes()
    data = json.loads(resource)
    assert data["library"] == "pyrmathcheb"
    names = {entry["function"] for entry in data["functions"]}
    assert "eval_series" in names
    assert all(hasattr(pyrmathcheb, name) for name in names)


if __name__ == "__main__":
    test_package_catalogue()
    print("assistant: package resource matches documentation")
