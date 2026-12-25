! SPDX-License-Identifier: MIT OR Apache-2.0
! Given the reference rows of tests/data/remez.tsv (named by RICEMATH_CHEB_REMEZ), when minimax fits them,
! then the errors and coefficients agree within the tolerance of tests/remez.rs. One invalid input is tested.
program minimax_test
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use ricemath_cheb
    implicit none
    type(cheb_error) :: err
    type(cheb_minimax) :: res
    character(len=2048) :: path, line
    character(len=64) :: kind_text, a_text, b_text
    real(c_double) :: a, b, e_ref, slack, coeffs(60), work(400), want(60)
    integer :: unit, ios, n, rows, k, length, power, status_len
    character(len=1024) :: list

    call get_environment_variable("RICEMATH_CHEB_REMEZ", path, status=status_len)
    if (status_len /= 0) then
        print "(a)", "minimax: skipped"
        stop
    end if
    open (newunit=unit, file=trim(path), status="old", action="read")
    rows = 0
    do
        read (unit, "(a)", iostat=ios) line
        if (ios /= 0) exit
        if (line(1:1) == "#") cycle
        call split(line, kind_text, a_text, b_text, n, e_ref, list)
        a = bound(a_text)
        b = bound(b_text)
        power = n + 1
        call minimax_work_len(n, length, err)
        call check(err%kind == CHEB_OK, "work length")
        coeffs = 0
        work = 0
        select case (trim(kind_text))
        case ("exp")
            call minimax(f_exp, cheb_interval(a, b), 1.0e-8_c_double, 60, coeffs(1:n + 1), work(1:length), res, err)
        case ("sin")
            call minimax(f_sin, cheb_interval(a, b), 1.0e-8_c_double, 60, coeffs(1:n + 1), work(1:length), res, err)
        case ("abs")
            call minimax(f_abs, cheb_interval(a, b), 1.0e-8_c_double, 60, coeffs(1:n + 1), work(1:length), res, err)
        case ("monomial")
            call minimax(f_pow, cheb_interval(a, b), 1.0e-8_c_double, 60, coeffs(1:n + 1), work(1:length), res, err)
        case ("exp_rel")
            call minimax_weighted(f_exp, w_exp, cheb_interval(a, b), 1.0e-8_c_double, 60, coeffs(1:n + 1), &
                                  work(1:length), res, err)
        case default
            call check(.false., "unknown row")
        end select
        call check(err%kind == CHEB_OK, "fit")
        slack = 1.0e-8_c_double * e_ref + 5.0e-14_c_double
        call check(res%levelled_error <= e_ref + slack .and. res%max_error >= e_ref - slack, "bounds")
        call check(abs(res%levelled_error - e_ref) <= 2.0e-8_c_double * e_ref + 5.0e-14_c_double, "levelled error")
        want = 0
        call numbers(list, want, k)
        do length = 1, k
            call check(abs(coeffs(length) - want(length)) <= 1.0e-7_c_double * e_ref + 5.0e-14_c_double, "coefficient")
        end do
        rows = rows + 1
    end do
    close (unit)
    call check(rows == 29, "29 rows")

    call minimax_work_len(51, length, err)
    call check(err%kind == CHEB_TOO_LARGE, "degree above 50")
    call minimax(f_nan, cheb_interval(-1.0_c_double, 1.0_c_double), 1.0e-8_c_double, 60, coeffs(1:3), work(1:30), res, err)
    call check(err%kind == CHEB_INVALID_INPUT, "NaN from f")
    print "(a)", "minimax: ok"

contains

    function f_exp(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = exp(t)
    end function
    function w_exp(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = exp(-t)
    end function
    function f_sin(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = sin(t)
    end function
    function f_abs(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = abs(t)
    end function
    function f_pow(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = t**power
    end function
    function f_nan(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = ieee_value(t, ieee_quiet_nan)
    end function

    function bound(text) result(v)
        character(len=*), intent(in) :: text
        real(c_double) :: v
        select case (trim(text))
        case ("pi")
            v = acos(-1.0_c_double)
        case ("pi/2")
            v = acos(-1.0_c_double) / 2
        case default
            read (text, *) v
        end select
    end function

    subroutine split(text, kind_text, a_text, b_text, degree, e, rest)
        character(len=*), intent(in) :: text
        character(len=*), intent(out) :: kind_text, a_text, b_text, rest
        integer, intent(out) :: degree
        real(c_double), intent(out) :: e
        character(len=64) :: d_text, e_text
        integer :: i, j, field
        character(len=64) :: parts(6)
        parts = ""
        field = 1
        i = 1
        do j = 1, len_trim(text) + 1
            if (j > len_trim(text) .or. text(j:j) == achar(9)) then
                if (field <= 5) parts(field) = text(i:j - 1)
                if (field == 6) exit
                field = field + 1
                i = j + 1
                if (field == 6) then
                    rest = text(i:len_trim(text))
                    exit
                end if
            end if
        end do
        kind_text = parts(1)
        a_text = parts(2)
        b_text = parts(3)
        d_text = parts(4)
        e_text = parts(5)
        read (d_text, *) degree
        read (e_text, *) e
    end subroutine

    subroutine numbers(text, out, count)
        character(len=*), intent(in) :: text
        real(c_double), intent(inout) :: out(:)
        integer, intent(out) :: count
        integer :: i, start
        count = 0
        start = 1
        do i = 1, len_trim(text) + 1
            if (i > len_trim(text) .or. text(i:i) == ",") then
                if (i > start) then
                    count = count + 1
                    read (text(start:i - 1), *) out(count)
                end if
                start = i + 1
            end if
        end do
    end subroutine

    subroutine check(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what
        if (ok) return
        print "(a,a,i0)", "minimax: FAILED: ", what, err%kind
        error stop 1
    end subroutine
end program minimax_test
