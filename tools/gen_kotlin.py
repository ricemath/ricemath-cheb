"""Write the Kotlin wrapper and the function table of the Kotlin page from the Java sources.

Use `--check` to compare the files on disk with the new text and exit 1 on a difference.
Standard library only.
"""
import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/cheb/Cheb.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/cheb/kotlin/Cheb.kt"
PAGE = ROOT / "kotlin/README.md"
FUNCS_PAGE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"

TYPES = {
    "double": "Double", "float": "Float", "long": "Long", "int": "Int", "String": "String",
    "double[]": "DoubleArray", "float[]": "FloatArray", "void": "Unit",
    "Interval": "Interval", "IntervalF32": "IntervalF32",
    "DoubleUnaryOperator": "(Double) -> Double", "FloatUnaryOperator": "(Float) -> Float",
    "UncertainValue": "UncertainValue", "UncertainValueF32": "UncertainValueF32",
    "MinimaxResult": "MinimaxResult", "MinimaxResultF32": "MinimaxResultF32",
    "AmplitudePhase": "AmplitudePhase", "AmplitudePhaseF32": "AmplitudePhaseF32",
}
ALIASES = ["AmplitudePhase", "AmplitudePhaseF32", "ChebException", "ErrorKind", "Interval",
           "IntervalF32", "MinimaxResult", "MinimaxResultF32", "UncertainValue",
           "UncertainValueF32"]
UNITS = {
    "coeffs": "curve unit", "values": "curve unit", "a": "curve unit", "b": "curve unit",
    "f": "curve unit", "g": "curve unit", "h": "curve unit", "stdDev": "curve unit",
    "tol": "curve unit", "interval": "x unit", "x": "x unit", "t": "x unit", "u": "x unit",
    "v": "x unit", "m": "count", "n": "count", "maxIter": "count", "degree": "count",
    "re": "data unit", "im": "data unit", "reStd": "data unit", "imStd": "data unit",
    "w": "curve unit",
}
RESULT_UNITS = {
    "definiteIntegral": "curve unit times x unit",
    "integralBetween": "curve unit times x unit",
    "derivativeAt": "curve unit per x unit",
    "barycentricDerivative": "curve unit per x unit",
    "barycentricDerivativeFirst": "curve unit per x unit",
    "amplitudePhase": "amplitude in data unit, phase in radians",
    "evalSeriesU": "value and standard deviation in curve unit",
    "roots": "count of roots; the roots are in x unit",
    "fromFnAdaptive": "count of terms",
    "minimaxWorkLen": "count", "fastWorkLen": "count",
}


class Param(NamedTuple):
    """One parameter of a Java method."""

    name: str
    jtype: str


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list
    doc: str


def kdoc_text(text: str) -> str:
    """Turn Javadoc inline tags into KDoc text."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return re.sub(r"\{@link ([^}]*)\}", r"[\1]", text)


def clean_doc(raw: str) -> list:
    """Return the cleaned lines of a Javadoc comment, without the throws lines."""
    lines = [re.sub(r"^\s*\*? ?", "", ln) for ln in raw.strip().splitlines()]
    out = []
    skip = False
    for ln in lines:
        if ln.startswith("@throws"):
            skip = True
        elif ln.startswith("@"):
            skip = False
        if not skip:
            out.append(kdoc_text(ln))
    while out and not out[-1]:
        out.pop()
    return out


def parse_java(text: str) -> list:
    """Parse the public static methods of Cheb.java."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*?)\*/\s*public static ([\w\[\]]+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL)
    methods = []
    for m in pattern.finditer(text):
        params = []
        for part in [p.strip() for p in m.group(4).split(",") if p.strip()]:
            jtype, name = part.rsplit(" ", 1)
            params.append(Param(name, jtype))
        methods.append(Method(m.group(3), m.group(2), params, "\n".join(clean_doc(m.group(1)))))
    return methods


def kparam(param: Param) -> str:
    """Return the Kotlin text of one parameter, with a default for an interval."""
    text = f"{param.name}: {TYPES[param.jtype]}"
    if param.jtype in ("Interval", "IntervalF32"):
        text += f" = {param.jtype}.unit()"
    return text


def signature(meth: Method) -> str:
    """Return the Kotlin signature of a method, on one line."""
    params = ", ".join(kparam(p) for p in meth.params)
    ret = "" if meth.ret == "void" else f": {TYPES[meth.ret]}"
    return f"fun {meth.name}({params}){ret}"


def call_arg(param: Param) -> str:
    """Return the text that passes a parameter to the Java method."""
    if param.jtype == "DoubleUnaryOperator":
        return f"DoubleUnaryOperator {{ {param.name}(it) }}"
    if param.jtype == "FloatUnaryOperator":
        return f"FloatUnaryOperator {{ {param.name}(it) }}"
    return param.name


def render_method(meth: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    doc = "\n".join(f" * {ln}".rstrip() for ln in meth.doc.splitlines())
    args = ", ".join(call_arg(p) for p in meth.params)
    return (f"/**\n{doc}\n */\n{signature(meth)} =\n"
            f"    com.ricemath.cheb.Cheb.{meth.name}({args})\n")


def render_kotlin(methods: list) -> str:
    """Return the full text of the generated Kotlin file."""
    head = (
        "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
        '@file:JvmName("ChebKotlin")\n\n'
        "package com.ricemath.cheb.kotlin\n\n"
        "import java.util.function.DoubleUnaryOperator\n"
        "import com.ricemath.cheb.FloatUnaryOperator\n\n"
    )
    alias = "".join(f"typealias {n} = com.ricemath.cheb.{n}\n" for n in ALIASES)
    return head + alias + "\n" + "\n".join(render_method(m) for m in methods)


def unit_of(param: Param) -> str:
    """Return the unit word of a parameter."""
    if param.name in ("out", "work"):
        return "array to fill"
    return UNITS.get(param.name, "number")


def result_text(meth: Method) -> str:
    """Return the result cell of the function table."""
    if meth.name in RESULT_UNITS:
        return RESULT_UNITS[meth.name]
    if meth.ret == "void":
        return "fills the array arguments"
    if meth.ret == "String":
        return "text"
    if meth.ret in ("double", "float"):
        return "number, curve unit"
    return "record with named fields"


def plain_words(text: str) -> dict:
    """Map the normalised name of each ### section of functions.md to its plain words."""
    out = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        name = re.sub(r"[^a-z0-9]", "", block.splitlines()[0].lower())
        found = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?=\n\s*\n|\n\*\*|\Z)", block, re.DOTALL)
        if found:
            out[name] = " ".join(found.group(1).split())
    return out


def group(methods: list) -> dict:
    """Group the methods by name, in order of first use."""
    out: dict = {}
    for meth in methods:
        out.setdefault(meth.name, []).append(meth)
    return out


def render_table(methods: list) -> str:
    """Return the function table and the sections of the page."""
    words = plain_words(FUNCS_PAGE.read_text(encoding="utf-8"))
    lines = ["| Function | Inputs, with units | Result, with unit | Forms |",
             "| --- | --- | --- | --- |"]
    sections = []
    for name, group_ in group(methods).items():
        first = group_[0]
        inputs = ", ".join(f"`{p.name}` ({unit_of(p)})" for p in first.params) or "none"
        forms = "`Double`, `Float`" if len(group_) > 1 else "one form"
        lines.append(f"| `{name}` | {inputs} | {result_text(first)} | {forms} |")
        sigs = "\n\n".join(f"```kotlin\n{signature(m)}\n```" for m in group_)
        key = re.sub(r"[^a-z0-9]", "", name.lower())
        text = words.get(key) or words.get("new" + key) or first.doc.splitlines()[0]
        sections.append(f"### `{name}`\n\n{sigs}\n\n**In plain words:** {text}\n")
    return "\n".join(lines) + "\n\n" + "\n".join(sections)


def render_page(page: str, methods: list) -> str:
    """Return the page with the generated block replaced."""
    start = page.index(BEGIN) + len(BEGIN)
    stop = page.index(END)
    return page[:start] + "\n" + render_table(methods) + page[stop:]


def main(argv: list) -> int:
    """Write the generated files, or compare them when `--check` is given."""
    methods = parse_java(JAVA.read_text(encoding="utf-8"))
    if not methods:
        message = "no public static method found in Cheb.java"
        raise SystemExit(message)
    files = {OUT: render_kotlin(methods)}
    if PAGE.is_file() and BEGIN in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = render_page(PAGE.read_text(encoding="utf-8"), methods)
    bad = 0
    for path, text in files.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"gen_kotlin: {path.relative_to(ROOT)} differs\n")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
