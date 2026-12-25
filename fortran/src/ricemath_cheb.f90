! SPDX-License-Identifier: MIT OR Apache-2.0
! Written by fortran/tools/gen_module.py. Change that file, not this one.
!> Chebyshev series routines: Fortran binding of the ricemath-cheb C library.
!> Each routine sets err. err%kind is 0 on success. No routine stops the program.
module ricemath_cheb
    use, intrinsic :: iso_c_binding
    implicit none
    private

    public :: c_double, c_float
    public :: cheb_minimax, cheb_minimax_f32, cheb_interval, cheb_interval_f32, cheb_error, cheb_function, cheb_function_f32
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

    public :: chebyshev_points_first
    interface chebyshev_points_first
        module procedure chebyshev_points_first_r64, chebyshev_points_first_r32
    end interface
    public :: chebyshev_points_second
    interface chebyshev_points_second
        module procedure chebyshev_points_second_r64, chebyshev_points_second_r32
    end interface
    public :: eval_series
    interface eval_series
        module procedure eval_series_r64, eval_series_r32
    end interface
    public :: eval_series_on
    interface eval_series_on
        module procedure eval_series_on_r64, eval_series_on_r32
    end interface
    public :: values_to_coeffs
    interface values_to_coeffs
        module procedure values_to_coeffs_r64, values_to_coeffs_r32
    end interface
    public :: coeffs_to_values
    interface coeffs_to_values
        module procedure coeffs_to_values_r64, coeffs_to_values_r32
    end interface
    public :: values_first_to_coeffs
    interface values_first_to_coeffs
        module procedure values_first_to_coeffs_r64, values_first_to_coeffs_r32
    end interface
    public :: coeffs_to_values_first
    interface coeffs_to_values_first
        module procedure coeffs_to_values_first_r64, coeffs_to_values_first_r32
    end interface
    public :: barycentric_weights_first
    interface barycentric_weights_first
        module procedure barycentric_weights_first_r64, barycentric_weights_first_r32
    end interface
    public :: barycentric_weights_second
    interface barycentric_weights_second
        module procedure barycentric_weights_second_r64, barycentric_weights_second_r32
    end interface
    public :: barycentric_eval
    interface barycentric_eval
        module procedure barycentric_eval_r64, barycentric_eval_r32
    end interface
    public :: barycentric_eval_first
    interface barycentric_eval_first
        module procedure barycentric_eval_first_r64, barycentric_eval_first_r32
    end interface
    public :: derivative
    interface derivative
        module procedure derivative_r64, derivative_r32
    end interface
    public :: integral
    interface integral
        module procedure integral_r64, integral_r32
    end interface
    public :: definite_integral
    interface definite_integral
        module procedure definite_integral_r64, definite_integral_r32
    end interface
    public :: series_add
    interface series_add
        module procedure series_add_r64, series_add_r32
    end interface
    public :: series_multiply
    interface series_multiply
        module procedure series_multiply_r64, series_multiply_r32
    end interface
    public :: hessenberg_eigenvalues
    interface hessenberg_eigenvalues
        module procedure hessenberg_eigenvalues_r64, hessenberg_eigenvalues_r32
    end interface
    public :: roots
    interface roots
        module procedure roots_r64, roots_r32
    end interface
    public :: barycentric_derivative
    interface barycentric_derivative
        module procedure barycentric_derivative_r64, barycentric_derivative_r32
    end interface
    public :: barycentric_derivative_first
    interface barycentric_derivative_first
        module procedure barycentric_derivative_first_r64, barycentric_derivative_first_r32
    end interface
    public :: series_extrema
    interface series_extrema
        module procedure series_extrema_r64, series_extrema_r32
    end interface
    public :: series_quotient
    interface series_quotient
        module procedure series_quotient_r64, series_quotient_r32
    end interface
    public :: series_compose
    interface series_compose
        module procedure series_compose_r64, series_compose_r32
    end interface
    public :: series_multiply_x
    interface series_multiply_x
        module procedure series_multiply_x_r64, series_multiply_x_r32
    end interface
    public :: series_from_monomial
    interface series_from_monomial
        module procedure series_from_monomial_r64, series_from_monomial_r32
    end interface
    public :: series_to_monomial
    interface series_to_monomial
        module procedure series_to_monomial_r64, series_to_monomial_r32
    end interface
    public :: derivative_at
    interface derivative_at
        module procedure derivative_at_r64, derivative_at_r32
    end interface
    public :: derivative_n
    interface derivative_n
        module procedure derivative_n_r64, derivative_n_r32
    end interface
    public :: integral_between
    interface integral_between
        module procedure integral_between_r64, integral_between_r32
    end interface
    public :: clenshaw_curtis_weights
    interface clenshaw_curtis_weights
        module procedure clenshaw_curtis_weights_r64, clenshaw_curtis_weights_r32
    end interface
    public :: fejer_weights
    interface fejer_weights
        module procedure fejer_weights_r64, fejer_weights_r32
    end interface
    public :: from_fn
    interface from_fn
        module procedure from_fn_r64, from_fn_r32
    end interface
    public :: from_fn_adaptive
    interface from_fn_adaptive
        module procedure from_fn_adaptive_r64, from_fn_adaptive_r32
    end interface
    public :: values_to_coeffs_fast
    interface values_to_coeffs_fast
        module procedure values_to_coeffs_fast_r64, values_to_coeffs_fast_r32
    end interface
    public :: values_first_to_coeffs_fast
    interface values_first_to_coeffs_fast
        module procedure values_first_to_coeffs_fast_r64, values_first_to_coeffs_fast_r32
    end interface
    public :: coeffs_to_values_fast
    interface coeffs_to_values_fast
        module procedure coeffs_to_values_fast_r64, coeffs_to_values_fast_r32
    end interface
    public :: coeffs_to_values_first_fast
    interface coeffs_to_values_first_fast
        module procedure coeffs_to_values_first_fast_r64, coeffs_to_values_first_fast_r32
    end interface
    public :: fast_work_len
    interface fast_work_len
        module procedure fast_work_len_r64
    end interface
    public :: amplitude_phase
    interface amplitude_phase
        module procedure amplitude_phase_r64, amplitude_phase_r32
    end interface
    public :: values_to_coeffs_u
    interface values_to_coeffs_u
        module procedure values_to_coeffs_u_r64, values_to_coeffs_u_r32
    end interface
    public :: coeffs_to_values_u
    interface coeffs_to_values_u
        module procedure coeffs_to_values_u_r64, coeffs_to_values_u_r32
    end interface
    public :: eval_series_u
    interface eval_series_u
        module procedure eval_series_u_r64, eval_series_u_r32
    end interface
    public :: minimax_work_len
    interface minimax_work_len
        module procedure minimax_work_len_r64
    end interface
    public :: minimax
    interface minimax
        module procedure minimax_r64, minimax_r32
    end interface
    public :: minimax_weighted
    interface minimax_weighted
        module procedure minimax_weighted_r64, minimax_weighted_r32
    end interface

    interface
        function c_kind(code) bind(c, name="rm_cheb_error_kind") result(kind)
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
        function c_chebyshev_points_first(out, &
                    detail) &
                bind(c, name="rm_cheb_chebyshev_points_first") result(code)
            import
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_chebyshev_points_first
        function c_chebyshev_points_first_f32(out, &
                    detail) &
                bind(c, name="rm_cheb_chebyshev_points_first_f32") result(code)
            import
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_chebyshev_points_first_f32
        function c_chebyshev_points_second(out, &
                    detail) &
                bind(c, name="rm_cheb_chebyshev_points_second") result(code)
            import
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_chebyshev_points_second
        function c_chebyshev_points_second_f32(out, &
                    detail) &
                bind(c, name="rm_cheb_chebyshev_points_second_f32") result(code)
            import
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_chebyshev_points_second_f32
        function c_eval_series(coeffs, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_eval_series") result(code)
            import
            type(slice), value :: coeffs
            real(c_double), value :: x
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_eval_series
        function c_eval_series_f32(coeffs, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_eval_series_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            real(c_float), value :: x
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_eval_series_f32
        function c_eval_series_on(interval, &
                    coeffs, &
                    t, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_eval_series_on") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            real(c_double), value :: t
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_eval_series_on
        function c_eval_series_on_f32(interval, &
                    coeffs, &
                    t, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_eval_series_on_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            real(c_float), value :: t
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_eval_series_on_f32
        function c_values_to_coeffs(values, &
                    coeffs, &
                    detail) &
                bind(c, name="rm_cheb_values_to_coeffs") result(code)
            import
            type(slice), value :: values
            type(slice), value :: coeffs
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_to_coeffs
        function c_values_to_coeffs_f32(values, &
                    coeffs, &
                    detail) &
                bind(c, name="rm_cheb_values_to_coeffs_f32") result(code)
            import
            type(slice_f32), value :: values
            type(slice_f32), value :: coeffs
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_to_coeffs_f32
        function c_coeffs_to_values(coeffs, &
                    values, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: values
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values
        function c_coeffs_to_values_f32(coeffs, &
                    values, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: values
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_f32
        function c_values_first_to_coeffs(values, &
                    coeffs, &
                    detail) &
                bind(c, name="rm_cheb_values_first_to_coeffs") result(code)
            import
            type(slice), value :: values
            type(slice), value :: coeffs
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_first_to_coeffs
        function c_values_first_to_coeffs_f32(values, &
                    coeffs, &
                    detail) &
                bind(c, name="rm_cheb_values_first_to_coeffs_f32") result(code)
            import
            type(slice_f32), value :: values
            type(slice_f32), value :: coeffs
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_first_to_coeffs_f32
        function c_coeffs_to_values_first(coeffs, &
                    values, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_first") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: values
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_first
        function c_coeffs_to_values_first_f32(coeffs, &
                    values, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_first_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: values
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_first_f32
        function c_barycentric_weights_first(out, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_weights_first") result(code)
            import
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_weights_first
        function c_barycentric_weights_first_f32(out, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_weights_first_f32") result(code)
            import
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_weights_first_f32
        function c_barycentric_weights_second(out, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_weights_second") result(code)
            import
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_weights_second
        function c_barycentric_weights_second_f32(out, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_weights_second_f32") result(code)
            import
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_weights_second_f32
        function c_barycentric_eval(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_eval") result(code)
            import
            type(slice), value :: values
            real(c_double), value :: x
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_eval
        function c_barycentric_eval_f32(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_eval_f32") result(code)
            import
            type(slice_f32), value :: values
            real(c_float), value :: x
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_eval_f32
        function c_barycentric_eval_first(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_eval_first") result(code)
            import
            type(slice), value :: values
            real(c_double), value :: x
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_eval_first
        function c_barycentric_eval_first_f32(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_eval_first_f32") result(code)
            import
            type(slice_f32), value :: values
            real(c_float), value :: x
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_eval_first_f32
        function c_derivative(interval, &
                    coeffs, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_derivative") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_derivative
        function c_derivative_f32(interval, &
                    coeffs, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_derivative_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_derivative_f32
        function c_integral(interval, &
                    coeffs, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_integral") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_integral
        function c_integral_f32(interval, &
                    coeffs, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_integral_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_integral_f32
        function c_definite_integral(interval, &
                    coeffs, &
                    area, &
                    detail) &
                bind(c, name="rm_cheb_definite_integral") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            real(c_double), intent(inout) :: area
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_definite_integral
        function c_definite_integral_f32(interval, &
                    coeffs, &
                    area, &
                    detail) &
                bind(c, name="rm_cheb_definite_integral_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            real(c_float), intent(inout) :: area
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_definite_integral_f32
        function c_series_add(a, &
                    b, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_add") result(code)
            import
            type(slice), value :: a
            type(slice), value :: b
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_add
        function c_series_add_f32(a, &
                    b, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_add_f32") result(code)
            import
            type(slice_f32), value :: a
            type(slice_f32), value :: b
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_add_f32
        function c_series_multiply(a, &
                    b, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_multiply") result(code)
            import
            type(slice), value :: a
            type(slice), value :: b
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_multiply
        function c_series_multiply_f32(a, &
                    b, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_multiply_f32") result(code)
            import
            type(slice_f32), value :: a
            type(slice_f32), value :: b
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_multiply_f32
        function c_hessenberg_eigenvalues(h, &
                    n, &
                    re, &
                    im, &
                    detail) &
                bind(c, name="rm_cheb_hessenberg_eigenvalues") result(code)
            import
            type(slice), value :: h
            integer(c_size_t), value :: n
            type(slice), value :: re
            type(slice), value :: im
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_hessenberg_eigenvalues
        function c_hessenberg_eigenvalues_f32(h, &
                    n, &
                    re, &
                    im, &
                    detail) &
                bind(c, name="rm_cheb_hessenberg_eigenvalues_f32") result(code)
            import
            type(slice_f32), value :: h
            integer(c_size_t), value :: n
            type(slice_f32), value :: re
            type(slice_f32), value :: im
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_hessenberg_eigenvalues_f32
        function c_roots(interval, &
                    coeffs, &
                    out, &
                    work, &
                    count, &
                    detail) &
                bind(c, name="rm_cheb_roots") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            type(slice), value :: out
            type(slice), value :: work
            integer(c_size_t), intent(inout) :: count
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_roots
        function c_roots_f32(interval, &
                    coeffs, &
                    out, &
                    work, &
                    count, &
                    detail) &
                bind(c, name="rm_cheb_roots_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: out
            type(slice_f32), value :: work
            integer(c_size_t), intent(inout) :: count
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_roots_f32
        function c_barycentric_derivative(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_derivative") result(code)
            import
            type(slice), value :: values
            real(c_double), value :: x
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_derivative
        function c_barycentric_derivative_f32(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_derivative_f32") result(code)
            import
            type(slice_f32), value :: values
            real(c_float), value :: x
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_derivative_f32
        function c_barycentric_derivative_first(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_derivative_first") result(code)
            import
            type(slice), value :: values
            real(c_double), value :: x
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_derivative_first
        function c_barycentric_derivative_first_f32(values, &
                    x, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_barycentric_derivative_first_f32") result(code)
            import
            type(slice_f32), value :: values
            real(c_float), value :: x
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_barycentric_derivative_first_f32
        function c_series_extrema(interval, &
                    coeffs, &
                    out, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_extrema") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            type(slice), value :: out
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_extrema
        function c_series_extrema_f32(interval, &
                    coeffs, &
                    out, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_extrema_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: out
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_extrema_f32
        function c_series_quotient(a, &
                    b, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_quotient") result(code)
            import
            type(slice), value :: a
            type(slice), value :: b
            type(slice), value :: coeffs
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_quotient
        function c_series_quotient_f32(a, &
                    b, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_quotient_f32") result(code)
            import
            type(slice_f32), value :: a
            type(slice_f32), value :: b
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_quotient_f32
        function c_series_compose(f, &
                    g, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_compose") result(code)
            import
            type(slice), value :: f
            type(slice), value :: g
            type(slice), value :: coeffs
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_compose
        function c_series_compose_f32(f, &
                    g, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_compose_f32") result(code)
            import
            type(slice_f32), value :: f
            type(slice_f32), value :: g
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_compose_f32
        function c_series_multiply_x(coeffs, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_multiply_x") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_multiply_x
        function c_series_multiply_x_f32(coeffs, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_multiply_x_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_multiply_x_f32
        function c_series_from_monomial(a, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_from_monomial") result(code)
            import
            type(slice), value :: a
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_from_monomial
        function c_series_from_monomial_f32(a, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_series_from_monomial_f32") result(code)
            import
            type(slice_f32), value :: a
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_from_monomial_f32
        function c_series_to_monomial(coeffs, &
                    out, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_to_monomial") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: out
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_to_monomial
        function c_series_to_monomial_f32(coeffs, &
                    out, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_series_to_monomial_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: out
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_series_to_monomial_f32
        function c_derivative_at(interval, &
                    coeffs, &
                    t, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_derivative_at") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            real(c_double), value :: t
            real(c_double), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_derivative_at
        function c_derivative_at_f32(interval, &
                    coeffs, &
                    t, &
                    y, &
                    detail) &
                bind(c, name="rm_cheb_derivative_at_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            real(c_float), value :: t
            real(c_float), intent(inout) :: y
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_derivative_at_f32
        function c_derivative_n(interval, &
                    coeffs, &
                    m, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_derivative_n") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            integer(c_size_t), value :: m
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_derivative_n
        function c_derivative_n_f32(interval, &
                    coeffs, &
                    m, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_derivative_n_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            integer(c_size_t), value :: m
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_derivative_n_f32
        function c_integral_between(interval, &
                    coeffs, &
                    u, &
                    v, &
                    area, &
                    detail) &
                bind(c, name="rm_cheb_integral_between") result(code)
            import
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            real(c_double), value :: u
            real(c_double), value :: v
            real(c_double), intent(inout) :: area
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_integral_between
        function c_integral_between_f32(interval, &
                    coeffs, &
                    u, &
                    v, &
                    area, &
                    detail) &
                bind(c, name="rm_cheb_integral_between_f32") result(code)
            import
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            real(c_float), value :: u
            real(c_float), value :: v
            real(c_float), intent(inout) :: area
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_integral_between_f32
        function c_clenshaw_curtis_weights(out, &
                    detail) &
                bind(c, name="rm_cheb_clenshaw_curtis_weights") result(code)
            import
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_clenshaw_curtis_weights
        function c_clenshaw_curtis_weights_f32(out, &
                    detail) &
                bind(c, name="rm_cheb_clenshaw_curtis_weights_f32") result(code)
            import
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_clenshaw_curtis_weights_f32
        function c_fejer_weights(out, &
                    detail) &
                bind(c, name="rm_cheb_fejer_weights") result(code)
            import
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_fejer_weights
        function c_fejer_weights_f32(out, &
                    detail) &
                bind(c, name="rm_cheb_fejer_weights_f32") result(code)
            import
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_fejer_weights_f32
        function c_from_fn(f, &
                    ctx, &
                    interval, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_from_fn") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(cheb_interval), value :: interval
            type(slice), value :: coeffs
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_from_fn
        function c_from_fn_f32(f, &
                    ctx, &
                    interval, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_from_fn_f32") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(cheb_interval_f32), value :: interval
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_from_fn_f32
        function c_from_fn_adaptive(f, &
                    ctx, &
                    interval, &
                    tol, &
                    coeffs, &
                    work, &
                    length, &
                    detail) &
                bind(c, name="rm_cheb_from_fn_adaptive") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(cheb_interval), value :: interval
            real(c_double), value :: tol
            type(slice), value :: coeffs
            type(slice), value :: work
            integer(c_size_t), intent(inout) :: length
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_from_fn_adaptive
        function c_from_fn_adaptive_f32(f, &
                    ctx, &
                    interval, &
                    tol, &
                    coeffs, &
                    work, &
                    length, &
                    detail) &
                bind(c, name="rm_cheb_from_fn_adaptive_f32") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(cheb_interval_f32), value :: interval
            real(c_float), value :: tol
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            integer(c_size_t), intent(inout) :: length
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_from_fn_adaptive_f32
        function c_values_to_coeffs_fast(values, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_values_to_coeffs_fast") result(code)
            import
            type(slice), value :: values
            type(slice), value :: coeffs
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_to_coeffs_fast
        function c_values_to_coeffs_fast_f32(values, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_values_to_coeffs_fast_f32") result(code)
            import
            type(slice_f32), value :: values
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_to_coeffs_fast_f32
        function c_values_first_to_coeffs_fast(values, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_values_first_to_coeffs_fast") result(code)
            import
            type(slice), value :: values
            type(slice), value :: coeffs
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_first_to_coeffs_fast
        function c_values_first_to_coeffs_fast_f32(values, &
                    coeffs, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_values_first_to_coeffs_fast_f32") result(code)
            import
            type(slice_f32), value :: values
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_first_to_coeffs_fast_f32
        function c_coeffs_to_values_fast(coeffs, &
                    values, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_fast") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: values
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_fast
        function c_coeffs_to_values_fast_f32(coeffs, &
                    values, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_fast_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: values
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_fast_f32
        function c_coeffs_to_values_first_fast(coeffs, &
                    values, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_first_fast") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: values
            type(slice), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_first_fast
        function c_coeffs_to_values_first_fast_f32(coeffs, &
                    values, &
                    work, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_first_fast_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: values
            type(slice_f32), value :: work
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_first_fast_f32
        function c_fast_work_len(n, &
                    length, &
                    detail) &
                bind(c, name="rm_cheb_fast_work_len") result(code)
            import
            integer(c_size_t), value :: n
            integer(c_size_t), intent(inout) :: length
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_fast_work_len
        function c_amplitude_phase(re, &
                    re_std, &
                    im, &
                    im_std, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_amplitude_phase") result(code)
            import
            real(c_double), value :: re
            real(c_double), value :: re_std
            real(c_double), value :: im
            real(c_double), value :: im_std
            type(slice), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_amplitude_phase
        function c_amplitude_phase_f32(re, &
                    re_std, &
                    im, &
                    im_std, &
                    out, &
                    detail) &
                bind(c, name="rm_cheb_amplitude_phase_f32") result(code)
            import
            real(c_float), value :: re
            real(c_float), value :: re_std
            real(c_float), value :: im
            real(c_float), value :: im_std
            type(slice_f32), value :: out
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_amplitude_phase_f32
        function c_values_to_coeffs_u(values, &
                    std_dev, &
                    coeffs, &
                    coeffs_std, &
                    detail) &
                bind(c, name="rm_cheb_values_to_coeffs_u") result(code)
            import
            type(slice), value :: values
            type(slice), value :: std_dev
            type(slice), value :: coeffs
            type(slice), value :: coeffs_std
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_to_coeffs_u
        function c_values_to_coeffs_u_f32(values, &
                    std_dev, &
                    coeffs, &
                    coeffs_std, &
                    detail) &
                bind(c, name="rm_cheb_values_to_coeffs_u_f32") result(code)
            import
            type(slice_f32), value :: values
            type(slice_f32), value :: std_dev
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: coeffs_std
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_values_to_coeffs_u_f32
        function c_coeffs_to_values_u(coeffs, &
                    std_dev, &
                    values, &
                    values_std, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_u") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: std_dev
            type(slice), value :: values
            type(slice), value :: values_std
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_u
        function c_coeffs_to_values_u_f32(coeffs, &
                    std_dev, &
                    values, &
                    values_std, &
                    detail) &
                bind(c, name="rm_cheb_coeffs_to_values_u_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: std_dev
            type(slice_f32), value :: values
            type(slice_f32), value :: values_std
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_coeffs_to_values_u_f32
        function c_eval_series_u(coeffs, &
                    std_dev, &
                    x, &
                    y, &
                    y_std, &
                    detail) &
                bind(c, name="rm_cheb_eval_series_u") result(code)
            import
            type(slice), value :: coeffs
            type(slice), value :: std_dev
            real(c_double), value :: x
            real(c_double), intent(inout) :: y
            real(c_double), intent(inout) :: y_std
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_eval_series_u
        function c_eval_series_u_f32(coeffs, &
                    std_dev, &
                    x, &
                    y, &
                    y_std, &
                    detail) &
                bind(c, name="rm_cheb_eval_series_u_f32") result(code)
            import
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: std_dev
            real(c_float), value :: x
            real(c_float), intent(inout) :: y
            real(c_float), intent(inout) :: y_std
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_eval_series_u_f32
        function c_minimax_work_len(degree, &
                    length, &
                    detail) &
                bind(c, name="rm_cheb_minimax_work_len") result(code)
            import
            integer(c_size_t), value :: degree
            integer(c_size_t), intent(inout) :: length
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_minimax_work_len
        function c_minimax(f, &
                    ctx, &
                    interval, &
                    tol, &
                    max_iter, &
                    coeffs, &
                    work, &
                    result, &
                    detail) &
                bind(c, name="rm_cheb_minimax") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(cheb_interval), value :: interval
            real(c_double), value :: tol
            integer(c_size_t), value :: max_iter
            type(slice), value :: coeffs
            type(slice), value :: work
            type(cheb_minimax), intent(inout) :: result
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_minimax
        function c_minimax_f32(f, &
                    ctx, &
                    interval, &
                    tol, &
                    max_iter, &
                    coeffs, &
                    work, &
                    result, &
                    detail) &
                bind(c, name="rm_cheb_minimax_f32") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(cheb_interval_f32), value :: interval
            real(c_float), value :: tol
            integer(c_size_t), value :: max_iter
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(cheb_minimax_f32), intent(inout) :: result
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_minimax_f32
        function c_minimax_weighted(f, &
                    ctx, &
                    w, &
                    ctx2, &
                    interval, &
                    tol, &
                    max_iter, &
                    coeffs, &
                    work, &
                    result, &
                    detail) &
                bind(c, name="rm_cheb_minimax_weighted") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(c_funptr), value :: w
            type(c_ptr), value :: ctx2
            type(cheb_interval), value :: interval
            real(c_double), value :: tol
            integer(c_size_t), value :: max_iter
            type(slice), value :: coeffs
            type(slice), value :: work
            type(cheb_minimax), intent(inout) :: result
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_minimax_weighted
        function c_minimax_weighted_f32(f, &
                    ctx, &
                    w, &
                    ctx2, &
                    interval, &
                    tol, &
                    max_iter, &
                    coeffs, &
                    work, &
                    result, &
                    detail) &
                bind(c, name="rm_cheb_minimax_weighted_f32") result(code)
            import
            type(c_funptr), value :: f
            type(c_ptr), value :: ctx
            type(c_funptr), value :: w
            type(c_ptr), value :: ctx2
            type(cheb_interval_f32), value :: interval
            real(c_float), value :: tol
            integer(c_size_t), value :: max_iter
            type(slice_f32), value :: coeffs
            type(slice_f32), value :: work
            type(cheb_minimax_f32), intent(inout) :: result
            type(c_detail), intent(inout) :: detail
            integer(c_int32_t) :: code
        end function c_minimax_weighted_f32
    end interface

contains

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

    function view(x) result(s)
        real(c_double), intent(in), contiguous, target :: x(:)
        type(slice) :: s
        s%ptr = c_null_ptr
        if (size(x) > 0) s%ptr = c_loc(x(1))
        s%len = size(x, kind=c_size_t)
    end function

    function call_back(t, ctx) bind(c) result(y)
        real(c_double), value :: t
        type(c_ptr), value :: ctx
        real(c_double) :: y
        type(callback), pointer :: box
        call c_f_pointer(ctx, box)
        y = box%f(t)
    end function

    function view_f32(x) result(s)
        real(c_float), intent(in), contiguous, target :: x(:)
        type(slice_f32) :: s
        s%ptr = c_null_ptr
        if (size(x) > 0) s%ptr = c_loc(x(1))
        s%len = size(x, kind=c_size_t)
    end function

    function call_back_f32(t, ctx) bind(c) result(y)
        real(c_float), value :: t
        type(c_ptr), value :: ctx
        real(c_float) :: y
        type(callback_f32), pointer :: box
        call c_f_pointer(ctx, box)
        y = box%f(t)
    end function

    subroutine chebyshev_points_first_r64(out, err)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_chebyshev_points_first(view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine chebyshev_points_first_r64

    subroutine chebyshev_points_first_r32(out, err)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_chebyshev_points_first_f32(view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine chebyshev_points_first_r32

    subroutine chebyshev_points_second_r64(out, err)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_chebyshev_points_second(view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine chebyshev_points_second_r64

    subroutine chebyshev_points_second_r32(out, err)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_chebyshev_points_second_f32(view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine chebyshev_points_second_r32

    subroutine eval_series_r64(coeffs, x, y, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(in) :: x
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_eval_series(view(coeffs), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine eval_series_r64

    subroutine eval_series_r32(coeffs, x, y, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(in) :: x
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_eval_series_f32(view_f32(coeffs), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine eval_series_r32

    subroutine eval_series_on_r64(interval, coeffs, t, y, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(in) :: t
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_eval_series_on(interval, &
                view(coeffs), &
                t, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine eval_series_on_r64

    subroutine eval_series_on_r32(interval, coeffs, t, y, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(in) :: t
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_eval_series_on_f32(interval, &
                view_f32(coeffs), &
                t, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine eval_series_on_r32

    subroutine values_to_coeffs_r64(values, coeffs, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_to_coeffs(view(values), &
                view(coeffs), &
                detail)
        call fill(err, code, detail)
    end subroutine values_to_coeffs_r64

    subroutine values_to_coeffs_r32(values, coeffs, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_to_coeffs_f32(view_f32(values), &
                view_f32(coeffs), &
                detail)
        call fill(err, code, detail)
    end subroutine values_to_coeffs_r32

    subroutine coeffs_to_values_r64(coeffs, values, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: values(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values(view(coeffs), &
                view(values), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_r64

    subroutine coeffs_to_values_r32(coeffs, values, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: values(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_f32(view_f32(coeffs), &
                view_f32(values), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_r32

    subroutine values_first_to_coeffs_r64(values, coeffs, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_first_to_coeffs(view(values), &
                view(coeffs), &
                detail)
        call fill(err, code, detail)
    end subroutine values_first_to_coeffs_r64

    subroutine values_first_to_coeffs_r32(values, coeffs, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_first_to_coeffs_f32(view_f32(values), &
                view_f32(coeffs), &
                detail)
        call fill(err, code, detail)
    end subroutine values_first_to_coeffs_r32

    subroutine coeffs_to_values_first_r64(coeffs, values, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: values(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_first(view(coeffs), &
                view(values), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_first_r64

    subroutine coeffs_to_values_first_r32(coeffs, values, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: values(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_first_f32(view_f32(coeffs), &
                view_f32(values), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_first_r32

    subroutine barycentric_weights_first_r64(out, err)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_barycentric_weights_first(view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_weights_first_r64

    subroutine barycentric_weights_first_r32(out, err)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_barycentric_weights_first_f32(view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_weights_first_r32

    subroutine barycentric_weights_second_r64(out, err)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_barycentric_weights_second(view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_weights_second_r64

    subroutine barycentric_weights_second_r32(out, err)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_barycentric_weights_second_f32(view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_weights_second_r32

    subroutine barycentric_eval_r64(values, x, y, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(in) :: x
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_eval(view(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_eval_r64

    subroutine barycentric_eval_r32(values, x, y, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(in) :: x
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_eval_f32(view_f32(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_eval_r32

    subroutine barycentric_eval_first_r64(values, x, y, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(in) :: x
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_eval_first(view(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_eval_first_r64

    subroutine barycentric_eval_first_r32(values, x, y, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(in) :: x
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_eval_first_f32(view_f32(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_eval_first_r32

    subroutine derivative_r64(interval, coeffs, out, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_derivative(interval, &
                view(coeffs), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine derivative_r64

    subroutine derivative_r32(interval, coeffs, out, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_derivative_f32(interval, &
                view_f32(coeffs), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine derivative_r32

    subroutine integral_r64(interval, coeffs, out, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_integral(interval, &
                view(coeffs), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine integral_r64

    subroutine integral_r32(interval, coeffs, out, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_integral_f32(interval, &
                view_f32(coeffs), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine integral_r32

    subroutine definite_integral_r64(interval, coeffs, area, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(out) :: area
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        area = 0
        code = c_definite_integral(interval, &
                view(coeffs), &
                area, &
                detail)
        call fill(err, code, detail)
    end subroutine definite_integral_r64

    subroutine definite_integral_r32(interval, coeffs, area, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(out) :: area
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        area = 0
        code = c_definite_integral_f32(interval, &
                view_f32(coeffs), &
                area, &
                detail)
        call fill(err, code, detail)
    end subroutine definite_integral_r32

    subroutine series_add_r64(a, b, out, err)
        real(c_double), intent(in), contiguous, target :: a(:)
        real(c_double), intent(in), contiguous, target :: b(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_add(view(a), &
                view(b), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_add_r64

    subroutine series_add_r32(a, b, out, err)
        real(c_float), intent(in), contiguous, target :: a(:)
        real(c_float), intent(in), contiguous, target :: b(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_add_f32(view_f32(a), &
                view_f32(b), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_add_r32

    subroutine series_multiply_r64(a, b, out, err)
        real(c_double), intent(in), contiguous, target :: a(:)
        real(c_double), intent(in), contiguous, target :: b(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_multiply(view(a), &
                view(b), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_multiply_r64

    subroutine series_multiply_r32(a, b, out, err)
        real(c_float), intent(in), contiguous, target :: a(:)
        real(c_float), intent(in), contiguous, target :: b(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_multiply_f32(view_f32(a), &
                view_f32(b), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_multiply_r32

    subroutine hessenberg_eigenvalues_r64(h, n, re, im, err)
        real(c_double), intent(inout), contiguous, target :: h(:)
        integer, intent(in) :: n
        real(c_double), intent(inout), contiguous, target :: re(:)
        real(c_double), intent(inout), contiguous, target :: im(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_hessenberg_eigenvalues(view(h), &
                int(n, c_size_t), &
                view(re), &
                view(im), &
                detail)
        call fill(err, code, detail)
    end subroutine hessenberg_eigenvalues_r64

    subroutine hessenberg_eigenvalues_r32(h, n, re, im, err)
        real(c_float), intent(inout), contiguous, target :: h(:)
        integer, intent(in) :: n
        real(c_float), intent(inout), contiguous, target :: re(:)
        real(c_float), intent(inout), contiguous, target :: im(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_hessenberg_eigenvalues_f32(view_f32(h), &
                int(n, c_size_t), &
                view_f32(re), &
                view_f32(im), &
                detail)
        call fill(err, code, detail)
    end subroutine hessenberg_eigenvalues_r32

    subroutine roots_r64(interval, coeffs, out, work, count, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        integer, intent(out) :: count
        integer(c_size_t) :: number
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        number = 0
        code = c_roots(interval, &
                view(coeffs), &
                view(out), &
                view(work), &
                number, &
                detail)
        count = int(number)
        call fill(err, code, detail)
    end subroutine roots_r64

    subroutine roots_r32(interval, coeffs, out, work, count, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        integer, intent(out) :: count
        integer(c_size_t) :: number
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        number = 0
        code = c_roots_f32(interval, &
                view_f32(coeffs), &
                view_f32(out), &
                view_f32(work), &
                number, &
                detail)
        count = int(number)
        call fill(err, code, detail)
    end subroutine roots_r32

    subroutine barycentric_derivative_r64(values, x, y, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(in) :: x
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_derivative(view(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_derivative_r64

    subroutine barycentric_derivative_r32(values, x, y, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(in) :: x
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_derivative_f32(view_f32(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_derivative_r32

    subroutine barycentric_derivative_first_r64(values, x, y, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(in) :: x
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_derivative_first(view(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_derivative_first_r64

    subroutine barycentric_derivative_first_r32(values, x, y, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(in) :: x
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_barycentric_derivative_first_f32(view_f32(values), &
                x, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine barycentric_derivative_first_r32

    subroutine series_extrema_r64(interval, coeffs, out, work, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_extrema(interval, &
                view(coeffs), &
                view(out), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_extrema_r64

    subroutine series_extrema_r32(interval, coeffs, out, work, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_extrema_f32(interval, &
                view_f32(coeffs), &
                view_f32(out), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_extrema_r32

    subroutine series_quotient_r64(a, b, coeffs, work, err)
        real(c_double), intent(in), contiguous, target :: a(:)
        real(c_double), intent(in), contiguous, target :: b(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_quotient(view(a), &
                view(b), &
                view(coeffs), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_quotient_r64

    subroutine series_quotient_r32(a, b, coeffs, work, err)
        real(c_float), intent(in), contiguous, target :: a(:)
        real(c_float), intent(in), contiguous, target :: b(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_quotient_f32(view_f32(a), &
                view_f32(b), &
                view_f32(coeffs), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_quotient_r32

    subroutine series_compose_r64(f, g, coeffs, work, err)
        real(c_double), intent(in), contiguous, target :: f(:)
        real(c_double), intent(in), contiguous, target :: g(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_compose(view(f), &
                view(g), &
                view(coeffs), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_compose_r64

    subroutine series_compose_r32(f, g, coeffs, work, err)
        real(c_float), intent(in), contiguous, target :: f(:)
        real(c_float), intent(in), contiguous, target :: g(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_compose_f32(view_f32(f), &
                view_f32(g), &
                view_f32(coeffs), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_compose_r32

    subroutine series_multiply_x_r64(coeffs, out, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_multiply_x(view(coeffs), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_multiply_x_r64

    subroutine series_multiply_x_r32(coeffs, out, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_multiply_x_f32(view_f32(coeffs), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_multiply_x_r32

    subroutine series_from_monomial_r64(a, out, err)
        real(c_double), intent(in), contiguous, target :: a(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_from_monomial(view(a), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_from_monomial_r64

    subroutine series_from_monomial_r32(a, out, err)
        real(c_float), intent(in), contiguous, target :: a(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_from_monomial_f32(view_f32(a), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine series_from_monomial_r32

    subroutine series_to_monomial_r64(coeffs, out, work, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: out(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_to_monomial(view(coeffs), &
                view(out), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_to_monomial_r64

    subroutine series_to_monomial_r32(coeffs, out, work, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: out(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_series_to_monomial_f32(view_f32(coeffs), &
                view_f32(out), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine series_to_monomial_r32

    subroutine derivative_at_r64(interval, coeffs, t, y, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(in) :: t
        real(c_double), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_derivative_at(interval, &
                view(coeffs), &
                t, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine derivative_at_r64

    subroutine derivative_at_r32(interval, coeffs, t, y, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(in) :: t
        real(c_float), intent(out) :: y
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        code = c_derivative_at_f32(interval, &
                view_f32(coeffs), &
                t, &
                y, &
                detail)
        call fill(err, code, detail)
    end subroutine derivative_at_r32

    subroutine derivative_n_r64(interval, coeffs, m, out, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        integer, intent(in) :: m
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_derivative_n(interval, &
                view(coeffs), &
                int(m, c_size_t), &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine derivative_n_r64

    subroutine derivative_n_r32(interval, coeffs, m, out, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        integer, intent(in) :: m
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_derivative_n_f32(interval, &
                view_f32(coeffs), &
                int(m, c_size_t), &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine derivative_n_r32

    subroutine integral_between_r64(interval, coeffs, u, v, area, err)
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(in) :: u
        real(c_double), intent(in) :: v
        real(c_double), intent(out) :: area
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        area = 0
        code = c_integral_between(interval, &
                view(coeffs), &
                u, &
                v, &
                area, &
                detail)
        call fill(err, code, detail)
    end subroutine integral_between_r64

    subroutine integral_between_r32(interval, coeffs, u, v, area, err)
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(in) :: u
        real(c_float), intent(in) :: v
        real(c_float), intent(out) :: area
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        area = 0
        code = c_integral_between_f32(interval, &
                view_f32(coeffs), &
                u, &
                v, &
                area, &
                detail)
        call fill(err, code, detail)
    end subroutine integral_between_r32

    subroutine clenshaw_curtis_weights_r64(out, err)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_clenshaw_curtis_weights(view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine clenshaw_curtis_weights_r64

    subroutine clenshaw_curtis_weights_r32(out, err)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_clenshaw_curtis_weights_f32(view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine clenshaw_curtis_weights_r32

    subroutine fejer_weights_r64(out, err)
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_fejer_weights(view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine fejer_weights_r64

    subroutine fejer_weights_r32(out, err)
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_fejer_weights_f32(view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine fejer_weights_r32

    subroutine from_fn_r64(f, interval, coeffs, work, err)
        procedure(cheb_function) :: f
        type(callback), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back)
        context = c_loc(box)
        code = c_from_fn(trampoline, &
                context, &
                interval, &
                view(coeffs), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine from_fn_r64

    subroutine from_fn_r32(f, interval, coeffs, work, err)
        procedure(cheb_function_f32) :: f
        type(callback_f32), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back_f32)
        context = c_loc(box)
        code = c_from_fn_f32(trampoline, &
                context, &
                interval, &
                view_f32(coeffs), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine from_fn_r32

    subroutine from_fn_adaptive_r64(f, interval, tol, coeffs, work, length, err)
        procedure(cheb_function) :: f
        type(callback), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in) :: tol
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        integer, intent(out) :: length
        integer(c_size_t) :: number
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back)
        context = c_loc(box)
        number = 0
        code = c_from_fn_adaptive(trampoline, &
                context, &
                interval, &
                tol, &
                view(coeffs), &
                view(work), &
                number, &
                detail)
        length = int(number)
        call fill(err, code, detail)
    end subroutine from_fn_adaptive_r64

    subroutine from_fn_adaptive_r32(f, interval, tol, coeffs, work, length, err)
        procedure(cheb_function_f32) :: f
        type(callback_f32), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in) :: tol
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        integer, intent(out) :: length
        integer(c_size_t) :: number
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back_f32)
        context = c_loc(box)
        number = 0
        code = c_from_fn_adaptive_f32(trampoline, &
                context, &
                interval, &
                tol, &
                view_f32(coeffs), &
                view_f32(work), &
                number, &
                detail)
        length = int(number)
        call fill(err, code, detail)
    end subroutine from_fn_adaptive_r32

    subroutine values_to_coeffs_fast_r64(values, coeffs, work, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_to_coeffs_fast(view(values), &
                view(coeffs), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine values_to_coeffs_fast_r64

    subroutine values_to_coeffs_fast_r32(values, coeffs, work, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_to_coeffs_fast_f32(view_f32(values), &
                view_f32(coeffs), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine values_to_coeffs_fast_r32

    subroutine values_first_to_coeffs_fast_r64(values, coeffs, work, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_first_to_coeffs_fast(view(values), &
                view(coeffs), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine values_first_to_coeffs_fast_r64

    subroutine values_first_to_coeffs_fast_r32(values, coeffs, work, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_first_to_coeffs_fast_f32(view_f32(values), &
                view_f32(coeffs), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine values_first_to_coeffs_fast_r32

    subroutine coeffs_to_values_fast_r64(coeffs, values, work, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_fast(view(coeffs), &
                view(values), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_fast_r64

    subroutine coeffs_to_values_fast_r32(coeffs, values, work, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_fast_f32(view_f32(coeffs), &
                view_f32(values), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_fast_r32

    subroutine coeffs_to_values_first_fast_r64(coeffs, values, work, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_first_fast(view(coeffs), &
                view(values), &
                view(work), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_first_fast_r64

    subroutine coeffs_to_values_first_fast_r32(coeffs, values, work, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_first_fast_f32(view_f32(coeffs), &
                view_f32(values), &
                view_f32(work), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_first_fast_r32

    subroutine fast_work_len_r64(n, length, err)
        integer, intent(in) :: n
        integer, intent(out) :: length
        integer(c_size_t) :: number
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        number = 0
        code = c_fast_work_len(int(n, c_size_t), &
                number, &
                detail)
        length = int(number)
        call fill(err, code, detail)
    end subroutine fast_work_len_r64

    subroutine amplitude_phase_r64(re, re_std, im, im_std, out, err)
        real(c_double), intent(in) :: re
        real(c_double), intent(in) :: re_std
        real(c_double), intent(in) :: im
        real(c_double), intent(in) :: im_std
        real(c_double), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_amplitude_phase(re, &
                re_std, &
                im, &
                im_std, &
                view(out), &
                detail)
        call fill(err, code, detail)
    end subroutine amplitude_phase_r64

    subroutine amplitude_phase_r32(re, re_std, im, im_std, out, err)
        real(c_float), intent(in) :: re
        real(c_float), intent(in) :: re_std
        real(c_float), intent(in) :: im
        real(c_float), intent(in) :: im_std
        real(c_float), intent(inout), contiguous, target :: out(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_amplitude_phase_f32(re, &
                re_std, &
                im, &
                im_std, &
                view_f32(out), &
                detail)
        call fill(err, code, detail)
    end subroutine amplitude_phase_r32

    subroutine values_to_coeffs_u_r64(values, std_dev, coeffs, coeffs_std, err)
        real(c_double), intent(in), contiguous, target :: values(:)
        real(c_double), intent(in), contiguous, target :: std_dev(:)
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: coeffs_std(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_to_coeffs_u(view(values), &
                view(std_dev), &
                view(coeffs), &
                view(coeffs_std), &
                detail)
        call fill(err, code, detail)
    end subroutine values_to_coeffs_u_r64

    subroutine values_to_coeffs_u_r32(values, std_dev, coeffs, coeffs_std, err)
        real(c_float), intent(in), contiguous, target :: values(:)
        real(c_float), intent(in), contiguous, target :: std_dev(:)
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: coeffs_std(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_values_to_coeffs_u_f32(view_f32(values), &
                view_f32(std_dev), &
                view_f32(coeffs), &
                view_f32(coeffs_std), &
                detail)
        call fill(err, code, detail)
    end subroutine values_to_coeffs_u_r32

    subroutine coeffs_to_values_u_r64(coeffs, std_dev, values, values_std, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(in), contiguous, target :: std_dev(:)
        real(c_double), intent(inout), contiguous, target :: values(:)
        real(c_double), intent(inout), contiguous, target :: values_std(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_u(view(coeffs), &
                view(std_dev), &
                view(values), &
                view(values_std), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_u_r64

    subroutine coeffs_to_values_u_r32(coeffs, std_dev, values, values_std, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(in), contiguous, target :: std_dev(:)
        real(c_float), intent(inout), contiguous, target :: values(:)
        real(c_float), intent(inout), contiguous, target :: values_std(:)
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        code = c_coeffs_to_values_u_f32(view_f32(coeffs), &
                view_f32(std_dev), &
                view_f32(values), &
                view_f32(values_std), &
                detail)
        call fill(err, code, detail)
    end subroutine coeffs_to_values_u_r32

    subroutine eval_series_u_r64(coeffs, std_dev, x, y, y_std, err)
        real(c_double), intent(in), contiguous, target :: coeffs(:)
        real(c_double), intent(in), contiguous, target :: std_dev(:)
        real(c_double), intent(in) :: x
        real(c_double), intent(out) :: y
        real(c_double), intent(out) :: y_std
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        y_std = 0
        code = c_eval_series_u(view(coeffs), &
                view(std_dev), &
                x, &
                y, &
                y_std, &
                detail)
        call fill(err, code, detail)
    end subroutine eval_series_u_r64

    subroutine eval_series_u_r32(coeffs, std_dev, x, y, y_std, err)
        real(c_float), intent(in), contiguous, target :: coeffs(:)
        real(c_float), intent(in), contiguous, target :: std_dev(:)
        real(c_float), intent(in) :: x
        real(c_float), intent(out) :: y
        real(c_float), intent(out) :: y_std
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        y = 0
        y_std = 0
        code = c_eval_series_u_f32(view_f32(coeffs), &
                view_f32(std_dev), &
                x, &
                y, &
                y_std, &
                detail)
        call fill(err, code, detail)
    end subroutine eval_series_u_r32

    subroutine minimax_work_len_r64(degree, length, err)
        integer, intent(in) :: degree
        integer, intent(out) :: length
        integer(c_size_t) :: number
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        number = 0
        code = c_minimax_work_len(int(degree, c_size_t), &
                number, &
                detail)
        length = int(number)
        call fill(err, code, detail)
    end subroutine minimax_work_len_r64

    subroutine minimax_r64(f, interval, tol, max_iter, coeffs, work, result, err)
        procedure(cheb_function) :: f
        type(callback), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in) :: tol
        integer, intent(in) :: max_iter
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_minimax), intent(out) :: result
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back)
        context = c_loc(box)
        code = c_minimax(trampoline, &
                context, &
                interval, &
                tol, &
                int(max_iter, c_size_t), &
                view(coeffs), &
                view(work), &
                result, &
                detail)
        call fill(err, code, detail)
    end subroutine minimax_r64

    subroutine minimax_r32(f, interval, tol, max_iter, coeffs, work, result, err)
        procedure(cheb_function_f32) :: f
        type(callback_f32), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in) :: tol
        integer, intent(in) :: max_iter
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_minimax_f32), intent(out) :: result
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back_f32)
        context = c_loc(box)
        code = c_minimax_f32(trampoline, &
                context, &
                interval, &
                tol, &
                int(max_iter, c_size_t), &
                view_f32(coeffs), &
                view_f32(work), &
                result, &
                detail)
        call fill(err, code, detail)
    end subroutine minimax_r32

    subroutine minimax_weighted_r64(f, w, interval, tol, max_iter, coeffs, work, result, err)
        procedure(cheb_function) :: f
        type(callback), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        procedure(cheb_function) :: w
        type(callback), target :: box2
        type(c_funptr) :: trampoline2
        type(c_ptr) :: context2
        type(cheb_interval), intent(in) :: interval
        real(c_double), intent(in) :: tol
        integer, intent(in) :: max_iter
        real(c_double), intent(inout), contiguous, target :: coeffs(:)
        real(c_double), intent(inout), contiguous, target :: work(:)
        type(cheb_minimax), intent(out) :: result
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back)
        context = c_loc(box)
        box2%f => w
        trampoline2 = c_funloc(call_back)
        context2 = c_loc(box2)
        code = c_minimax_weighted(trampoline, &
                context, &
                trampoline2, &
                context2, &
                interval, &
                tol, &
                int(max_iter, c_size_t), &
                view(coeffs), &
                view(work), &
                result, &
                detail)
        call fill(err, code, detail)
    end subroutine minimax_weighted_r64

    subroutine minimax_weighted_r32(f, w, interval, tol, max_iter, coeffs, work, result, err)
        procedure(cheb_function_f32) :: f
        type(callback_f32), target :: box
        type(c_funptr) :: trampoline
        type(c_ptr) :: context
        procedure(cheb_function_f32) :: w
        type(callback_f32), target :: box2
        type(c_funptr) :: trampoline2
        type(c_ptr) :: context2
        type(cheb_interval_f32), intent(in) :: interval
        real(c_float), intent(in) :: tol
        integer, intent(in) :: max_iter
        real(c_float), intent(inout), contiguous, target :: coeffs(:)
        real(c_float), intent(inout), contiguous, target :: work(:)
        type(cheb_minimax_f32), intent(out) :: result
        type(cheb_error), intent(out) :: err
        type(c_detail) :: detail
        integer(c_int32_t) :: code
        box%f => f
        trampoline = c_funloc(call_back_f32)
        context = c_loc(box)
        box2%f => w
        trampoline2 = c_funloc(call_back_f32)
        context2 = c_loc(box2)
        code = c_minimax_weighted_f32(trampoline, &
                context, &
                trampoline2, &
                context2, &
                interval, &
                tol, &
                int(max_iter, c_size_t), &
                view_f32(coeffs), &
                view_f32(work), &
                result, &
                detail)
        call fill(err, code, detail)
    end subroutine minimax_weighted_r32
end module ricemath_cheb
