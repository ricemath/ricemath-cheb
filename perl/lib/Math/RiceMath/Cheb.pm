package Math::RiceMath::Cheb;

use strict;
use warnings;

use Exporter 'import';

our $VERSION = '0.1.0';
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
    [ qw(chebyshev_points_second rm_cheb_chebyshev_points_second), [qw(out:m)],                 0 ],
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

=head1 FUNCTIONS

=over 4

=item series_add / series_add_f32

    series_add(a, b, out);

=item series_multiply / series_multiply_f32

    series_multiply(a, b, out);

=item series_multiply_x / series_multiply_x_f32

    series_multiply_x(coeffs, out);

=item series_from_monomial / series_from_monomial_f32

    series_from_monomial(a, out);

=item series_to_monomial / series_to_monomial_f32

    series_to_monomial(coeffs, out, work);

=item derivative / derivative_f32

    derivative(interval, coeffs, out);

=item integral / integral_f32

    integral(interval, coeffs, out);

=item definite_integral / definite_integral_f32

    definite_integral(interval, coeffs);

=item derivative_at / derivative_at_f32

    derivative_at(interval, coeffs, t);

=item derivative_n / derivative_n_f32

    derivative_n(interval, coeffs, m, out);

=item integral_between / integral_between_f32

    integral_between(interval, coeffs, u, v);

=item clenshaw_curtis_weights / clenshaw_curtis_weights_f32

    clenshaw_curtis_weights(out);

=item fejer_weights / fejer_weights_f32

    fejer_weights(out);

=item eval_series / eval_series_f32

    eval_series(coeffs, x);

=item eval_series_on / eval_series_on_f32

    eval_series_on(interval, coeffs, t);

=item hessenberg_eigenvalues / hessenberg_eigenvalues_f32

    hessenberg_eigenvalues(h, n, re, im);

=item chebyshev_points_first / chebyshev_points_first_f32

    chebyshev_points_first(out);

=item chebyshev_points_second / chebyshev_points_second_f32

    chebyshev_points_second(out);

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
