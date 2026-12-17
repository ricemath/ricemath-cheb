! SPDX-License-Identifier: MIT OR Apache-2.0
! Given input that the C library rejects, when a routine is called, then the caller gets an error and the
! program goes on.
program errors
    use ricemath_cheb
    implicit none
    type(cheb_error) :: err
    real(c_double) :: y, none(0), one(1), out(2), coeffs(33), work(33)
    real(c_float) :: yf, nonef(0)
    integer :: length

    call eval_series(none, 0.0_c_double, y, err)
    call check(err%kind == CHEB_EMPTY_SLICE .or. err%kind == CHEB_INVALID_INPUT, "empty series")
    call eval_series(nonef, 0.0_c_float, yf, err)
    call check(err%kind /= CHEB_OK, "empty f32 series")
    one = 1
    call derivative(cheb_interval(1, 0), one, out(1:1), err)
    call check(err%kind == CHEB_INVALID_INPUT .and. err%position == 1, "bad interval")
    call check(err%field /= "" .and. err%reason /= "", "error text")
    call series_add(one, one, out, err)
    call check(err%kind == CHEB_LENGTH_MISMATCH, "wrong output length")
    call from_fn_adaptive(identity, cheb_interval(), 2.0_c_double, coeffs, work, length, err)
    call check(err%kind == CHEB_INVALID_INPUT .and. length == 0, "bad tolerance")
    call hessenberg_eigenvalues(one, -1, out(1:1), out(2:2), err)
    call check(err%kind /= CHEB_OK, "negative size")
    call check(cheb_error_kind_name(CHEB_EMPTY_SLICE) == "empty_slice", "kind name")
    call check(len(cheb_version()) > 0, "version")

    call from_fn_adaptive(identity, cheb_interval(), 1.0e-12_c_double, coeffs, work, length, err)
    call check(err%kind == CHEB_OK .and. length == 2, "a good call after the errors")
    print "(a)", "errors: ok"

contains

    function identity(t) result(value)
        real(c_double), intent(in) :: t
        real(c_double) :: value
        value = t
    end function

    subroutine check(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what
        if (ok) return
        print "(a,a,a,i0)", "errors: FAILED: ", what, ", kind ", err%kind
        error stop 1
    end subroutine
end program errors
