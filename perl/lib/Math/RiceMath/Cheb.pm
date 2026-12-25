package Math::RiceMath::Cheb;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = 'v0.1.2';
our @EXPORT_OK;
use Symbol qw(qualify_to_ref);
use Math::RiceMath::Cheb::FFI;
my @functions = (
    [ qw(series_add rm_cheb_series_add),                     [qw(a:s b:s out:m)],               0 ],
    [ qw(series_multiply rm_cheb_series_multiply),           [qw(a:s b:s out:m)],               0 ],
    [ qw(series_multiply_x rm_cheb_series_multiply_x),       [qw(coeffs:s out:m)],              0 ],
    [ qw(series_from_monomial rm_cheb_series_from_monomial), [qw(a:s out:m)],                   0 ],
    [ qw(series_to_monomial rm_cheb_series_to_monomial),     [qw(coeffs:s out:m work:m)],       0 ],
    [ qw(derivative rm_cheb_derivative),                     [qw(interval:i coeffs:s out:m)],   0 ],
    [ qw(integral rm_cheb_integral),                         [qw(interval:i coeffs:s out:m)],   0 ],
    [ qw(definite_integral rm_cheb_definite_integral),       [qw(interval:i coeffs:s)],         1 ],
    [ qw(derivative_at rm_cheb_derivative_at),               [qw(interval:i coeffs:s t:v)],     1 ],
    [ qw(derivative_n rm_cheb_derivative_n),         [qw(interval:i coeffs:s m:n out:m)],       0 ],
    [ qw(integral_between rm_cheb_integral_between), [qw(interval:i coeffs:s u:v v:v)],         1 ],
    [ qw(clenshaw_curtis_weights rm_cheb_clenshaw_curtis_weights), [qw(out:m)],                 0 ],
    [ qw(fejer_weights rm_cheb_fejer_weights),                     [qw(out:m)],                 0 ],
    [ qw(eval_series rm_cheb_eval_series),                         [qw(coeffs:s x:v)],          1 ],
    [ qw(eval_series_on rm_cheb_eval_series_on),                 [qw(interval:i coeffs:s t:v)], 1 ],
    [ qw(hessenberg_eigenvalues rm_cheb_hessenberg_eigenvalues), [qw(h:m n:n re:m im:m)],       0 ],
    [ qw(chebyshev_points_first rm_cheb_chebyshev_points_first), [qw(out:m)],                   0 ],
    [ qw(chebyshev_points_second rm_cheb_chebyshev_points_second),       [qw(out:m)],           0 ],
    [ qw(barycentric_weights_second rm_cheb_barycentric_weights_second), [qw(out:m)],           0 ],
    [ qw(barycentric_weights_first rm_cheb_barycentric_weights_first),   [qw(out:m)],           0 ],
    [ qw(barycentric_eval rm_cheb_barycentric_eval),                     [qw(values:s x:v)],    1 ],
    [ qw(barycentric_eval_first rm_cheb_barycentric_eval_first),         [qw(values:s x:v)],    1 ],
    [ qw(barycentric_derivative rm_cheb_barycentric_derivative),         [qw(values:s x:v)],    1 ],
    [   qw(barycentric_derivative_first rm_cheb_barycentric_derivative_first), [qw(values:s x:v)],
        1
    ],
    [ qw(roots rm_cheb_roots),                       [qw(interval:i coeffs:s out:m work:m)], 2 ],
    [ qw(series_extrema rm_cheb_series_extrema),     [qw(interval:i coeffs:s work:m)],       4 ],
    [ qw(values_to_coeffs rm_cheb_values_to_coeffs), [qw(values:s coeffs:m)],                0 ],
    [ qw(coeffs_to_values rm_cheb_coeffs_to_values), [qw(coeffs:s values:m)],                0 ],
    [   qw(values_to_coeffs_u rm_cheb_values_to_coeffs_u),
        [qw(values:s std_dev:s coeffs:m coeffs_std:m)],
        0
    ],
    [   qw(coeffs_to_values_u rm_cheb_coeffs_to_values_u),
        [qw(coeffs:s std_dev:s values:m values_std:m)],
        0
    ],
    [ qw(eval_series_u rm_cheb_eval_series_u),     [qw(coeffs:s std_dev:s x:v)],            3 ],
    [ qw(amplitude_phase rm_cheb_amplitude_phase), [qw(re:v re_std:v im:v im_std:v out:m)], 0 ],
    [ qw(values_first_to_coeffs rm_cheb_values_first_to_coeffs), [qw(values:s coeffs:m)],   0 ],
    [ qw(coeffs_to_values_first rm_cheb_coeffs_to_values_first), [qw(coeffs:s values:m)],   0 ],
    [   qw(from_fn_adaptive rm_cheb_from_fn_adaptive), [qw(f:c interval:i tol:v coeffs:m work:m)],
        2
    ],
    [ qw(values_to_coeffs_fast rm_cheb_values_to_coeffs_fast), [qw(values:s coeffs:m work:m)], 0 ],
    [   qw(values_first_to_coeffs_fast rm_cheb_values_first_to_coeffs_fast),
        [qw(values:s coeffs:m work:m)], 0
    ],
    [ qw(coeffs_to_values_fast rm_cheb_coeffs_to_values_fast), [qw(coeffs:s values:m work:m)], 0 ],
    [   qw(coeffs_to_values_first_fast rm_cheb_coeffs_to_values_first_fast),
        [qw(coeffs:s values:m work:m)], 0
    ],
    [ qw(from_fn rm_cheb_from_fn),                 [qw(f:c interval:i coeffs:m work:m)],    0 ],
    [ qw(series_quotient rm_cheb_series_quotient), [qw(a:s b:s coeffs:m work:m)],           0 ],
    [ qw(series_compose rm_cheb_series_compose),   [qw(f:s g:s coeffs:m work:m)],           0 ],
    [ qw(amplitude_phase rm_cheb_amplitude_phase), [qw(re:v re_std:v im:v im_std:v out:m)], 0 ],
);

for my $row (@functions) {
    my ( $name, $c_name, $args, $scalar ) = @{$row};
    for my $single ( 0, 1 ) {
        my $suffix = $single ? q{_f32} : q{};
        push @EXPORT_OK, $name . $suffix;
        *{ qualify_to_ref( $name . $suffix, __PACKAGE__ ) }
            = Math::RiceMath::Cheb::FFI::binding( $c_name . $suffix, $args, $single, $scalar );
    }
}

for my $single ( 0, 1 ) {
    my $suffix = $single ? q{_f32} : q{};
    for my $row ( [ q{minimax}, 0 ], [ q{minimax_weighted}, 1 ] ) {
        my ( $name, $weighted ) = @{$row};
        push @EXPORT_OK, $name . $suffix;
        *{ qualify_to_ref( $name . $suffix, __PACKAGE__ ) }
            = Math::RiceMath::Cheb::FFI::minimax_binding( q{rm_cheb_} . $name . $suffix,
            $single, $weighted );
    }
}
push @EXPORT_OK, q{minimax_work_len};
*{ qualify_to_ref( q{minimax_work_len}, __PACKAGE__ ) }
    = Math::RiceMath::Cheb::FFI::work_len_binding();

1;

__END__

=head1 NAME

Math::RiceMath::Cheb - Chebyshev points, series, calculus, interpolation and roots

=head1 VERSION

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Cheb qw(from_fn eval_series_on definite_integral);

    my @coeffs = (0) x 5;
    my @work = (0) x 5;
    my $interval = [0, 2];
    from_fn(sub { return $_[0] * $_[0] }, $interval, \@coeffs, \@work);
    printf "value: %.6f\n", eval_series_on($interval, \@coeffs, 1.5);
    printf "integral: %.6f\n", definite_integral($interval, \@coeffs);

This prints C<value: 2.250000> and C<integral: 2.666667> on separate lines.

=head1 DESCRIPTION

This module calculates Chebyshev points, series and interpolation values. It builds series from functions and finds derivatives, integrals and roots. It also calculates series algebra, extrema and Hessenberg eigenvalues. It calls the verified Rust core through the C shared library C<ricemath-cheb-capi> with L<FFI::Platypus>. Get a prebuilt library from L<https://github.com/ricemath/ricemath-cheb/releases>. Set C<RICEMATH_CHEB_LIB> to select its full path.

=head1 INSTALLATION

Run C<cpanm Math::RiceMath::Cheb>. It installs the C library through L<Alien::RiceMath>. To use another build, set C<RICEMATH_CHEB_LIB> to the full path of the shared library, or put the prebuilt C<ricemath-cheb-capi> library from L<https://github.com/ricemath/ricemath-cheb/releases> in a system library directory. Use Perl 5.20 or later and FFI::Platypus 2.00 or later. In a checkout, the loader can use the library under C<target/release>. See L<https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/perl.md> for the local build steps.

=head1 EXPORTS

Nothing is exported by default. All functions below are in C<@EXPORT_OK>. Request names with C<use Math::RiceMath::Cheb qw(eval_series eval_series_f32);>.

=head1 FUNCTIONS

=over 4

=item chebyshev_points_first / chebyshev_points_first_f32 / chebyshev_points_second / chebyshev_points_second_f32 / values_to_coeffs / values_to_coeffs_f32 / coeffs_to_values / coeffs_to_values_f32 / values_first_to_coeffs / values_first_to_coeffs_f32 / coeffs_to_values_first / coeffs_to_values_first_f32

=item eval_series / eval_series_f32 / eval_series_on / eval_series_on_f32 / barycentric_weights_second / barycentric_weights_second_f32 / barycentric_weights_first / barycentric_weights_first_f32 / barycentric_eval / barycentric_eval_f32 / barycentric_eval_first / barycentric_eval_first_f32

=item barycentric_derivative / barycentric_derivative_f32 / barycentric_derivative_first / barycentric_derivative_first_f32 / from_fn / from_fn_f32 / from_fn_adaptive / from_fn_adaptive_f32 / derivative / derivative_f32 / integral / integral_f32

=item definite_integral / definite_integral_f32 / derivative_at / derivative_at_f32 / derivative_n / derivative_n_f32 / integral_between / integral_between_f32 / clenshaw_curtis_weights / clenshaw_curtis_weights_f32 / fejer_weights / fejer_weights_f32

=item series_add / series_add_f32 / series_multiply / series_multiply_f32 / series_multiply_x / series_multiply_x_f32 / series_from_monomial / series_from_monomial_f32 / series_to_monomial / series_to_monomial_f32 / series_quotient / series_quotient_f32

=item series_compose / series_compose_f32 / hessenberg_eigenvalues / hessenberg_eigenvalues_f32 / roots / roots_f32 / series_extrema / series_extrema_f32

=item values_to_coeffs_fast / values_to_coeffs_fast_f32 / values_first_to_coeffs_fast / values_first_to_coeffs_fast_f32 / coeffs_to_values_fast / coeffs_to_values_fast_f32 / coeffs_to_values_first_fast / coeffs_to_values_first_fast_f32 / amplitude_phase / amplitude_phase_f32

=item values_to_coeffs_u / values_to_coeffs_u_f32 / coeffs_to_values_u / coeffs_to_values_u_f32 / eval_series_u / eval_series_u_f32

=item minimax_work_len / minimax / minimax_f32 / minimax_weighted / minimax_weighted_f32

=back

Array arguments are references to plain Perl arrays, such as C<\@coeffs>. Create output and work arrays at the required length before each call. The binding copies writable arrays back on success. It does not size them. Do not share writable arrays between calls in progress. An interval is C<[a, b]> with finite ends, C<a E<lt> b>, and a positive half-width. Points and samples use rising point order. Series entries are Chebyshev coefficients. The unit interval is C<[-1, 1]>. The length limit is 4097. The order limit is 256. The examples are pieces of a program. Import the function before use. Each C<_f32> form has the same arguments, domains, result type and errors as its base form. It rounds numeric inputs and callback results to C<float>. All functions can throw C<LibraryNotFound> if the shared library is missing. A wrong argument count throws a text error. See L</ERRORS> for error classes.

=head2 chebyshev_points_first

Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function. C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097. Result: nothing (C<undef>): the function fills the array that you give it. The points on the unit interval, from -1 up to 1. The ends are not included. Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>. Example: C<< my @out = (0) x 3; chebyshev_points_first( \@out ); >>.

=head2 chebyshev_points_first_f32

Use L</chebyshev_points_first> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 chebyshev_points_second

Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function. C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097. Result: nothing (C<undef>): the function fills the array that you give it. The points on the unit interval, from -1 up to 1. The ends are included. Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>. Example: C<< my @out = (0) x 3; chebyshev_points_second( \@out ); >>.

=head2 chebyshev_points_second_f32

Use L</chebyshev_points_second> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 values_to_coeffs

Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points. C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. It must have the same length as C<values>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the series, in C<coeffs>. Errors: C<values> is empty or longer than 4097, a value is not finite, or C<coeffs> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @coeffs = (0) x 3; values_to_coeffs( [ 1, 2, 4 ], \@coeffs ); >>.

=head2 values_to_coeffs_f32

Use L</values_to_coeffs> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 coeffs_to_values

Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<values> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The values at the second-kind points, in C<values>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<values> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @values = (0) x 3; coeffs_to_values( [ 2.5, 1.5, 1 ], \@values ); >>.

=head2 coeffs_to_values_f32

Use L</coeffs_to_values> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 values_to_coeffs_u

Turns n readings with standard deviations into the numbers of their series, with a standard deviation for each number. C<values> (array reference of numbers): readings at the second-kind points. Length 1 to 4097. Each must be finite. C<std_dev> (array reference of numbers): the standard deviation of each reading, or one number for all. Each must be finite and not negative. C<coeffs> (array reference of numbers): an empty list to fill, with the same length as C<values>. C<coeffs_std> (array reference of numbers): an empty list to fill, with the same length as C<values>. Result: nothing (C<undef>): the function fills the two arrays that you give it. The series in C<coeffs> and its standard deviations in C<coeffs_std>. Errors: an input is empty, too long or not finite, a standard deviation is not valid, or an output has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @c = (0) x 3; my @s = (0) x 3; values_to_coeffs_u( [ 1, 2, 4 ], [0], \@c, \@s ); >>.

=head2 values_to_coeffs_u_f32

Use L</values_to_coeffs_u> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 coeffs_to_values_u

Turns the numbers of a series, with standard deviations, back into readings at the second-kind points, with a standard deviation for each reading. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<std_dev> (array reference of numbers): the standard deviation of each coefficient, or one number for all. Each must be finite and not negative. C<values> (array reference of numbers): an empty list to fill, with the same length as C<coeffs>. C<values_std> (array reference of numbers): an empty list to fill, with the same length as C<coeffs>. Result: nothing (C<undef>): the function fills the two arrays that you give it. The readings in C<values> and their standard deviations in C<values_std>. Errors: an input is empty, too long or not finite, a standard deviation is not valid, or an output has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @v = (0) x 3; my @s = (0) x 3; coeffs_to_values_u( [ 2.5, 1.5, 1 ], [0], \@v, \@s ); >>.

=head2 coeffs_to_values_u_f32

Use L</coeffs_to_values_u> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 eval_series_u

Tells you the value of a series, and its standard deviation, at one point on the range -1 to 1. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<std_dev> (array reference of numbers): the standard deviation of each coefficient, or one number for all. Each must be finite and not negative. C<x> (number): the point. It must be finite. Result: a list of two numbers. The value of the series at C<x>, and its standard deviation. Errors: C<coeffs> is empty or too long, a number is not finite, or a standard deviation is not valid. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my ( $v, $s ) = eval_series_u( [ 1, 2 ], [0], 0 ); >>.

=head2 eval_series_u_f32

Use L</eval_series_u> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 amplitude_phase

Gives the amplitude and the phase of a complex number whose real and imaginary parts have standard deviations. C<re>, C<re_std>, C<im>, C<im_std> (numbers): the real part and its standard deviation, the imaginary part and its standard deviation. All must be finite, and the deviations must not be negative. C<out> (array reference of numbers): an empty list of 4 numbers to fill. Result: nothing (C<undef>): the function fills C<out> with the amplitude, its standard deviation, the phase in radians and its standard deviation. Errors: an input is not finite, a deviation is negative, or the amplitude is not larger than the combined deviation. Classes: C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 4; amplitude_phase( 3, 0, 4, 0, \@out ); >>.

=head2 amplitude_phase_f32

Use L</amplitude_phase> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 values_first_to_coeffs

Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points. C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. It must have the same length as C<values>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the series, in C<coeffs>. Errors: C<values> is empty or longer than 4097, a value is not finite, or C<coeffs> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @coeffs = (0) x 3; values_first_to_coeffs( [ 1, 2, 4 ], \@coeffs ); >>.

=head2 values_first_to_coeffs_f32

Use L</values_first_to_coeffs> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 coeffs_to_values_first

Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<values> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The values at the first-kind points, in C<values>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<values> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @values = (0) x 3; coeffs_to_values_first( [ 2.5, 1.5, 1 ], \@values ); >>.

=head2 coeffs_to_values_first_f32

Use L</coeffs_to_values_first> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 eval_series

Tells you the value of a series at one point, when the series lives on the range -1 to 1. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<x> (number): the point. It must be finite. The result is accurate for -1 to 1. Result: a number. The value of the series at C<x>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $v = eval_series( [ 1.5, 2, 0.5 ], 0.5 ); >>.

=head2 eval_series_f32

Use L</eval_series> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 eval_series_on

Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<t> (number): the point, in the units of the interval. It must be finite. The result is accurate from C<a> to C<b>. Result: a number. The value of the series at C<t>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<t> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $v = eval_series_on( [ 0, 2 ], [ 1.5, 2, 0.5 ], 1.5 ); >>.

=head2 eval_series_on_f32

Use L</eval_series_on> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 barycentric_weights_second

Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples. C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097. Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each point. Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>. Example: C<< my @out = (0) x 3; barycentric_weights_second( \@out ); >>.

=head2 barycentric_weights_second_f32

Use L</barycentric_weights_second> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 barycentric_weights_first

Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples. C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097. Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each point. Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>. Example: C<< my @out = (0) x 3; barycentric_weights_first( \@out ); >>.

=head2 barycentric_weights_first_f32

Use L</barycentric_weights_first> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 barycentric_eval

Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points. C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read. It must be finite. The result is accurate for -1 to 1. Result: a number. The value at C<x>. If C<x> is one of the points, you get that exact reading. Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $v = barycentric_eval( [ 1, 2, 4 ], 0.5 ); >>.

=head2 barycentric_eval_f32

Use L</barycentric_eval> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 barycentric_eval_first

Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points. C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read. It must be finite. The result is accurate for -1 to 1. Result: a number. The value at C<x>. If C<x> is one of the points, you get that exact reading. Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $v = barycentric_eval_first( [ 1, 2, 4 ], 0.5 ); >>.

=head2 barycentric_eval_first_f32

Use L</barycentric_eval_first> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 barycentric_derivative

Tells you the slope of a curve at one point, from readings at the second-kind points. Use it when you have samples and you want the slope, with no series. C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read, on the unit interval. It must be finite. Result: a number. The slope at C<x>, for each unit step of the unit coordinate. Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $v = barycentric_derivative( [ 1, 2, 4 ], 0.5 ); >>.

=head2 barycentric_derivative_f32

Use L</barycentric_derivative> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 barycentric_derivative_first

Tells you the slope of a curve at one point, from readings at the first-kind points. Use it when you have samples and you want the slope, with no series. C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read, on the unit interval. It must be finite. Result: a number. The slope at C<x>, for each unit step of the unit coordinate. Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $v = barycentric_derivative_first( [ 1, 2, 4 ], 0.5 ); >>.

=head2 barycentric_derivative_first_f32

Use L</barycentric_derivative_first> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 from_fn

Builds a series from a function that you can call. Use it when you know how many terms you want. C<f> (code reference): your function. It must return a finite number at each point of the interval. C<interval> (array reference C<[a, b]>): the range to cover. C<coeffs> (array reference of numbers): an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. C<work> (array reference of numbers): a work slice with length at least n. Result: nothing (C<undef>): the function fills the array that you give it. The n coefficients of the series, in C<coeffs>. Errors: C<coeffs> is empty or longer than 4097, C<work> is shorter than n, or C<f> returns a number that is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>. Example: C<< my @coeffs = (0) x 3; my @work   = (0) x 3; from_fn( sub { return $_[0] * $_[0] }, [ 0, 2 ], \@coeffs, \@work ); >>.

=head2 from_fn_f32

Use L</from_fn> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 from_fn_adaptive

Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs. C<f> (code reference): your function. It must return a finite number at each point of the interval. C<interval> (array reference C<[a, b]>): the range to cover. C<tol> (number): the error that you accept, a number above 0 and below 1. C<coeffs> (array reference of numbers): an empty list to fill. Its length must be at least 33. C<work> (array reference of numbers): a work slice. It must hold the largest size that fits in C<coeffs>. The sizes are 17, 33, 65, and so on, up to 4097. Result: an integer. The number of terms that it kept. The coefficients are in the start of C<coeffs>. Errors: C<tol> is not finite or not between 0 and 1, C<coeffs> or C<work> is too short, C<f> returns a number that is not finite, or no size is enough for the tolerance. Classes: C<InvalidInput>, C<SliceTooShort>, C<NoConvergence>. Example: C<< my @coeffs = (0) x 33; my @work   = (0) x 33; my $n = from_fn_adaptive( sub { return $_[0] * $_[0] }, [ 0, 2 ], 1e-9, \@coeffs, \@work ); >>.

=head2 minimax_work_len

Gives the length of the C<work> array that L</minimax> needs. C<degree> (integer): the degree of the polynomial, 0 to 50. Result: an integer, C<7 * (degree + 2) + 2>. Errors: the degree is above 50. Class: C<TooLarge>. Example: C<< my $n = minimax_work_len(2); >> gives 30.

=head2 minimax

Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method). C<f> (code reference): your function. It must return a finite number. C<interval> (array reference C<[a, b]>): the range. C<tol> (number): stop when the largest error is within this fraction of the levelled error; above 0. C<max_iter> (integer): the most exchange steps, 1 or more. C<coeffs> (array reference): C<degree + 1> numbers to fill. They are Chebyshev coefficients on the interval. C<work> (array reference): C<minimax_work_len(degree)> numbers or more. Result: a hash reference with C<levelled_error>, C<max_error>, C<iterations> and C<status> (0 converged, 1 rounding limit). Errors: a bad interval or tolerance, a short array, a degree above 50, C<f> returns a number that is not finite, or no convergence. Classes: C<InvalidInput>, C<SliceTooShort>, C<TooLarge>, C<NoConvergence>. Example: C<< my @c = (0) x 4; my @w = (0) x minimax_work_len(3); my $r = minimax( sub { return exp $_[0] }, [ -1, 1 ], 1e-8, 60, \@c, \@w ); >>.

=head2 minimax_f32

Use L</minimax> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 minimax_weighted

Like L</minimax>, but it minimises the largest value of C<w(t) * (p(t) - f(t))>. C<w> (code reference) comes after C<f> and must return a finite number above 0. Example: C<< my $r = minimax_weighted( sub { exp $_[0] }, sub { exp( -$_[0] ) }, [ 0, 1 ], 1e-8, 60, \@c, \@w ); >>. Errors and classes are those of L</minimax>.

=head2 minimax_weighted_f32

Use L</minimax_weighted> with this name. Numbers use C<float>.

=head2 from_fn_adaptive_f32

Use L</from_fn_adaptive> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 derivative

Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the slope series, in C<out>. The last one is zero. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<out> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 3; derivative( [ 0, 2 ], [ 1.5, 2, 0.5 ], \@out ); >>.

=head2 derivative_f32

Use L</derivative> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 integral

Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. Its length must be one more than the length of C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the area series, in C<out>. The area at the left end is zero. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<out> has the wrong length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 4; integral( [ 0, 2 ], [ 1.5, 2, 0.5 ], \@out ); >>.

=head2 integral_f32

Use L</integral> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 definite_integral

Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. Result: a number. The area, in the units of the curve times the units of the interval. Errors: C<coeffs> is empty or longer than 4097, or a coefficient is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $area = definite_integral( [ 0, 2 ], [ 1.5, 2, 0.5 ] ); >>.

=head2 definite_integral_f32

Use L</definite_integral> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 derivative_at

Tells you the slope of a series at one point of your interval. Use it when you want one slope, not a series. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<t> (number): the point, in the units of the interval. It must be finite. Result: a number. The slope at C<t>, in the units of the curve per unit of the interval. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<t> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $slope = derivative_at( [ 0, 2 ], [ 1.5, 2, 0.5 ], 1.5 ); >>.

=head2 derivative_at_f32

Use L</derivative_at> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 derivative_n

Gives you the series of the m-th slope of a curve. Use it when you want the slope of the slope, or higher. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<m> (integer): how many times to take the slope. It must not be negative. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the m-th slope series, in C<out>. If C<m> is not below the length of C<coeffs>, all of them are zero. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, C<m> is negative, or C<out> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 3; derivative_n( [ 0, 2 ], [ 1.5, 2, 0.5 ], 2, \@out ); >>.

=head2 derivative_n_f32

Use L</derivative_n> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 integral_between

Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the interval. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<u> (number): the start point, in the units of the interval. It must be finite. C<v> (number): the end point, in the same units. It must be finite. Result: a number. The area from C<u> to C<v>, in the units of the curve times the units of the interval. It is negative when C<v> is below C<u>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<u> or C<v> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my $area = integral_between( [ 0, 2 ], [ 1.5, 2, 0.5 ], 0, 1 ); >>.

=head2 integral_between_f32

Use L</integral_between> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 clenshaw_curtis_weights

Gives you the weights of an area rule for n second-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1. C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097. Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each second-kind point. They have no unit. Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>. Example: C<< my @out = (0) x 3; clenshaw_curtis_weights( \@out ); >>.

=head2 clenshaw_curtis_weights_f32

Use L</clenshaw_curtis_weights> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 fejer_weights

Gives you the weights of an area rule for n first-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1. C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097. Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each first-kind point. They have no unit. Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>. Example: C<< my @out = (0) x 3; fejer_weights( \@out ); >>.

=head2 fejer_weights_f32

Use L</fejer_weights> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_add

Adds two series. Use it when you add two curves that live on the same interval. C<a> (array reference of numbers): the first series. Length 1 to 4097. Each must be finite. C<b> (array reference of numbers): the second series, with the same rules. The lengths may differ. C<out> (array reference of numbers): an empty list to fill. Its length must equal the longer of the two. Result: nothing (C<undef>): the function fills the array that you give it. The sum series, in C<out>. Errors: C<a> or C<b> is empty, longer than 4097, or holds a number that is not finite, or C<out> has the wrong length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 3; series_add( [ 1, 2 ], [ 0.5, 0.5, 0.25 ], \@out ); >>.

=head2 series_add_f32

Use L</series_add> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_multiply

Multiplies two series. Use it when you multiply two curves that live on the same interval. C<a> (array reference of numbers): the first series. Length 1 to 4097. Each must be finite. C<b> (array reference of numbers): the second series, with the same rules. C<out> (array reference of numbers): an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost. Result: nothing (C<undef>): the function fills the array that you give it. The product series, in C<out>. Terms that do not fit in C<out> are dropped. Errors: C<a> or C<b> is empty, longer than 4097, or holds a number that is not finite, or C<out> has length 0 or above 4097. Classes: C<EmptySlice>, C<EmptySlice>, C<TooLarge>, C<InvalidInput>. Example: C<< my @out = (0) x 3; series_multiply( [ 1, 1 ], [ 1, 1 ], \@out ); >>.

=head2 series_multiply_f32

Use L</series_multiply> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_multiply_x

Multiplies a series by the plain variable x. Use it to build a curve step by step. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. Its length must be one more than the length of C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of x times the series, in C<out>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<out> has the wrong length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 3; series_multiply_x( [ 1, 2 ], \@out ); >>.

=head2 series_multiply_x_f32

Use L</series_multiply_x> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_from_monomial

Turns a list of powers of x into a Chebyshev series. Use it when your curve comes as a plain polynomial. C<a> (array reference of numbers): the coefficients of 1, x, x squared, and so on. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<a>. Result: nothing (C<undef>): the function fills the array that you give it. The Chebyshev coefficients, in C<out>. Errors: C<a> is empty or longer than 4097, a number is not finite, or C<out> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>. Example: C<< my @out = (0) x 3; series_from_monomial( [ 1, 2, 3 ], \@out ); >>.

=head2 series_from_monomial_f32

Use L</series_from_monomial> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_to_monomial

Turns a Chebyshev series into a list of powers of x. Use it when you need a plain polynomial. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. C<work> (array reference of numbers): a work slice with at least 2 times n entries, where n is the length of C<coeffs>. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of 1, x, x squared, and so on, in C<out>. Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, C<out> has a different length, or C<work> is too short. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>. Example: C<< my @out  = (0) x 3; my @work = (0) x 6; series_to_monomial( [ 2.5, 2, 1.5 ], \@out, \@work ); >>.

=head2 series_to_monomial_f32

Use L</series_to_monomial> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_quotient

Divides one series by another. Use it when you divide two curves on the interval from -1 to 1. C<a> (array reference of numbers): the top series. C<b> (array reference of numbers): the bottom series. It must not be zero anywhere on the interval. Length 1 to 4097, each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. Its length n is the number of terms of the answer. C<work> (array reference of numbers): a work slice with at least 2 times n entries. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the quotient, in C<coeffs>. Errors: C<a>, C<b> or C<coeffs> is empty, longer than 4097, or holds a number that is not finite, C<work> is too short, or C<b> is zero or gives a quotient that is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>. Example: C<< my @coeffs = (0) x 4; my @work   = (0) x 8; series_quotient( [1], [ 2, 0.5 ], \@coeffs, \@work ); >>.

=head2 series_quotient_f32

Use L</series_quotient> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_compose

Puts one series inside another. Use it to get f of g of x. C<f> (array reference of numbers): the outer series. C<g> (array reference of numbers): the inner series. Its values must stay between -1 and 1. Length 1 to 4097, each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. Its length n is the number of terms of the answer. C<work> (array reference of numbers): a work slice with at least 2 times n entries. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of f of g, in C<coeffs>. Errors: C<f>, C<g> or C<coeffs> is empty, longer than 4097, or holds a number that is not finite, C<work> is too short, or C<g> leaves the range -1 to 1. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>. Example: C<< my @coeffs = (0) x 2; my @work   = (0) x 4; series_compose( [ 1, 1 ], [ 0.5, 0.25 ], \@coeffs, \@work ); >>.

=head2 series_compose_f32

Use L</series_compose> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 hessenberg_eigenvalues

Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table. C<h> (array reference of numbers): the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. C<n> (integer): the size, from 1 to 256. C<re> (array reference of numbers): an empty list of length n for the real parts. C<im> (array reference of numbers): an empty list of length n for the imaginary parts. Result: nothing (C<undef>): the function fills the array that you give it. The eigenvalues, as real parts in C<re> and imaginary parts in C<im>. Errors: C<n> is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps. Classes: C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<NoConvergence>. Example: C<< my @h  = ( 2, 1, 1, 2 ); my @re = (0) x 2; my @im = (0) x 2; hessenberg_eigenvalues( \@h, 2, \@re, \@im ); >>.

=head2 hessenberg_eigenvalues_f32

Use L</hessenberg_eigenvalues> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 roots

Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. C<out> (array reference of numbers): an empty list to fill. It must hold at least d entries, where d is the degree. C<work> (array reference of numbers): a work slice with at least d times d plus 2 times d entries. Result: an integer. The number of real roots found. The roots are in the start of C<out>, in rising order, in the units of the interval. Errors: C<coeffs> has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, C<out> or C<work> is too short, or the eigenvalue step does not finish. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>, C<NoConvergence>. Example: C<< my @out  = (0); my @work = (0) x 3; my $n = roots( [ -1, 1 ], [ 0.25, 1 ], \@out, \@work ); >>.

=head2 roots_f32

Use L</roots> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 series_extrema

Finds the lowest and the highest value of a curve on its interval. Use it when you want to know the range of a curve. C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Each must be finite. The degree must be at most 256. C<work> (array reference of numbers): a work slice with at least n plus d times d plus 2 times d entries, where n is the length of C<coeffs> and d is the degree. Result: an array reference with 4 numbers. Four numbers: the place of the lowest value, the lowest value, the place of the highest value, and the highest value. When values tie, the smallest place wins. Errors: C<coeffs> has a number that is not finite, is empty, or is longer than 4097. It also fails when the degree is above 256, C<work> is too short, or the eigenvalue step does not finish. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>, C<NoConvergence>. Example: C<< my @work = (0) x 12; my $ext = series_extrema( [ 0, 2 ], [ 1.5, 0, 0.5 ], \@work ); >>.

=head2 series_extrema_f32

Use L</series_extrema> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 values_to_coeffs_fast

Turns n readings of a function into the n numbers of its series, with a fast cosine transform. Use it for long lists. It does the work of C<values_to_coeffs>. C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 16777216. Each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. It must have the same length as C<values>. C<work> (array reference of numbers): a work slice with at least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the series, in C<coeffs>. Errors: C<values> is empty or longer than 16777216, a value is not finite, C<coeffs> has a different length, or C<work> is too short. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>. Example: C<< my @coeffs = (0) x 3; my @work = (0) x 76; values_to_coeffs_fast( [ 1, 0, 1 ], \@coeffs, \@work ); >>.

=head2 values_to_coeffs_fast_f32

Use L</values_to_coeffs_fast> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 values_first_to_coeffs_fast

Turns n readings of a function into the n numbers of its series, with a fast cosine transform. The readings come from the first-kind points. It does the work of C<values_first_to_coeffs>. C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 16777216. Each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. It must have the same length as C<values>. C<work> (array reference of numbers): a work slice with at least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the series, in C<coeffs>. Errors: C<values> is empty or longer than 16777216, a value is not finite, C<coeffs> has a different length, or C<work> is too short. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>. Example: C<< my @coeffs = (0) x 3; my @work = (0) x 76; values_first_to_coeffs_fast( [ 1, 0, 1 ], \@coeffs, \@work ); >>.

=head2 values_first_to_coeffs_fast_f32

Use L</values_first_to_coeffs_fast> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 coeffs_to_values_fast

Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of C<coeffs_to_values>. C<coeffs> (array reference of numbers): the series. Length 1 to 16777216. Each must be finite. C<values> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. C<work> (array reference of numbers): a work slice with at least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. Result: nothing (C<undef>): the function fills the array that you give it. The readings at the second-kind points, in C<values>. Errors: C<coeffs> is empty or longer than 16777216, a value is not finite, C<values> has a different length, or C<work> is too short. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>. Example: C<< my @values = (0) x 3; my @work = (0) x 76; coeffs_to_values_fast( [ 0.5, 0, 0.5 ], \@values, \@work ); >>.

=head2 coeffs_to_values_fast_f32

Use L</coeffs_to_values_fast> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 coeffs_to_values_first_fast

Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of C<coeffs_to_values_first>. C<coeffs> (array reference of numbers): the series. Length 1 to 16777216. Each must be finite. C<values> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. C<work> (array reference of numbers): a work slice with at least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. Result: nothing (C<undef>): the function fills the array that you give it. The readings at the first-kind points, in C<values>. Errors: C<coeffs> is empty or longer than 16777216, a value is not finite, C<values> has a different length, or C<work> is too short. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>. Example: C<< my @values = (0) x 3; my @work = (0) x 76; coeffs_to_values_first_fast( [ 0.5, 0, 0.5 ], \@values, \@work ); >>.

=head2 coeffs_to_values_first_fast_f32

Use L</coeffs_to_values_first_fast> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head2 amplitude_phase

Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number. Use it when you read a wave and want its amplitude and phase. C<re> (number): the real part, finite. C<re_std> (number): its standard deviation, finite, zero or more. C<im> (number): the imaginary part, finite. C<im_std> (number): its standard deviation, finite, zero or more. C<out> (array reference of numbers): an empty list of 4 entries to fill. Result: nothing (C<undef>): the function fills the array that you give it. The amplitude, its standard deviation, the phase in radians, and its standard deviation, in C<out>. Errors: a part is not finite, a standard deviation is negative or not finite, C<out> does not hold 4 entries, or the amplitude is not larger than its noise. Classes: C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>. Example: C<< my @out = (0) x 4; amplitude_phase( 3, 0, 4, 0, \@out ); >>.

=head2 amplitude_phase_f32

Use L</amplitude_phase> with this name. Its call, example, domains, result and errors apply. Numbers use C<float>.

=head1 ERRORS

A nonzero C status throws an object derived from L<Math::RiceMath::Cheb::Error>. Catch it with C<eval>. Save C<$@> at once. Use C<ref> and C<isa> to check its class. The class names below have the prefix C<Math::RiceMath::Cheb::Error::>. C<InvalidInput> (kind 1): A number is not finite or is outside its domain. An interval can also be invalid. C<TooLarge> (kind 2): A length, degree or order is above its limit. C<LengthMismatch> (kind 3): Array lengths do not match the required lengths. C<SliceTooShort> (kind 4): An output or work array is too short. C<EmptySlice> (kind 5): A required array is empty. C<NoConvergence> (kind 6): An adaptive approximation or eigenvalue method did not finish. C<NullPointer> (kind 7): C received a null pointer with a positive length. C<Panic> (kind 8): C caught a Rust panic. C<UnknownError> (kind 9): C returned an unknown error. C<LibraryNotFound>: The loader did not find the shared library. No C call took place. Set C<RICEMATH_CHEB_LIB> to the full path of the library file. C<Ok> (kind 0): The error module defines this subclass for the success kind. Success does not throw it.

All subclasses inherit the base accessors: C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, C<position>, C<expected>, C<found>, C<index>, C<expected_value>, C<found_value> and C<message>. C<field> keeps the Rust core name, such as C<coeffs>. C<position> is the zero-based C argument position, or -1 when absent. A detail number that C did not set is C<undef>. String conversion gives C<message>. C<LibraryNotFound> has a message; its C detail fields are unset. The base method C<throw> takes named fields and throws an object of its class. C<from_detail> builds an object from a C detail record and a kind name.

A callback exception is caught before it crosses C. The binding throws the same string or object again after the call. Callbacks can call other library routines. Each call has its own buffers and detail record. A wrong Perl argument count throws a text error before the C call.

=head1 NUMBER TYPES AND ACCURACY

The base forms convert Perl numbers to C<double>. The C<_f32> forms round numbers and callback results to C<float>. Arrays hold plain Perl numbers. Counts and orders, such as C<m> and C<n>, are integers passed as C<size_t>. There is no separate exact-integer or string arithmetic interface. Numeric strings use Perl and FFI numeric conversion, as do other numeric scalars. The binding does not promise arbitrary precision integer or decimal results. For equal input bits and callback values, results equal the Rust core bits. Tests replay core results in both precisions. They compare result bits, status codes and error details. Accuracy follows the Rust core tolerances. Evaluation accuracy applies on the series interval. Changing from powers of x to a long Chebyshev series can lose accuracy. Roots have no guarantee for a double root.

=head1 SEE ALSO

L<Math::RiceMath::Cheb::Error>, L<Math::RiceMath::Cheb::FFI>, L<Math::RiceMath>, L<FFI::Platypus>, L<https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-cheb/issues>. Read the module page at L<https://metacpan.org/pod/Math::RiceMath::Cheb>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. This software is licensed under MIT OR Apache-2.0. See the LICENSE file in the distribution and L<https://justanyone.com>.

=cut
