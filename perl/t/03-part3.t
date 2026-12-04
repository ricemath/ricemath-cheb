package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Cheb ();
use FindBin qw($Bin);

my @names = qw(barycentric_weights_second barycentric_weights_first barycentric_eval
    barycentric_eval_first barycentric_derivative barycentric_derivative_first roots
    series_extrema values_to_coeffs coeffs_to_values values_first_to_coeffs
    coeffs_to_values_first from_fn_adaptive from_fn series_quotient series_compose);
for my $name (@names) {
    for my $suffix ( q{}, q{_f32} ) {
        ok( Math::RiceMath::Cheb->can( $name . $suffix ), "Given the module, then $name$suffix exists" );
    }
}
done_testing;
1;
