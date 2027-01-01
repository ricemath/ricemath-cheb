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
         "minimax_work_len": 13, "minimax": 14, "minimax_weighted": 14}
# Exports that the C header offers for double only; both thunks call it.
DOUBLE_ONLY = ("minimax_work_len",)
# Exports that this gateway cannot offer, with the reason.
UNSUPPORTED: dict[str, str] = {
    "eval_series_batch": "the other languages get the batch calls with a later task",
    "eval_series_on_batch": "the other languages get the batch calls with a later task",
}
# Minimax fits take the degree as a last argument; the output vector holds the
# coefficients, then levelled_error, max_error, iterations and status.
MINIMAX = ("minimax", "minimax_weighted")
Bound = dict[str, tuple[str, list[str]]]
PARAMS: dict[str, list[str]] = {}

def parse() -> tuple[Bound, dict[str, str]]:
    """Return bindings for numeric exports and the named missing exports."""
    decls = {m[1]: m[2].split(", ")[:-1] for m in DECL.finditer(HEADER.read_text())
             if m[2].endswith(DETAIL) and m[1] not in UNSUPPORTED}
    bound: Bound = {}
    for name, params in decls.items():
        if name.endswith(("_f32", "_ratio", "_i64")) and (
            name.endswith("_f32") or name.rsplit("_", 1)[0] in decls
        ):
            continue
        PARAMS[name] = params
        parts = [p.rpartition(" ") for p in params
                 if p != "void *ctx" and "*" not in p and "slice_mut" not in p]
        if name == "hessenberg_eigenvalues":
            parts.insert(0, ("rm_cheb_slice", " ", "h"))
        sig = "".join(CODE[p[0]] for p in parts)
        names = [p[2] for p in parts]
        if mode(name) in (4, 7, 8, 14) or not parts:
            sig += "N"
            names.append("degree" if name in MINIMAX else "n")
        bound[name] = (sig, names)
    skipped = {n: "missing C export" for n in MISSING if n not in bound}
    skipped.update(UNSUPPORTED)
    return bound, skipped

def mode(name: str) -> int:
    """Select the output length rule from the C contract."""
    if PARAMS[name][-1] == "double *out":
        return 0
    return MODES.get(name, 4 if len(PARAMS[name]) == 1 else 1)

SLICE_ARGS = {"work": ("a->work", "a->nw"), "h": ("a->v[0]", "a->nv[0]"),
              "im": ("a->imag", "a->nout"), "coeffs_std": ("a->imag", "a->nout"),
              "values_std": ("a->imag", "a->nout")}
CTX = {"void *ctx": "a->ctx", "void *fctx": "a->ctx", "void *wctx": "a->ctx2",
       "double *out_std": "a->imag", "size_t *out": "a->count",
       "size_t *count": "a->count", "size_t *len": "a->count"}

def typed_arg(c: str, slot: int, real: str, suffix: str, tag: str) -> str:
    """Return the C text for one typed input of code c."""
    return {"S": f"({real})a->x[{slot}]",
            "I": f"(rm_cheb_interval{suffix}){{({real})a->iv[0], ({real})a->iv[1]}}",
            "V": f"(rm_cheb_slice{suffix}){{a->v[{slot}], a->nv[{slot}]}}",
            "N": f"a->z[{slot}]", "F": f"callback_{tag}"}[c]

def other_arg(name: str, param: str, suffix: str) -> str:
    """Return the C text for a context, count, buffer or result parameter."""
    typ, _, arg = param.rpartition(" ")
    if param in CTX:
        return CTX[param]
    if name in MINIMAX and arg == "*result":
        return "&res"
    if name in MINIMAX and arg == "coeffs":
        return f"(rm_cheb_slice_mut{suffix}){{out, a->z[1] + 1}}"
    if typ == "rm_cheb_slice_mut":
        ptr, length = SLICE_ARGS.get(arg, ("out", "a->nout"))
        return f"(rm_cheb_slice_mut{suffix}){{{ptr}, {length}}}"
    return "out"

def call_text(name: str, suffix: str, real: str, tag: str) -> str:
    """Return the comma list of C arguments for the export."""
    args, slots = [], {"S": 0, "V": 0, "N": 0}
    for param in PARAMS[name]:
        typ = param.rpartition(" ")[0]
        if typ in CODE and "*" not in param:
            c = CODE[typ]
            args.append(typed_arg(c, slots.get(c, 0), real, suffix, tag))
            slots[c] = slots.get(c, 0) + 1
        else:
            args.append(other_arg(name, param, suffix))
    return ", ".join([*args, "d"])

def thunk(name: str, *, single: bool) -> str:
    """Build a call from the header, with private output and scratch buffers."""
    suffix, real, tag = ("_f32", "float", "f") if single else ("", "double", "d")
    if name in DOUBLE_ONLY:
        suffix = ""
    call = call_text(name, suffix, real, tag)
    head = (f"static int32_t rm_call_{name}_{tag}(const rm_args *a, void *out,\n"
            f"                                  rm_cheb_error_detail *d)\n{{\n")
    if name in MINIMAX:
        return (f"{head}    rm_cheb_minimax_result{suffix} res = {{0}};\n"
                f"    const int32_t status = rm_cheb_{name}{suffix}({call});\n"
                f"    if (status == 0) {{\n"
                f"        {real} *o = ({real} *)out;\n"
                f"        const size_t k = a->z[1] + 1;\n"
                f"        o[k] = res.levelled_error;\n"
                f"        o[k + 1] = res.max_error;\n"
                f"        o[k + 2] = ({real})res.iterations;\n"
                f"        o[k + 3] = ({real})res.status;\n"
                f"    }}\n    return status;\n}}\n")
    unused = "(void)out;\n    " if name in ("fast_work_len", "minimax_work_len") else ""
    return f"{head}    {unused}return rm_cheb_{name}{suffix}({call});\n}}\n"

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
    if name in MINIMAX:
        output = ("struct with coeffs (column), levelled_error, max_error, iterations\n"
                  "    %      and status (0 converged, 1 rounding limit); input precision")
    extra_call = ", varargin{:}" if extra else ""
    unpack = ""
    if name in MINIMAX:
        unpack = """    if isempty(err)
        k = degree + 1;
        out = struct('coeffs', out(1:k), 'levelled_error', out(k + 1), ...
                     'max_error', out(k + 2), 'iterations', out(k + 3), 'status', out(k + 4));
    end
"""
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
{unpack}end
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
