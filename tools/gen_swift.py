"""Write the Swift wrapper files and the function table of the Swift page from the C header.

Use no argument to write the files. Use --check to compare them and fail on a difference.
The standard library is the only dependency.
"""

from __future__ import annotations

import argparse
import importlib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_cheb.h"
OUT_DIR = ROOT / "swift/Sources/RiceMathCheb"
PAGE = ROOT / "swift/README.md"
FUNCS_MD = ROOT / "docs/pages/functions.md"
PREFIX = "rm_cheb_"
HAND_WRITTEN = {"error_kind", "error_kind_name", "status_name", "version"}
DECL = re.compile(r"^int32_t (rm_cheb_\w+)\((.*)\);$", re.MULTILINE)
TABLE_MARKS = ("<!-- functions-table:begin -->", "<!-- functions-table:end -->")
SECTION_MARKS = ("<!-- functions-sections:begin -->", "<!-- functions-sections:end -->")
SECTION_PARTS = ("In plain words", "Inputs", "Result", "It fails when")
BANNER = (
    "// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_cheb.h.\n"
    "// Run: python3 tools/gen_swift.py\n\n"
)


@dataclass(frozen=True)
class Param:
    """One argument of a C function."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of the header."""

    cname: str
    params: tuple[Param, ...]

    @property
    def base(self) -> str:
        """Return the name without the prefix."""
        return self.cname.removeprefix(PREFIX)

    @property
    def f32(self) -> bool:
        """Return True for the float form."""
        return self.base.endswith("_f32")

    @property
    def stem(self) -> str:
        """Return the name without the prefix and without the float suffix."""
        return self.base.removesuffix("_f32")


def camel(name: str) -> str:
    """Turn a snake case name into a camel case name."""
    head, *rest = name.split("_")
    return head + "".join(w.capitalize() for w in rest)


def parse(text: str) -> list[Func]:
    """Read the function declarations of the header."""
    funcs = []
    for m in DECL.finditer(text):
        if m.group(1) in {"rm_cheb_eval_series_batch", "rm_cheb_eval_series_on_batch"}:
            continue  # The other languages get the batch calls with a later task.
        if m.group(1).endswith(("_ratio", "_i64")) and m.group(1).rsplit("_", 1)[0] + "(" in text:
            continue  # The forms of this language come with its own task.
        params = []
        for raw in m.group(2).split(", "):
            star = "*" if "*" in raw else ""
            words = raw.replace("*", " ").split()
            params.append(Param(" ".join(words[:-1]) + star, words[-1]))
        funcs.append(Func(m.group(1), tuple(params)))
    return [f for f in funcs if f.stem not in HAND_WRITTEN]


def kind_of(p: Param) -> str:
    """Name the role of an argument."""
    c = p.ctype.replace("_f32", "")
    table = {
        "rm_cheb_error_detail*": "detail",
        "rm_cheb_slice": "in",
        "rm_cheb_slice_mut": "mut",
        "rm_cheb_interval": "interval",
        "double": "scalar",
        "float": "scalar",
        "size_t": "scalar",
        "rm_cheb_fn": "callback",
        "void*": "ctx",
        "double*": "outptr",
        "float*": "outptr",
        "size_t*": "outptr",
        "rm_cheb_minimax_result*": "result",
    }
    if c not in table:
        message = "unknown C type in the header: " + p.ctype
        raise ValueError(message)
    return table[c]


def swift_name(name: str) -> str:
    """Return the Swift name of an argument."""
    return camel(name)


def scalar_type(ctype: str) -> str:
    """Return the Swift type of a C number."""
    return {"double": "Double", "float": "Float", "size_t": "Int"}[ctype.rstrip("*")]


def decl(p: Param, *, f32: bool) -> str | None:
    """Return the Swift parameter text of an argument, or None when it is hidden."""
    kind = kind_of(p)
    num = "Float" if f32 else "Double"
    sfx = "F32" if f32 else ""
    n = swift_name(p.name)
    result = None
    if kind == "in":
        result = f"_ {n}: [{num}]"
    elif kind == "mut":
        result = f"_ {n}: inout [{num}]"
    elif kind == "interval":
        result = f"_ {n}: Interval{sfx}"
    elif kind == "scalar":
        result = f"_ {n}: {scalar_type(p.ctype)}"
    elif kind == "callback":
        result = f"_ {n}: @escaping ({num}) -> {num}"
    return result


def return_type(fn: Func) -> str | None:
    """Return the Swift result type, or None for no result."""
    sfx = "F32" if fn.f32 else ""
    outs = [p for p in fn.params if kind_of(p) in ("outptr", "result")]
    if not outs:
        return None
    if len(outs) == 1:
        if kind_of(outs[0]) == "result":
            return "MinimaxResult" + sfx
        return scalar_type(outs[0].ctype)
    if [p.name for p in outs] == ["out", "out_std"]:
        return "UncertainValue" + sfx
    message = "no result rule for " + fn.cname
    raise ValueError(message)


def return_stmt(fn: Func) -> str | None:
    """Return the Swift return statement, or None for no result."""
    outs = [p for p in fn.params if kind_of(p) in ("outptr", "result")]
    if not outs:
        return None
    sfx = "F32" if fn.f32 else ""
    if len(outs) == 1:
        n = swift_name(outs[0].name)
        if kind_of(outs[0]) == "result":
            return (
                f"return MinimaxResult{sfx}(levelledError: o_{n}.levelled_error, "
                f"maxError: o_{n}.max_error, iterations: o_{n}.iterations, status: o_{n}.status)"
            )
        return f"return o_{n}"
    return f"return UncertainValue{sfx}(value: o_out, stdDev: o_outStd)"


def swift_signature(fn: Func) -> str:
    """Return the Swift declaration line of a wrapper (without the name suffix rule)."""
    parts = [d for p in fn.params if (d := decl(p, f32=fn.f32)) is not None]
    ret = return_type(fn)
    tail = f" -> {ret}" if ret else ""
    return f"({', '.join(parts)}) throws{tail}"


def prepare(fn: Func) -> tuple[list[str], list[str], list[tuple[str, str]], list[str]]:
    """Return setup lines, call arguments, array arguments and callback boxes."""
    sfx = "F32" if fn.f32 else ""
    suffix32 = "_f32" if fn.f32 else ""
    pre = ["var detail = rm_cheb_error_detail()"]
    args: list[str] = []
    arrays: list[tuple[str, str]] = []
    boxes: list[str] = []
    for p in fn.params:
        kind = kind_of(p)
        n = swift_name(p.name)
        if kind == "detail":
            args.append("&detail")
        elif kind in ("in", "mut"):
            ctor = "rm_cheb_slice" + ("_mut" if kind == "mut" else "") + suffix32
            args.append(f"{ctor}(ptr: p{len(arrays)}.baseAddress, len: p{len(arrays)}.count)")
            arrays.append((n, kind))
        elif kind == "interval":
            args.append(f"rm_cheb_interval{suffix32}(a: {n}.a, b: {n}.b)")
        elif kind == "scalar":
            args.append(n)
        elif kind == "callback":
            pre.append(f"let box_{n} = ChebCallback{sfx}({n})")
            boxes.append(f"box_{n}")
            args.append(f"chebTrampoline{sfx}")
        elif kind == "ctx":
            args.append(f"Unmanaged.passUnretained({boxes[-1]}).toOpaque()")
        elif kind == "outptr":
            pre.append(f"var o_{n}: {scalar_type(p.ctype)} = 0")
            args.append(f"&o_{n}")
        else:
            pre.append(f"var o_{n} = rm_cheb_minimax_result{suffix32}()")
            args.append(f"&o_{n}")
    return pre, args, arrays, boxes


def render(fn: Func, swift_fn_name: str) -> str:
    """Return the Swift source of one wrapper."""
    pre, args, arrays, boxes = prepare(fn)
    call = f"{fn.cname}({', '.join(args)})"
    if boxes:
        call = f"withExtendedLifetime(({', '.join(boxes)})) {{ {call} }}"
    lines = [f"    /// Calls `{fn.cname}`; throws `ChebError` when the library refuses the input."]
    lines.append(f"    public static func {swift_fn_name}{swift_signature(fn)} {{")
    lines += [f"        {x}" for x in pre]
    depth = 2
    if arrays:
        pad = "    " * depth
        lines.append(f"{pad}let code: Int32 = {arrays[0][0]}.{_method(arrays[0][1])} {{ p0 in")
        lines += [
            f"{'    ' * (depth + i)}{n}.{_method(kind)} {{ p{i} in"
            for i, (n, kind) in enumerate(arrays[1:], start=1)
        ]
        lines.append(f"{'    ' * (depth + len(arrays))}{call}")
        lines += [f"{'    ' * (depth + i)}}}" for i in range(len(arrays) - 1, -1, -1)]
    else:
        lines.append(f"{'    ' * depth}let code: Int32 = {call}")
    lines.append("        try chebCheck(code, detail)")
    ret = return_stmt(fn)
    if ret:
        lines.append(f"        {ret}")
    lines.append("    }")
    return "\n".join(lines)


def _method(kind: str) -> str:
    """Return the buffer method for an array role."""
    return "withUnsafeMutableBufferPointer" if kind == "mut" else "withUnsafeBufferPointer"


def swift_names(funcs: list[Func]) -> dict[str, str]:
    """Map each C name to a Swift name. A float form with the same types gets the suffix F32."""
    by_stem = {f.stem: f for f in funcs if not f.f32}
    names = {}
    for fn in funcs:
        name = camel(fn.stem)
        twin = by_stem.get(fn.stem)
        if fn.f32 and twin is not None and _same_types(fn, twin):
            name += "F32"
        names[fn.cname] = name
    return names


def _same_types(a: Func, b: Func) -> bool:
    """Return True when the two wrappers have the same Swift parameter types."""

    def key(fn: Func) -> list[str]:
        return [d for p in fn.params if (d := decl(p, f32=fn.f32)) is not None]

    return key(a) == key(b)


def source_files(funcs: list[Func]) -> dict[Path, str]:
    """Return the text of each generated Swift file."""
    names = swift_names(funcs)
    files = {}
    for f32, fname in ((False, "ChebFunctions.swift"), (True, "ChebFunctionsF32.swift")):
        body = [render(f, names[f.cname]) for f in funcs if f.f32 == f32]
        head = "import CRiceMathCheb\n\nextension Cheb {\n"
        files[OUT_DIR / fname] = BANNER + head + "\n\n".join(body) + "\n}\n"
    return files


def unit_of(stem: str) -> str:
    """Return the unit text of the result of a function."""
    if "points" in stem or "roots" in stem or stem == "series_extrema":
        return "x unit"
    if any(w in stem for w in ("weights", "work_len", "from_monomial", "to_monomial")):
        return "no unit"
    if "derivative" in stem:
        return "f unit per x unit"
    if "integral" in stem:
        return "f unit times x unit"
    return "f unit"


def input_unit(name: str, ctype: str) -> str:
    """Return the unit text of an input."""
    if ctype == "size_t":
        return "count"
    if name in ("x", "t", "u", "v") or "interval" in ctype:
        return "x unit"
    return "f unit"


def table_row(group: list[Func], names: dict[str, str]) -> str:
    """Return one table line for the functions of a stem."""
    main = next((f for f in group if not f.f32), group[0])
    shown = sorted({names[f.cname] for f in group if not f.f32} or {names[main.cname]})
    f32_names = sorted({names[f.cname] for f in group if f.f32 and names[f.cname] not in shown})
    first = ", ".join(f"`{n}`" for n in shown + f32_names)
    ins = [
        f"`{swift_name(p.name)}` ({input_unit(p.name, p.ctype)})"
        for p in main.params
        if kind_of(p) in ("in", "mut", "interval", "scalar", "callback")
    ]
    ret = return_type(main) or "nothing"
    if ret.startswith("Uncertain") or return_type(main) is None:
        out_note = ret
    else:
        out_note = f"`{ret.removesuffix('F32')}` ({unit_of(main.stem)})"
    muts = [swift_name(p.name) for p in main.params if kind_of(p) == "mut"]
    if muts:
        out_note += "; fills " + ", ".join(f"`{m}`" for m in muts)
    return f"| {first} | {', '.join(ins) or 'none'} | {out_note} |"


def table_text(funcs: list[Func]) -> str:
    """Return the function table of the page."""
    names = swift_names(funcs)
    groups: dict[str, list[Func]] = {}
    for f in funcs:
        groups.setdefault(re.sub(r"_u$", "", f.stem), []).append(f)
    head = "| Function (`Double` and `Float` forms) | Inputs (unit) | Result (unit) |"
    rows = [head, "|---|---|---|"]
    rows += [table_row(group, names) for group in groups.values()]
    return "\n".join(rows)


def md_sections() -> dict[str, dict[str, str]]:
    """Read the parts of each function section of docs/pages/functions.md."""
    out: dict[str, dict[str, str]] = {}
    current: dict[str, str] | None = None
    for line in FUNCS_MD.read_text(encoding="utf-8").splitlines():
        if line.startswith("### "):
            current = {}
            out[line[4:].strip().strip("`")] = current
        elif line.startswith("#"):
            current = None
        elif current is not None:
            m = re.match(r"\*\*([^*]+):\*\* ?(.*)", line)
            if m:
                current[m.group(1)] = m.group(2).rstrip()
    return out


def crate_functions() -> list[str]:
    """Return the names of the functions that tools/check_pages.py asks a page to show."""
    sys.path.insert(0, str(ROOT / "tools"))
    module = importlib.import_module("check_pages")
    return list(module.crate_functions(ROOT))


def sections_text(funcs: list[Func]) -> str:
    """Return the function sections of the page."""
    names = swift_names(funcs)
    by_stem = {f.stem: f for f in funcs if not f.f32}
    md = md_sections()
    out = []
    for stem in crate_functions():
        fn = by_stem[stem]
        sig = f"public static func {names[fn.cname]}{swift_signature(fn)}"
        f32 = next((f for f in funcs if f.f32 and f.stem == stem), None)
        block = [f"### `{names[fn.cname]}`", "", "```swift", f"Cheb.{names[fn.cname]}", sig]
        if f32 is not None:
            block.append(f"public static func {names[f32.cname]}{swift_signature(f32)}")
        block += ["```", ""]
        for part in SECTION_PARTS:
            block.append(f"**{part}:** {md[stem][part]}  ")
        out.append("\n".join(block))
    return "\n\n".join(out)


def splice(text: str, marks: tuple[str, str], body: str) -> str:
    """Replace the text between two marker comments."""
    begin, end = marks
    i, j = text.index(begin), text.index(end)
    return text[: i + len(begin)] + "\n" + body + "\n" + text[j:]


def page_text(funcs: list[Func]) -> str:
    """Return the page with both generated parts replaced."""
    text = PAGE.read_text(encoding="utf-8")
    text = splice(text, TABLE_MARKS, table_text(funcs))
    return splice(text, SECTION_MARKS, sections_text(funcs))


def main() -> int:
    """Write the files, or with --check compare them."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail when a file differs")
    args = parser.parse_args()
    funcs = parse(HEADER.read_text(encoding="utf-8"))
    files = source_files(funcs)
    if PAGE.is_file() and TABLE_MARKS[0] in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = page_text(funcs)
    bad = 0
    for path, text in files.items():
        have = path.read_text(encoding="utf-8") if path.is_file() else None
        if args.check:
            if have != text:
                sys.stderr.write(f"gen_swift: {path.relative_to(ROOT)} differs\n")
                bad += 1
        elif have != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
