"""Check complete assistant entries, executable examples and the MCP word search.

Usage: PYTHONPATH=python check_assistant.py PACKAGE [--write | --self-test].
The cheb binding fills lists in place. Results include named output lists, but not scratch.
JSON callbacks use {"polynomial": [constant, linear, ...]}; no text is evaluated.
"""

import copy
import importlib
import inspect
import json
import math
import re
import sys
import typing
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent
DATA, QUESTIONS = "docs/assistant/functions.json", "docs/assistant/questions.tsv"
FORMS = ("_u", "_propagate", "_f32", "_batch", "_exact")
FIELDS = {
    "function": str,
    "summary": str,
    "other_names": list,
    "group": str,
    "whole_task": bool,
    "inputs": list,
    "outputs": list,
    "forms": list,
    "example": dict,
    "source": str,
}
WEIGHTS = (("function", 3.0), ("other_names", 3.0), ("summary", 1.0), ("group", 1.0))
COMMON = frozenset(
    re.findall(
        r"\w+",
        "a an and are at be by can do does for from get give has have how i if in is it me my of"
        " on or per that the this to what when which will with",
    )
)
SUMMARY, FIRST, WORD_START, PHRASE = 100, 3, 4, 20.0
OTHER_NAMES, QUESTION_COUNT = range(2, 9), range(20, 51)
Entry = dict[str, typing.Any]
Function = Callable[..., object]


def words(value: object) -> list[str]:
    """Return the words of a text or of a list of texts in lower case."""
    text = " ".join(map(str, value)) if isinstance(value, list) else str(value)
    return re.findall(r"[a-z0-9]+", text.lower())


def public(package: ModuleType) -> dict[str, Function]:
    """Return plain public functions, including their compiled Python implementations."""
    every = {
        n: f for n, f in vars(package).items()
        if (inspect.isfunction(f) or inspect.isbuiltin(f)) and n[0] != "_"
    }
    bases = {n: next((n.removesuffix(e) for e in FORMS if n.endswith(e)), "") for n in every}
    return {n: f for n, f in every.items() if bases[n] not in every}


def build(kind: object, value: object) -> object:
    """Make a record argument, list, or safe polynomial callback."""
    if isinstance(value, dict) and set(value) == {"polynomial"}:
        coefficients = value["polynomial"]

        def polynomial(x: float) -> float:
            """Evaluate coefficients in ascending power order."""
            return sum(c * x**i for i, c in enumerate(coefficients))

        return polynomial
    if isinstance(value, dict) and isinstance(kind, type):
        return kind(**value)
    if isinstance(value, list) and typing.get_args(kind):
        return [build(typing.get_args(kind)[0], x) for x in value]
    return value


def simple(value: object) -> object:
    """Return a result as JSON data: a record is an object of names."""
    if hasattr(value, "_asdict"):
        return {k: simple(v) for k, v in value._asdict().items()}
    if isinstance(value, list | tuple):
        return [simple(x) for x in value]
    return value if isinstance(value, bool | int | float | str | None) else str(value)


def same(a: object, b: object) -> bool:
    """Compare results; the last digits of a number may differ across platforms."""
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(same, a, b))
    if isinstance(a, float) and isinstance(b, int | float):
        return a == b or math.isclose(a, b, rel_tol=1e-12)
    return a == b


def run(function: Function, entry: Entry) -> object:
    """Call the example and keep returned values and named in-place outputs."""
    kinds = typing.get_type_hints(function)
    arguments = copy.deepcopy(entry["example"]["arguments"])
    given = {k: build(kinds.get(k), v) for k, v in arguments.items()}
    # Minimax exposes positional *args in both backends.
    if entry["function"] in {"minimax", "minimax_weighted"}:
        result = function(given.pop("f"), *given.pop("args"), **given)
    else:
        result = function(**given)
    outputs = {x["name"]: simple(arguments[x["name"]]) for x in entry["outputs"]
               if x["name"] in arguments}
    if outputs:
        if result is not None:
            outputs["return"] = simple(result)
        return outputs
    return simple(result)


def search(entries: list[Entry], question: str) -> list[str]:
    """Return functions in the order of the word search of the MCP server."""
    asked = [w for w in words(question) if w not in COMMON]
    texts = [{f: words(e[f]) for f, _ in WEIGHTS} for e in entries]

    def hit(word: str, there: list[str]) -> bool:
        return any(w == word or (len(word) >= WORD_START and w.startswith(word)) for w in there)

    often = {w: sum(hit(w, t["function"] + t["summary"]) for t in texts) for w in asked}
    order = []
    for entry, text in zip(entries, texts, strict=True):
        score = 0.0
        for word in asked:
            best = max((weight for f, weight in WEIGHTS if hit(word, text[f])), default=0.0)
            score += best * (1 + math.log(1 + len(entries) / (1 + often[word])))
        phrase = " ".join(text["summary"] + text["other_names"])
        if score and len(asked) > 1 and f" {
