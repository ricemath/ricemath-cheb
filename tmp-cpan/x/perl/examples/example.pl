package main;
use strict;
use warnings;
use Carp                 qw(croak);
use Math::RiceMath::Cheb qw(chebyshev_points_second_f32 from_fn eval_series_on
    definite_integral roots eval_series);

my @points = (0) x 3;
chebyshev_points_second_f32( \@points );
printf "points: %.0f %.0f %.0f\n", @points;

my $interval = [ 0, 2 ];
my @coeffs   = (0) x 5;
my @work     = (0) x 5;
from_fn( sub { return $_[0] * $_[0] }, $interval, \@coeffs, \@work );
printf "value: %.6f\n",    eval_series_on( $interval, \@coeffs, 1.5 );
printf "integral: %.6f\n", definite_integral( $interval, \@coeffs );

my @roots   = (0);
my @scratch = (0) x 3;
my $count   = roots( [ -1, 1 ], [ 0.25, 1 ], \@roots, \@scratch );
printf "roots: %d %.6f\n", $count, $roots[0];

my $ok    = eval { eval_series( [], 0 ); 1 };
my $error = $@;
croak 'Expected EmptySlice'
    if $ok
    || !ref $error
    || !$error->isa('Math::RiceMath::Cheb::Error::EmptySlice');
printf "error: %s at %s (status %d)\n", $error->kind_name, $error->field, $error->status;

1;
