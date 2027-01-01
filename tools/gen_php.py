"""Generate the PHP declarations, the wrapper class and the page tables from the C header.

Use ``python3 tools/gen_php.py`` to write the files and ``--check`` to find a stale file.
Only the Python standard library is used.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_cheb.h"
DECL = ROOT / "php/src/declarations.h"
WRAP = ROOT / "php/src/Cheb.php"
PAGE = ROOT / "php/README.md"
TEXT = ROOT / "php/function-text.tsv"
FUNCS_MD = ROOT / "docs/pages/functions.md"
HAND = {"error_kind", "error_kind_name", "status_name"}
TABLE = ("<!-- functions-table:begin -->", "<!-- functions-table:end -->")
SECTIONS = ("<!-- functions-sections:begin -->", "<!-- functions-sections:end -->")
PLAIN = r"\*\*In plain words:\*\*\s*(.*?)(?=\n\s*\n|\n\*\*|\Z)"


@dataclass(frozen=True)
class Param:
    """One argument of a C function."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of the header."""

    ret: str
    name: str
    params: tuple[Param, ...]


@dataclass(frozen=True)
class Rule:
    """The PHP rules of one function: extra arguments, set-up lines, array lengths and result."""

    ret: str
    expr: str
    lens: tuple[tuple[str, str], ...] = ()
    extra: tuple[str, ...] = ()
    pre: str = ""


def c(name: str) -> str:
    """Give the PHP count expression of an array argument."""
    return f"\\count(${name})"


D = "$d"
DPRE = "$d = \\max(1, \\count($coeffs) - 1);"
SAME = (("coeffs", c("values")),)
ARR_OUT = ("array", "$bOut->toList()")
FAST = (("work", "self::fastWorkLen{F}(" + c("values") + ")"),)
FAST_C = (("work", "self::fastWorkLen{F}(" + c("coeffs") + ")"),)
MM_LENS = (("coeffs", "$degree + 1"), ("work", "self::minimaxWorkLen($degree)"))
MM_PARTS = [
    "new MinimaxResult($bCoeffs->toList(), (float) $oResult[0]->levelled_error, ",
    "(float) $oResult[0]->max_error, (int) $oResult[0]->iterations, ",
    "(int) $oResult[0]->status, $ffi->rm_cheb_status_name((int) $oResult[0]->status))",
]
MM_EXPR = "".join(MM_PARTS)
MM_RET = ("MinimaxResult", MM_EXPR)
VALUES_OUT = (("values", c("coeffs")), *FAST_C)
RULES: dict[str, Rule] = {
    "chebyshev_points_first": Rule(*ARR_OUT, (("out", "$n"),), ("int $n",)),
    "chebyshev_points_second": Rule(*ARR_OUT, (("out", "$n"),), ("int $n",)),
    "barycentric_weights_first": Rule(*ARR_OUT, (("out", "$n"),), ("int $n",)),
    "barycentric_weights_second": Rule(*ARR_OUT, (("out", "$n"),), ("int $n",)),
    "clenshaw_curtis_weights": Rule(*ARR_OUT, (("out", "$n"),), ("int $n",)),
    "fejer_weights": Rule(*ARR_OUT, (("out", "$n"),), ("int $n",)),
    "eval_series": Rule("float", "(float) $oOut[0]"),
    "eval_series_on": Rule("float", "(float) $oOut[0]"),
    "values_to_coeffs": Rule("array", "$bCoeffs->toList()", SAME),
    "values_first_to_coeffs": Rule("array", "$bCoeffs->toList()", SAME),
    "coeffs_to_values": Rule("array", "$bValues->toList()", (("values", c("coeffs")),)),
    "coeffs_to_values_first": Rule("array", "$bValues->toList()", (("values", c("coeffs")),)),
    "values_to_coeffs_fast": Rule("array", "$bCoeffs->toList()", (*SAME, *FAST)),
    "values_first_to_coeffs_fast": Rule("array", "$bCoeffs->toList()", (*SAME, *FAST)),
    "coeffs_to_values_fast": Rule("array", "$bValues->toList()", VALUES_OUT),
    "coeffs_to_values_first_fast": Rule("array", "$bValues->toList()", VALUES_OUT),
    "values_to_coeffs_u": Rule(
        "UncertainSeries",
        "new UncertainSeries($bCoeffs->toList(), $bCoeffsStd->toList())",
        (("coeffs", c("values")), ("coeffs_std", c("values"))),
    ),
    "coeffs_to_values_u": Rule(
        "UncertainSeries",
        "new UncertainSeries($bValues->toList(), $bValuesStd->toList())",
        (("values", c("coeffs")), ("values_std", c("coeffs"))),
    ),
    "eval_series_u": Rule("Uncertain", "new Uncertain((float) $oOut[0], (float) $oOutStd[0])"),
    "amplitude_phase": Rule(
        "AmplitudePhase",
        "new AmplitudePhase(...$bOut->toList())",
        (("out", "4"),),
    ),
    "fast_work_len": Rule("int", "(int) $oOut[0]"),
    "minimax_work_len": Rule("int", "(int) $oLen[0]"),
    "barycentric_eval": Rule("float", "(float) $oOut[0]"),
    "barycentric_eval_first": Rule("float", "(float) $oOut[0]"),
    "barycentric_derivative": Rule("float", "(float) $oOut[0]"),
    "barycentric_derivative_first": Rule("float", "(float) $oOut[0]"),
    "derivative": Rule("array", "$bOut->toList()", (("out", c("coeffs")),)),
    "integral": Rule("array", "$bOut->toList()", (("out", c("coeffs") + " + 1"),)),
    "definite_integral": Rule("float", "(float) $oOut[0]"),
    "derivative_at": Rule("float", "(float) $oOut[0]"),
    "integral_between": Rule("float", "(float) $oOut[0]"),
    "derivative_n": Rule("array", "$bOut->toList()", (("out", c("coeffs")),)),
    "series_add": Rule("array", "$bOut->toList()", (("out", f"\\max({c('a')}, {c('b')})"),)),
    "series_multiply": Rule(
        "array",
        "$bOut->toList()",
        (("out", f"\\max(1, \\min(Native::MAX_LEN, {c('a')} + {c('b')} - 1))"),),
    ),
    "hessenberg_eigenvalues": Rule(
        "Eigenvalues",
        "new Eigenvalues($bRe->toList(), $bIm->toList())",
        (("re", "$n"), ("im", "$n")),
    ),
    "roots": Rule(
        "array",
        "$bOut->toList((int) $oCount[0])",
        (("out", D), ("work", "$d * $d + 2 * $d")),
        (),
        DPRE,
    ),
    "series_extrema": Rule(
        "Extrema",
        "new Extrema(...$bOut->toList())",
        (("out", "4"), ("work", c("coeffs") + " + $d * $d + 2 * $d")),
        (),
        DPRE,
    ),
    "series_quotient": Rule(
        "array",
        "$bCoeffs->toList()",
        (("coeffs", "$m"), ("work", "2 * $m")),
        (),
        f"$m = \\max({c('a')}, {c('b')});",
    ),
    "series_compose": Rule(
        "array",
        "$bCoeffs->toList()",
        (("coeffs", "$m"), ("work", "2 * $m")),
        (),
        f"$m = \\max({c('f')}, {c('g')});",
    ),
    "series_multiply_x": Rule("array", "$bOut->toList()", (("out", c("coeffs") + " + 1"),)),
    "series_from_monomial": Rule("array", "$bOut->toList()", (("out", c("a")),)),
    "series_to_monomial": Rule(
        "array", "$bOut->toList()", (("out", c("coeffs")), ("work", "2 * " + c("coeffs")))
    ),
    "from_fn": Rule("array", "$bCoeffs->toList()", (("coeffs", "$n"), ("work", "$n")), ("int $n",)),
    "from_fn_adaptive": Rule(
        "array",
        "$bCoeffs->toList((int) $oLen[0])",
        (("coeffs", "$capacity"), ("work", "Native::adaptiveWork($capacity)")),
        ("int $capacity = 129",),
    ),
    "minimax": Rule(*MM_RET, MM_LENS, ("int $degree",)),
    "minimax_weighted": Rule(*MM_RET, MM_LENS, ("int $degree",)),
}
INOUT = {("hessenberg_eigenvalues", "h")}


def strip_comments(text: str) -> str:
    """Remove the C comments of a text."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def parse_params(text: str) -> tuple[Param, ...]:
    """Split the argument text of a prototype into parameters."""
    if text.strip() in ("", "void"):
        return ()
    out = []
    for part in text.split(","):
        m = re.match(r"^\s*(.*?)\s*(\w+)\s*$", part)
        if not m:
            message = f"cannot read the argument: {part}"
            raise ValueError(message)
        ctype, name = m.group(1), m.group(2)
        if ctype.endswith("*") is False and part.strip().split()[-1].startswith("*"):
            ctype += " *"
        out.append(Param(ctype.replace("const ", "").strip(), name))
    return tuple(out)


def parse_header(text: str) -> tuple[list[str], list[Func]]:
    """Read the type lines and the functions of the header."""
    body = strip_comments(text)
    types = [
        ln.strip()
        for ln in body.splitlines()
        if ln.strip().startswith("typedef") and ln.strip().endswith(";")
    ]
    funcs = []
    for m in re.finditer(r"^([\w ]+?[\s*]+)(rm_cheb_\w+)\(([^)]*)\);", body, re.MULTILINE):
        if m.group(2) in {"rm_cheb_eval_series_batch", "rm_cheb_eval_series_on_batch"}:
            continue  # The other languages get the batch calls with a later task.
        if m.group(1).strip().startswith("typedef"):
            continue
        if m.group(2).endswith(("_ratio", "_i64")) and m.group(2).rsplit("_", 1)[0] + "(" in text:
            continue  # The forms of this language come with its own task.
        ret = m.group(1).strip().replace(" *", " *")
        funcs.append(Func(ret, m.group(2), parse_params(" ".join(m.group(3).split()))))
    return types, funcs


def declarations(text: str) -> str:
    """Give the text of declarations.h: no preprocessor line, each type one time."""
    body = strip_comments(text)
    lines = [
        "/* DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_cheb.h. */",
        "/* The declarations for FFI::cdef. */",
    ]
    seen: set[str] = set()
    for ln in body.splitlines():
        s = ln.strip()
        if s.startswith("typedef") and s not in seen:
            seen.add(s)
            lines.append(s)
    for m in re.finditer(r"^([\w ]+?[\s*]+rm_cheb_\w+\([^)]*\);)", body, re.MULTILINE):
        stmt = " ".join(m.group(1).split())
        if not stmt.startswith("typedef"):
            lines.append(stmt)
    return "\n".join(lines) + "\n"


def up(name: str) -> str:
    """Give the name with a capital first letter."""
    return name[:1].upper() + name[1:]


def cam(name: str) -> str:
    """Turn a snake case name into a camel case name."""
    head, *rest = name.split("_")
    return head + "".join(w.capitalize() for w in rest)


def base_of(name: str) -> str:
    """Give the name without the prefix and without the float suffix."""
    return name.removeprefix("rm_cheb_").removesuffix("_f32")


def elem(ctype: str) -> str:
    """Give the C element type of a slice type."""
    return "float" if ctype.endswith("_f32") else "double"


def setup_param(f: Func, p: Param, rule: Rule) -> tuple[str, str, str]:
    """Give the PHP parameter, the set-up line and the C argument of one C parameter."""
    nm, ct = cam(p.name), p.ctype
    el = elem(ct)
    base = base_of(f.name)
    if ct.startswith("rm_cheb_slice_mut"):
        if (base, p.name) in INOUT:
            line = f"$b{up(nm)} = Native::input($ffi, '{el}', ${nm}, '{ct}');"
            return f"array ${nm}", line, f"$b{up(nm)}->struct"
        lens = dict(rule.lens)
        expr = lens[p.name].replace("{F}", "F32" if f.name.endswith("_f32") else "")
        cn = cam("b_" + p.name)
        return "", f"${cn} = Native::output($ffi, '{el}', {expr}, '{ct}');", f"${cn}->struct"
    if ct.startswith("rm_cheb_slice"):
        cn = cam("b_" + p.name)
        line = f"${cn} = Native::input($ffi, '{el}', ${nm}, '{ct}');"
        return f"array ${nm}", line, f"${cn}->struct"
    if ct.startswith("rm_cheb_interval"):
        line = f"$i{up(nm)} = Native::interval($ffi, ${nm}, '{ct}');"
        return f"Interval ${nm}", line, f"$i{up(nm)}"
    if ct.startswith("rm_cheb_fn"):
        line = f"$c{up(nm)} = Native::callback(${nm}, $thrown);"
        return f"callable ${nm}", line, f"$c{up(nm)}"
    return setup_scalar(p, nm)


def setup_scalar(p: Param, nm: str) -> tuple[str, str, str]:
    """Give the PHP parts of a scalar, a pointer or a result parameter."""
    ct = p.ctype
    if ct in ("double", "float"):
        return f"float ${nm}", "", f"${nm}"
    if ct == "size_t":
        return f"int ${nm}", "", f"${nm}"
    if ct == "void *":
        return "", "", "null"
    if ct.startswith("rm_cheb_minimax_result"):
        line = f"$o{up(nm)} = $ffi->new('{ct.removesuffix('*').strip()}[1]');"
        return "", line, f"$o{up(nm)}"
    base = ct.removesuffix("*").strip()
    line = f"$o{up(nm)} = $ffi->new('{base}[1]');"
    return "", line, f"$o{up(nm)}"


def method_name(f: Func) -> str:
    """Give the PHP method name of a C function."""
    short = f.name.removeprefix("rm_cheb_")
    return cam(short.removesuffix("_f32")) + ("F32" if short.endswith("_f32") else "")


def wrapper(f: Func) -> tuple[str, str]:
    """Give the PHP signature line and the full method text of one function."""
    base = base_of(f.name)
    rule = RULES[base]
    params, setup, args = [], [], []
    for p in f.params:
        if p.name == "detail":
            continue
        php, line, arg = setup_param(f, p, rule)
        if php:
            params.append(php)
        if line:
            setup.append(line)
        args.append(arg)
    params += [e.replace("{F}", "") for e in rule.extra]
    sig = f"public static function {method_name(f)}({', '.join(params)}): {rule.ret}"
    suffix = "F32" if f.name.endswith("_f32") else ""
    lines = ["    /** " + doc_line(base) + " */", "    " + sig, "    {"]
    lines.extend(("        $ffi = Native::ffi();", "        $thrown = [];"))
    if rule.pre:
        lines.append("        " + rule.pre)
    lines += ["        " + s for s in setup]
    lines.extend((
        f"        Native::call($ffi, '{f.name}', [{', '.join(args)}], $thrown);",
        "        return " + rule.expr.replace("{F}", suffix) + ";",
        "    }",
    ))
    return sig, "\n".join(lines)


def doc_line(base: str) -> str:
    """Give the one line of the doc comment of a function."""
    plain = load_text().get(base, ("", "", ""))[0]
    return plain.split(". ")[0].rstrip(".") + "."


def load_text() -> dict[str, tuple[str, str, str]]:
    """Read function-text.tsv: base name to plain words, inputs and result."""
    out = {}
    for line in TEXT.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        name, plain, inputs, result = line.split("\t")
        out[name] = (plain, inputs, result)
    return out


def plain_from_functions_md() -> dict[str, str]:
    """Read the In plain words text of docs/pages/functions.md, by function name."""
    text = FUNCS_MD.read_text(encoding="utf-8")
    out = {}
    for m in re.finditer(r"^### (\w+)\s*\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL):
        p = re.search(PLAIN, m.group(2), re.DOTALL)
        if p:
            out[m.group(1)] = " ".join(p.group(1).split())
    return out


def wrapper_class(funcs: list[Func]) -> str:
    """Give the text of Cheb.php."""
    head = (
        "<?php\n\n"
        "// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_cheb.h.\n\n"
        "declare(strict_types=1);\n\n"
        "namespace RiceMath\\Cheb;\n\n"
        "/**\n * The functions of the C library. Each function ending in F32 is the float form.\n"
        " * A float form rounds in float; the result is a PHP float.\n */\n"
        "final class Cheb\n{\n"
        "    /** Give the version text of the C library. */\n"
        "    public static function version(): string\n    {\n"
        "        $ffi = Native::ffi();\n\n"
        "        return $ffi->rm_cheb_version();\n    }\n"
    )
    body = []
    for f in funcs:
        name = f.name.removeprefix("rm_cheb_")
        if name in HAND or name == "version":
            continue
        body.append(wrapper(f)[1])
    return head + "\n" + "\n\n".join(body) + "\n}\n"


def table_and_sections(funcs: list[Func]) -> tuple[str, str]:
    """Give the function table and the function sections of the page."""
    text, md = load_text(), plain_from_functions_md()
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    rows.append("| `version` | none | The version text of the C library (text). |")
    secs = []
    for f in funcs:
        if f.name.endswith("_f32") or f.name.removeprefix("rm_cheb_") in HAND | {"version"}:
            continue
        base = base_of(f.name)
        plain, inputs, result = text[base]
        plain = md.get(base, plain)
        names = method_name(f)
        has32 = any(g.name == f.name + "_f32" for g in funcs)
        shown = f"`{names}`" + (f" and `{names}F32`" if has32 else "")
        rows.append(f"| {shown} | {inputs} | {result} |".replace("\n", " "))
        sig = wrapper(f)[0].replace("public static function ", "Cheb::")
        secs.append(
            f"### `{names}`\n\n```php\n{sig}\n```\n\n**In plain words:** {plain}\n\n"
            f"**Inputs:** {inputs}\n\n**Result:** {result}\n\n"
            "**It fails when:** an input is not valid. `ChebException` names the argument.\n"
        )
    return "\n".join(rows) + "\n", "\n".join(secs)


def replace_between(text: str, marks: tuple[str, str], new: str) -> str:
    """Replace the text between two marker comments."""
    a, b = marks
    i, j = text.index(a) + len(a), text.index(b)
    return text[:i] + "\n" + new + text[j:]


def outputs(funcs: list[Func]) -> dict[Path, str]:
    """Give the text of each generated file."""
    result = {DECL: declarations(HEADER.read_text(encoding="utf-8")), WRAP: wrapper_class(funcs)}
    if PAGE.is_file() and TABLE[0] in PAGE.read_text(encoding="utf-8"):
        table, secs = table_and_sections(funcs)
        page = replace_between(PAGE.read_text(encoding="utf-8"), TABLE, table)
        result[PAGE] = replace_between(page, SECTIONS, "\n" + secs + "\n")
    return result


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check find a file that is not current."""
    funcs = parse_header(HEADER.read_text(encoding="utf-8"))[1]
    stale = 0
    for path, text in outputs(funcs).items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if "--check" in argv:
            if old != text:
                sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not current\n")
                stale = 1
        elif old != text:
            path.write_text(text, encoding="utf-8")
    return stale


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
