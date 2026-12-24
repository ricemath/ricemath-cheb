! SPDX-License-Identifier: MIT OR Apache-2.0
! Given each routine of the C header, when called from Fortran with the fixture cases, then the status,
! the result bits and the error field equal those of the C library's Rust core.
! RICEMATH_CHEB_RESULTS names the file of the fixture_results program, RICEMATH_CHEB_SAMPLES its
! --matlab-samples file (values of the test functions).
module replay_support
    use, intrinsic :: iso_fortran_env, only: int64, error_unit
    use ricemath_cheb
    implicit none

    integer, parameter :: LINE_LENGTH = 1000000, MAX_SAMPLES = 200000
    character(len=8), parameter :: TEST_NAMES(0:8) = [character(len=8) :: &
        "const3", "line", "poly5", "exp", "runge", "nearpole", "abs", "osc", "nan"]
    integer :: sample_count = 0, sample_index = 0
    integer :: sample_single(MAX_SAMPLES), sample_function(MAX_SAMPLES)
    integer(int64) :: sample_t(MAX_SAMPLES), sample_y(MAX_SAMPLES)

contains

    function bits(x) result(b)
        real(c_double), intent(in) :: x
        integer(int64) :: b
        b = transfer(x, b)
    end function

    function lookup(single, t) result(y)
        integer, intent(in) :: single
        real(c_double), intent(in) :: t
        real(c_double) :: y
        integer :: i
        do i = 1, sample_count
            if (sample_t(i) == bits(t) .and. sample_function(i) == sample_index .and. sample_single(i) == single) then
                y = transfer(sample_y(i), y)
                return
            end if
        end do
        error stop "replay: a callback point has no sample"
    end function

    function sampled(t) result(y)
        real(c_double), intent(in) :: t
        real(c_double) :: y
        y = lookup(0, t)
    end function

    function sampled_f32(t) result(y)
        real(c_float), intent(in) :: t
        real(c_float) :: y
        y = real(lookup(1, real(t, c_double)), c_float)
    end function

    subroutine read_samples(path)
        character(len=*), intent(in) :: path
        integer :: unit, status, single, id
        integer(int64) :: t, y
        open (newunit=unit, file=path, status="old", action="read")
        do
            read (unit, *, iostat=status) single, id, t, y
            if (status /= 0) exit
            exit
        end do
        rewind (unit)
        do
            call read_sample(unit, status)
            if (status /= 0) exit
        end do
        close (unit)
    end subroutine

    subroutine read_sample(unit, status)
        integer, intent(in) :: unit
        integer, intent(out) :: status
        character(len=80) :: line
        integer :: first, second
        read (unit, "(a)", iostat=status) line
        if (status /= 0) return
        if (sample_count == MAX_SAMPLES) error stop "replay: too many samples"
        sample_count = sample_count + 1
        read (line(1:1), *) sample_single(sample_count)
        first = 3
        second = first + index(line(first:), " ") - 1
        read (line(first:second), *) sample_function(sample_count)
        read (line(second + 1:second + 16), "(z16)") sample_t(sample_count)
        read (line(second + 18:second + 33), "(z16)") sample_y(sample_count)
    end subroutine

    ! Split a comma list of 16-digit hexadecimal f64 bit patterns.
    subroutine decode(text, values)
        character(len=*), intent(in) :: text
        real(c_double), allocatable, intent(out) :: values(:)
        integer(int64) :: b
        integer :: i, n
        n = 0
        if (len(text) >= 16) n = (len(text) + 1) / 17
        allocate (values(n))
        do i = 1, n
            read (text(17 * i - 16:17 * i - 1), "(z16)") b
            values(i) = transfer(b, values(i))
        end do
    end subroutine

    ! Call one routine in f64. out receives the result list on success.
    subroutine run64(name, a, out, err)
        character(len=*), intent(in) :: name
        real(c_double), intent(in), target :: a(:)
        real(c_double), allocatable, intent(out) :: out(:)
        type(cheb_error), intent(out) :: err
        type(cheb_interval) :: iv
        real(c_double), allocatable :: work(:), second(:), h(:)
        real(c_double) :: y
        integer :: n, m, d, count
        procedure(cheb_function), pointer :: cb
        cb => sampled
        include "calls.inc"
    end subroutine

    ! The same calls in f32: arguments and results are converted at the boundary.
    subroutine run32(name, wide, result, err)
        character(len=*), intent(in) :: name
        real(c_double), intent(in) :: wide(:)
        real(c_double), allocatable, intent(out) :: result(:)
        type(cheb_error), intent(out) :: err
        type(cheb_interval_f32) :: iv
        real(c_float), allocatable :: a(:), out(:), work(:), second(:), h(:)
        real(c_float) :: y
        integer :: n, m, d, count
        allocate (a(size(wide)))
        a = real(wide, c_float)
        call calls32(name, a, out, err, iv, work, second, h, y, n, m, d, count)
        allocate (result(0))
        if (allocated(out)) result = real(out, c_double)
    end subroutine

    subroutine calls32(name, a, out, err, iv, work, second, h, y, n, m, d, count)
        character(len=*), intent(in) :: name
        real(c_float), intent(in), target :: a(:)
        real(c_float), allocatable, intent(out) :: out(:)
        type(cheb_error), intent(out) :: err
        type(cheb_interval_f32), intent(inout) :: iv
        real(c_float), allocatable, intent(inout) :: work(:), second(:), h(:)
        real(c_float), intent(inout) :: y
        integer, intent(inout) :: n, m, d, count
        procedure(cheb_function_f32), pointer :: cb
        cb => sampled_f32
        include "calls.inc"
    end subroutine

end module replay_support

program replay
    use replay_support
    implicit none
    character(len=4096) :: results_path, samples_path
    character(len=LINE_LENGTH), allocatable :: line
    integer :: unit, status, length, rows, expected, failures, i, start(9), stop_(9), pass
    integer :: expected_total
    real(c_double), allocatable :: args(:), want(:), got(:)
    type(cheb_error) :: err
    character(len=:), allocatable :: name, field
    integer :: want_status

    call get_environment_variable("RICEMATH_CHEB_RESULTS", results_path, status=status)
    if (status /= 0) then
        print "(a)", "replay: SKIPPED, RICEMATH_CHEB_RESULTS is not set"
        stop
    end if
    call get_environment_variable("RICEMATH_CHEB_SAMPLES", samples_path, status=status)
    if (status /= 0) error stop "replay: RICEMATH_CHEB_SAMPLES is not set"
    call read_samples(trim(samples_path))

    allocate (line)
    rows = 0
    expected = -1
    expected_total = 0
    failures = 0
    ! Pass 1 reads the main results file. Pass 2 reads the --uncertainty-cases file (fast
    ! transforms, amplitude_phase), when RICEMATH_CHEB_UNCERTAINTY names it.
    do pass = 1, 2
    if (pass == 2) then
        call get_environment_variable("RICEMATH_CHEB_UNCERTAINTY", results_path, status=status)
        if (status /= 0) exit
        expected_total = expected_total + expected
        expected = -1
    end if
    open (newunit=unit, file=trim(results_path), status="old", action="read")
    do
        read (unit, "(a)", iostat=status, advance="no", size=length) line
        if (status > 0 .or. is_iostat_end(status)) exit
        if (.not. is_iostat_eor(status)) error stop "replay: a line is too long"
        if (line(1:4) == "END ") then
            read (line(5:length), *) expected
            cycle
        end if
        ! Columns: R, kind, routine, case, test function, arguments, status, results, field.
        start(1) = 1
        do i = 1, 8
            stop_(i) = start(i) + index(line(start(i):length), achar(9)) - 2
            start(i + 1) = stop_(i) + 2
        end do
        stop_(9) = length
        rows = rows + 1
        name = line(start(3):stop_(3))
        ! The _u routines (value with standard deviation) have no Fortran form yet: count, skip.
        if (len(name) > 2) then
            if (name(len(name) - 1:) == "_u") cycle
        end if
        call decode(line(start(6):stop_(6)), args)
        read (line(start(7):stop_(7)), *) want_status
        call decode(line(start(8):stop_(8)), want)
        field = line(start(9):stop_(9))
        if (field == "-") field = ""
        do i = 0, 8
            if (line(start(5):stop_(5)) == TEST_NAMES(i)) sample_index = i
        end do
        if (line(start(2):stop_(2)) == "f32") then
            call run32(name, args, got, err)
        else
            call run64(name, args, got, err)
        end if
        if (.not. same()) then
            failures = failures + 1
            if (failures <= 10) write (error_unit, "(a,1x,a,1x,a,a,i0,a,i0,1x,a)") line(start(2):stop_(2)), name, &
                line(start(4):stop_(4)), ": status ", err%kind, " want ", want_status, trim(err%field)
        end if
    end do
    close (unit)
    end do
    expected_total = expected_total + expected
    print "(a,i0,a,i0,a)", "replay: ", rows, " cases, ", failures, " differences"
    if (rows /= expected_total) error stop "replay: the case count differs from END"
    if (failures /= 0) error stop "replay: differences"

contains

    logical function same()
        integer :: k
        same = err%kind == want_status
        if (.not. same) return
        if (want_status /= 0) then
            same = trim(err%field) == field
            return
        end if
        same = size(got) == size(want)
        if (.not. same) return
        do k = 1, size(got)
            if (bits(got(k)) /= bits(want(k))) same = .false.
        end do
    end function
end program replay
