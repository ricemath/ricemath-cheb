! SPDX-License-Identifier: MIT OR Apache-2.0
program example
    use ricemath_cheb
    implicit none
    type(cheb_interval) :: interval
    type(cheb_error) :: err
    real(c_double) :: coeffs(33), work(33), y, area
    integer :: length

    ! Make a series for t*t on the range 0 to 2.
    interval = cheb_interval(0.0_c_double, 2.0_c_double)
    call from_fn_adaptive(square, interval, 1.0e-12_c_double, coeffs, work, length, err)
    if (err%kind /= CHEB_OK) error stop "from_fn_adaptive failed"

    ! Read the curve at 1.5 and find the area under it.
    call eval_series_on(interval, coeffs(1:length), 1.5_c_double, y, err)
    if (err%kind /= CHEB_OK) error stop "eval_series_on failed"
    call definite_integral(interval, coeffs(1:length), area, err)
    if (err%kind /= CHEB_OK) error stop "definite_integral failed"
    print "(a,f0.6)", "p(1.5) = ", y
    print "(a,f0.6)", "area = ", area

    ! A tolerance of 2 is not allowed. The program reads the error and goes on.
    call from_fn_adaptive(square, interval, 2.0_c_double, coeffs, work, length, err)
    if (err%kind /= CHEB_OK) then
        print "(a)", "error " // cheb_error_kind_name(err%kind) // " in " // trim(err%field) // ": " // trim(err%reason)
    end if

contains

    function square(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = t * t
    end function
end program example
