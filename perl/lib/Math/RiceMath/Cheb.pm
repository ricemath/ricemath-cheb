package Math::RiceMath::Cheb;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = 'v0.1.1';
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
    [ qw(values_first_to_coeffs rm_cheb_values_first_to_coeffs), [qw(values:s coeffs:m)],    0 ],
    [ qw(coeffs_to_values_first rm_cheb_coeffs_to_values_first), [qw(coeffs:s values:m)],    0 ],
    [   qw(from_fn_adaptive rm_cheb_from_fn_adaptive), [qw(f:c interval:i tol:v coeffs:m work:m)],
        2
    ],
    [ qw(from_fn rm_cheb_from_fn),                 [qw(f:c interval:i coeffs:m work:m)], 0 ],
    [ qw(series_quotient rm_cheb_series_quotient), [qw(a:s b:s coeffs:m work:m)],        0 ],
    [ qw(series_compose rm_cheb_series_compose),   [qw(f:s g:s coeffs:m work:m)],        0 ],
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

1;

__END__

=head1 NAME

Math::RiceMath::Cheb - Chebyshev points, series, calculus, interpolation and roots

=head1 VERSION

Version v0.1.1.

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

Install the prebuilt C<ricemath-cheb-capi> shared library from L<https://github.com/ricemath/ricemath-cheb/releases>. Put it in a system library directory, or set C<RICEMATH_CHEB_LIB> to its full path. Then install the Perl module:

    cpanm Math::RiceMath::Cheb

Use Perl 5.20 or later and FFI::Platypus 2.00 or later. In a checkout, the loader can use the library under C<target/release>. See L<https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/perl.md> for the local build steps.

=head1 EXPORTS

Nothing is exported by default. Request names from C<@EXPORT_OK>:

    use Math::RiceMath::Cheb qw(eval_series eval_series_f32);

All functions below are in C<@EXPORT_OK>.

=head1 FUNCTIONS

=over 4

=item chebyshev_points_first / chebyshev_points_first_f32 / chebyshev_points_second / chebyshev_points_second_f32 / values_to_coeffs / values_to_coeffs_f32 / coeffs_to_values / coeffs_to_values_f32 / values_first_to_coeffs / values_first_to_coeffs_f32 / coeffs_to_values_first / coeffs_to_values_first_f32

=item eval_series / eval_series_f32 / eval_series_on / eval_series_on_f32 / barycentric_weights_second / barycentric_weights_second_f32 / barycentric_weights_first / barycentric_weights_first_f32 / barycentric_eval / barycentric_eval_f32 / barycentric_eval_first / barycentric_eval_first_f32

=item barycentric_derivative / barycentric_derivative_f32 / barycentric_derivative_first / barycentric_derivative_first_f32 / from_fn / from_fn_f32 / from_fn_adaptive / from_fn_adaptive_f32 / derivative / derivative_f32 / integral / integral_f32

=item definite_integral / definite_integral_f32 / derivative_at / derivative_at_f32 / derivative_n / derivative_n_f32 / integral_between / integral_between_f32 / clenshaw_curtis_weights / clenshaw_curtis_weights_f32 / fejer_weights / fejer_weights_f32

=item series_add / series_add_f32 / series_multiply / series_multiply_f32 / series_multiply_x / series_multiply_x_f32 / series_from_monomial / series_from_monomial_f32 / series_to_monomial / series_to_monomial_f32 / series_quotient / series_quotient_f32

=item series_compose / series_compose_f32 / hessenberg_eigenvalues / hessenberg_eigenvalues_f32 / roots / roots_f32 / series_extrema / series_extrema_f32

=back

Array arguments are references to plain Perl arrays, such as C<\@coeffs>.
Create output and work arrays at the required length before each call.
The binding copies writable arrays back on success. It does not size them.
Do not share writable arrays between calls in progress.
An interval is C<[a, b]> with finite ends, C<a E<lt> b>, and a positive half-width.
Points and samples use rising point order. Series entries are Chebyshev coefficients.
The unit interval is C<[-1, 1]>. The length limit is 4097. The order limit is 256.

The examples are pieces of a program. Import the function before use.
Each C<_f32> form has the same arguments, domains, result type and errors as its
base form. It rounds numeric inputs and callback results to C<float>.
All functions can throw C<LibraryNotFound> if the shared library is missing.
A wrong argument count throws a text error. See L</ERRORS> for error classes.

=head2 chebyshev_points_first

Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

    chebyshev_points_first(\@out);

C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.
Result: nothing (C<undef>): the function fills the array that you give it. The points on the unit interval, from -1 up to 1. The ends are not included.
Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>.

    my @out = (0) x 3; chebyshev_points_first( \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 chebyshev_points_first_f32

Single precision of L</chebyshev_points_first>. Use the call and example above with C<chebyshev_points_first_f32> in place of C<chebyshev_points_first>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 chebyshev_points_second

Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

    chebyshev_points_second(\@out);

C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.
Result: nothing (C<undef>): the function fills the array that you give it. The points on the unit interval, from -1 up to 1. The ends are included.
Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>.

    my @out = (0) x 3; chebyshev_points_second( \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 chebyshev_points_second_f32

Single precision of L</chebyshev_points_second>. Use the call and example above with C<chebyshev_points_second_f32> in place of C<chebyshev_points_second>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 values_to_coeffs

Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

    values_to_coeffs(\@values, \@coeffs);

C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. It must have the same length as C<values>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the series, in C<coeffs>.
Errors: C<values> is empty or longer than 4097, a value is not finite, or C<coeffs> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @coeffs = (0) x 3; values_to_coeffs( [ 1, 2, 4 ], \@coeffs ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;

=head2 values_to_coeffs_f32

Single precision of L</values_to_coeffs>. Use the call and example above with C<values_to_coeffs_f32> in place of C<values_to_coeffs>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 coeffs_to_values

Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

    coeffs_to_values(\@coeffs, \@values);

C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<values> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The values at the second-kind points, in C<values>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<values> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @values = (0) x 3; coeffs_to_values( [ 2.5, 1.5, 1 ], \@values ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @values;

=head2 coeffs_to_values_f32

Single precision of L</coeffs_to_values>. Use the call and example above with C<coeffs_to_values_f32> in place of C<coeffs_to_values>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 values_first_to_coeffs

Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

    values_first_to_coeffs(\@values, \@coeffs);

C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. It must have the same length as C<values>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the series, in C<coeffs>.
Errors: C<values> is empty or longer than 4097, a value is not finite, or C<coeffs> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @coeffs = (0) x 3; values_first_to_coeffs( [ 1, 2, 4 ], \@coeffs ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;

=head2 values_first_to_coeffs_f32

Single precision of L</values_first_to_coeffs>. Use the call and example above with C<values_first_to_coeffs_f32> in place of C<values_first_to_coeffs>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 coeffs_to_values_first

Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

    coeffs_to_values_first(\@coeffs, \@values);

C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<values> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The values at the first-kind points, in C<values>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<values> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @values = (0) x 3; coeffs_to_values_first( [ 2.5, 1.5, 1 ], \@values ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @values;

=head2 coeffs_to_values_first_f32

Single precision of L</coeffs_to_values_first>. Use the call and example above with C<coeffs_to_values_first_f32> in place of C<coeffs_to_values_first>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 eval_series

Tells you the value of a series at one point, when the series lives on the range -1 to 1.

    my $value = eval_series(\@coeffs, $x);

C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<x> (number): the point. It must be finite. The result is accurate for -1 to 1.
Result: a number. The value of the series at C<x>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $v = eval_series( [ 1.5, 2, 0.5 ], 0.5 ); printf "%.6f\n", $v;

=head2 eval_series_f32

Single precision of L</eval_series>. Use the call and example above with C<eval_series_f32> in place of C<eval_series>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 eval_series_on

Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

    my $value = eval_series_on($interval, \@coeffs, $t);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<t> (number): the point, in the units of the interval. It must be finite. The result is accurate from C<a> to C<b>.
Result: a number. The value of the series at C<t>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<t> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $v = eval_series_on( [ 0, 2 ], [ 1.5, 2, 0.5 ], 1.5 ); printf "%.6f\n", $v;

=head2 eval_series_on_f32

Single precision of L</eval_series_on>. Use the call and example above with C<eval_series_on_f32> in place of C<eval_series_on>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 barycentric_weights_second

Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

    barycentric_weights_second(\@out);

C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.
Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each point.
Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>.

    my @out = (0) x 3; barycentric_weights_second( \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 barycentric_weights_second_f32

Single precision of L</barycentric_weights_second>. Use the call and example above with C<barycentric_weights_second_f32> in place of C<barycentric_weights_second>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 barycentric_weights_first

Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

    barycentric_weights_first(\@out);

C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.
Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each point.
Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>.

    my @out = (0) x 3; barycentric_weights_first( \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 barycentric_weights_first_f32

Single precision of L</barycentric_weights_first>. Use the call and example above with C<barycentric_weights_first_f32> in place of C<barycentric_weights_first>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 barycentric_eval

Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

    my $value = barycentric_eval(\@values, $x);

C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read. It must be finite. The result is accurate for -1 to 1.
Result: a number. The value at C<x>. If C<x> is one of the points, you get that exact reading.
Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $v = barycentric_eval( [ 1, 2, 4 ], 0.5 ); printf "%.6f\n", $v;

=head2 barycentric_eval_f32

Single precision of L</barycentric_eval>. Use the call and example above with C<barycentric_eval_f32> in place of C<barycentric_eval>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 barycentric_eval_first

Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

    my $value = barycentric_eval_first(\@values, $x);

C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read. It must be finite. The result is accurate for -1 to 1.
Result: a number. The value at C<x>. If C<x> is one of the points, you get that exact reading.
Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $v = barycentric_eval_first( [ 1, 2, 4 ], 0.5 ); printf "%.6f\n", $v;

=head2 barycentric_eval_first_f32

Single precision of L</barycentric_eval_first>. Use the call and example above with C<barycentric_eval_first_f32> in place of C<barycentric_eval_first>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 barycentric_derivative

Tells you the slope of a curve at one point, from readings at the second-kind points. Use it when you have samples and you want the slope, with no series.

    my $value = barycentric_derivative(\@values, $x);

C<values> (array reference of numbers): readings at the second-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read, on the unit interval. It must be finite.
Result: a number. The slope at C<x>, for each unit step of the unit coordinate.
Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $v = barycentric_derivative( [ 1, 2, 4 ], 0.5 ); printf "%.6f\n", $v;

=head2 barycentric_derivative_f32

Single precision of L</barycentric_derivative>. Use the call and example above with C<barycentric_derivative_f32> in place of C<barycentric_derivative>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 barycentric_derivative_first

Tells you the slope of a curve at one point, from readings at the first-kind points. Use it when you have samples and you want the slope, with no series.

    my $value = barycentric_derivative_first(\@values, $x);

C<values> (array reference of numbers): readings at the first-kind points, in rising order. Length 1 to 4097. Each must be finite. C<x> (number): the point to read, on the unit interval. It must be finite.
Result: a number. The slope at C<x>, for each unit step of the unit coordinate.
Errors: C<values> is empty or longer than 4097, a value is not finite, or C<x> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $v = barycentric_derivative_first( [ 1, 2, 4 ], 0.5 ); printf "%.6f\n", $v;

=head2 barycentric_derivative_first_f32

Single precision of L</barycentric_derivative_first>. Use the call and example above with C<barycentric_derivative_first_f32> in place of C<barycentric_derivative_first>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 from_fn

Builds a series from a function that you can call. Use it when you know how many terms you want.

    from_fn($f, $interval, \@coeffs, \@work);

C<f> (code reference): your function. It must return a finite number at each point of the interval. C<interval> (array reference C<[a, b]>): the range to cover. C<coeffs> (array reference of numbers): an empty list to fill. Its length n is the number of terms. Allowed: 1 to 4097. C<work> (array reference of numbers): a work slice with length at least n.
Result: nothing (C<undef>): the function fills the array that you give it. The n coefficients of the series, in C<coeffs>.
Errors: C<coeffs> is empty or longer than 4097, C<work> is shorter than n, or C<f> returns a number that is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>.

    my @coeffs = (0) x 3; my @work   = (0) x 3; from_fn( sub { return $_[0] * $_[0] }, [ 0, 2 ], \@coeffs, \@work ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;

=head2 from_fn_f32

Single precision of L</from_fn>. Use the call and example above with C<from_fn_f32> in place of C<from_fn>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 from_fn_adaptive

Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.

    my $count = from_fn_adaptive($f, $interval, $tol, \@coeffs, \@work);

C<f> (code reference): your function. It must return a finite number at each point of the interval. C<interval> (array reference C<[a, b]>): the range to cover. C<tol> (number): the error that you accept, a number above 0 and below 1. C<coeffs> (array reference of numbers): an empty list to fill. Its length must be at least 33. C<work> (array reference of numbers): a work slice. It must hold the largest size that fits in C<coeffs>. The sizes are 17, 33, 65, and so on, up to 4097.
Result: an integer. The number of terms that it kept. The coefficients are in the start of C<coeffs>.
Errors: C<tol> is not finite or not between 0 and 1, C<coeffs> or C<work> is too short, C<f> returns a number that is not finite, or no size is enough for the tolerance. Classes: C<InvalidInput>, C<SliceTooShort>, C<NoConvergence>.

    my @coeffs = (0) x 33; my @work   = (0) x 33; my $n = from_fn_adaptive( sub { return $_[0] * $_[0] }, [ 0, 2 ], 1e-9, \@coeffs, \@work ); printf "%d [%s]\n", $n, join ' ', map { sprintf '%.6f', $_ } @coeffs[ 0 .. $n - 1 ];

=head2 from_fn_adaptive_f32

Single precision of L</from_fn_adaptive>. Use the call and example above with C<from_fn_adaptive_f32> in place of C<from_fn_adaptive>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 derivative

Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

    derivative($interval, \@coeffs, \@out);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the slope series, in C<out>. The last one is zero.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<out> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @out = (0) x 3; derivative( [ 0, 2 ], [ 1.5, 2, 0.5 ], \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 derivative_f32

Single precision of L</derivative>. Use the call and example above with C<derivative_f32> in place of C<derivative>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 integral

Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

    integral($interval, \@coeffs, \@out);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. Its length must be one more than the length of C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the area series, in C<out>. The area at the left end is zero.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<out> has the wrong length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @out = (0) x 4; integral( [ 0, 2 ], [ 1.5, 2, 0.5 ], \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 integral_f32

Single precision of L</integral>. Use the call and example above with C<integral_f32> in place of C<integral>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 definite_integral

Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

    my $value = definite_integral($interval, \@coeffs);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite.
Result: a number. The area, in the units of the curve times the units of the interval.
Errors: C<coeffs> is empty or longer than 4097, or a coefficient is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $area = definite_integral( [ 0, 2 ], [ 1.5, 2, 0.5 ] ); printf "%.6f\n", $area;

=head2 definite_integral_f32

Single precision of L</definite_integral>. Use the call and example above with C<definite_integral_f32> in place of C<definite_integral>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 derivative_at

Tells you the slope of a series at one point of your interval. Use it when you want one slope, not a series.

    my $value = derivative_at($interval, \@coeffs, $t);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<t> (number): the point, in the units of the interval. It must be finite.
Result: a number. The slope at C<t>, in the units of the curve per unit of the interval.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<t> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $slope = derivative_at( [ 0, 2 ], [ 1.5, 2, 0.5 ], 1.5 ); printf "%.6f\n", $slope;

=head2 derivative_at_f32

Single precision of L</derivative_at>. Use the call and example above with C<derivative_at_f32> in place of C<derivative_at>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 derivative_n

Gives you the series of the m-th slope of a curve. Use it when you want the slope of the slope, or higher.

    derivative_n($interval, \@coeffs, $m, \@out);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<m> (integer): how many times to take the slope. It must not be negative. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the m-th slope series, in C<out>. If C<m> is not below the length of C<coeffs>, all of them are zero.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, C<m> is negative, or C<out> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @out = (0) x 3; derivative_n( [ 0, 2 ], [ 1.5, 2, 0.5 ], 2, \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 derivative_n_f32

Single precision of L</derivative_n>. Use the call and example above with C<derivative_n_f32> in place of C<derivative_n>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 integral_between

Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the interval.

    my $value = integral_between($interval, \@coeffs, $u, $v);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<u> (number): the start point, in the units of the interval. It must be finite. C<v> (number): the end point, in the same units. It must be finite.
Result: a number. The area from C<u> to C<v>, in the units of the curve times the units of the interval. It is negative when C<v> is below C<u>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<u> or C<v> is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my $area = integral_between( [ 0, 2 ], [ 1.5, 2, 0.5 ], 0, 1 ); printf "%.6f\n", $area;

=head2 integral_between_f32

Single precision of L</integral_between>. Use the call and example above with C<integral_between_f32> in place of C<integral_between>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 clenshaw_curtis_weights

Gives you the weights of an area rule for n second-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1.

    clenshaw_curtis_weights(\@out);

C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.
Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each second-kind point. They have no unit.
Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>.

    my @out = (0) x 3; clenshaw_curtis_weights( \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 clenshaw_curtis_weights_f32

Single precision of L</clenshaw_curtis_weights>. Use the call and example above with C<clenshaw_curtis_weights_f32> in place of C<clenshaw_curtis_weights>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 fejer_weights

Gives you the weights of an area rule for n first-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1.

    fejer_weights(\@out);

C<out> (array reference of numbers): an empty list to fill. Its length n is the number of points. Allowed: 1 to 4097.
Result: nothing (C<undef>): the function fills the array that you give it. n weights, one for each first-kind point. They have no unit.
Errors: C<out> has length 0, or length above 4097. Classes: C<EmptySlice>, C<TooLarge>.

    my @out = (0) x 3; fejer_weights( \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 fejer_weights_f32

Single precision of L</fejer_weights>. Use the call and example above with C<fejer_weights_f32> in place of C<fejer_weights>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_add

Adds two series. Use it when you add two curves that live on the same interval.

    series_add(\@a, \@b, \@out);

C<a> (array reference of numbers): the first series. Length 1 to 4097. Each must be finite. C<b> (array reference of numbers): the second series, with the same rules. The lengths may differ. C<out> (array reference of numbers): an empty list to fill. Its length must equal the longer of the two.
Result: nothing (C<undef>): the function fills the array that you give it. The sum series, in C<out>.
Errors: C<a> or C<b> is empty, longer than 4097, or holds a number that is not finite, or C<out> has the wrong length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @out = (0) x 3; series_add( [ 1, 2 ], [ 0.5, 0.5, 0.25 ], \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 series_add_f32

Single precision of L</series_add>. Use the call and example above with C<series_add_f32> in place of C<series_add>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_multiply

Multiplies two series. Use it when you multiply two curves that live on the same interval.

    series_multiply(\@a, \@b, \@out);

C<a> (array reference of numbers): the first series. Length 1 to 4097. Each must be finite. C<b> (array reference of numbers): the second series, with the same rules. C<out> (array reference of numbers): an empty list to fill. Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost.
Result: nothing (C<undef>): the function fills the array that you give it. The product series, in C<out>. Terms that do not fit in C<out> are dropped.
Errors: C<a> or C<b> is empty, longer than 4097, or holds a number that is not finite, or C<out> has length 0 or above 4097. Classes: C<EmptySlice>, C<EmptySlice>, C<TooLarge>, C<InvalidInput>.

    my @out = (0) x 3; series_multiply( [ 1, 1 ], [ 1, 1 ], \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 series_multiply_f32

Single precision of L</series_multiply>. Use the call and example above with C<series_multiply_f32> in place of C<series_multiply>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_multiply_x

Multiplies a series by the plain variable x. Use it to build a curve step by step.

    series_multiply_x(\@coeffs, \@out);

C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. Its length must be one more than the length of C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of x times the series, in C<out>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, or C<out> has the wrong length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @out = (0) x 3; series_multiply_x( [ 1, 2 ], \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 series_multiply_x_f32

Single precision of L</series_multiply_x>. Use the call and example above with C<series_multiply_x_f32> in place of C<series_multiply_x>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_from_monomial

Turns a list of powers of x into a Chebyshev series. Use it when your curve comes as a plain polynomial.

    series_from_monomial(\@a, \@out);

C<a> (array reference of numbers): the coefficients of 1, x, x squared, and so on. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<a>.
Result: nothing (C<undef>): the function fills the array that you give it. The Chebyshev coefficients, in C<out>.
Errors: C<a> is empty or longer than 4097, a number is not finite, or C<out> has a different length. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>.

    my @out = (0) x 3; series_from_monomial( [ 1, 2, 3 ], \@out ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 series_from_monomial_f32

Single precision of L</series_from_monomial>. Use the call and example above with C<series_from_monomial_f32> in place of C<series_from_monomial>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_to_monomial

Turns a Chebyshev series into a list of powers of x. Use it when you need a plain polynomial.

    series_to_monomial(\@coeffs, \@out, \@work);

C<coeffs> (array reference of numbers): the series. Length 1 to 4097. Each must be finite. C<out> (array reference of numbers): an empty list to fill. It must have the same length as C<coeffs>. C<work> (array reference of numbers): a work slice with at least 2 times n entries, where n is the length of C<coeffs>.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of 1, x, x squared, and so on, in C<out>.
Errors: C<coeffs> is empty or longer than 4097, a coefficient is not finite, C<out> has a different length, or C<work> is too short. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<SliceTooShort>.

    my @out  = (0) x 3; my @work = (0) x 6; series_to_monomial( [ 2.5, 2, 1.5 ], \@out, \@work ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;

=head2 series_to_monomial_f32

Single precision of L</series_to_monomial>. Use the call and example above with C<series_to_monomial_f32> in place of C<series_to_monomial>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_quotient

Divides one series by another. Use it when you divide two curves on the interval from -1 to 1.

    series_quotient(\@a, \@b, \@coeffs, \@work);

C<a> (array reference of numbers): the top series. C<b> (array reference of numbers): the bottom series. It must not be zero anywhere on the interval. Length 1 to 4097, each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. Its length n is the number of terms of the answer. C<work> (array reference of numbers): a work slice with at least 2 times n entries.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of the quotient, in C<coeffs>.
Errors: C<a>, C<b> or C<coeffs> is empty, longer than 4097, or holds a number that is not finite, C<work> is too short, or C<b> is zero or gives a quotient that is not finite. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>.

    my @coeffs = (0) x 4; my @work   = (0) x 8; series_quotient( [1], [ 2, 0.5 ], \@coeffs, \@work ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;

=head2 series_quotient_f32

Single precision of L</series_quotient>. Use the call and example above with C<series_quotient_f32> in place of C<series_quotient>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_compose

Puts one series inside another. Use it to get f of g of x.

    series_compose(\@f, \@g, \@coeffs, \@work);

C<f> (array reference of numbers): the outer series. C<g> (array reference of numbers): the inner series. Its values must stay between -1 and 1. Length 1 to 4097, each must be finite. C<coeffs> (array reference of numbers): an empty list to fill. Its length n is the number of terms of the answer. C<work> (array reference of numbers): a work slice with at least 2 times n entries.
Result: nothing (C<undef>): the function fills the array that you give it. The coefficients of f of g, in C<coeffs>.
Errors: C<f>, C<g> or C<coeffs> is empty, longer than 4097, or holds a number that is not finite, C<work> is too short, or C<g> leaves the range -1 to 1. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>.

    my @coeffs = (0) x 2; my @work   = (0) x 4; series_compose( [ 1, 1 ], [ 0.5, 0.25 ], \@coeffs, \@work ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;

=head2 series_compose_f32

Single precision of L</series_compose>. Use the call and example above with C<series_compose_f32> in place of C<series_compose>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 hessenberg_eigenvalues

Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

    hessenberg_eigenvalues(\@h, $n, \@re, \@im);

C<h> (array reference of numbers): the table, as n times n numbers, row by row. The function changes it. Numbers on and above the first lower diagonal must be finite. C<n> (integer): the size, from 1 to 256. C<re> (array reference of numbers): an empty list of length n for the real parts. C<im> (array reference of numbers): an empty list of length n for the imaginary parts.
Result: nothing (C<undef>): the function fills the array that you give it. The eigenvalues, as real parts in C<re> and imaginary parts in C<im>.
Errors: C<n> is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps. Classes: C<TooLarge>, C<InvalidInput>, C<LengthMismatch>, C<NoConvergence>.

    my @h  = ( 2, 1, 1, 2 ); my @re = (0) x 2; my @im = (0) x 2; hessenberg_eigenvalues( \@h, 2, \@re, \@im ); printf "[%s] [%s]\n", join( ' ', map { sprintf '%.6f', $_ } @re ), join( ' ', map { sprintf '%.6f', $_ } @im );

=head2 hessenberg_eigenvalues_f32

Single precision of L</hessenberg_eigenvalues>. Use the call and example above with C<hessenberg_eigenvalues_f32> in place of C<hessenberg_eigenvalues>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 roots

Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

    my $count = roots($interval, \@coeffs, \@out, \@work);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. C<out> (array reference of numbers): an empty list to fill. It must hold at least d entries, where d is the degree. C<work> (array reference of numbers): a work slice with at least d times d plus 2 times d entries.
Result: an integer. The number of real roots found. The roots are in the start of C<out>, in rising order, in the units of the interval.
Errors: C<coeffs> has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, C<out> or C<work> is too short, or the eigenvalue step does not finish. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>, C<NoConvergence>.

    my @out  = (0); my @work = (0) x 3; my $n = roots( [ -1, 1 ], [ 0.25, 1 ], \@out, \@work ); printf "%d [%s]\n", $n, join ' ', map { sprintf '%.6f', $_ } @out[ 0 .. $n - 1 ];

=head2 roots_f32

Single precision of L</roots>. Use the call and example above with C<roots_f32> in place of C<roots>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head2 series_extrema

Finds the lowest and the highest value of a curve on its interval. Use it when you want to know the range of a curve.

    my $extrema = series_extrema($interval, \@coeffs, \@work);

C<interval> (array reference C<[a, b]>): the range of the series. C<coeffs> (array reference of numbers): the series. Each must be finite. The degree must be at most 256. C<work> (array reference of numbers): a work slice with at least n plus d times d plus 2 times d entries, where n is the length of C<coeffs> and d is the degree.
Result: an array reference with 4 numbers. Four numbers: the place of the lowest value, the lowest value, the place of the highest value, and the highest value. When values tie, the smallest place wins.
Errors: C<coeffs> has a number that is not finite, is empty, or is longer than 4097. It also fails when the degree is above 256, C<work> is too short, or the eigenvalue step does not finish. Classes: C<EmptySlice>, C<TooLarge>, C<InvalidInput>, C<SliceTooShort>, C<NoConvergence>.

    my @work = (0) x 12; my $ext = series_extrema( [ 0, 2 ], [ 1.5, 0, 0.5 ], \@work ); printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @{$ext};

=head2 series_extrema_f32

Single precision of L</series_extrema>. Use the call and example above with C<series_extrema_f32> in place of C<series_extrema>. The inputs, limits, result and errors are the same. Numeric values use C<float>.

=head1 ERRORS

A nonzero C status throws an object derived from L<Math::RiceMath::Cheb::Error>. Catch it with C<eval>. Save C<$@> at once. Use C<ref> and C<isa> to check its class. The class names below have the prefix C<Math::RiceMath::Cheb::Error::>.

=over 4

=item C<InvalidInput> (kind 1)

A number is not finite or is outside its domain. An interval can also be invalid.

=item C<TooLarge> (kind 2)

A length, degree or order is above its limit.

=item C<LengthMismatch> (kind 3)

Array lengths do not match the required lengths.

=item C<SliceTooShort> (kind 4)

An output or work array is too short.

=item C<EmptySlice> (kind 5)

A required array is empty.

=item C<NoConvergence> (kind 6)

An adaptive approximation or eigenvalue method did not finish.

=item C<NullPointer> (kind 7)

C received a null pointer with a positive length.

=item C<Panic> (kind 8)

C caught a Rust panic.

=item C<UnknownError> (kind 9)

C returned an unknown error.

=item C<LibraryNotFound>

The loader did not find the shared library. No C call took place. Set C<RICEMATH_CHEB_LIB> to the full path of the library file.

=item C<Ok> (kind 0)

The error module defines this subclass for the success kind. Success does not throw it.

=back

All subclasses inherit the base accessors: C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, C<position>, C<expected>, C<found>, C<index>, C<expected_value>, C<found_value> and C<message>. C<field> keeps the Rust core name, such as C<coeffs>. C<position> is the zero-based C argument position, or -1 when absent. A detail number that C did not set is C<undef>. String conversion gives C<message>. C<LibraryNotFound> has a message; its C detail fields are unset. The base method C<throw> takes named fields and throws an object of its class. C<from_detail> builds an object from a C detail record and a kind name.

A callback exception is caught before it crosses C. The binding throws the same
string or object again after the call. Callbacks can call other library routines. Each call has its own buffers and detail record. A wrong Perl argument count throws a text error before the C call.

=head1 NUMBER TYPES AND ACCURACY

The base forms convert Perl numbers to C<double>. The C<_f32> forms round
numbers and callback results to C<float>. Arrays hold plain Perl numbers. Counts and orders, such as C<m> and C<n>, are integers passed as C<size_t>. There is no separate exact-integer or string arithmetic interface. Numeric strings use Perl and FFI numeric conversion, as do other numeric scalars. The binding does not promise arbitrary precision integer or decimal results.

For equal input bits and callback values, results equal the Rust core bits. Tests replay core results in both precisions. They compare result bits, status
codes and error details. Accuracy follows the Rust core tolerances. Evaluation accuracy applies on the series interval. Changing from powers of x
to a long Chebyshev series can lose accuracy. Roots have no guarantee for a double root.

=head1 SEE ALSO

L<Math::RiceMath::Cheb::Error>, L<Math::RiceMath::Cheb::FFI>, L<Math::RiceMath>, L<FFI::Platypus>, L<https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-cheb/issues>. Read the module page at L<https://metacpan.org/pod/Math::RiceMath::Cheb>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.

This software is licensed under MIT OR Apache-2.0. See the LICENSE file in the distribution and L<https://justanyone.com>.

=cut
