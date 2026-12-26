"""Write fortran/src/ricemath_cheb.f90 from the routine table below (run from anywhere).

The table follows capi/include/ricemath_cheb.h. Each routine is written for real64 and real32.
"""
from pathlib import Path

# (name, arguments). Argument codes: kind:name
#   iv interval, in array, out array (written), io array (changed), x scalar input,
#   r scalar result, n size_t input, cnt size_t result, fn callback
ROUTINES = [
    ("chebyshev_points_first", "out:out"),
    ("chebyshev_points_second", "out:out"),
    ("eval_series", "in:coeffs x:x r:y"),
    ("eval_series_on", "iv:interval in:coeffs x:t r:y"),
    ("values_to_coeffs", "in:values out:coeffs"),
    ("coeffs_to_values", "in:coeffs out:values"),
    ("values_first_to_coeffs", "in:values out:coeffs"),
    ("coeffs_to_values_first", "in:coeffs out:values"),
    ("barycentric_weights_first", "out:out"),
    ("barycentric_weights_second", "out:out"),
    ("barycentric_eval", "in:values x:x r:y"),
    ("barycentric_eval_first", "in:values x:x r:y"),
    ("derivative", "iv:interval in:coeffs out:out"),
    ("integral", "iv:interval in:coeffs out:out"),
    ("definite_integral", "iv:interval in:coeffs r:area"),
    ("series_add", "in:a in:b out:out"),
    ("series_multiply", "in:a in:b out:out"),
    ("hessenberg_eigenvalues", "io:h n:n out:re out:im"),
    ("roots", "iv:interval in:coeffs out:out io:work cnt:count"),
    ("barycentric_derivative", "in:values x:x r:y"),
    ("barycentric_derivative_first", "in:values x:x r:y"),
    ("series_extrema", "iv:interval in:coeffs out:out io:work"),
    ("series_quotient", "in:a in:b out:coeffs io:work"),
    ("series_compose", "in:f in:g out:coeffs io:work"),
    ("series_multiply_x", "in:coeffs out:out"),
    ("series_from_monomial", "in:a out:out"),
    ("series_to_monomial", "in:coeffs out:out io:work"),
    ("derivative_at", "iv:interval in:coeffs x:t r:y"),
    ("derivative_n", "iv:interval in:coeffs n:m out:out"),
    ("integral_between", "iv:interval in:coeffs x:u x:v r:area"),
    ("clenshaw_curtis_weights", "out:out"),
    ("fejer_weights", "out:out"),
    ("from_fn", "fn:f iv:interval out:coeffs io:work"),
    ("from_fn_adaptive", "fn:f iv:interval x:tol io:coeffs io:work cnt:length"),
    ("values_to_coeffs_fast", "in:values out:coeffs io:work"),
    ("values_first_to_coeffs_fast", "in:values out:coeffs io:work"),
    ("coeffs_to_values_fast", "in:coeffs out:values io:work"),
    ("coeffs_to_values_first_fast", "in:coeffs out:values io:work"),
    ("fast_work_len", "n:n cnt:length"),
    ("amplitude_phase", "x:re x:re_std x:im x:im_std out:out"),
    ("values_to_coeffs_u", "in:values in:std_dev out:coeffs out:coeffs_std"),
    ("coeffs_to_values_u", "in:coeffs in:std_dev out:values out:values_std"),
    ("eval_series_u", "in:coeffs in:std_dev x:x r:y r:y_std"),
    ("minimax_work_len", "n:degree cnt:length"),
    ("minimax", "fn:f iv:interval x:tol n:max_iter out:coeffs io:work res:result"),
    ("minimax_weighted", "fn:f fn:w iv:interval x:tol n:max_iter out:coeffs io:work res:result"),
]


def specific(name: str, spec: str, s: str) -> tuple[list[str], list[str]]:
    """Return the C interface and the Fortran wrapper of one routine in one precision."""
    real = "real(c_float)" if s else "real(c_double)"
    names, cargs, decl, cdecl, pre, post = [], [], [], [], [], []
    for item in spec.split():
        code, a = item.split(":")
        if code == "fn":
            k = sum(1 for d in decl if d.startswith("procedure(")) + 1
            tag = "" if k == 1 else str(k)
            names.append(a)
            cargs += [f"trampoline{tag}", f"context{tag}"]
            cdecl += [f"type(c_funptr), value :: {a}", f"type(c_ptr), value :: ctx{tag}"]
            decl += [f"procedure(cheb_function{s}) :: {a}",
                     f"type(callback{s}), target :: box{tag}",
                     f"type(c_funptr) :: trampoline{tag}", f"type(c_ptr) :: context{tag}"]
            pre += [f"box{tag}%f => {a}", f"trampoline{tag} = c_funloc(call_back{s})",
                    f"context{tag} = c_loc(box{tag})"]
            continue
        if code == "res":
            names.append(a)
            decl.append(f"type(cheb_minimax{s}), intent(out) :: {a}")
            cdecl.append(f"type(cheb_minimax{s}), intent(inout) :: {a}")
            cargs.append(a)
            continue
        names.append(a)
        cdecl_name = a
        if code == "iv":
            decl.append(f"type(cheb_interval{s}), intent(in) :: {a}")
            cdecl.append(f"type(cheb_interval{s}), value :: {cdecl_name}")
            cargs.append(a)
        elif code in ("in", "out", "io"):
            intent = {"in": "in", "out": "inout", "io": "inout"}[code]
            decl.append(f"{real}, intent({intent}), contiguous, target :: {a}(:)")
            cdecl.append(f"type(slice{s}), value :: {cdecl_name}")
            cargs.append(f"view{s}({a})")
        elif code == "x":
            decl.append(f"{real}, intent(in) :: {a}")
            cdecl.append(f"{real}, value :: {cdecl_name}")
            cargs.append(a)
        elif code == "r":
            decl.append(f"{real}, intent(out) :: {a}")
            cdecl.append(f"{real}, intent(inout) :: {cdecl_name}")
            cargs.append(a)
            pre.append(f"{a} = 0")
        elif code == "n":
            decl.append(f"integer, intent(in) :: {a}")
            cdecl.append(f"integer(c_size_t), value :: {cdecl_name}")
            cargs.append(f"int({a}, c_size_t)")
        elif code == "cnt":
            decl.extend((f"integer, intent(out) :: {a}", "integer(c_size_t) :: number"))
            cdecl.append(f"integer(c_size_t), intent(inout) :: {cdecl_name}")
            cargs.append("number")
            pre.append("number = 0")
            post.append(f"{a} = int(number)")
    return _assemble(name, s, (names, cargs, decl, cdecl, pre, post))


def _assemble(
    name: str, s: str, parts: tuple[list[str], ...]
) -> tuple[list[str], list[str]]:
    """Join the collected pieces into the C interface and the Fortran wrapper."""
    bits = "32" if s else "64"
    names, cargs, decl, cdecl, pre, post = parts
    cnames = [c.split(":: ")[1] for c in cdecl] + ["detail"]
    cdecl.append("type(c_detail), intent(inout) :: detail")
    c_name = f"c_{name}{s}"
    if len(c_name) > 63:
        raise SystemExit("name too long: " + c_name)
    joined = ", &\n            ".join(cnames)
    interface = [
        f"function {c_name}({joined}) &",
        f'        bind(c, name="rm_cheb_{name}{s}") result(code)',
        "    import",
        *["    " + c for c in cdecl],
        "    integer(c_int32_t) :: code",
        f"end function {c_name}",
    ]
    args = [*names, "err"]
    wrapper = [f"subroutine {name}_r{bits}({', '.join(args)})"]
    wrapper += ["    " + d for d in decl]
    wrapper += ["    type(cheb_error), intent(out) :: err", "    type(c_detail) :: detail",
                "    integer(c_int32_t) :: code"]
    wrapper += ["    " + p for p in pre]
    call = ", &\n            ".join([*cargs, "detail"])
    wrapper.append(f"    code = {c_name}({call})")
    wrapper += ["    " + p for p in post]
    wrapper += ["    call fill(err, code, detail)", f"end subroutine {name}_r{bits}"]
    return interface, wrapper


HEAD = """! SPDX-License-Identifier: MIT OR Apache-2.0
! Written by fortran/tools/gen_module.py. Change that file, not this one.
!> Chebyshev series routines: Fortran binding of the ricemath-cheb C library.
!> Each routine sets err. err%kind is 0 on success. No routine stops the program.
module ricemath_cheb
    use, intrinsic :: iso_c_binding
    implicit none
    private

    public :: c_double, c_float
    public :: cheb_minimax, cheb_minimax_f32, cheb_interval, cheb_interval_f32, cheb_error, \
cheb_function, cheb_function_f32
    public :: cheb_error_kind_name, cheb_version
    integer, parameter, public :: CHEB_OK = 0, CHEB_INVALID_INPUT = 1, CHEB_TOO_LARGE = 2
    integer, parameter, public :: CHEB_LENGTH_MISMATCH = 3, CHEB_SLICE_TOO_SHORT = 4
    integer, parameter, public :: CHEB_EMPTY_SLICE = 5, CHEB_NO_CONVERGENCE = 6
    integer, parameter, public :: CHEB_NULL_POINTER = 7, CHEB_PANIC = 8, CHEB_UNKNOWN_ERROR = 9

    !> The range [a, b] of a series, with a < b.
    type, bind(c) :: cheb_interval
        real(c_double) :: a = -1, b = 1
    end type
    type, bind(c) :: cheb_interval_f32
        real(c_float) :: a = -1, b = 1
    end type

    !> What a call reports. position counts the C arguments from 1; 0 means none.
    type :: cheb_error
        integer :: code = 0, kind = 0, position = 0
        character(len=32) :: field = ""
        character(len=128) :: reason = ""
        integer(c_int64_t) :: expected = 0, found = 0, index = 0
        real(c_double) :: expected_value = 0, found_value = 0
    end type

    !> The result of minimax: errors, number of solves, stop reason (0 converged, 1 rounding limit).
    type, bind(c) :: cheb_minimax
        real(c_double) :: levelled_error = 0, max_error = 0
        integer(c_size_t) :: iterations = 0
        integer(c_int32_t) :: status = 0
    end type
    type, bind(c) :: cheb_minimax_f32
        real(c_float) :: levelled_error = 0, max_error = 0
        integer(c_size_t) :: iterations = 0
        integer(c_int32_t) :: status = 0
    end type

    type, bind(c) :: c_detail
        integer(c_int32_t) :: code, set
        integer(c_int64_t) :: expected, found, index
        real(c_double) :: expected_value, found_value
        character(kind=c_char) :: field(32), reason(128)
    end type

    type, bind(c) :: slice
        type(c_ptr) :: ptr
        integer(c_size_t) :: len
    end type
    type, bind(c) :: slice_f32
        type(c_ptr) :: ptr
        integer(c_size_t) :: len
    end type

    !> The shape of a function that from_fn and from_fn_adaptive can read.
    abstract interface
        function cheb_function(t) result(y)
            import :: c_double
            real(c_double), intent(in) :: t
            real(c_double) :: y
        end function
        function cheb_function_f32(t) result(y)
            import :: c_float
            real(c_float), intent(in) :: t
            real(c_float) :: y
        end function
    end interface

    type :: callback
        procedure(cheb_function), pointer, nopass :: f => null()
    end type
    type :: callback_f32
        procedure(cheb_function_f32), pointer, nopass :: f => null()
    end type
"""

TAIL = """
    function cheb_version() result(text)
        character(len=:), allocatable :: text
        text = from_c(c_version())
    end function

    !> The name of an error kind (err%kind).
    function cheb_error_kind_name(code) result(text)
        integer, intent(in) :: code
        character(len=:), allocatable :: text
        text = from_c(c_kind_name(int(code, c_int32_t)))
    end function

    function from_c(ptr) result(text)
        type(c_ptr), intent(in) :: ptr
        character(len=:), allocatable :: text
        character(kind=c_char), pointer :: chars(:)
        integer :: i, n
        call c_f_pointer(ptr, chars, [256])
        n = 0
        do while (n < 256)
            if (chars(n + 1) == c_null_char) exit
            n = n + 1
        end do
        allocate (character(len=n) :: text)
        do i = 1, n
            text(i:i) = chars(i)
        end do
    end function

    subroutine fill(err, code, detail)
        type(cheb_error), intent(inout) :: err
        integer(c_int32_t), intent(in) :: code
        type(c_detail), intent(in) :: detail
        err%code = int(code)
        if (code == 0) return
        err%kind = int(c_kind(code))
        err%position = int(code) / 256
        call copy_text(detail%field, err%field)
        call copy_text(detail%reason, err%reason)
        err%expected = detail%expected
        err%found = detail%found
        err%index = detail%index
        err%expected_value = detail%expected_value
        err%found_value = detail%found_value
    end subroutine

    subroutine copy_text(chars, text)
        character(kind=c_char), intent(in) :: chars(:)
        character(len=*), intent(out) :: text
        integer :: i
        text = ""
        do i = 1, min(size(chars), len(text))
            if (chars(i) == c_null_char) exit
            text(i:i) = chars(i)
        end do
    end subroutine
"""


def helpers(s: str, real: str) -> str:
    """Return the view and callback helpers of one precision."""
    return f"""
    function view{s}(x) result(s)
        {real}, intent(in), contiguous, target :: x(:)
        type(slice{s}) :: s
        s%ptr = c_null_ptr
        if (size(x) > 0) s%ptr = c_loc(x(1))
        s%len = size(x, kind=c_size_t)
    end function

    function call_back{s}(t, ctx) bind(c) result(y)
        {real}, value :: t
        type(c_ptr), value :: ctx
        {real} :: y
        type(callback{s}), pointer :: box
        call c_f_pointer(ctx, box)
        y = box%f(t)
    end function
"""


def indent(lines: list[str], n: int) -> str:
    """Indent each line by n spaces and drop trailing blanks."""
    return "".join((" " * n + x).rstrip() + "\n" for x in "\n".join(lines).split("\n"))


def main() -> None:
    """Write the Fortran module file."""
    generics, interfaces, wrappers = [], [], []
    for name, spec in ROUTINES:
        # A routine with no real argument has one form: the length counts entries, not bytes.
        plain = all(i.split(":")[0] in ("n", "cnt") for i in spec.split())
        procs = f"{name}_r64" if plain else f"{name}_r64, {name}_r32"
        generics += [f"    public :: {name}", f"    interface {name}",
                     f"        module procedure {procs}", "    end interface"]
        for s in ("",) if plain else ("", "_f32"):
            interface, wrapper = specific(name, spec, s)
            interfaces.append(indent(interface, 8))
            wrappers.append(indent(wrapper, 4))
    support = """        function c_kind(code) bind(c, name="rm_cheb_error_kind") result(kind)
            import
            integer(c_int32_t), value :: code
            integer(c_int32_t) :: kind
        end function
        function c_kind_name(code) bind(c, name="rm_cheb_error_kind_name") result(text)
            import
            integer(c_int32_t), value :: code
            type(c_ptr) :: text
        end function
        function c_version() bind(c, name="rm_cheb_version") result(text)
            import
            type(c_ptr) :: text
        end function
"""
    out = (HEAD + "\n" + "\n".join(generics) + "\n\n    interface\n" + support + "".join(interfaces)
           + "    end interface\n\ncontains\n" + TAIL + helpers("", "real(c_double)")
           + helpers("_f32", "real(c_float)") + "\n" + "\n".join(wrappers)
           + "end module ricemath_cheb\n")
    path = Path(__file__).resolve().parent.parent / "src" / "ricemath_cheb.f90"
    path.parent.mkdir(exist_ok=True)
    path.write_text(out, encoding="utf-8")


if __name__ == "__main__":
    main()
