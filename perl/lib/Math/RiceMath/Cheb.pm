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

Math::RiceMath::Cheb - Chebyshev routines over the ricemath-cheb C library

=head1 SYNOPSIS

    use Math::RiceMath::Cheb ();
    print "version $Math::RiceMath::Cheb::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-cheb crate with FFI::Platypus.
Slices are array references. Output and work arrays have the required length
before the call. Each writable argument receives its C result on success.
An interval is an array reference [a, b]. Scalar functions return a number.
The _f32 forms round inputs and outputs to the C float type.
roots returns the root count. from_fn_adaptive returns the chopped length.
series_extrema returns [min location, min value, max location, max value].
from_fn and from_fn_adaptive take a code reference as f. A callback exception
is caught before it crosses C and is thrown again unchanged after the call.
Callbacks may call other library routines. Each call keeps its own storage.

=head1 FUNCTIONS

=over 4

=item series_add / series_add_f32

=item series_multiply / series_multiply_f32

=item series_multiply_x / series_multiply_x_f32

=item series_from_monomial(a, out) / series_from_monomial_f32

=item series_to_monomial / series_to_monomial_f32

=item derivative / derivative_f32

=item integral / integral_f32

=item definite_integral / definite_integral_f32

=item derivative_at / derivative_at_f32

=item derivative_n / derivative_n_f32

=item integral_between(interval, coeffs, u, v) / integral_between_f32

=item clenshaw_curtis_weights(out) / clenshaw_curtis_weights_f32

=item fejer_weights / fejer_weights_f32

=item eval_series / eval_series_f32

=item eval_series_on / eval_series_on_f32

=item hessenberg_eigenvalues(h, n, re, im) / hessenberg_eigenvalues_f32

=item chebyshev_points_first(out) / chebyshev_points_first_f32

=item chebyshev_points_second(out) / chebyshev_points_second_f32

=item barycentric_weights_second(out) / barycentric_weights_second_f32

=item barycentric_weights_first(out) / barycentric_weights_first_f32

=item barycentric_eval(values, x) / barycentric_eval_f32

=item barycentric_eval_first(values, x) / barycentric_eval_first_f32

=item barycentric_derivative(values, x) / barycentric_derivative_f32

=item barycentric_derivative_first(values, x) / barycentric_derivative_first_f32

=item roots(interval, coeffs, out, work) / roots_f32

=item series_extrema(interval, coeffs, work) / series_extrema_f32

=item values_to_coeffs(values, coeffs) / values_to_coeffs_f32

=item coeffs_to_values(coeffs, values) / coeffs_to_values_f32

=item values_first_to_coeffs(values, coeffs) / values_first_to_coeffs_f32

=item coeffs_to_values_first(coeffs, values) / coeffs_to_values_first_f32

=item from_fn_adaptive(f, interval, tol, coeffs, work) / from_fn_adaptive_f32

=item from_fn(f, interval, coeffs, work) / from_fn_f32

=item series_quotient(a, b, coeffs, work) / series_quotient_f32

=item series_compose(f, g, coeffs, work) / series_compose_f32

=back

=head1 ERRORS

A nonzero C status throws a Math::RiceMath::Cheb::Error subclass.
The object has the C status, kind, kind_name, field, reason and position.
Only numbers marked by the C detail set bits are defined.
See L<Math::RiceMath::Cheb::Error>. A missing library throws LibraryNotFound.
Set RICEMATH_CHEB_LIB to select a shared library. Otherwise the loader uses
libricemath_cheb_capi.so (.dylib on macOS) in target/release under the repository root.

=head1 LICENSE

MIT OR Apache-2.0

=cut
