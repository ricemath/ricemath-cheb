"""Generate MEX bindings: gen_mex.py [--check | --list | --list-skipped]."""
import difflib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_cheb.h"
OUT = ROOT / "matlab" / "generated"
GEN = OUT / "+ricemath" / "+cheb"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice"
DECL = re.compile(r"^int32_t rm_cheb_(\w+)\((.*)\);$", re.MULTILINE)
CODE = {"rm_cheb_interval": "I", "rm_cheb_slice": "V", "double": "S",
        "size_t": "N", "rm_cheb_fn": "F"}
INPUTS = {"I": "interval as [a b]", "V": "coefficient or value vector", "S": "real array",
          "N": "integer length or order", "F": "function handle"}
DETAIL = "rm_cheb_error_detail *detail"
MISSING = ("barycentric_derivative", "barycentric_derivative_first",
           "series_compose", "series_extrema", "series_quotient")
# Output modes: scalar, same length, one longer, max length, explicit length,
# eigenvalues, roots, fixed construction, adaptive construction.
MODES = {"integral": 2, "series_multiply_x": 2, "series_add": 3,
         "series_multiply": 4, "hessenberg_eigenvalues": 5, "roots": 6,
         "from_fn": 7, "from_fn_adaptive": 8, "series_extrema": 9,
         "series_quotient": 4, "series_compose": 4,
         "values_to_coeffs_u": 10, "coeffs_to_values_u": 10,
         "eval_series_u": 11, "amplitude_phase": 12, "fast_work_len": 13,
         "minimax_work_len": 13}
# Exports that the C header offers for double only; both thunks call it.
DOUBLE_ONLY = ("minimax_work_len",)
# Exports that this gateway cannot offer: the degree and the result record have no slot.
UNSUPPORTED = {"minimax": "needs a degree and a result record",
               "minimax_weighted": "needs a degree, two callbacks and a result record"}
Bound = dict[str, tuple[str, list[str]]]
PARAMS: dict[str, list[str]] = {}

def parse() -> tuple[Bound, dict[str, str]]:
    """Return bindings for numeric exports and the named missing exports."""
    decls = {m[1]: m[2].split(", ")[:-1] for m in DECL.finditer(HEADER.read_text())
             if m[2].endswith(DETAIL) and m[1] not in UNSUPPORTED}
    bound: Bound = {}
    for name, params in decls.items():
        if name.endswith("_f32"):
            continue
        PARAMS[name] = params
        parts = [p.rpartition(" ") for p in params
                 if p != "void *ctx" and "*" not in p and "slice_mut" not in p]
        if name == "hessenberg_eigenvalues":
            parts.insert(0, ("rm_cheb_slice", " ", "h"))
        sig = "".join(CODE[p[0]] for p in parts)
        names = [p[2] for p in parts]
        if mode(name) in (4, 7, 8) or not parts:
            sig += "N"
            names.append("n")
        bound[name] = (sig, names)
    skipped = {n: "missing C export" for n in MISSING if n not in bound}
    skipped.update(UNSUPPORTED)
    return bound, skipped

def mode(name: str) -> int:
    """Select the output length rule from the C contract."""
    if PARAMS[name][-1] == "double *out":
        return 0
    return MODES.get(name, 4 if len(PARAMS[name]) == 1 else 1)

def thunk(name: str, *, single: bool) -> str:
    """Build a call from the header, with private output and scratch buffers."""
    suffix, real, tag = ("_f32", "float", "f") if single else ("", "double", "d")
    if name in DOUBLE_ONLY:
        suffix = ""
    args, slots = [], {"S": 0, "V": 0, "N": 0}
    for param in PARAMS[name]:
        typ, _, arg = param.rpartition(" ")
        if typ in CODE and "*" not in param:
            c = CODE[typ]
            slot = slots.get(c, 0)
            args.append({"S": f"({real})a->x[{slot}]",
                         "I": f"(rm_cheb_interval{suffix}){{({real})a->iv[0], ({real})a->iv[1]}}",
                         "V": f"(rm_cheb_slice{suffix}){{a->v[{slot}], a->nv[{slot}]}}",
                         "N": f"a->z[{slot}]", "F": f"callback_{tag}"}[c])
            slots[c] = slot + 1
        elif param == "void *ctx":
            args.append("a->ctx")
        elif typ == "rm_cheb_slice_mut":
            ptr, length = {"work": ("a->work", "a->nw"),
                           "h": ("a->v[0]", "a->nv[0]"),
                           "im": ("a->imag", "a->nout"),
                           "coeffs_std": ("a->imag", "a->nout"),
                           "values_std": ("a->imag", "a->nout")}.get(arg, ("out", "a->nout"))
            args.append(f"(rm_cheb_slice_mut{suffix}){{{ptr}, {length}}}")
        elif param == "double *out_std":
            args.append("a->imag")
        elif param in ("size_t *out", "size_t *count", "size_t *len"):
            args.append("a->count")
        else:
            args.append("out")
    call = ", ".join([*args, "d"])
    unused = "(void)out;\n    " if name in ("fast_work_len", "minimax_work_len") else ""
    return (f"static int32_t rm_call_{name}_{tag}(const rm_args *a, void *out,\n"
            f"                                  rm_cheb_error_detail *d)\n"
            f"{{\n    {unused}return rm_cheb_{name}{suffix}({call});\n}}\n")

def table(bound: Bound) -> str:
    """Return the text of the gateway table header."""
    text = "/* Generated by tools/matlab/gen_mex.py. Do not edit. */\n"
    rows = []
    for name, (sig, _) in sorted(bound.items()):
        text += thunk(name, single=False) + thunk(name, single=True)
        rows.append(f'    {{"{name}", "{sig}", {mode(name)}, rm_call_{name}_d, rm_call_{name}_f}},')
    return text + "static const rm_entry rm_table[] = {\n" + "\n".join(rows) + "\n};\n"

def wrapper(name: str, sig: str = "", names: tuple[str, ...] | list[str] = ()) -> str:
    """Return a wrapper with the common help and call format."""
    shown = ", ".join(names)
    extra = ", varargin" if name == "from_fn_adaptive" else ""
    inputs = "\n".join(
        f"    %   {n}: {INPUTS[c]}; real, double or single."
        for c, n in zip(sig, names, strict=True)
    ) or "    %   none."
    output = "version string"
    if name != "version":
        output = ("result column vector; input precision" if mode(name) else
                  "result; input shape and precision")
    extra_call = ", varargin{:}" if extra else ""
    call_args = ", " + shown if shown else ""
    return f"""function [out, err] = {name}({shown}{extra})
    % {name.upper()}  Chebyshev C library routine.
    %   out = ricemath.cheb.{name}({shown})
    % Inputs (dimensionless):
{inputs}
    % Outputs:
    %   out: {output}.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    {COPYRIGHT}
    [out, err] = ricemath_cheb_call(nargout, '{name}'{call_args}{extra_call});
end
"""

def files(bound: Bound) -> dict[pathlib.Path, str]:
    """Return every generated file with its text."""
    out = {OUT / "ricemath_cheb_mex_table.h": table(bound),
           OUT / "miss_hit.cfg": "enable: false\n", GEN / "version.m": wrapper("version")}
    out.update({GEN / (n + ".m"): wrapper(n, s, args) for n, (s, args) in bound.items()})
    return out

def main(argv: list[str]) -> int:
    """List exports, check generated content, or write generated files."""
    mode = argv[1] if len(argv) > 1 else ""
    bound, skipped = parse()
    if mode in ("--list", "--list-skipped"):
        print("\n".join(sorted(bound) if mode == "--list" else
                        (f"{n}: {r}" for n, r in sorted(skipped.items()))))
        return 0
    want, bad = files(bound), []
    for path, text in want.items():
        if mode == "--check":
            have = path.read_text() if path.exists() else ""
            bad += difflib.unified_diff(have.splitlines(keepends=True),
                                        text.splitlines(keepends=True),
                                        str(path), "expected")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    bad += [f"stale file {p}\n" for p in sorted(GEN.glob("*.m")) if p not in want]
    sys.stdout.write("".join(bad))
    return int(bool(bad))

if __name__ == "__main__":
    sys.exit(main(sys.argv))
